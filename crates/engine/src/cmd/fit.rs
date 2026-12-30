//! Curve fitting (personal Excel-parity branch): trendline coefficients written to cells
//! (`chart.trendlineCoefficients`, from the Format Chart pane) and arbitrary-function
//! least-squares fitting (`data.curveFit`, Data › Analysis › Curve Fit, next to Solver).
//!
//! The fit is Levenberg–Marquardt on the residuals directly, not the Solver engine: Solver
//! optimises a workbook objective cell by projected gradient descent, so using it would mean
//! writing helper cells and a sum-of-squares formula into the sheet and recalculating the
//! workbook at every evaluation. LM here evaluates the user's formula in-process (the formula
//! parser's tree, a small numeric subset), needs no helper cells, and converges in a handful
//! of iterations on the smooth models curve fitting is for. Optional parameter bounds are
//! kept by clamping trial steps; optional per-point weights give weighted least squares.
//!
//! Everything is validated before anything is written: a refused call leaves the workbook
//! and the undo history untouched. A successful call writes values (not formulas) in one
//! undo step.

use gridcraft_core::{CellRef, MAX_COLS, MAX_ROWS, RangeRef, Value};
use gridcraft_formula::{BinOp, Expr, UnOp};
use gridcraft_model::{ChartKind, Series, TrendlineKind, Workbook};
use serde_json::{Value as Json, json};

use super::whatif::parse_range;
use super::{CommandSpec, Result, Session, bad, bool_param, cmd, edit, has_doc, split_sheet, str_param, u32_param};

const TREND_CMD: &str = "chart.trendlineCoefficients";
const FIT_CMD: &str = "data.curveFit";
/// Most parameters a fit may have (the normal equations are dense).
const MAX_PARAMS: usize = 20;
/// Most data points a fit reads.
const MAX_POINTS: usize = 100_000;
/// Points sampled for the fitted-curve helper series on a scatter chart.
const CURVE_POINTS: usize = 101;
/// Name of the helper series a fit adds to (or replaces on) a scatter chart.
const FIT_SERIES_NAME: &str = "Curve fit";

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "chart.trendlineCoefficients",
            "Write Trendline Coefficients to Cells",
            ["Chart Design", "Analysis"],
            None,
            "{chart?: id (default the last chart on the active sheet), series?: index (default 0), trendline?: index (default 0), at?: \"B20\" (top-left of the output; default the active cell)} → {equation, coefficients: [{label, value}], rSquared, range}. Writes the equation text, each coefficient (label and value) and R² as values in two columns from `at`, in one undo step. Linear, exponential, logarithmic, power and polynomial (every coefficient) trendlines; a moving average has no coefficients and is refused.",
            has_doc,
            trendline_coefficients
        ),
        cmd!(
            "data.curveFit",
            "Curve Fit…",
            ["Data", "Analysis"],
            None,
            "{formula: \"a*EXP(-b*x)+c\" (y as a function of x and the parameters; + - * / ^, EXP LN LOG LOG10 SQRT ABS SIN COS TAN ASIN ACOS ATAN SINH COSH TANH POWER, PI()), parameters: \"a=10, b=0.5 [0, 2], c\" (initial values, optional [min, max] bounds; an initial value may be a cell, \"a=D3\", to re-fit from earlier results) or [{name, initial|cell, min?, max?}], xRange: \"A2:A21\", yRange: \"B2:B21\", weightsRange?: \"C2:C21\" (weighted least squares), at?: \"D2\" (top-left of the results; default two columns right of the y range), residuals?: bool (write y - fitted under the results), overlay?: bool (add/replace the fitted curve on a scatter chart as a helper series over points written under the results), chart?: id (for overlay; default the last chart)} → {parameters: [{name, value, initial}], rSquared, rmse, points, iterations, converged, range}. Least squares by Levenberg-Marquardt; at most 20 parameters and 100000 points, more points than parameters. Refused whole, nothing written, on a bad formula, mismatched or non-numeric ranges, or invalid bounds. One undo step.",
            has_doc,
            curve_fit
        ),
    ]
}

// ---------------------------------------------------------------- shared helpers

/// The output anchor: `at` (a cell, optionally sheet-qualified to the active sheet), else
/// `default`.
fn anchor(s: &Session, p: &Json, cmd: &str, default: CellRef) -> Result<CellRef> {
    let Some(t) = str_param(p, "at").map(str::trim).filter(|t| !t.is_empty()) else { return Ok(default) };
    let (sh, body) = split_sheet(t);
    if let Some(name) = sh
        && s.doc()?.wb.sheet_index(&name) != Some(s.doc()?.wb.active_sheet())
    {
        return Err(bad(cmd, format!("`at` names sheet `{name}`; results are written on the active sheet")));
    }
    CellRef::parse(body.trim()).ok_or_else(|| bad(cmd, format!("`at` is not a cell: `{t}`")))
}

/// Checks a `rows` × 2 output block at `at` fits on the sheet.
fn check_block(cmd: &str, at: CellRef, rows: usize) -> Result<()> {
    if at.col + 1 >= MAX_COLS || u64::from(at.row) + rows as u64 > u64::from(MAX_ROWS) {
        return Err(bad(cmd, format!("the results do not fit on the sheet from {}", at.a1())));
    }
    Ok(())
}

/// Writes label/value rows from `at` inside an edit, touching every cell.
fn write_rows(cx: &mut super::Ctx, sheet: usize, at: CellRef, rows: &[(String, Value)]) -> Result<()> {
    let sh = cx.sheet_mut(sheet)?;
    for (i, (label, value)) in rows.iter().enumerate() {
        let row = at.row + i as u32;
        sh.set_value(CellRef::new(row, at.col), Value::text(label.clone()));
        sh.set_value(CellRef::new(row, at.col + 1), value.clone());
    }
    for i in 0..rows.len() {
        cx.touch(sheet, CellRef::new(at.row + i as u32, at.col));
        cx.touch(sheet, CellRef::new(at.row + i as u32, at.col + 1));
    }
    Ok(())
}

fn num_value(v: f64) -> Value {
    Value::Number(v)
}

// ---------------------------------------------------------------- trendline coefficients

fn trendline_coefficients(s: &mut Session, p: &Json) -> Result<Json> {
    let d = s.doc()?;
    let si = d.wb.active_sheet();
    let sh = d.wb.sheet(si).ok_or_else(|| bad(TREND_CMD, "no sheet"))?;
    let ci = match u32_param(p, "chart").or_else(|| p.get("chart").and_then(Json::as_str).and_then(|t| t.trim().parse().ok())) {
        Some(id) => sh.charts.iter().position(|c| c.id == id),
        None => sh.charts.len().checked_sub(1),
    }
    .ok_or_else(|| bad(TREND_CMD, "no chart on this sheet (select a chart first)"))?;
    let chart = sh.charts.get(ci).ok_or_else(|| bad(TREND_CMD, "no such chart"))?.clone();
    let series_idx = u32_param(p, "series").unwrap_or(0) as usize;
    let trend_idx = u32_param(p, "trendline").unwrap_or(0) as usize;
    let series = chart.series.get(series_idx).ok_or_else(|| bad(TREND_CMD, format!("the chart has no series {}", series_idx + 1)))?;
    let spec = series
        .trendlines
        .get(trend_idx)
        .ok_or_else(|| bad(TREND_CMD, "that series has no trendline (add one with Add Chart Element › Trendline first)"))?
        .clone();
    if matches!(spec.kind, TrendlineKind::MovingAverage(_)) {
        return Err(bad(TREND_CMD, "a moving-average trendline has no coefficients to write"));
    }
    // The points the renderer fits: scatter/bubble series use their x values, category
    // series are fitted against the category number 1..n.
    let data = gridcraft_chart::resolve(&d.wb, si, &chart);
    let sd = data.series.get(series_idx).ok_or_else(|| bad(TREND_CMD, "that series has no data"))?;
    let scatter = matches!(sd.kind, ChartKind::Scatter | ChartKind::ScatterLines | ChartKind::Bubble);
    let pts: Vec<(f64, f64)> = sd
        .values
        .iter()
        .enumerate()
        .filter_map(|(j, v)| {
            let y = (*v)?;
            let x = if scatter { sd.x.as_ref().and_then(|xs| xs.get(j).copied().flatten())? } else { (j + 1) as f64 };
            Some((x, y))
        })
        .collect();
    let fit = gridcraft_chart::trendline_coefficients(&spec, &pts)
        .ok_or_else(|| bad(TREND_CMD, "the trendline cannot be fitted to this series (too few usable points, or all x equal)"))?;
    let at = anchor(s, p, TREND_CMD, s.doc()?.selection.active)?;
    let mut rows: Vec<(String, Value)> = vec![("Equation".into(), Value::text(fit.equation.clone()))];
    rows.extend(fit.coefficients.iter().map(|(label, v)| (label.clone(), num_value(*v))));
    rows.push(("R²".into(), fit.r2.map_or_else(|| Value::text("n/a"), num_value)));
    check_block(TREND_CMD, at, rows.len())?;
    let range = RangeRef::new(at, CellRef::new(at.row + rows.len() as u32 - 1, at.col + 1)).a1();
    let out = json!({
        "equation": fit.equation,
        "coefficients": fit.coefficients.iter().map(|(label, v)| json!({"label": label, "value": v})).collect::<Vec<_>>(),
        "rSquared": fit.r2,
        "range": range,
    });
    edit(s, |cx| write_rows(cx, si, at, &rows))?;
    Ok(out)
}

// ---------------------------------------------------------------- the model formula

/// The formula without a leading `=` or `y =`, as people write it either way.
fn normalize_formula(text: &str) -> &str {
    let mut t = text.trim();
    if let Some(rest) = t.strip_prefix('=') {
        t = rest.trim();
    }
    if (t.starts_with('y') || t.starts_with('Y'))
        && let Some(rest) = t[1..].trim_start().strip_prefix('=')
    {
        t = rest.trim();
    }
    t
}

/// A parsed `y = f(x; params)` model.
struct Model {
    expr: Expr,
    names: Vec<String>,
}

impl Model {
    /// Parses and validates the formula against the parameter names. Every name used must
    /// be `x`, a parameter, or a constant (`pi`, `e`); cell references are refused so a
    /// parameter cannot silently mean a cell.
    fn parse(text: &str, names: &[String]) -> Result<Model> {
        let t = normalize_formula(text);
        if t.is_empty() {
            return Err(bad(FIT_CMD, "the formula is empty"));
        }
        let expr = gridcraft_formula::parse(t).map_err(|e| bad(FIT_CMD, format!("the formula does not parse: {}", e.msg)))?;
        let mut used_x = false;
        let mut check = |e: &Expr| -> Result<()> {
            match e {
                Expr::Number(_) | Expr::Paren(_) | Expr::Unary(UnOp::Neg | UnOp::Plus | UnOp::Percent, _) => Ok(()),
                Expr::Name(n) => {
                    if n.eq_ignore_ascii_case("x") {
                        used_x = true;
                        Ok(())
                    } else if names.iter().any(|p| p.eq_ignore_ascii_case(n)) || n.eq_ignore_ascii_case("pi") || n.eq_ignore_ascii_case("e") {
                        Ok(())
                    } else {
                        Err(bad(FIT_CMD, format!("`{n}` in the formula is not x or one of the parameters ({})", names.join(", "))))
                    }
                }
                Expr::Binary(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Pow, _, _) => Ok(()),
                Expr::Call(f, args) => {
                    let arity = match f.as_str() {
                        "EXP" | "LN" | "LOG10" | "SQRT" | "ABS" | "SIN" | "COS" | "TAN" | "ASIN" | "ACOS" | "ATAN" | "SINH" | "COSH" | "TANH" => {
                            Some(1)
                        }
                        "POWER" => Some(2),
                        // LOG(x) is base 10, as in Excel.
                        "LOG" if args.len() == 1 || args.len() == 2 => return Ok(()),
                        "PI" => Some(0),
                        _ => None,
                    };
                    match arity {
                        Some(n) if args.len() == n => Ok(()),
                        Some(n) => Err(bad(FIT_CMD, format!("{f} takes {n} argument(s) in a fit formula"))),
                        None => Err(bad(
                            FIT_CMD,
                            format!(
                                "{f} is not supported in a fit formula (use EXP, LN, LOG, LOG10, SQRT, ABS, SIN, COS, TAN, ASIN, ACOS, ATAN, SINH, COSH, TANH, POWER, PI)"
                            ),
                        )),
                    }
                }
                Expr::Ref(_) => {
                    Err(bad(FIT_CMD, "the formula holds a cell reference; use x and the parameter names (a name like B2 reads as a cell)"))
                }
                _ => Err(bad(
                    FIT_CMD,
                    "that part of the formula is not supported in a fit (numbers, x, parameters, + - * / ^ and the listed functions only)",
                )),
            }
        };
        let mut err = None;
        expr.walk(&mut |e| {
            if err.is_none()
                && let Err(x) = check(e)
            {
                err = Some(x);
            }
        });
        if let Some(e) = err {
            return Err(e);
        }
        if !used_x {
            return Err(bad(FIT_CMD, "the formula does not use x"));
        }
        for n in names {
            let mut used = false;
            expr.walk(&mut |e| {
                if let Expr::Name(m) = e
                    && m.eq_ignore_ascii_case(n)
                {
                    used = true;
                }
            });
            if !used {
                return Err(bad(FIT_CMD, format!("parameter `{n}` does not appear in the formula")));
            }
        }
        Ok(Model { expr, names: names.to_vec() })
    }

    fn eval(&self, x: f64, params: &[f64]) -> f64 {
        eval_expr(&self.expr, x, &self.names, params)
    }
}

fn eval_expr(e: &Expr, x: f64, names: &[String], params: &[f64]) -> f64 {
    match e {
        Expr::Number(n) => *n,
        Expr::Name(n) => {
            if n.eq_ignore_ascii_case("x") {
                x
            } else if n.eq_ignore_ascii_case("pi") {
                std::f64::consts::PI
            } else if n.eq_ignore_ascii_case("e") {
                std::f64::consts::E
            } else {
                names.iter().position(|p| p.eq_ignore_ascii_case(n)).and_then(|i| params.get(i).copied()).unwrap_or(f64::NAN)
            }
        }
        Expr::Paren(inner) => eval_expr(inner, x, names, params),
        Expr::Unary(op, inner) => {
            let v = eval_expr(inner, x, names, params);
            match op {
                UnOp::Neg => -v,
                UnOp::Percent => v / 100.0,
                _ => v,
            }
        }
        Expr::Binary(op, a, b) => {
            let (a, b) = (eval_expr(a, x, names, params), eval_expr(b, x, names, params));
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                BinOp::Pow => a.powf(b),
                _ => f64::NAN,
            }
        }
        Expr::Call(f, args) => {
            let a = |i: usize| args.get(i).map_or(f64::NAN, |e| eval_expr(e, x, names, params));
            match f.as_str() {
                "EXP" => a(0).exp(),
                "LN" => a(0).ln(),
                "LOG10" => a(0).log10(),
                "LOG" => {
                    if args.len() == 1 {
                        a(0).log10()
                    } else {
                        a(0).log(a(1))
                    }
                }
                "SQRT" => a(0).sqrt(),
                "ABS" => a(0).abs(),
                "SIN" => a(0).sin(),
                "COS" => a(0).cos(),
                "TAN" => a(0).tan(),
                "ASIN" => a(0).asin(),
                "ACOS" => a(0).acos(),
                "ATAN" => a(0).atan(),
                "SINH" => a(0).sinh(),
                "COSH" => a(0).cosh(),
                "TANH" => a(0).tanh(),
                "POWER" => a(0).powf(a(1)),
                "PI" => std::f64::consts::PI,
                _ => f64::NAN,
            }
        }
        _ => f64::NAN,
    }
}

// ---------------------------------------------------------------- parameters

struct Param {
    name: String,
    initial: f64,
    min: Option<f64>,
    max: Option<f64>,
}

fn valid_name(n: &str) -> bool {
    !n.is_empty()
        && n.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !n.eq_ignore_ascii_case("x")
        && !n.eq_ignore_ascii_case("pi")
        && !n.eq_ignore_ascii_case("e")
        && CellRef::parse(n).is_none()
}

/// One initial value: a number, or a cell reference whose number is read (re-fitting from
/// an earlier results block).
fn initial_value(wb: &Workbook, text: &str, name: &str) -> Result<f64> {
    let t = text.trim();
    if let Ok(v) = t.parse::<f64>() {
        return if v.is_finite() { Ok(v) } else { Err(bad(FIT_CMD, format!("the initial value of `{name}` is not finite"))) };
    }
    let (sh, body) = split_sheet(t);
    if let Some(c) = CellRef::parse(body.trim()) {
        let si = match sh {
            Some(sheet) => wb.sheet_index(&sheet).ok_or_else(|| bad(FIT_CMD, format!("no sheet named `{sheet}`")))?,
            None => wb.active_sheet(),
        };
        return match wb.sheet(si).map(|s| s.value(c)) {
            Some(Value::Number(v)) if v.is_finite() => Ok(v),
            _ => Err(bad(FIT_CMD, format!("the initial value of `{name}` reads {t}, which does not hold a number"))),
        };
    }
    Err(bad(FIT_CMD, format!("the initial value of `{name}` is not a number or a cell: `{t}`")))
}

fn parse_parameters(wb: &Workbook, p: &Json) -> Result<Vec<Param>> {
    let mut out: Vec<Param> = Vec::new();
    let push = |name: &str, initial: f64, min: Option<f64>, max: Option<f64>, out: &mut Vec<Param>| -> Result<()> {
        let name = name.trim();
        if !valid_name(name) {
            return Err(bad(
                FIT_CMD,
                format!("`{name}` is not a usable parameter name (letters, digits and _, not x/pi/e, and not a cell reference like B2)"),
            ));
        }
        if out.iter().any(|q: &Param| q.name.eq_ignore_ascii_case(name)) {
            return Err(bad(FIT_CMD, format!("parameter `{name}` is listed twice")));
        }
        if !initial.is_finite() {
            return Err(bad(FIT_CMD, format!("the initial value of `{name}` is not finite")));
        }
        if let (Some(lo), Some(hi)) = (min, max)
            && lo >= hi
        {
            return Err(bad(FIT_CMD, format!("the bounds of `{name}` are empty or reversed ([{lo}, {hi}])")));
        }
        if min.is_some_and(|lo| initial < lo) || max.is_some_and(|hi| initial > hi) {
            return Err(bad(FIT_CMD, format!("the initial value of `{name}` ({initial}) is outside its bounds")));
        }
        out.push(Param { name: name.to_string(), initial, min, max });
        Ok(())
    };
    match p.get("parameters") {
        Some(Json::String(text)) => {
            // name [= initial] [[min, max]] entries, split on commas outside [ ].
            let mut parts: Vec<String> = Vec::new();
            let mut depth = 0i32;
            let mut cur = String::new();
            for c in text.chars() {
                match c {
                    '[' => depth += 1,
                    ']' => depth -= 1,
                    ',' if depth == 0 => {
                        parts.push(std::mem::take(&mut cur));
                        continue;
                    }
                    _ => {}
                }
                cur.push(c);
            }
            parts.push(cur);
            for part in parts.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
                let (head, bounds) = match part.split_once('[') {
                    Some((h, b)) => {
                        let b = b.strip_suffix(']').ok_or_else(|| bad(FIT_CMD, format!("the bounds in `{part}` need a closing ]")))?;
                        let (lo, hi) = b.split_once(',').ok_or_else(|| bad(FIT_CMD, format!("bounds are [min, max] in `{part}`")))?;
                        let num = |t: &str| -> Result<Option<f64>> {
                            let t = t.trim();
                            if t.is_empty() {
                                return Ok(None);
                            }
                            t.parse::<f64>()
                                .ok()
                                .filter(|v| v.is_finite())
                                .map(Some)
                                .ok_or_else(|| bad(FIT_CMD, format!("`{t}` in the bounds of `{part}` is not a number")))
                        };
                        (h.trim(), (num(lo)?, num(hi)?))
                    }
                    None => (part, (None, None)),
                };
                let (name, initial) = match head.split_once('=') {
                    Some((n, v)) => (n.trim(), initial_value(wb, v, n.trim())?),
                    None => (head, 1.0),
                };
                push(name, initial, bounds.0, bounds.1, &mut out)?;
            }
        }
        Some(Json::Array(items)) => {
            for item in items {
                let name = item.get("name").and_then(Json::as_str).ok_or_else(|| bad(FIT_CMD, "each parameter needs a `name`"))?;
                let initial = match (item.get("initial").or_else(|| item.get("value")), item.get("cell").and_then(Json::as_str)) {
                    (Some(Json::Number(n)), _) => {
                        n.as_f64().filter(|v| v.is_finite()).ok_or_else(|| bad(FIT_CMD, format!("the initial value of `{name}` is not finite")))?
                    }
                    (Some(Json::String(t)), _) => initial_value(wb, t, name)?,
                    (_, Some(cell)) => initial_value(wb, cell, name)?,
                    _ => 1.0,
                };
                let bound = |k: &str| -> Result<Option<f64>> {
                    match item.get(k) {
                        None | Some(Json::Null) => Ok(None),
                        Some(v) => v
                            .as_f64()
                            .filter(|x| x.is_finite())
                            .map(Some)
                            .ok_or_else(|| bad(FIT_CMD, format!("the `{k}` bound of `{name}` is not a finite number"))),
                    }
                };
                push(name, initial, bound("min")?, bound("max")?, &mut out)?;
            }
        }
        Some(Json::Object(map)) => {
            for (name, v) in map {
                let initial = match v {
                    Json::Number(n) => {
                        n.as_f64().filter(|x| x.is_finite()).ok_or_else(|| bad(FIT_CMD, format!("the initial value of `{name}` is not finite")))?
                    }
                    Json::String(t) => initial_value(wb, t, name)?,
                    _ => return Err(bad(FIT_CMD, format!("the initial value of `{name}` is not a number"))),
                };
                push(name, initial, None, None, &mut out)?;
            }
        }
        _ => return Err(bad(FIT_CMD, "give `parameters`, e.g. \"a=10, b=0.5, c=1\"")),
    }
    if out.is_empty() {
        return Err(bad(FIT_CMD, "give at least one parameter, e.g. \"a=10, b=0.5, c=1\""));
    }
    if out.len() > MAX_PARAMS {
        return Err(bad(FIT_CMD, format!("at most {MAX_PARAMS} parameters can be fitted ({} given)", out.len())));
    }
    Ok(out)
}

// ---------------------------------------------------------------- data ranges

/// A one-row or one-column range of finite numbers, in order.
fn read_vector(wb: &Workbook, p: &Json, key: &str, what: &str) -> Result<Option<(usize, RangeRef, Vec<f64>)>> {
    let Some(t) = str_param(p, key).map(str::trim).filter(|t| !t.is_empty()) else { return Ok(None) };
    let (si, r) = parse_range(wb, t, FIT_CMD)?;
    if r.width() > 1 && r.height() > 1 {
        return Err(bad(FIT_CMD, format!("the {what} range {t} is a block; give one row or one column")));
    }
    if r.count() > MAX_POINTS as u64 {
        return Err(bad(FIT_CMD, format!("the {what} range holds more than {MAX_POINTS} points")));
    }
    let sh = wb.sheet(si).ok_or_else(|| bad(FIT_CMD, "no such sheet"))?;
    let mut out = Vec::with_capacity(r.count() as usize);
    for c in r.iter() {
        match sh.value(c) {
            Value::Number(v) if v.is_finite() => out.push(v),
            Value::Empty => return Err(bad(FIT_CMD, format!("{} in the {what} range is empty; every point needs a number", c.a1()))),
            _ => return Err(bad(FIT_CMD, format!("{} in the {what} range does not hold a number", c.a1()))),
        }
    }
    Ok(Some((si, r, out)))
}

// ---------------------------------------------------------------- Levenberg–Marquardt

struct FitOutcome {
    params: Vec<f64>,
    fitted: Vec<f64>,
    iterations: usize,
    converged: bool,
}

/// Weighted least squares by Levenberg–Marquardt with a central-difference Jacobian and
/// bounds kept by clamping. `Err` only when the model is not finite at the initial values.
fn levenberg_marquardt(model: &Model, xs: &[f64], ys: &[f64], ws: &[f64], params: &[Param]) -> Result<FitOutcome> {
    let m = params.len();
    let clamp = |v: &mut [f64]| {
        for (x, q) in v.iter_mut().zip(params) {
            if let Some(lo) = q.min {
                *x = x.max(lo);
            }
            if let Some(hi) = q.max {
                *x = x.min(hi);
            }
        }
    };
    let residuals = |p: &[f64]| -> Option<Vec<f64>> {
        let mut out = Vec::with_capacity(xs.len());
        for ((x, y), w) in xs.iter().zip(ys).zip(ws) {
            let f = model.eval(*x, p);
            if !f.is_finite() {
                return None;
            }
            out.push(w.sqrt() * (f - y));
        }
        Some(out)
    };
    let cost = |r: &[f64]| r.iter().map(|v| v * v).sum::<f64>();
    let mut p: Vec<f64> = params.iter().map(|q| q.initial).collect();
    clamp(&mut p);
    let mut r = residuals(&p).ok_or_else(|| {
        let at = xs.iter().find(|x| !model.eval(**x, &p).is_finite()).copied().unwrap_or(0.0);
        bad(FIT_CMD, format!("the formula is not finite at the initial parameters (first at x = {at}); choose initial values where it is defined"))
    })?;
    let mut cur = cost(&r);
    let mut lambda = 1e-3f64;
    let mut iterations = 0usize;
    let mut converged = cur == 0.0;
    let mut improved = false;
    for _ in 0..200 {
        if converged {
            break;
        }
        iterations += 1;
        // Jacobian by central differences, one-sided at a bound.
        let mut jac: Vec<Vec<f64>> = vec![vec![0.0; m]; xs.len()];
        let mut usable = true;
        for j in 0..m {
            let pj = p.get(j).copied().unwrap_or(0.0);
            let h = 1e-6 * pj.abs().max(1e-2);
            let lo = params.get(j).and_then(|q| q.min).unwrap_or(f64::NEG_INFINITY);
            let hi = params.get(j).and_then(|q| q.max).unwrap_or(f64::INFINITY);
            let (a, b) = ((pj - h).max(lo), (pj + h).min(hi));
            if b <= a {
                continue;
            }
            let mut pa = p.clone();
            let mut pb = p.clone();
            if let Some(v) = pa.get_mut(j) {
                *v = a;
            }
            if let Some(v) = pb.get_mut(j) {
                *v = b;
            }
            let (Some(ra), Some(rb)) = (residuals(&pa), residuals(&pb)) else {
                usable = false;
                break;
            };
            for (i, row) in jac.iter_mut().enumerate() {
                if let Some(v) = row.get_mut(j) {
                    *v = (rb.get(i).copied().unwrap_or(0.0) - ra.get(i).copied().unwrap_or(0.0)) / (b - a);
                }
            }
        }
        if !usable {
            if !improved {
                return Err(bad(
                    FIT_CMD,
                    "the formula is not finite near the initial parameters, so no step can be tried; choose initial values inside its domain",
                ));
            }
            break;
        }
        // Normal equations JᵀJ and Jᵀr.
        let mut jtj = vec![vec![0.0f64; m]; m];
        let mut jtr = vec![0.0f64; m];
        for (row, ri) in jac.iter().zip(&r) {
            for i in 0..m {
                let ji = row.get(i).copied().unwrap_or(0.0);
                if let Some(v) = jtr.get_mut(i) {
                    *v += ji * ri;
                }
                for j in 0..m {
                    if let Some(v) = jtj.get_mut(i).and_then(|r| r.get_mut(j)) {
                        *v += ji * row.get(j).copied().unwrap_or(0.0);
                    }
                }
            }
        }
        // Projected gradient: a component pushing a parameter out through its bound does
        // not count against optimality there. The tolerance scales with the Jacobian
        // column and the residual size: an absolute 1e-10 is below the finite-difference
        // Jacobian's own error on ordinary data, so a fit that had plainly converged
        // (a linear fit at R² = 0.978) still reported "no (iteration limit)".
        let projected_small = jtr.iter().enumerate().zip(&p).zip(params).all(|(((i, g), v), q)| {
            let blocked = (q.min.is_some_and(|lo| *v <= lo) && *g > 0.0) || (q.max.is_some_and(|hi| *v >= hi) && *g < 0.0);
            let scale = jtj.get(i).and_then(|r| r.get(i)).copied().unwrap_or(0.0).sqrt() * (1.0 + cur.sqrt());
            blocked || g.abs() <= 1e-8 * scale.max(1e-12)
        });
        if projected_small {
            converged = true;
            break;
        }
        let mut accepted = false;
        for _ in 0..60 {
            let mut a = jtj.clone();
            for i in 0..m {
                let diag = a.get(i).and_then(|r| r.get(i)).copied().unwrap_or(0.0);
                if let Some(v) = a.get_mut(i).and_then(|r| r.get_mut(i)) {
                    *v = diag + lambda * diag.max(1e-30) + lambda * 1e-30;
                }
            }
            let rhs: Vec<f64> = jtr.iter().map(|v| -v).collect();
            let Some(step) = solve_linear(a, rhs) else {
                lambda *= 10.0;
                continue;
            };
            let mut trial: Vec<f64> = p.iter().zip(&step).map(|(v, d)| v + d).collect();
            clamp(&mut trial);
            match residuals(&trial) {
                Some(rt) if cost(&rt) < cur => {
                    let new = cost(&rt);
                    let rel = (cur - new) / cur.max(1e-300);
                    let step_rel = trial.iter().zip(&p).map(|(t, v)| (t - v).abs() / (1.0 + v.abs())).fold(0.0f64, f64::max);
                    p = trial;
                    r = rt;
                    cur = new;
                    lambda = (lambda / 10.0).max(1e-15);
                    accepted = true;
                    improved = true;
                    if rel < 1e-12 || (rel < 1e-10 && step_rel < 1e-10) || cur == 0.0 {
                        converged = true;
                    }
                    break;
                }
                _ => {
                    lambda *= 10.0;
                    if lambda > 1e15 {
                        break;
                    }
                }
            }
        }
        if !accepted {
            // No damped step improves the fit. That is convergence only when the projected
            // gradient is also small; otherwise the result says so honestly.
            converged = projected_small;
            break;
        }
    }
    let fitted: Vec<f64> = xs.iter().map(|x| model.eval(*x, &p)).collect();
    Ok(FitOutcome { params: p, fitted, iterations, converged })
}

/// Gaussian elimination with partial pivoting; `None` when (nearly) singular.
fn solve_linear(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    let big = a.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    if !(big.is_finite() && big > 0.0) {
        return None;
    }
    for col in 0..n {
        let piv = (col..n).max_by(|&i, &j| {
            let vi = a.get(i).and_then(|r| r.get(col)).map_or(0.0, |v| v.abs());
            let vj = a.get(j).and_then(|r| r.get(col)).map_or(0.0, |v| v.abs());
            vi.total_cmp(&vj)
        })?;
        a.swap(col, piv);
        b.swap(col, piv);
        let pivot = *a.get(col)?.get(col)?;
        if !pivot.is_finite() || pivot.abs() <= big * 1e-14 {
            return None;
        }
        let prow = a.get(col)?.clone();
        let pb = *b.get(col)?;
        for row in col + 1..n {
            let f = a.get(row)?.get(col).copied().unwrap_or(0.0) / pivot;
            if let Some(r) = a.get_mut(row) {
                for (v, pv) in r.iter_mut().zip(&prow).skip(col) {
                    *v -= f * pv;
                }
            }
            if let Some(v) = b.get_mut(row) {
                *v -= f * pb;
            }
        }
    }
    let mut x = vec![0.0f64; n];
    for row in (0..n).rev() {
        let s: f64 = (row + 1..n).map(|c| a.get(row).and_then(|r| r.get(c)).copied().unwrap_or(0.0) * x.get(c).copied().unwrap_or(0.0)).sum();
        let v = (b.get(row)? - s) / a.get(row)?.get(row)?;
        if !v.is_finite() {
            return None;
        }
        *x.get_mut(row)? = v;
    }
    Some(x)
}

// ---------------------------------------------------------------- curve fit command

fn curve_fit(s: &mut Session, p: &Json) -> Result<Json> {
    let wb = s.doc()?.wb.clone();
    let formula =
        str_param(p, "formula").map(str::trim).filter(|t| !t.is_empty()).ok_or_else(|| bad(FIT_CMD, "give a `formula`, e.g. \"a*EXP(-b*x)+c\""))?;
    let params = parse_parameters(&wb, p)?;
    let names: Vec<String> = params.iter().map(|q| q.name.clone()).collect();
    let model = Model::parse(formula, &names)?;
    let (_, _, xs) = read_vector(&wb, p, "xRange", "x")?.ok_or_else(|| bad(FIT_CMD, "give an `xRange`, e.g. \"A2:A21\""))?;
    let (_, y_range, ys) = read_vector(&wb, p, "yRange", "y")?.ok_or_else(|| bad(FIT_CMD, "give a `yRange`, e.g. \"B2:B21\""))?;
    if xs.len() != ys.len() {
        return Err(bad(FIT_CMD, format!("the x range holds {} points and the y range {}; they must match", xs.len(), ys.len())));
    }
    if xs.len() <= params.len() {
        return Err(bad(FIT_CMD, format!("{} points cannot fit {} parameters; give more points than parameters", xs.len(), params.len())));
    }
    let ws = match read_vector(&wb, p, "weightsRange", "weights")? {
        Some((_, _, w)) => {
            if w.len() != xs.len() {
                return Err(bad(FIT_CMD, format!("the weights range holds {} values for {} points; they must match", w.len(), xs.len())));
            }
            if w.iter().any(|v| *v < 0.0) {
                return Err(bad(FIT_CMD, "weights must not be negative"));
            }
            if w.iter().filter(|v| **v > 0.0).count() <= params.len() {
                return Err(bad(FIT_CMD, "too few points with a positive weight to fit the parameters"));
            }
            w
        }
        None => vec![1.0; xs.len()],
    };
    let outcome = levenberg_marquardt(&model, &xs, &ys, &ws, &params)?;
    // Statistics on the unweighted residuals, so R²/RMSE describe the data as plotted.
    let n = xs.len() as f64;
    let mean = ys.iter().sum::<f64>() / n;
    let ss_res: f64 = ys.iter().zip(&outcome.fitted).map(|(y, f)| (y - f).powi(2)).sum();
    let ss_tot: f64 = ys.iter().map(|y| (y - mean).powi(2)).sum();
    let r2 = if ss_tot > 0.0 { Some(1.0 - ss_res / ss_tot) } else { None };
    let rmse = (ss_res / n).sqrt();

    let si = wb.active_sheet();
    let default_at = CellRef::new(y_range.start.row, (y_range.end.col + 2).min(MAX_COLS - 2));
    let at = anchor(s, p, FIT_CMD, default_at)?;
    let residuals = bool_param(p, "residuals").unwrap_or(false);
    let overlay = bool_param(p, "overlay").unwrap_or(false);
    // The chart to overlay on, resolved and checked before anything is written.
    let chart_idx = if overlay {
        let sh = wb.sheet(si).ok_or_else(|| bad(FIT_CMD, "no sheet"))?;
        let idx = match u32_param(p, "chart").or_else(|| p.get("chart").and_then(Json::as_str).and_then(|t| t.trim().parse().ok())) {
            Some(id) => sh.charts.iter().position(|c| c.id == id),
            None => sh.charts.len().checked_sub(1),
        }
        .ok_or_else(|| bad(FIT_CMD, "overlay needs a scatter chart on this sheet (none found)"))?;
        let kind = sh.charts.get(idx).map(|c| c.kind);
        if !matches!(kind, Some(ChartKind::Scatter | ChartKind::ScatterLines)) {
            return Err(bad(FIT_CMD, "the fitted curve can only be overlaid on a scatter chart"));
        }
        Some(idx)
    } else {
        None
    };
    let mut rows: Vec<(String, Value)> = vec![("Formula".into(), Value::text(format!("y = {}", normalize_formula(formula))))];
    for (q, v) in params.iter().zip(&outcome.params) {
        rows.push((q.name.clone(), num_value(*v)));
    }
    rows.push(("R²".into(), r2.map_or_else(|| Value::text("n/a"), num_value)));
    rows.push(("RMSE".into(), num_value(rmse)));
    rows.push(("Points".into(), num_value(n)));
    rows.push(("Converged".into(), Value::text(if outcome.converged { "yes" } else { "no (iteration limit)" })));
    let stats_rows = rows.len();
    if residuals {
        rows.push(("Residual (y - fitted)".into(), Value::text("")));
        rows.extend(ys.iter().zip(&outcome.fitted).enumerate().map(|(i, (y, f))| (format!("Point {}", i + 1), num_value(y - f))));
    }
    // Helper points for the overlay curve, under everything else.
    let curve: Vec<(f64, f64)> = if overlay {
        let (lo, hi) = xs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (lo.min(*x), hi.max(*x)));
        (0..CURVE_POINTS)
            .filter_map(|i| {
                let x = if hi > lo { lo + (hi - lo) * i as f64 / (CURVE_POINTS - 1) as f64 } else { lo };
                let y = model.eval(x, &outcome.params);
                y.is_finite().then_some((x, y))
            })
            .collect()
    } else {
        Vec::new()
    };
    if overlay && curve.len() < 2 {
        return Err(bad(FIT_CMD, "the fitted curve is not finite over the x range, so it cannot be drawn"));
    }
    let total_rows = rows.len() + if overlay { 1 + curve.len() } else { 0 };
    check_block(FIT_CMD, at, total_rows)?;
    let range = RangeRef::new(at, CellRef::new(at.row + stats_rows as u32 - 1, at.col + 1)).a1();
    let out = json!({
        "parameters": params.iter().zip(&outcome.params).map(|(q, v)| json!({"name": q.name, "value": v, "initial": q.initial})).collect::<Vec<_>>(),
        "rSquared": r2,
        "rmse": rmse,
        "points": xs.len(),
        "iterations": outcome.iterations,
        "converged": outcome.converged,
        "range": range,
    });
    let sheet_name = wb.sheet(si).map(|sh| sh.name.clone()).unwrap_or_default();
    edit(s, |cx| {
        write_rows(cx, si, at, &rows)?;
        if let Some(ci) = chart_idx {
            let head = at.row + rows.len() as u32;
            let sh = cx.sheet_mut(si)?;
            sh.set_value(CellRef::new(head, at.col), Value::text("Fit x"));
            sh.set_value(CellRef::new(head, at.col + 1), Value::text("Fit y"));
            for (i, (x, y)) in curve.iter().enumerate() {
                sh.set_value(CellRef::new(head + 1 + i as u32, at.col), num_value(*x));
                sh.set_value(CellRef::new(head + 1 + i as u32, at.col + 1), num_value(*y));
            }
            for i in 0..=curve.len() {
                cx.touch(si, CellRef::new(head + i as u32, at.col));
                cx.touch(si, CellRef::new(head + i as u32, at.col + 1));
            }
            let q = gridcraft_formula::quote_sheet(&sheet_name);
            let abs = |row: u32, col: u32| format!("{q}!${}${}", gridcraft_core::col_to_letters(col), row + 1);
            let series = Series {
                name: Some(FIT_SERIES_NAME.into()),
                categories: Some(format!("{}:{}", abs(head + 1, at.col), abs(head + curve.len() as u32, at.col))),
                values: format!("{}:{}", abs(head + 1, at.col + 1), abs(head + curve.len() as u32, at.col + 1)),
                bubble_sizes: None,
                color: None,
                secondary: false,
                kind: Some(ChartKind::ScatterLines),
                quartiles: Default::default(),
                smooth: false,
                trendlines: Vec::new(),
                number_format: None,
                innermost_categories: false,
            };
            let chart = cx.sheet_mut(si)?.charts.get_mut(ci).ok_or_else(|| bad(FIT_CMD, "the chart no longer exists"))?;
            // Re-fitting replaces the earlier fitted curve instead of stacking series.
            match chart.series.iter().position(|se| se.name.as_deref() == Some(FIT_SERIES_NAME)) {
                Some(i) => {
                    if let Some(slot) = chart.series.get_mut(i) {
                        *slot = series;
                    }
                }
                None => chart.series.push(series),
            }
        }
        Ok(())
    })?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use gridcraft_core::Value;
    use serde_json::json;

    use crate::Session;

    fn session(rows: Vec<serde_json::Value>) -> Session {
        let mut s = Session::new();
        s.new_workbook();
        s.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
        s
    }

    fn num(s: &Session, a1: &str) -> f64 {
        match s.doc().unwrap().wb.active().unwrap().value(gridcraft_core::CellRef::parse(a1).unwrap()) {
            Value::Number(v) => v,
            other => panic!("{a1} holds {other:?}, not a number"),
        }
    }

    fn text(s: &Session, a1: &str) -> String {
        match s.doc().unwrap().wb.active().unwrap().value(gridcraft_core::CellRef::parse(a1).unwrap()) {
            Value::Text(t) => t.to_string(),
            other => panic!("{a1} holds {other:?}, not text"),
        }
    }

    #[test]
    fn exponential_decay_fit_recovers_parameters() {
        let rows: Vec<_> = (0..21).map(|i| json!([i as f64 * 0.25, 10.0 * (-0.5 * i as f64 * 0.25).exp() + 2.0])).collect();
        let mut s = session(rows);
        let r = s
            .execute(
                "data.curveFit",
                json!({"formula": "a*EXP(-b*x)+c", "parameters": "a=8, b=0.3, c=1", "xRange": "A1:A21", "yRange": "B1:B21", "at": "D1", "residuals": true}),
            )
            .unwrap();
        let got: Vec<f64> = r["parameters"].as_array().unwrap().iter().map(|p| p["value"].as_f64().unwrap()).collect();
        assert!((got[0] - 10.0).abs() < 1e-6, "{got:?}");
        assert!((got[1] - 0.5).abs() < 1e-6, "{got:?}");
        assert!((got[2] - 2.0).abs() < 1e-6, "{got:?}");
        assert!(r["rSquared"].as_f64().unwrap() > 0.999999);
        // Written as values: formula text, parameters, R², RMSE, then residuals.
        assert_eq!(text(&s, "D1"), "Formula");
        assert_eq!(text(&s, "E1"), "y = a*EXP(-b*x)+c");
        assert!((num(&s, "E2") - 10.0).abs() < 1e-6);
        assert!(num(&s, "E10").abs() < 1e-6, "first residual");
        // One undo step removes the whole block.
        s.execute("edit.undo", json!({})).unwrap();
        assert_eq!(text_or_empty(&s, "D1"), "");
        assert_eq!(text_or_empty(&s, "E2"), "");
    }

    fn text_or_empty(s: &Session, a1: &str) -> String {
        match s.doc().unwrap().wb.active().unwrap().value(gridcraft_core::CellRef::parse(a1).unwrap()) {
            Value::Text(t) => t.to_string(),
            Value::Empty => String::new(),
            other => format!("{other:?}"),
        }
    }

    #[test]
    fn gaussian_and_polynomial_fits_recover_parameters() {
        let rows: Vec<_> = (0..41)
            .map(|i| {
                let x = i as f64 * 0.25 - 5.0;
                json!([x, 3.0 * (-(x - 1.0).powi(2) / (2.0 * 0.8f64.powi(2))).exp() + 0.5])
            })
            .collect();
        let mut s = session(rows);
        let r = s
            .execute(
                "data.curveFit",
                // Parentheses matter: Excel binds unary minus tighter than ^, so -(x-mu)^2
                // would square the negation. The fit formula follows Excel precedence.
                json!({"formula": "amp*EXP(-((x-mu)^2)/(2*sig^2))+base", "parameters": "amp=2, mu=0, sig=1 [0.1, 5], base=0", "xRange": "A1:A41", "yRange": "B1:B41", "at": "D1"}),
            )
            .unwrap();
        let got: Vec<f64> = r["parameters"].as_array().unwrap().iter().map(|p| p["value"].as_f64().unwrap()).collect();
        for (g, want) in got.iter().zip([3.0, 1.0, 0.8, 0.5]) {
            assert!((g - want).abs() < 1e-5, "{got:?}");
        }
        // Polynomial through the same machinery.
        let rows: Vec<_> = (0..11).map(|i| json!([i as f64, 2.0 * (i as f64).powi(2) - 3.0 * i as f64 + 1.0])).collect();
        let mut s = session(rows);
        let r = s
            .execute("data.curveFit", json!({"formula": "a*x^2+b*x+c", "parameters": [{"name": "a", "initial": 0}, {"name": "b", "initial": 0}, {"name": "c", "initial": 0}], "xRange": "A1:A11", "yRange": "B1:B11", "at": "D1"}))
            .unwrap();
        let got: Vec<f64> = r["parameters"].as_array().unwrap().iter().map(|p| p["value"].as_f64().unwrap()).collect();
        for (g, want) in got.iter().zip([2.0, -3.0, 1.0]) {
            assert!((g - want).abs() < 1e-8, "{got:?}");
        }
    }

    #[test]
    fn linear_fit_reports_converged() {
        // Toyohide's Windows case: a good linear fit reported
        // "Converged: no (iteration limit)".
        let rows = vec![json!([1.0, 1.530623]), json!([2.0, 2.824058]), json!([2.5, 2.500648]), json!([5.0, 5.736413]), json!([7.0, 7.151631])];
        let mut s = session(rows);
        let r = s
            .execute("data.curveFit", json!({"formula": "a*x+b", "parameters": "a=1, b=0", "xRange": "A1:A5", "yRange": "B1:B5", "at": "D1"}))
            .unwrap();
        assert_eq!(r["converged"], json!(true), "{r}");
        assert!((r["parameters"][0]["value"].as_f64().unwrap() - 0.961335).abs() < 1e-5, "{r}");
        assert!((r["parameters"][1]["value"].as_f64().unwrap() - 0.584003).abs() < 1e-5, "{r}");
        assert!((r["rSquared"].as_f64().unwrap() - 0.978666).abs() < 1e-5, "{r}");
    }

    #[test]
    fn weighted_fit_and_bounds_are_honoured() {
        // One wild outlier with weight 0 must not pull the line.
        let mut rows: Vec<_> = (0..10).map(|i| json!([i as f64, 2.0 * i as f64 + 1.0, 1.0])).collect();
        rows.push(json!([10.0, 500.0, 0.0]));
        let mut s = session(rows);
        let r = s
            .execute(
                "data.curveFit",
                json!({"formula": "a*x+b", "parameters": "a=0, b=0", "xRange": "A1:A11", "yRange": "B1:B11", "weightsRange": "C1:C11", "at": "E1"}),
            )
            .unwrap();
        let got: Vec<f64> = r["parameters"].as_array().unwrap().iter().map(|p| p["value"].as_f64().unwrap()).collect();
        assert!((got[0] - 2.0).abs() < 1e-8 && (got[1] - 1.0).abs() < 1e-8, "{got:?}");
        // A bound the unconstrained optimum crosses is kept.
        let r = s
            .execute(
                "data.curveFit",
                json!({"formula": "a*x+b", "parameters": "a=0 [0, 1], b=0", "xRange": "A1:A10", "yRange": "B1:B10", "at": "E10"}),
            )
            .unwrap();
        assert!(r["parameters"][0]["value"].as_f64().unwrap() <= 1.0 + 1e-12);
    }

    #[test]
    fn validation_refuses_and_writes_nothing() {
        let rows: Vec<_> = (0..6).map(|i| json!([i as f64, i as f64 * 2.0])).collect();
        let mut s = session(rows);
        let before = s.doc().unwrap().wb.clone();
        for params in [
            json!({"formula": "a*FOO(x)", "parameters": "a=1", "xRange": "A1:A6", "yRange": "B1:B6", "at": "D1"}),
            json!({"formula": "a*x+q", "parameters": "a=1", "xRange": "A1:A6", "yRange": "B1:B6", "at": "D1"}),
            json!({"formula": "a*x+b", "parameters": "a=1, b=1", "xRange": "A1:A5", "yRange": "B1:B6", "at": "D1"}),
            json!({"formula": "a*x+b", "parameters": "a=1 [2, 1], b=1", "xRange": "A1:A6", "yRange": "B1:B6", "at": "D1"}),
            json!({"formula": "a*x+b", "parameters": "a=5 [0, 1], b=1", "xRange": "A1:A6", "yRange": "B1:B6", "at": "D1"}),
            json!({"formula": "a*LN(x)+b", "parameters": "a=1, b=1", "xRange": "A1:A6", "yRange": "B1:B6", "at": "D1"}),
        ] {
            assert!(s.execute("data.curveFit", params).is_err());
            assert_eq!(s.doc().unwrap().wb, before);
        }
        // Non-numeric data.
        s.execute("cell.set", json!({"cell": "B3", "input": "text"})).unwrap();
        assert!(
            s.execute("data.curveFit", json!({"formula": "a*x+b", "parameters": "a=1, b=1", "xRange": "A1:A6", "yRange": "B1:B6", "at": "D1"}))
                .is_err()
        );
        assert_eq!(text_or_empty(&s, "D1"), "");
    }

    #[test]
    fn trendline_coefficients_to_cells_and_overlay() {
        // Scatter data y = 2x² - 3x + 1 with a polynomial trendline.
        let mut rows = vec![json!(["x", "y"])];
        for i in 0..11 {
            rows.push(json!([i as f64, 2.0 * (i as f64).powi(2) - 3.0 * i as f64 + 1.0]));
        }
        let mut s = session(rows);
        s.execute("insert.chart", json!({"range": "A1:B12", "type": "scatter"})).unwrap();
        s.execute(
            "chart.addElement",
            json!({"element": "trendline", "type": "polynomial", "order": 2, "displayEquation": true, "displayRSquared": true}),
        )
        .unwrap();
        let r = s.execute("chart.trendlineCoefficients", json!({"at": "D1"})).unwrap();
        let coefs: Vec<f64> = r["coefficients"].as_array().unwrap().iter().map(|c| c["value"].as_f64().unwrap()).collect();
        assert_eq!(coefs.len(), 3);
        for (g, want) in coefs.iter().zip([2.0, -3.0, 1.0]) {
            assert!((g - want).abs() < 1e-8, "{coefs:?}");
        }
        assert!(text(&s, "E1").starts_with("y ="));
        assert!((num(&s, "E2") - 2.0).abs() < 1e-8);
        assert!((num(&s, "E5") - 1.0).abs() < 1e-8, "R² row");
        s.execute("edit.undo", json!({})).unwrap();
        assert_eq!(text_or_empty(&s, "D1"), "");
        // Moving average: refused, nothing written.
        s.execute("chart.addElement", json!({"element": "trendline", "type": "movingAverage", "period": 3})).unwrap();
        assert!(s.execute("chart.trendlineCoefficients", json!({"at": "D1", "trendline": 1})).is_err());
        assert_eq!(text_or_empty(&s, "D1"), "");
        // Overlay: fitted curve becomes a helper series; re-fitting replaces it.
        for _ in 0..2 {
            s.execute(
                "data.curveFit",
                json!({"formula": "a*x^2+b*x+c", "parameters": "a=0, b=0, c=0", "xRange": "A2:A12", "yRange": "B2:B12", "at": "D1", "overlay": true}),
            )
            .unwrap();
        }
        let chart = &s.doc().unwrap().wb.active().unwrap().charts[0];
        assert_eq!(chart.series.iter().filter(|se| se.name.as_deref() == Some("Curve fit")).count(), 1);
        let fit_series = chart.series.iter().find(|se| se.name.as_deref() == Some("Curve fit")).unwrap();
        assert!(fit_series.values.contains("$E$"), "{}", fit_series.values);
    }
}
