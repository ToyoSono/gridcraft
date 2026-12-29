//! Value-axis scaling ("nice numbers") and label formatting.

use gridcraft_core::{DateSystem, Value, number_to_text};
use gridcraft_model::ChartAxis;
use gridcraft_numfmt::{NumberFormat, format_value};

/// Largest magnitude we plot; bigger values are clamped so ranges stay finite.
pub(crate) const MAX_ABS: f64 = 1e300;

/// Most tick intervals drawn, however small a unit the user asks for: past this the effective
/// unit is a whole multiple of the asked one, so labels and gridlines stay readable.
const MAX_INTERVALS: f64 = 100.0;

/// A value-axis scale: `min..=max` with major ticks every `step` (on a logarithmic axis `step`
/// is in powers of ten: 1 ticks each decade) and minor ticks every `minor_step` when set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub minor_step: Option<f64>,
    pub log: bool,
    pub reverse: bool,
}

impl Default for Scale {
    fn default() -> Self {
        Scale { min: 0.0, max: 1.0, step: 0.2, minor_step: None, log: false, reverse: false }
    }
}

impl Scale {
    fn linear(min: f64, max: f64, step: f64) -> Scale {
        Scale { min, max, step, ..Scale::default() }
    }

    /// Tick values from `min` towards `max` by `step`, never past `max`.
    fn ticks_by(&self, step: f64) -> Vec<f64> {
        if !(self.min.is_finite() && self.max.is_finite() && self.max > self.min && step.is_finite() && step > 0.0) {
            return vec![self.min];
        }
        if self.log {
            if self.min <= 0.0 {
                return vec![self.min];
            }
            let (lo, hi) = (self.min.log10(), self.max.log10());
            let n = (((hi - lo) / step).floor() as i64).clamp(0, MAX_INTERVALS as i64);
            return (0..=n).map(|i| 10f64.powf(lo + i as f64 * step)).collect();
        }
        let span = self.max - self.min;
        // A unit far smaller than the span is drawn at a whole multiple of itself.
        let step = if span / step > MAX_INTERVALS { step * (span / step / MAX_INTERVALS).ceil() } else { step };
        let n = ((span / step + 1e-9).floor() as i64).clamp(0, MAX_INTERVALS as i64 + 1);
        (0..=n)
            .map(|i| {
                let v = self.min + i as f64 * step;
                // Snap away accumulated float error, but only onto a multiple of the step that is
                // really that close: a `min` off the step grid must keep its own ticks.
                let snapped = (v / step).round() * step;
                let v = if (snapped - v).abs() < step * 1e-9 { snapped } else { v };
                if v.abs() < step * 1e-9 { 0.0 } else { v }
            })
            .collect()
    }

    /// Major tick values.
    pub fn ticks(&self) -> Vec<f64> {
        self.ticks_by(self.step)
    }

    /// Minor tick values (empty when no minor unit is set), major ticks included.
    pub fn minor_ticks(&self) -> Vec<f64> {
        self.minor_step.map_or_else(Vec::new, |s| self.ticks_by(s))
    }

    /// Position of `v` along the axis, 0 at `min`, 1 at `max`, unclamped (a reversed axis
    /// counts down). A non-positive value on a logarithmic axis sits far below `min`.
    pub fn frac_raw(&self, v: f64) -> f64 {
        let f = if self.log {
            if !(v.is_finite() && v > 0.0 && self.min > 0.0 && self.max > self.min) {
                -1.0
            } else {
                (v.log10() - self.min.log10()) / (self.max.log10() - self.min.log10())
            }
        } else {
            let span = self.max - self.min;
            if span.is_finite() && span > 0.0 && v.is_finite() { (v - self.min) / span } else { 0.0 }
        };
        if self.reverse { 1.0 - f } else { f }
    }

    /// Position of `v` along the axis, 0 at `min`, 1 at `max` (clamped to a sane band).
    pub fn frac(&self, v: f64) -> f32 {
        self.frac_raw(v).clamp(-0.5, 1.5) as f32
    }
}

pub(crate) fn clean(v: f64) -> f64 {
    if v.is_finite() { v.clamp(-MAX_ABS, MAX_ABS) } else { 0.0 }
}

/// Picks a "nice" scale (steps of 1, 2 or 5 × 10ⁿ, 4–9 gridlines) covering `lo..=hi`.
///
/// `force_zero` always includes 0 (columns, bars, areas). Otherwise 0 is still included when the
/// data sits reasonably close to it (min below 5/6 of max), like common spreadsheet behaviour.
/// A little headroom is added past the data so the extreme value doesn't touch the frame.
pub fn nice_scale(lo: f64, hi: f64, force_zero: bool) -> Scale {
    let (mut lo, mut hi) = (clean(lo), clean(hi));
    if lo > hi {
        std::mem::swap(&mut lo, &mut hi);
    }
    if force_zero || (lo > 0.0 && lo < hi * 5.0 / 6.0) || lo == hi {
        lo = lo.min(0.0);
    }
    if force_zero || (hi < 0.0 && hi > lo * 5.0 / 6.0) || lo == hi {
        hi = hi.max(0.0);
    }
    if lo == hi {
        // Both zero.
        return Scale::linear(0.0, 1.0, 0.2);
    }
    let range = hi - lo;
    if hi > 0.0 {
        hi += range * 0.05;
    }
    if lo < 0.0 {
        lo -= range * 0.05;
    }
    let range = hi - lo;
    if !range.is_finite() || range <= 0.0 {
        return Scale::linear(0.0, 1.0, 0.2);
    }
    let e = (range / 8.0).log10().floor();
    let mut chosen = None;
    'outer: for k in [e - 1.0, e, e + 1.0, e + 2.0] {
        let p = 10f64.powf(k);
        for m in [1.0, 2.0, 5.0] {
            let s = m * p;
            if !(s.is_finite() && s > 0.0) {
                continue;
            }
            let intervals = (hi / s - 1e-9).ceil() - (lo / s + 1e-9).floor();
            if intervals <= 8.0 {
                chosen = Some(s);
                break 'outer;
            }
        }
    }
    let step = chosen.unwrap_or(range);
    let mut min = (lo / step + 1e-9).floor() * step;
    let mut max = (hi / step - 1e-9).ceil() * step;
    if min.abs() < step * 1e-9 {
        min = 0.0;
    }
    if max.abs() < step * 1e-9 {
        max = 0.0;
    }
    if !(min.is_finite() && max.is_finite()) || max <= min {
        return Scale::linear(lo, hi, range);
    }
    Scale::linear(min, max, step)
}

/// A unit as a step in the scale's own terms: itself on a linear axis; on a logarithmic axis
/// the multiplier between ticks as powers of ten (10 → 1, 100 → 2, and the 1 some files write
/// for one power of ten → 1).
fn unit_step(unit: Option<f64>, log: bool) -> Option<f64> {
    unit.filter(|u| u.is_finite() && *u > 0.0).map(|u| if log { if u <= 1.0 { 1.0 } else { u.log10() } } else { u })
}

/// The scale for data spanning `lo..=hi` under the user's axis settings: an Auto bound or unit
/// comes from [`nice_scale`] (or, on a logarithmic axis, from the powers of ten around the
/// positive data, whose smallest value is `pos_lo` when the span itself reaches zero or below,
/// as a bar's does). One fixed bound that the automatic other bound would cross moves the
/// automatic bound out by the automatic span instead.
pub fn axis_scale(lo: f64, hi: f64, pos_lo: Option<f64>, force_zero: bool, axis: &ChartAxis) -> Scale {
    let axis = axis.sanitized();
    if axis.log {
        let pos_lo = pos_lo.filter(|v| v.is_finite() && *v > 0.0).or_else(|| (lo > 0.0).then_some(lo));
        let auto_min = pos_lo.map_or(1.0, |v| 10f64.powf(clean(v).log10().floor()));
        let auto_max = if hi > 0.0 { 10f64.powf(clean(hi).log10().ceil()) } else { auto_min * 10.0 };
        let mut min = axis.min.unwrap_or(auto_min);
        let mut max = axis.max.unwrap_or(auto_max);
        if max <= min {
            // One bound fixed past the automatic other: keep a decade (or the automatic span).
            let decades = (auto_max.log10() - auto_min.log10()).max(1.0);
            if axis.min.is_some() && axis.max.is_none() {
                max = min * 10f64.powf(decades);
            } else if axis.max.is_some() && axis.min.is_none() {
                min = max / 10f64.powf(decades);
            } else {
                max = min * 10.0;
            }
        }
        return Scale {
            min,
            max,
            step: unit_step(axis.major_unit, true).unwrap_or(1.0),
            minor_step: unit_step(axis.minor_unit, true),
            log: true,
            reverse: axis.reverse,
        };
    }
    let auto = nice_scale(lo, hi, force_zero);
    let mut min = axis.min.unwrap_or(auto.min);
    let mut max = axis.max.unwrap_or(auto.max);
    if max <= min {
        let span = (auto.max - auto.min).max(1.0);
        if axis.min.is_some() && axis.max.is_none() {
            max = min + span;
        } else if axis.max.is_some() && axis.min.is_none() {
            min = max - span;
        } else {
            max = min + span;
        }
    }
    let step = unit_step(axis.major_unit, false)
        .unwrap_or_else(|| if axis.min.is_none() && axis.max.is_none() { auto.step } else { nice_scale(min, max, false).step });
    Scale { min, max, step, minor_step: unit_step(axis.minor_unit, false), log: false, reverse: axis.reverse }
}

/// A number format prepared once and reused for many labels.
pub(crate) struct Fmt {
    general: bool,
    fmt: NumberFormat,
}

impl Fmt {
    pub fn new(code: &str) -> Fmt {
        let t = code.trim();
        let general = t.is_empty() || t.eq_ignore_ascii_case("general");
        Fmt { general, fmt: NumberFormat::parse_cached(if general { "General" } else { t }) }
    }
    /// Formats `v`; `step` (axis labels) fixes the decimals for General.
    pub fn format(&self, v: f64, step: Option<f64>) -> String {
        let mut v = clean(v);
        if let Some(s) = step
            && s > 0.0
            && (v / s).abs() < 1e-9
        {
            v = 0.0;
        }
        if self.general {
            return general_text(v, step);
        }
        let mut t = format_value(&Value::Number(v), &self.fmt, DateSystem::D1900).text;
        if t.chars().count() > 40 {
            t = t.chars().take(40).collect();
        }
        t
    }
}

fn general_text(v: f64, step: Option<f64>) -> String {
    if v == 0.0 {
        return "0".into();
    }
    match step {
        Some(s) if s.is_finite() && s > 0.0 && v.abs() < 1e11 && v.abs() >= 1e-9 => {
            // Decimals the step itself needs (2.5 → one, 0.25 → two), not just its magnitude.
            let mut d = (-s.log10().floor()).clamp(0.0, 10.0) as usize;
            while d < 10 && (s * 10f64.powi(d as i32)).fract().abs() > 1e-9 && (s * 10f64.powi(d as i32)).fract().abs() < 1.0 - 1e-9 {
                d += 1;
            }
            let t = format!("{:.*}", d, v);
            if t.trim_start_matches('-').chars().all(|c| c == '0' || c == '.') { "0".into() } else { t }
        }
        _ => number_to_text(v),
    }
}

/// Formats a number with a format code (General shows up to the precision implied by `step`).
pub fn format_number(v: f64, code: &str, step: Option<f64>) -> String {
    Fmt::new(code).format(v, step)
}
