use std::borrow::Cow;

use super::legend::cat_label;
use super::{AXIS, AXIS_TITLE_SIZE, Chart, ChartData, Ctx, DARK_TEXT, Fmt, GRID, HAlign, LABEL_SIZE, PI, Prim, Rgba, Scale, TEXT, VAlign, WHITE};

#[derive(Clone, Copy, Debug)]
pub(super) struct Bx {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) w: f32,
    pub(super) h: f32,
}

impl Bx {
    pub(super) fn right(&self) -> f32 {
        self.x + self.w
    }
    pub(super) fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub(super) fn ok(&self) -> bool {
        self.w.is_finite() && self.h.is_finite() && self.w > 4.0 && self.h > 4.0
    }
    pub(super) fn cx(&self) -> f32 {
        self.x + self.w / 2.0
    }
    pub(super) fn cy(&self) -> f32 {
        self.y + self.h / 2.0
    }
}

/// Text colour readable on `fill`.
pub(super) fn on(fill: Rgba) -> Rgba {
    let l = 0.299 * fill[0] as f32 + 0.587 * fill[1] as f32 + 0.114 * fill[2] as f32;
    if l < 150.0 { WHITE } else { DARK_TEXT }
}

pub(super) fn chart_title(chart: &Chart, data: &ChartData) -> Option<String> {
    match &chart.title {
        Some(t) => Some(t.trim().to_string()).filter(|t| !t.is_empty()),
        None if data.series.len() == 1 => data.series.first().map(|s| s.name.clone()).filter(|t| !t.is_empty()),
        None => None,
    }
}

pub(super) fn axis_titles(ctx: &mut Ctx, chart: &Chart, mut area: Bx) -> Bx {
    let lh = AXIS_TITLE_SIZE * 1.4 + 2.0;
    if let Some(t) = chart.x_title.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        let t = ctx.fit(t, AXIS_TITLE_SIZE, area.w);
        ctx.text(area.cx(), area.bottom(), &t, AXIS_TITLE_SIZE, TEXT, (HAlign::Center, VAlign::Bottom));
        area.h -= lh;
    }
    if let Some(t) = chart.y_title.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        let t = ctx.fit(t, AXIS_TITLE_SIZE, area.h);
        if !t.is_empty() {
            ctx.out.push(Prim::Text {
                x: area.x,
                y: area.cy(),
                text: t,
                size: AXIS_TITLE_SIZE,
                color: TEXT,
                bold: false,
                align: HAlign::Center,
                valign: VAlign::Top,
                rotation: -PI / 2.0,
            });
        }
        area.x += lh;
        area.w -= lh;
    }
    area
}

// ---------------------------------------------------------------- axes frame

/// The labels of a category axis, one per slot. Only the labels the axis measures or draws are
/// built, so a long series does not format or copy a label for every category.
#[derive(Clone, Copy)]
pub(super) enum Labels<'a> {
    /// A list of labels (histogram bins, sorted Pareto categories, box-and-whisker series).
    List(&'a [String]),
    /// `slots` slots: `data`'s category labels for the first `cats`, then `tail` (empty after a
    /// trendline forecast, "Total" for a waterfall's added total column).
    Cats { data: &'a ChartData, cats: usize, slots: usize, tail: &'a str },
}

impl<'a> Labels<'a> {
    /// The first `n` category labels of `data`.
    pub(super) fn cats(data: &'a ChartData, n: usize) -> Self {
        Labels::Cats { data, cats: n, slots: n, tail: "" }
    }
    pub(super) fn len(&self) -> usize {
        match self {
            Labels::List(l) => l.len(),
            Labels::Cats { slots, .. } => *slots,
        }
    }
    /// Label of slot `j`.
    pub(super) fn get(&self, j: usize) -> Cow<'a, str> {
        match *self {
            Labels::List(l) => Cow::Borrowed(l.get(j).map_or("", String::as_str)),
            Labels::Cats { data, cats, tail, .. } => {
                if j < cats {
                    cat_label(data, j)
                } else {
                    Cow::Borrowed(tail)
                }
            }
        }
    }
    /// Widest of the first 2,000 labels at `size`.
    fn widest(&self, ctx: &Ctx, size: f32) -> f32 {
        (0..self.len().min(2000)).map(|j| ctx.tw(&self.get(j), size)).fold(0.0f32, f32::max)
    }
}

pub(super) enum CatAxis<'a> {
    /// Category labels and, for a multi-level axis, the outer levels (nearest the labels first;
    /// one entry per category, non-empty where a group starts; a missing entry counts as empty).
    /// The last field draws the categories in reverse order (the caller mirrors its marks
    /// the same way); a numeric axis reverses through its scale instead.
    Labels(Labels<'a>, &'a [&'a [String]], bool),
    /// A data table supplies the labels below a vertical chart. Its stub must clear the plot.
    Table(Labels<'a>, f32, bool),
    Numeric(Scale, &'a Fmt),
}

/// Groups of an outer category level: `(first, end)` index pairs, a group starting at every
/// non-empty entry (and at the first category).
pub(super) fn level_groups(level: &[String], n: usize) -> Vec<(usize, usize)> {
    let mut starts: Vec<usize> = (0..n).filter(|&j| j == 0 || level.get(j).is_some_and(|t| !t.is_empty())).collect();
    starts.push(n);
    starts.windows(2).filter_map(|w| Some((*w.first()?, *w.get(1)?))).collect()
}

pub(super) struct ValAxis<'a> {
    pub(super) scale: Scale,
    pub(super) fmt: &'a Fmt,
}

impl ValAxis<'_> {
    fn labels(&self) -> Vec<(f64, String)> {
        // On a logarithmic axis the step is in powers of ten, not label decimals.
        let step = if self.scale.log { None } else { Some(self.scale.step) };
        self.scale.ticks().into_iter().map(|v| (v, self.fmt.format(v, step))).collect()
    }
}

/// A minor gridline's colour: fainter than the major gridlines'.
const MINOR_GRID: Rgba = [0xEC, 0xEC, 0xEC, 0xFF];

/// Minor gridlines of `scale` across `plot` (along the value axis when `horizontal`).
fn minor_gridlines(ctx: &mut Ctx, plot: Bx, scale: &Scale, horizontal: bool) {
    for v in scale.minor_ticks() {
        if horizontal {
            let xx = plot.x + scale.frac(v) * plot.w;
            ctx.vline(xx, plot.y, plot.bottom(), MINOR_GRID, 0.5);
        } else {
            let yy = plot.bottom() - scale.frac(v) * plot.h;
            ctx.hline(plot.x, plot.right(), yy, MINOR_GRID, 0.5);
        }
    }
}

/// Every `k`th of `n` labels fits a line height each in `extent`: labels closer together than
/// that are thinned (gridlines keep every tick).
fn label_skip(extent: f32, n: usize) -> usize {
    ((LABEL_SIZE * 1.4 / (extent / n.saturating_sub(1).max(1) as f32)).ceil() as usize).max(1)
}

/// The numeric (scatter) category axis: minor gridlines, tick labels and the zero line.
fn numeric_axis(ctx: &mut Ctx, plot: Bx, s: &Scale, f: &Fmt, grid: bool) {
    if grid {
        minor_gridlines(ctx, plot, s, true);
    }
    let ticks = s.ticks();
    let step = if s.log { None } else { Some(s.step) };
    let labels: Vec<String> = ticks.iter().map(|v| f.format(*v, step)).collect();
    let lw = labels.iter().map(|t| ctx.tw(t, LABEL_SIZE)).fold(0.0f32, f32::max);
    let slot = plot.w / ticks.len().max(1) as f32;
    let k = (((lw + 6.0) / slot.max(1e-3)).ceil() as usize).max(1);
    for (v, t) in ticks.iter().zip(&labels).step_by(k) {
        let xx = plot.x + s.frac(*v) * plot.w;
        ctx.text(xx, plot.bottom() + 3.0, t, LABEL_SIZE, TEXT, (HAlign::Center, VAlign::Top));
    }
    if s.min <= 0.0 && s.max >= 0.0 {
        let xx = plot.x + s.frac(0.0) * plot.w;
        ctx.vline(xx, plot.y, plot.bottom(), AXIS, 0.75);
    }
}

/// Category labels under a vertical chart, with the outer levels' rows below them.
fn cat_labels_below(ctx: &mut Ctx, plot: Bx, l: Labels, outer: &[&[String]], cat_reverse: bool) {
    let (ls, lh) = (LABEL_SIZE, LABEL_SIZE * 1.4);
    let n = l.len().max(1);
    let cw = plot.w / n as f32;
    // Slot `j`'s left edge, mirrored when the categories run in reverse.
    let slot_x = |j: usize| if cat_reverse { plot.right() - (j as f32 + 1.0) * cw } else { plot.x + j as f32 * cw };
    let lw = l.widest(ctx, ls);
    let k = (((lw + 6.0) / cw.max(1e-3)).ceil() as usize).clamp(1, n);
    for j in (0..l.len()).step_by(k) {
        let t = ctx.fit(&l.get(j), ls, cw * k as f32 - 2.0);
        ctx.text(slot_x(j) + cw / 2.0, plot.bottom() + 3.0, &t, ls, TEXT, (HAlign::Center, VAlign::Top));
    }
    // Outer levels, one row each below the labels: a group's name centred under its
    // categories, and a separator at each group boundary down through the rows.
    for (i, level) in outer.iter().enumerate() {
        let top = plot.bottom() + 3.0 + lh * (i as f32 + 1.0);
        for (first, end) in level_groups(level, n) {
            let (x0, x1) = if cat_reverse {
                (plot.right() - end as f32 * cw, plot.right() - first as f32 * cw)
            } else {
                (plot.x + first as f32 * cw, plot.x + end as f32 * cw)
            };
            if let Some(t) = level.get(first).filter(|t| !t.is_empty()) {
                let t = ctx.fit(t, ls, x1 - x0 - 2.0);
                ctx.text((x0 + x1) / 2.0, top, &t, ls, TEXT, (HAlign::Center, VAlign::Top));
            }
            if first > 0 {
                ctx.vline(if cat_reverse { x1 } else { x0 }, plot.bottom(), top + lh - 2.0, AXIS, 0.75);
            }
        }
        ctx.vline(if cat_reverse { plot.x } else { plot.right() }, plot.bottom(), top + lh - 2.0, AXIS, 0.75);
    }
}

/// The secondary value axis's labels, right of the plot.
fn secondary_labels(ctx: &mut Ctx, plot: Bx, axis: Option<(&ValAxis, &[(f64, String)])>) {
    if let Some((a, l)) = axis {
        let k = label_skip(plot.h, l.len());
        for (i, (v, t)) in l.iter().enumerate() {
            if i % k == 0 {
                let yy = plot.bottom() - a.scale.frac(*v) * plot.h;
                ctx.text(plot.right() + 4.0, yy, t, LABEL_SIZE, TEXT, (HAlign::Left, VAlign::Middle));
            }
        }
    }
}

/// Draws gridlines, axis labels and the category axis line; returns the plot rectangle.
pub(super) fn frame(ctx: &mut Ctx, area: Bx, cat: CatAxis, y: &ValAxis, y2: Option<&ValAxis>, horizontal: bool, grid: bool) -> Bx {
    let cat_reverse = match &cat {
        CatAxis::Labels(_, _, r) | CatAxis::Table(_, _, r) => *r,
        CatAxis::Numeric(..) => false,
    };
    let ls = LABEL_SIZE;
    let lh = ls * 1.4;
    let ylabels = y.labels();
    let stub = match &cat {
        CatAxis::Table(_, width, _) => *width,
        _ => 0.0,
    };
    let maxw = |ctx: &Ctx, l: &[(f64, String)]| l.iter().map(|(_, t)| ctx.tw(t, ls)).fold(0.0f32, f32::max);
    if !horizontal {
        let left = (maxw(ctx, &ylabels) + 6.0).min(area.w * 0.4).max(stub);
        let y2labels = y2.map(ValAxis::labels);
        let right = match (&y2labels, &cat) {
            (Some(l), _) => (maxw(ctx, l) + 6.0).min(area.w * 0.3),
            (None, CatAxis::Numeric(s, f)) => (ctx.tw(&f.format(s.max, Some(s.step)), ls) / 2.0).min(area.w * 0.2),
            _ => 4.0,
        };
        let levels = match &cat {
            CatAxis::Labels(_, o, _) => o.len() as f32,
            CatAxis::Numeric(..) | CatAxis::Table(..) => 0.0,
        };
        let plot = Bx { x: area.x + left, y: area.y + lh * 0.5, w: area.w - left - right, h: area.h - lh * 1.5 - 4.0 - lh * levels };
        if !plot.ok() {
            return plot;
        }
        if grid {
            minor_gridlines(ctx, plot, &y.scale, false);
        }
        let k = label_skip(plot.h, ylabels.len());
        for (i, (v, t)) in ylabels.iter().enumerate() {
            let yy = plot.bottom() - y.scale.frac(*v) * plot.h;
            if grid {
                ctx.hline(plot.x, plot.right(), yy, GRID, 0.75);
            }
            if i % k == 0 {
                ctx.text(plot.x - 4.0, yy, t, ls, TEXT, (HAlign::Right, VAlign::Middle));
            }
        }
        secondary_labels(ctx, plot, y2.zip(y2labels.as_deref()));
        let zero = if y.scale.min <= 0.0 && y.scale.max >= 0.0 { 0.0 } else { y.scale.min };
        let y0 = plot.bottom() - y.scale.frac(zero) * plot.h;
        ctx.hline(plot.x, plot.right(), y0, AXIS, 0.75);
        match cat {
            CatAxis::Table(..) => {}
            CatAxis::Labels(l, outer, _) => cat_labels_below(ctx, plot, l, outer, cat_reverse),
            CatAxis::Numeric(s, f) => numeric_axis(ctx, plot, &s, f, grid),
        }
        plot
    } else {
        let (labels, outer): (Labels, &[&[String]]) = match cat {
            CatAxis::Labels(l, o, _) => (l, o),
            CatAxis::Table(l, _, _) => (l, &[]),
            CatAxis::Numeric(..) => (Labels::List(&[]), &[]),
        };
        let lw = (labels.widest(ctx, ls) + 6.0).min(area.w * 0.35);
        // Outer levels stand in columns left of the labels, each as wide as its longest name.
        let level_w: Vec<f32> =
            outer.iter().map(|l| (l.iter().take(2000).map(|t| ctx.tw(t, ls)).fold(0.0f32, f32::max) + 6.0).min(area.w * 0.15)).collect();
        let levels_w: f32 = level_w.iter().sum();
        let right = ylabels.last().map(|(_, t)| ctx.tw(t, ls) / 2.0).unwrap_or(0.0).min(area.w * 0.2) + 2.0;
        let left = (lw + levels_w).max(stub);
        let plot = Bx { x: area.x + left, y: area.y + 2.0, w: area.w - left - right, h: area.h - lh - 6.0 };
        if !plot.ok() {
            return plot;
        }
        if grid {
            minor_gridlines(ctx, plot, &y.scale, true);
        }
        let vw = maxw(ctx, &ylabels);
        let slot = plot.w / ylabels.len().max(1) as f32;
        let k = (((vw + 6.0) / slot.max(1e-3)).ceil() as usize).max(1);
        for (i, (v, t)) in ylabels.iter().enumerate() {
            let xx = plot.x + y.scale.frac(*v) * plot.w;
            if grid {
                ctx.vline(xx, plot.y, plot.bottom(), GRID, 0.75);
            }
            if i % k == 0 {
                ctx.text(xx, plot.bottom() + 3.0, t, ls, TEXT, (HAlign::Center, VAlign::Top));
            }
        }
        let zero = if y.scale.min <= 0.0 && y.scale.max >= 0.0 { 0.0 } else { y.scale.min };
        let x0 = plot.x + y.scale.frac(zero) * plot.w;
        ctx.vline(x0, plot.y, plot.bottom(), AXIS, 0.75);
        let n = labels.len().max(1);
        let ch = plot.h / n as f32;
        let k = ((lh / ch.max(1e-3)).ceil() as usize).clamp(1, n);
        for j in (0..labels.len()).step_by(k) {
            let t = ctx.fit(&labels.get(j), ls, lw - 6.0);
            let yy = if cat_reverse { plot.y + (j as f32 + 0.5) * ch } else { plot.bottom() - (j as f32 + 0.5) * ch };
            ctx.text(plot.x - 4.0, yy, &t, ls, TEXT, (HAlign::Right, VAlign::Middle));
        }
        // Outer levels: a group's name centred beside its categories, separators at the
        // boundaries running right to the axis.
        let mut x1 = plot.x - lw;
        for (level, w) in outer.iter().zip(&level_w) {
            let x0 = x1 - w;
            for (first, end) in level_groups(level, n) {
                let (y0, y1) = if cat_reverse {
                    (plot.y + first as f32 * ch, plot.y + end as f32 * ch)
                } else {
                    (plot.bottom() - end as f32 * ch, plot.bottom() - first as f32 * ch)
                };
                if let Some(t) = level.get(first).filter(|t| !t.is_empty()) {
                    let t = ctx.fit(t, ls, w - 4.0);
                    ctx.text((x0 + x1) / 2.0, (y0 + y1) / 2.0, &t, ls, TEXT, (HAlign::Center, VAlign::Middle));
                }
                if first > 0 {
                    ctx.hline(x0, plot.x, if cat_reverse { y0 } else { y1 }, AXIS, 0.75);
                }
            }
            ctx.hline(x0, plot.x, if cat_reverse { plot.bottom() } else { plot.y }, AXIS, 0.75);
            x1 = x0;
        }
        plot
    }
}

pub(super) fn value_range(it: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    it.fold(None, |acc, v| match acc {
        None => Some((v, v)),
        Some((a, b)) => Some((a.min(v), b.max(v))),
    })
}
