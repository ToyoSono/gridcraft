//! DrawingML preset shape geometry (`a:prstGeom`), written from the standard
//! preset names: each preset is approximated by closed polygons in the unit
//! box (curves sampled), so every painter (screen, print, SVG) shares one
//! outline. Adjustment values (`a:avLst`) are kept as fractions; the first
//! adjustment steers the main proportion where a preset has one.

/// One preset in the shape gallery: DrawingML name, label, category.
pub struct PresetInfo {
    pub name: &'static str,
    pub label: &'static str,
    pub category: &'static str,
}

macro_rules! catalog {
    ($(($cat:expr, $name:expr, $label:expr)),* $(,)?) => {
        pub const PRESETS: &[PresetInfo] = &[$(PresetInfo { name: $name, label: $label, category: $cat }),*];
    };
}

catalog![
    ("Basic", "rect", "Rectangle"),
    ("Basic", "roundRect", "Rounded Rectangle"),
    ("Basic", "ellipse", "Oval"),
    ("Basic", "triangle", "Isosceles Triangle"),
    ("Basic", "rtTriangle", "Right Triangle"),
    ("Basic", "diamond", "Diamond"),
    ("Basic", "pentagon", "Regular Pentagon"),
    ("Basic", "homePlate", "Pentagon"),
    ("Basic", "hexagon", "Hexagon"),
    ("Basic", "octagon", "Octagon"),
    ("Basic", "parallelogram", "Parallelogram"),
    ("Basic", "trapezoid", "Trapezoid"),
    ("Basic", "donut", "Donut"),
    ("Basic", "blockArc", "Block Arc"),
    ("Basic", "chord", "Chord"),
    ("Basic", "teardrop", "Teardrop"),
    ("Basic", "frame", "Frame"),
    ("Basic", "halfFrame", "Half Frame"),
    ("Basic", "corner", "L-Shape"),
    ("Basic", "diagStripe", "Diagonal Stripe"),
    ("Basic", "plus", "Cross"),
    ("Basic", "moon", "Moon"),
    ("Basic", "sun", "Sun"),
    ("Basic", "cloud", "Cloud"),
    ("Basic", "heart", "Heart"),
    ("Basic", "lightningBolt", "Lightning"),
    ("Basic", "foldedCorner", "Folded Corner"),
    ("Basic", "bevel", "Bevel"),
    ("Basic", "cube", "Cube"),
    ("Basic", "can", "Can"),
    ("Basic", "arc", "Arc"),
    ("Basic", "pie", "Pie"),
    ("Basic", "plaque", "Plaque"),
    ("Basic", "funnel", "Funnel"),
    ("Basic", "gear6", "Gear 6"),
    ("Basic", "gear9", "Gear 9"),
    ("Basic", "mathPlus", "Plus"),
    ("Basic", "mathMinus", "Minus"),
    ("Basic", "mathMultiply", "Multiply"),
    ("Basic", "mathDivide", "Divide"),
    ("Basic", "mathEqual", "Equal"),
    ("Basic", "mathNotEqual", "Not Equal"),
    ("Basic", "round1Rect", "Round Single Corner Rectangle"),
    ("Basic", "round2SameRect", "Round Same Side Corner Rectangle"),
    ("Basic", "round2DiagRect", "Round Diagonal Corner Rectangle"),
    ("Basic", "snip1Rect", "Snip Single Corner Rectangle"),
    ("Basic", "snip2SameRect", "Snip Same Side Corner Rectangle"),
    ("Basic", "snip2DiagRect", "Snip Diagonal Corner Rectangle"),
    ("Basic", "snipRoundRect", "Snip and Round Single Corner Rectangle"),
    ("Flowchart", "flowChartProcess", "Process"),
    ("Flowchart", "flowChartAlternateProcess", "Alternate Process"),
    ("Flowchart", "flowChartDecision", "Decision"),
    ("Flowchart", "flowChartInputOutput", "Data"),
    ("Flowchart", "flowChartPredefinedProcess", "Predefined Process"),
    ("Flowchart", "flowChartInternalStorage", "Internal Storage"),
    ("Flowchart", "flowChartDocument", "Document"),
    ("Flowchart", "flowChartMultidocument", "Multidocument"),
    ("Flowchart", "flowChartTerminator", "Terminator"),
    ("Flowchart", "flowChartPreparation", "Preparation"),
    ("Flowchart", "flowChartManualInput", "Manual Input"),
    ("Flowchart", "flowChartManualOperation", "Manual Operation"),
    ("Flowchart", "flowChartConnector", "Connector"),
    ("Flowchart", "flowChartOffpageConnector", "Off-page Connector"),
    ("Flowchart", "flowChartPunchedCard", "Card"),
    ("Flowchart", "flowChartPunchedTape", "Punched Tape"),
    ("Flowchart", "flowChartSummingJunction", "Summing Junction"),
    ("Flowchart", "flowChartOr", "Or"),
    ("Flowchart", "flowChartCollate", "Collate"),
    ("Flowchart", "flowChartSort", "Sort"),
    ("Flowchart", "flowChartExtract", "Extract"),
    ("Flowchart", "flowChartMerge", "Merge"),
    ("Flowchart", "flowChartOnlineStorage", "Stored Data"),
    ("Flowchart", "flowChartDelay", "Delay"),
    ("Flowchart", "flowChartMagneticTape", "Sequential Access Storage"),
    ("Flowchart", "flowChartMagneticDisk", "Magnetic Disk"),
    ("Flowchart", "flowChartMagneticDrum", "Direct Access Storage"),
    ("Flowchart", "flowChartDisplay", "Display"),
    ("Arrows", "rightArrow", "Right Arrow"),
    ("Arrows", "leftArrow", "Left Arrow"),
    ("Arrows", "upArrow", "Up Arrow"),
    ("Arrows", "downArrow", "Down Arrow"),
    ("Arrows", "leftRightArrow", "Left-Right Arrow"),
    ("Arrows", "upDownArrow", "Up-Down Arrow"),
    ("Arrows", "quadArrow", "Quad Arrow"),
    ("Arrows", "bentArrow", "Bent Arrow"),
    ("Arrows", "bentUpArrow", "Bent-Up Arrow"),
    ("Arrows", "uturnArrow", "U-Turn Arrow"),
    ("Arrows", "curvedRightArrow", "Curved Right Arrow"),
    ("Arrows", "curvedLeftArrow", "Curved Left Arrow"),
    ("Arrows", "curvedUpArrow", "Curved Up Arrow"),
    ("Arrows", "curvedDownArrow", "Curved Down Arrow"),
    ("Arrows", "stripedRightArrow", "Striped Right Arrow"),
    ("Arrows", "notchedRightArrow", "Notched Right Arrow"),
    ("Arrows", "chevron", "Chevron"),
    ("Arrows", "circularArrow", "Circular Arrow"),
    ("Arrows", "swooshArrow", "Swoosh Arrow"),
    ("Arrows", "leftRightCircularArrow", "Left-Right Circular Arrow"),
    ("Stars and Banners", "star4", "4-Point Star"),
    ("Stars and Banners", "star5", "5-Point Star"),
    ("Stars and Banners", "star6", "6-Point Star"),
    ("Stars and Banners", "star7", "7-Point Star"),
    ("Stars and Banners", "star8", "8-Point Star"),
    ("Stars and Banners", "star12", "12-Point Star"),
    ("Stars and Banners", "star16", "16-Point Star"),
    ("Stars and Banners", "star24", "24-Point Star"),
    ("Stars and Banners", "star32", "32-Point Star"),
    ("Stars and Banners", "irregularSeal1", "Explosion 1"),
    ("Stars and Banners", "irregularSeal2", "Explosion 2"),
    ("Stars and Banners", "ribbon", "Up Ribbon"),
    ("Stars and Banners", "ribbon2", "Down Ribbon"),
    ("Stars and Banners", "ellipseRibbon", "Curved Up Ribbon"),
    ("Stars and Banners", "ellipseRibbon2", "Curved Down Ribbon"),
    ("Stars and Banners", "verticalScroll", "Vertical Scroll"),
    ("Stars and Banners", "horizontalScroll", "Horizontal Scroll"),
    ("Stars and Banners", "wave", "Wave"),
    ("Stars and Banners", "doubleWave", "Double Wave"),
    ("Callouts", "wedgeRectCallout", "Rectangular Callout"),
    ("Callouts", "wedgeRoundRectCallout", "Rounded Rectangular Callout"),
    ("Callouts", "wedgeEllipseCallout", "Oval Callout"),
    ("Callouts", "cloudCallout", "Cloud Callout"),
    ("Callouts", "borderCallout1", "Line Callout 1"),
    ("Callouts", "borderCallout2", "Line Callout 2"),
    ("Callouts", "borderCallout3", "Line Callout 3"),
    ("Callouts", "accentCallout1", "Line Callout 1 (Accent Bar)"),
    ("Callouts", "accentCallout2", "Line Callout 2 (Accent Bar)"),
    ("Callouts", "accentCallout3", "Line Callout 3 (Accent Bar)"),
    ("Callouts", "accentBorderCallout1", "Line Callout 1 (Border and Accent Bar)"),
    ("Callouts", "accentBorderCallout2", "Line Callout 2 (Border and Accent Bar)"),
    ("Callouts", "accentBorderCallout3", "Line Callout 3 (Border and Accent Bar)"),
];

pub fn preset_info(name: &str) -> Option<&'static PresetInfo> {
    PRESETS.iter().find(|p| p.name == name)
}

/// Natural insertion size (points) for presets whose Excel appearance
/// depends on a non-square box. leftRightArrow / upDownArrow have
/// adj1 = adj2 = 0.5 (shaft half the cross side, each head half the
/// short side long), so a square box is a diamond in Excel too; Excel
/// shapes are drawn wide / tall (about 2.7:1 in Toyohide's check), and
/// inserting at that aspect gives the thin-shaft arrow instead.
/// quadArrow is square. `None` keeps the generic 144x96 default.
pub fn preset_default_size(name: &str) -> Option<(f32, f32)> {
    match name {
        "leftRightArrow" => Some((192.0, 72.0)),
        "upDownArrow" => Some((72.0, 192.0)),
        "quadArrow" => Some((96.0, 96.0)),
        _ => None,
    }
}

type Pt = (f32, f32);
type Poly = Vec<Pt>;

fn poly(pts: &[(f32, f32)]) -> Poly {
    pts.to_vec()
}
fn arc(cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32, n: usize) -> Poly {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}
fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> Poly {
    arc(cx, cy, rx, ry, 0.0, std::f32::consts::TAU, 48)
}
fn quad(p0: Pt, p1: Pt, p2: Pt, n: usize) -> Poly {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            (u * u * p0.0 + 2.0 * u * t * p1.0 + t * t * p2.0, u * u * p0.1 + 2.0 * u * t * p1.1 + t * t * p2.1)
        })
        .collect()
}
fn cubic(p0: Pt, p1: Pt, p2: Pt, p3: Pt, n: usize) -> Poly {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            (
                u * u * u * p0.0 + 3.0 * u * u * t * p1.0 + 3.0 * u * t * t * p2.0 + t * t * t * p3.0,
                u * u * u * p0.1 + 3.0 * u * u * t * p1.1 + 3.0 * u * t * t * p2.1 + t * t * t * p3.1,
            )
        })
        .collect()
}
fn join(mut a: Poly, b: Poly) -> Poly {
    a.extend(b.into_iter().skip(1));
    a
}
fn round_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Poly {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let mut p = arc(x + w - r, y + r, r, r, -std::f32::consts::FRAC_PI_2, 0.0, 8);
    p = join(p, arc(x + w - r, y + h - r, r, r, 0.0, std::f32::consts::FRAC_PI_2, 8));
    p = join(p, arc(x + r, y + h - r, r, r, std::f32::consts::FRAC_PI_2, std::f32::consts::PI, 8));
    join(p, arc(x + r, y + r, r, r, std::f32::consts::PI, 1.5 * std::f32::consts::PI, 8))
}
fn star(n: usize, inner: f32, jitter: f32) -> Poly {
    (0..2 * n)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / n as f32;
            let r = if i % 2 == 0 { 0.5 } else { 0.5 * inner };
            let r = (r * (1.0 + jitter * ((i * 37 % 5) as f32 - 2.0) / 2.0)).min(0.5);
            (0.5 + r * a.cos(), 0.5 + r * a.sin())
        })
        .collect()
}
fn regular(n: usize, rot: f32) -> Poly {
    (0..n)
        .map(|i| {
            let a = rot + i as f32 * std::f32::consts::TAU / n as f32;
            (0.5 + 0.5 * a.cos(), 0.5 + 0.5 * a.sin())
        })
        .collect()
}
/// Right-pointing block arrow in the unit box; `head`/`shaft` are fractions.
fn arrow_r(head: f32, shaft: f32) -> Poly {
    let t = (1.0 - shaft) / 2.0;
    poly(&[(0.0, t), (1.0 - head, t), (1.0 - head, 0.0), (1.0, 0.5), (1.0 - head, 1.0), (1.0 - head, 1.0 - t), (0.0, 1.0 - t)])
}
/// A hairline subpath for an internal fold/leader line: fill is a sliver,
/// the stroke draws the line itself.
fn hairline(a: Pt, b: Pt) -> Poly {
    let d = (b.0 - a.0, b.1 - a.1);
    let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-6);
    let n = (-d.1 / l * 0.0012, d.0 / l * 0.0012);
    poly(&[a, b, (b.0 + n.0, b.1 + n.1), (a.0 + n.0, a.1 + n.1)])
}
fn map(p: &Poly, f: impl Fn(Pt) -> Pt) -> Poly {
    p.iter().map(|&q| f(q)).collect()
}
fn flip_x(p: &Poly) -> Poly {
    map(p, |(x, y)| (1.0 - x, y))
}
fn flip_y(p: &Poly) -> Poly {
    map(p, |(x, y)| (x, 1.0 - y))
}
fn transpose(p: &Poly) -> Poly {
    map(p, |(x, y)| (y, x))
}

/// Short-side fractions for a box of aspect `width / height`: a length of
/// `f * ss` (the DrawingML guide unit, `ss` = short side) is `f * sx` of
/// the width and `f * sy` of the height. Square box: both 1.
fn ss_factors(aspect: f32) -> (f32, f32) {
    let aspect = if aspect.is_finite() && aspect > 0.0 { aspect } else { 1.0 };
    (1.0 / aspect.max(1.0), aspect.min(1.0))
}
fn adj_at(adj: &[f64], i: usize, d: f32) -> f32 {
    adj.get(i).map_or(d, |v| (*v as f32).clamp(-1.0, 2.0))
}

/// Can / magnetic disk: vertical cylinder. The top ellipse is `adj * ss`
/// tall (can adj default 0.25, disk fixed 1/3, matching its inner
/// connection site at y = 1/3); the bottom half of the top ellipse is an
/// internal line.
fn can_subpaths(adj: &[f64], aspect: f32, default_adj: f32) -> Vec<Poly> {
    let (_, sy) = ss_factors(aspect);
    let ry = (adj_at(adj, 0, default_adj).clamp(0.02, 0.98) / 2.0 * sy).min(0.49);
    let mut p = arc(0.5, ry, 0.5, ry, std::f32::consts::PI, std::f32::consts::TAU, 24);
    p.push((1.0, 1.0 - ry));
    p = join(p, arc(0.5, 1.0 - ry, 0.5, ry, 0.0, std::f32::consts::PI, 24));
    let top = arc(0.5, ry, 0.5, ry, 0.0, std::f32::consts::PI, 24);
    let mut sliver = top.clone();
    sliver.extend(top.iter().rev().map(|&(x, y)| (x, y + 0.0012)));
    vec![p, sliver]
}

/// Direct-access storage (magnetic drum): the can turned on its side, a
/// horizontal cylinder. Elliptical faces are 1/3 of the short side wide
/// (inner site at x = 2/3); the left half of the right face ellipse is an
/// internal line.
fn drum_subpaths(adj: &[f64], aspect: f32) -> Vec<Poly> {
    let (sx, _) = ss_factors(aspect);
    let rx = (adj_at(adj, 0, 1.0 / 3.0).clamp(0.02, 0.98) / 2.0 * sx).min(0.49);
    let mut p = arc(rx, 0.5, rx, 0.5, -std::f32::consts::FRAC_PI_2, -1.5 * std::f32::consts::PI, 24);
    p.push((1.0 - rx, 1.0));
    p = join(p, arc(1.0 - rx, 0.5, rx, 0.5, std::f32::consts::FRAC_PI_2, -std::f32::consts::FRAC_PI_2, 24));
    let face = arc(1.0 - rx, 0.5, rx, 0.5, -std::f32::consts::FRAC_PI_2, -1.5 * std::f32::consts::PI, 24);
    let mut sliver = face.clone();
    sliver.extend(face.iter().rev().map(|&(x, y)| (x + 0.0012, y)));
    vec![p, sliver]
}

/// Stored data: left side convex, right side concave, both arcs 1/6 of
/// the width deep (right site at x = 5/6, the concave arc's innermost
/// point).
fn online_storage_subpaths() -> Vec<Poly> {
    let d = 1.0 / 6.0;
    let mut p = poly(&[(d, 0.0), (1.0, 0.0)]);
    p = join(p, arc(1.0, 0.5, d, 0.5, -std::f32::consts::FRAC_PI_2, -1.5 * std::f32::consts::PI, 24));
    p.push((d, 1.0));
    p = join(p, arc(d, 0.5, d, 0.5, std::f32::consts::FRAC_PI_2, 1.5 * std::f32::consts::PI, 24));
    vec![p]
}

/// Gear: solid (no centre hole, as Excel draws it). Teeth are centred at
/// -90deg + i*step, where the connection sites sit on the tooth-tip
/// chords; tooth depth is adj1 of the short side (gear6 0.15, gear9
/// 0.10), so the root radius is 0.5 - adj1.
fn gear_subpaths(name: &str, adj: &[f64]) -> Vec<Poly> {
    let (n, depth) = if name == "gear6" { (6usize, adj_at(adj, 0, 0.15)) } else { (9usize, adj_at(adj, 0, 0.10)) };
    let root = 0.5 - depth.clamp(0.02, 0.4);
    let w = std::f32::consts::TAU / n as f32;
    let mut p = Vec::new();
    for i in 0..n {
        let c = -std::f32::consts::FRAC_PI_2 + i as f32 * w;
        for (da, r) in [(-0.32 * w, root), (-0.20 * w, 0.5), (0.20 * w, 0.5), (0.32 * w, root), (0.5 * w, root)] {
            p.push((0.5 + r * (c + da).cos(), 0.5 + r * (c + da).sin()));
        }
    }
    vec![p]
}

/// Quad arrow: adj1 shaft width, adj2 head half-width, adj3 head length,
/// all fractions of the short side (defaults 0.225 each), so a wide box
/// keeps the head and shaft proportions instead of stretching them.
fn quad_arrow_subpaths(adj: &[f64], aspect: f32) -> Vec<Poly> {
    let (sx, sy) = ss_factors(aspect);
    let sw = adj_at(adj, 0, 0.225).clamp(0.01, 0.9) / 2.0;
    let hw = adj_at(adj, 1, 0.225).clamp(0.01, 0.49);
    let hl = adj_at(adj, 2, 0.225).clamp(0.01, 0.49);
    let (swx, swy, hwx, hwy, hlx, hly) = (sw * sx, sw * sy, hw * sx, hw * sy, hl * sx, hl * sy);
    let c = 0.5;
    vec![poly(&[
        (c, 0.0),
        (c + hwx, hly),
        (c + swx, hly),
        (c + swx, c - swy),
        (1.0 - hlx, c - swy),
        (1.0 - hlx, c - hwy),
        (1.0, c),
        (1.0 - hlx, c + hwy),
        (1.0 - hlx, c + swy),
        (c + swx, c + swy),
        (c + swx, 1.0 - hly),
        (c + hwx, 1.0 - hly),
        (c, 1.0),
        (c - hwx, 1.0 - hly),
        (c - swx, 1.0 - hly),
        (c - swx, c + swy),
        (hlx, c + swy),
        (hlx, c + hwy),
        (0.0, c),
        (hlx, c - hwy),
        (hlx, c - swy),
        (c - swx, c - swy),
        (c - swx, hly),
        (c - hwx, hly),
    ])]
}

/// Bent-up arrow: horizontal shaft along the bottom turning up at the
/// right, head pointing up (head centre x = 0.75, base y = 0.25 in a
/// square box, where the sites sit), with a sharp inner corner. Bent
/// arrow: vertical shaft up the left turning right at the top, head
/// pointing right (tip (1, 0.25), base corners (0.75, 0) / (0.75, 0.5)),
/// the bend swept as a quarter arc (outer radius 0.5 ss, inner
/// 0.5 ss - thickness). adj1 shaft thickness, adj2 head half-width,
/// adj3 head length, defaults 0.25 of the short side each.
fn bent_arrow_subpaths(name: &str, adj: &[f64], aspect: f32) -> Vec<Poly> {
    let (sx, sy) = ss_factors(aspect);
    let th = adj_at(adj, 0, 0.25).clamp(0.01, 0.9);
    let hw = adj_at(adj, 1, 0.25).clamp(0.01, 0.49);
    let hl = adj_at(adj, 2, 0.25).clamp(0.01, 0.49);
    if name == "bentUpArrow" {
        let cx = 1.0 - hw * sx;
        let (shaft_l, shaft_r) = (cx - th * sx / 2.0, cx + th * sx / 2.0);
        let head_base = hl * sy;
        let shaft_top = 1.0 - th * sy;
        let mut p = poly(&[(0.0, 1.0), (0.0, shaft_top), (shaft_l, shaft_top)]);
        p.extend([(shaft_l, head_base), (cx - hw * sx, head_base), (cx, 0.0), (cx + hw * sx, head_base), (shaft_r, head_base), (shaft_r, 1.0)]);
        return vec![p];
    }
    let cy = hw * sy;
    let base_x = 1.0 - hl * sx;
    let shaft_b = cy + th * sy / 2.0;
    // Bend centre: outer arc (radius 0.5 ss) tangent to the left edge
    // and the horizontal shaft's top edge; inner arc shares the centre
    // and is tangent to the vertical shaft's right edge and the
    // horizontal shaft's bottom edge.
    let (orx, ory) = (0.5 * sx, 0.5 * sy);
    let (irx, iry) = ((0.5 - th).max(0.01) * sx, (0.5 - th).max(0.01) * sy);
    let (bcx, bcy) = (orx, shaft_b + iry);
    let mut p = poly(&[(0.0, 1.0), (0.0, bcy)]);
    p = join(p, arc(bcx, bcy, orx, ory, -std::f32::consts::PI, -std::f32::consts::FRAC_PI_2, 20));
    p.extend([(base_x, cy - th * sy / 2.0), (base_x, cy - hw * sy), (1.0, cy), (base_x, cy + hw * sy), (base_x, shaft_b), (bcx, shaft_b)]);
    p = join(p, arc(bcx, bcy, irx, iry, -std::f32::consts::FRAC_PI_2, -std::f32::consts::PI, 16));
    p.push((th * sx, 1.0));
    vec![p]
}

/// Guide points of the curved-right arrow in a box `w` x `h`
/// (absolute units, short side `ss`): centre height of the elliptical
/// loop, head base x, shaft top/bottom and head base top/bottom at
/// that x, head tip height and tail-cut centre height. ECMA-376
/// guides: adj1 shaft thickness, adj2 head width, adj3 head length,
/// defaults 0.25 / 0.5 / 0.25 of the short side.
fn curved_right_guides(adj: &[f64], w: f32, h: f32) -> (f32, f32, f32, f32, f32, f32, f32, f32) {
    let ss = w.min(h);
    let aw = adj_at(adj, 1, 0.5).clamp(0.02, 0.98) * ss;
    let th = adj_at(adj, 0, 0.25).clamp(0.01, 0.9) * ss;
    let th = th.min(aw);
    let ah = adj_at(adj, 2, 0.25).clamp(0.01, 0.49) * ss;
    let g8 = h / 2.0 - (th + aw) / 4.0;
    let g18 = g8 + th;
    let cy = (g8 + g18) / 2.0;
    let g23 = (w * w - ah * ah).max(0.0).sqrt() * g8 / w;
    let (shaft_t, shaft_b) = (g8 + g23, g18 + g23);
    let half = (aw - th) / 2.0;
    (cy, w - ah, shaft_t, shaft_b, shaft_t - half, shaft_b + half, (shaft_t + shaft_b) / 2.0, th / 2.0)
}

/// Curved arrow (right form; the others are mirrors/rotations of it):
/// an elliptical loop band centred on the right edge — the tail cut
/// at the upper right, the band sweeping left and back to a head at
/// the lower right pointing right, as Excel draws it. The outer
/// ellipse touches the top edge and the left site; the inner ellipse
/// meets the tail cut's bottom and pinches to the same left point.
fn curved_arrow_subpaths(name: &str, adj: &[f64], aspect: f32) -> Vec<Poly> {
    // The up/down forms rotate the right form, so their box is the
    // reciprocal aspect before rotation.
    let aspect = if matches!(name, "curvedUpArrow" | "curvedDownArrow") && aspect.is_finite() && aspect > 0.0 { 1.0 / aspect } else { aspect };
    let aspect = if aspect.is_finite() && aspect > 0.0 { aspect } else { 1.0 };
    let (w, h) = (aspect, 1.0);
    let (cy, base_x, _shaft_t, _shaft_b, base_t, base_b, tip_y, tail_y) = curved_right_guides(adj, w, h);
    let th = tail_y * 2.0;
    // Outer arc: tail top (w, 0) around the left to below the head
    // base; inner arc back from above the head base to the tail cut.
    let theta = ((base_x - w) / w).clamp(-1.0, 1.0).acos();
    let mut p = arc(
        w,
        cy,
        w,
        cy,
        -std::f32::consts::FRAC_PI_2,
        -std::f32::consts::FRAC_PI_2 - (std::f32::consts::TAU - theta - std::f32::consts::FRAC_PI_2),
        64,
    );
    // The arc above ends at angle theta - 2pi (lower right); append
    // the head, then the inner arc from angle theta back through the
    // left pinch to the tail cut bottom (w, th).
    p.extend([(base_x, base_b), (w, tip_y), (base_x, base_t)]);
    let inner = arc(w, cy, w, (cy - th).max(0.01), theta, theta + (std::f32::consts::TAU - theta - std::f32::consts::FRAC_PI_2), 64);
    p = join(p, inner);
    p.push((w, 0.0));
    let p = map(&p, |(x, y)| (x / w, y / h));
    let p = match name {
        "curvedLeftArrow" => flip_x(&p),
        // Rotate the right form a quarter turn anticlockwise: (x, y) ->
        // (y, 1 - x), head tip at the top.
        "curvedUpArrow" => map(&p, |(x, y)| (y, 1.0 - x)),
        "curvedDownArrow" => flip_y(&map(&p, |(x, y)| (y, 1.0 - x))),
        _ => p,
    };
    vec![p]
}

/// Circular arrow / left-right circular arrow: a half-arch band
/// (outer ellipse inset by half the band thickness adj1, default
/// 0.125 ss; inner ellipse one band thinner) ending in a head whose
/// base corners sit either side of the band end and whose tip is at
/// mid-height, as Excel draws it. The single arrow's other end is a
/// flat tail cut at mid-height on the left; the left-right form has
/// a mirrored head there instead.
fn circular_arrow_subpaths(name: &str, adj: &[f64], aspect: f32) -> Vec<Poly> {
    let aspect = if aspect.is_finite() && aspect > 0.0 { aspect } else { 1.0 };
    let (w, h) = (aspect, 1.0);
    let ss = w.min(h);
    let th = adj_at(adj, 0, 0.125).clamp(0.01, 0.49) * ss;
    let (cx, cy) = (w / 2.0, h / 2.0);
    let (orx, ory) = ((w - th) / 2.0, (h - th) / 2.0);
    let (irx, iry) = ((orx - th).max(0.01), (ory - th).max(0.01));
    // Band-end centre on the mid ellipse at the preset's end angle
    // (adj3 default 340.96 degrees, mapped through the ellipse axes
    // as the guides do), head base corners th either side of it in x,
    // tip at mid-height.
    let end = |sign: f32| {
        let (mx, my) = (orx - th / 2.0, ory - th / 2.0);
        let a = (-19.04_f32).to_radians();
        let phi = (mx * a.sin()).atan2(my * a.cos());
        let centre = (cx + sign * mx * phi.cos(), cy + my * phi.sin());
        (centre, (centre.0 + sign * th, centre.1), (centre.0 - sign * th, centre.1), (cx + sign * mx, cy))
    };
    let (_c, base_o, base_i, tip) = end(1.0);
    let theta_o = ((base_o.1 - cy) / ory).clamp(-1.0, 1.0).asin();
    let theta_i = ((base_i.1 - cy) / iry).clamp(-1.0, 1.0).asin();
    let mut p;
    if name == "leftRightCircularArrow" {
        let (_cl, base_ol, base_il, tip_l) = end(-1.0);
        p = arc(cx, cy, orx, ory, std::f32::consts::PI - theta_o, std::f32::consts::TAU + theta_o, 64);
        p.extend([base_o, tip, base_i]);
        p = join(p, arc(cx, cy, irx, iry, theta_i, -std::f32::consts::PI - theta_i, 56));
        p.extend([base_il, tip_l, base_ol]);
    } else {
        p = arc(cx, cy, orx, ory, std::f32::consts::PI, std::f32::consts::TAU + theta_o, 64);
        p.extend([base_o, tip, base_i]);
        p = join(p, arc(cx, cy, irx, iry, theta_i, -std::f32::consts::PI, 56));
    }
    vec![map(&p, |(x, y)| (x / w, y / h))]
}

/// Moon: crescent whose outer ellipse touches the left site and both
/// right corners (the tips), with its innermost point at adj
/// (default 0.5) of the short side from the left. The inner arc is a
/// pair of cubics rather than a second right-edge ellipse: that
/// ellipse meets the tips tangentially, so on a wide box the crescent
/// trails into long needle-thin tails, where Excel's tips are short
/// and blunt. The cubics leave each tip at an angle and reach the
/// inner point with a vertical tangent, keeping every site on the
/// outline.
fn moon_subpaths(adj: &[f64], aspect: f32) -> Vec<Poly> {
    let aspect = if aspect.is_finite() && aspect > 0.0 { aspect } else { 1.0 };
    let inner_x = (adj_at(adj, 0, 0.5).clamp(0.02, 0.98) * aspect.min(1.0) / aspect).clamp(0.01, 0.99);
    // Physical coordinates (height 1, width `aspect`) so the tip
    // angle does not flatten as the box widens; x is normalised back
    // at the end.
    let w = aspect;
    let inner = inner_x * w;
    let d = w - inner;
    let outer = arc(w, 0.5, w, 0.5, -std::f32::consts::FRAC_PI_2, -1.5 * std::f32::consts::PI, 48);
    let lower = cubic((w, 1.0), (w - 0.30 * d, 0.80), (inner, 0.78), (inner, 0.5), 24);
    let upper = cubic((inner, 0.5), (inner, 0.22), (w - 0.30 * d, 0.20), (w, 0.0), 24);
    let p = join(join(outer, lower), upper);
    vec![map(&p, |(x, y)| (x / w, y))]
}

/// Swoosh arrow: a slender sweeping band from the bottom-left tail
/// (0, 1) to a head at the upper right, tip (1, 0.2), head corners
/// (0.82, 0) and (0.88, 0.5), where the sites sit. The upper edge is
/// convex and the lower edge concave, so the band tapers to the tail
/// point and widens into the head, as Excel draws it; a spline
/// through guide points bulged into a thick leaf with a kinked neck.
fn swoosh_arrow_subpaths() -> Vec<Poly> {
    let mut p = cubic((0.0, 1.0), (0.06, 0.68), (0.20, 0.46), (0.42, 0.34), 20);
    p = join(p, cubic((0.42, 0.34), (0.62, 0.24), (0.75, 0.08), (0.81925, 0.0), 20));
    p.extend([(1.0, 0.2), (0.87558, 0.5)]);
    p = join(p, cubic((0.87558, 0.5), (0.68, 0.46), (0.56, 0.50), (0.42, 0.56), 20));
    p = join(p, cubic((0.42, 0.56), (0.22, 0.66), (0.08, 0.85), (0.0, 1.0), 20));
    vec![p]
}

/// U-turn arrow guides in a box `aspect` x 1 (physical units, short
/// side `ss`): shaft thickness, head centre x, head width, head base
/// and tip heights, and the arch centre/radii. Defaults adj1 shaft
/// 0.25, adj2 head width 0.5, adj3 head length 0.25, all of `ss`.
/// In a square box the stem is x 0..0.25, the right shaft
/// 0.625..0.875 under a head spanning 0.5..1.0 with its base at
/// y = 0.5 and tip (0.75, 0.75), and the arch is the half-annulus
/// centred (0.4375, 0.4375) with outer radius 0.4375 and inner
/// 0.1875 — the top site x = 0.4375. The earlier form ran the outer
/// ellipse to the right edge and the inner arc to the head centre,
/// which filled the hollow and made the head a fat diamond.
fn uturn_guides(adj: &[f64], aspect: f32) -> (f32, f32, f32, f32, f32, f32, f32, f32) {
    let aspect = if aspect.is_finite() && aspect > 0.0 { aspect } else { 1.0 };
    let ss = aspect.min(1.0);
    let th = adj_at(adj, 0, 0.25).clamp(0.01, 0.9) * ss;
    let head_w = adj_at(adj, 1, 0.5).clamp(0.02, 1.0) * ss;
    let head_l = adj_at(adj, 2, 0.25).clamp(0.01, 0.9) * ss;
    let cx = aspect - head_w / 2.0;
    let head_base = 0.5;
    let shaft_r = cx + th / 2.0;
    let arch_cx = shaft_r / 2.0;
    let arch_ry = arch_cx.min(head_base);
    (th, cx, head_w, head_base, head_base + head_l, arch_cx, arch_ry, aspect)
}

fn uturn_arrow_subpaths(adj: &[f64], aspect: f32) -> Vec<Poly> {
    let (th, cx, head_w, head_base, tip_y, arch_cx, arch_ry, w) = uturn_guides(adj, aspect);
    let shaft_r = cx + th / 2.0;
    let mut p = poly(&[(0.0, 1.0), (0.0, arch_ry)]);
    p = join(p, arc(arch_cx, arch_ry, arch_cx, arch_ry, std::f32::consts::PI, std::f32::consts::TAU, 40));
    p.extend([(shaft_r, head_base), (cx + head_w / 2.0, head_base), (cx, tip_y), (cx - head_w / 2.0, head_base), (cx - th / 2.0, head_base)]);
    let irx = (arch_cx - th).max(0.01);
    let iry = (arch_ry - th).max(0.01);
    p = join(p, arc(arch_cx, arch_ry, irx, iry, 0.0, -std::f32::consts::PI, 32));
    p.push((th, 1.0));
    vec![map(&p, |(x, y)| (x / w, y))]
}

/// Left-right arrow: adj1 shaft height and adj2 head length, both
/// fractions of the short side (defaults 0.5 each), so in a square
/// box the two heads meet at the centre and the shape is the
/// diamond Excel draws; a wide box shows the shaft.
fn left_right_arrow_subpaths(adj: &[f64], aspect: f32) -> Vec<Poly> {
    let (sx, sy) = ss_factors(aspect);
    let h = (adj_at(adj, 1, 0.5).clamp(0.01, 1.0) * sx).min(0.5);
    let t = 0.5 - adj_at(adj, 0, 0.5).clamp(0.01, 1.0) * sy / 2.0;
    vec![poly(&[(0.0, 0.5), (h, 0.0), (h, t), (1.0 - h, t), (1.0 - h, 0.0), (1.0, 0.5), (1.0 - h, 1.0), (1.0 - h, 1.0 - t), (h, 1.0 - t), (h, 1.0)])]
}

/// Closed subpaths (unit box) for preset `name`; `None` when unknown (the
/// caller draws a bounding-box placeholder). Holes are extra subpaths and
/// fill even-odd. `adj` holds adjustment fractions (DrawingML `gd` values
/// divided by 100000); missing entries take the preset's usual default.
pub fn preset_subpaths(name: &str, adj: &[f64]) -> Option<Vec<Poly>> {
    let a = |i: usize, d: f32| adj.get(i).map_or(d, |v| (*v as f32).clamp(-1.0, 2.0));
    let one = |p: Poly| Some(vec![p]);
    match name {
        "rect" | "flowChartProcess" => one(poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])),
        "roundRect" | "flowChartAlternateProcess" => one(round_rect(0.0, 0.0, 1.0, 1.0, a(0, 0.16667))),
        "ellipse" | "flowChartConnector" | "flowChartMagneticTape" => one(ellipse(0.5, 0.5, 0.5, 0.5)),
        "triangle" => one(poly(&[(0.5, 0.0), (1.0, 1.0), (0.0, 1.0)])),
        "rtTriangle" => one(poly(&[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)])),
        "diamond" | "flowChartDecision" => one(poly(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)])),
        "pentagon" => one(regular(5, -std::f32::consts::FRAC_PI_2)),
        "homePlate" => {
            let h = a(0, 0.5);
            one(poly(&[(0.0, 0.0), (1.0 - h * 0.5, 0.0), (1.0, 0.5), (1.0 - h * 0.5, 1.0), (0.0, 1.0)]))
        }
        "hexagon" => {
            let h = a(0, 0.25);
            one(poly(&[(h, 0.0), (1.0 - h, 0.0), (1.0, 0.5), (1.0 - h, 1.0), (h, 1.0), (0.0, 0.5)]))
        }
        "octagon" => {
            let h = a(0, 0.29289);
            one(poly(&[(h, 0.0), (1.0 - h, 0.0), (1.0, h), (1.0, 1.0 - h), (1.0 - h, 1.0), (h, 1.0), (0.0, 1.0 - h), (0.0, h)]))
        }
        "parallelogram" | "flowChartInputOutput" => {
            let h = a(0, 0.25);
            one(poly(&[(h, 0.0), (1.0, 0.0), (1.0 - h, 1.0), (0.0, 1.0)]))
        }
        "trapezoid" | "flowChartManualOperation" => {
            let h = a(0, 0.25);
            one(poly(&[(h, 0.0), (1.0 - h, 0.0), (1.0, 1.0), (0.0, 1.0)]))
        }
        "donut" => {
            let t = a(0, 0.25).clamp(0.02, 0.49);
            Some(vec![ellipse(0.5, 0.5, 0.5, 0.5), ellipse(0.5, 0.5, 0.5 - t, 0.5 - t)])
        }
        "frame" => {
            let t = a(0, 0.125).clamp(0.01, 0.49);
            Some(vec![poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), poly(&[(t, t), (1.0 - t, t), (1.0 - t, 1.0 - t), (t, 1.0 - t)])])
        }
        "halfFrame" => {
            // Top bar and left leg, each ending in a diagonal point
            // (sites on those diagonals); bar thickness adj (1/3).
            let t = a(0, 0.33333).clamp(0.01, 0.9);
            one(poly(&[(0.0, 0.0), (1.0, 0.0), (1.0 - t, t), (t, t), (t, 1.0 - t), (0.0, 1.0)]))
        }
        "corner" => {
            let t = a(0, 0.5).clamp(0.05, 0.95);
            one(poly(&[(0.0, 0.0), (t, 0.0), (t, 1.0 - t), (1.0, 1.0 - t), (1.0, 1.0), (0.0, 1.0)]))
        }
        "diagStripe" => {
            // Parallelogram stripe from the top edge to the
            // bottom-left corner (adj 0.5: top segment from x = 0.5).
            let t = a(0, 0.5).clamp(0.05, 0.95);
            one(poly(&[(0.0, 1.0 - t), (t, 0.0), (1.0, 0.0), (0.0, 1.0)]))
        }
        "plus" | "mathPlus" => {
            // mathPlus is inset in the box (its sites sit at 0.13255 /
            // 0.86745); the plain cross fills the box.
            let (lo, hi, t) =
                if name == "mathPlus" { (0.13255, 0.86745, a(0, 0.2352).clamp(0.02, 0.49) / 2.0) } else { (0.0, 1.0, a(0, 0.25).clamp(0.02, 0.49)) };
            let (l, r) = (0.5 - t, 0.5 + t);
            one(poly(&[(l, lo), (r, lo), (r, l), (hi, l), (hi, r), (r, r), (r, hi), (l, hi), (l, r), (lo, r), (lo, l), (l, l)]))
        }
        "mathMinus" => one(poly(&[(0.13255, 0.3824), (0.86745, 0.3824), (0.86745, 0.6176), (0.13255, 0.6176)])),
        "mathMultiply" => {
            let p = preset_subpaths("plus", &[0.18])?.into_iter().next()?;
            one(map(&p, |(x, y)| {
                let (dx, dy) = (x - 0.5, y - 0.5);
                let c = std::f32::consts::FRAC_1_SQRT_2;
                (0.5 + (dx - dy) * c * 1.04, 0.5 + (dx + dy) * c * 1.04)
            }))
        }
        "mathDivide" => Some(vec![
            ellipse(0.5, 0.17647, 0.05882, 0.05882),
            poly(&[(0.13255, 0.41176), (0.86745, 0.41176), (0.86745, 0.58824), (0.13255, 0.58824)]),
            ellipse(0.5, 0.82353, 0.05882, 0.05882),
        ]),
        "mathEqual" => Some(vec![
            poly(&[(0.13255, 0.20588), (0.86745, 0.20588), (0.86745, 0.44118), (0.13255, 0.44118)]),
            poly(&[(0.13255, 0.55882), (0.86745, 0.55882), (0.86745, 0.79412), (0.13255, 0.79412)]),
        ]),
        "mathNotEqual" => {
            let mut v = preset_subpaths("mathEqual", &[])?;
            v.push(poly(&[(0.59735, 0.04022), (0.73735, 0.04022), (0.40265, 0.95978), (0.26265, 0.95978)]));
            Some(v)
        }
        "moon" => Some(moon_subpaths(adj, 1.0)),
        "sun" => {
            let mut p = Vec::new();
            for i in 0..8 {
                let a0 = i as f32 * std::f32::consts::FRAC_PI_4;
                p.push((0.5 + 0.5 * a0.cos(), 0.5 + 0.5 * a0.sin()));
                let a1 = a0 + std::f32::consts::FRAC_PI_8;
                p.push((0.5 + 0.30 * a1.cos(), 0.5 + 0.30 * a1.sin()));
            }
            let ring = ellipse(0.5, 0.5, 0.25, 0.25);
            let mut sliver = ring.clone();
            sliver.extend(ring.iter().rev().map(|&(x, y)| (0.5 + (x - 0.5) * 0.995, 0.5 + (y - 0.5) * 0.995)));
            Some(vec![p, sliver])
        }
        "cloud" => {
            // Perimeter points joined by outward-bulging quadratic bumps.
            let pts: [(f32, f32); 12] = [
                (0.08, 0.62),
                (0.15, 0.42),
                (0.33, 0.30),
                (0.52, 0.21),
                (0.70, 0.27),
                (0.84, 0.41),
                (0.90, 0.59),
                (0.82, 0.75),
                (0.64, 0.83),
                (0.44, 0.85),
                (0.24, 0.79),
                (0.10, 0.71),
            ];
            let mut p = Vec::new();
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                let out = (mid.0 - 0.5, mid.1 - 0.53);
                let l = (out.0 * out.0 + out.1 * out.1).sqrt().max(1e-6);
                let ctrl = (mid.0 + out.0 / l * 0.085, mid.1 + out.1 / l * 0.085);
                p = join(p, quad(a, ctrl, b, 10));
            }
            one(p)
        }
        "heart" => {
            let l = cubic((0.5, 1.0), (0.05, 0.62), (0.0, 0.35), (0.12, 0.18), 16);
            let l = join(l, cubic((0.12, 0.18), (0.24, 0.02), (0.45, 0.05), (0.5, 0.28), 12));
            let r = flip_x(&l);
            let mut p = l;
            p.extend(r.into_iter().rev().skip(1));
            one(p)
        }
        // Diagonal bolt, tip at the bottom-right corner. The
        // connection sites are the outer tips; between them the
        // outline cuts in to a notch on each side, which is what
        // makes the classic zigzag — joining the sites directly
        // filled it into a kite.
        "lightningBolt" => one(poly(&[
            (0.39222, 0.0),
            (0.0, 0.18009),
            (0.34, 0.40),
            (0.2325, 0.44931),
            (0.52, 0.62),
            (0.46352, 0.69051),
            (1.0, 1.0),
            (0.76745, 0.55588),
            (0.54, 0.36),
            (0.59537, 0.28148),
        ])),
        "foldedCorner" => {
            // The fold cuts the bottom-right corner (adj default 1/6).
            let f = a(0, 0.16667).clamp(0.02, 0.9);
            Some(vec![
                poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0 - f), (1.0 - f, 1.0), (0.0, 1.0)]),
                hairline((1.0 - f, 1.0), (1.0 - f + f / 5.0, 1.0 - f + f / 5.0)),
                hairline((1.0 - f + f / 5.0, 1.0 - f + f / 5.0), (1.0, 1.0 - f)),
            ])
        }
        "bevel" => {
            let t = a(0, 0.125).clamp(0.01, 0.49);
            let mut v = vec![poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])];
            for (p, q) in [((t, t), (1.0 - t, t)), ((1.0 - t, t), (1.0 - t, 1.0 - t)), ((1.0 - t, 1.0 - t), (t, 1.0 - t)), ((t, 1.0 - t), (t, t))] {
                v.push(hairline(p, q));
            }
            for (p, q) in [((0.0, 0.0), (t, t)), ((1.0, 0.0), (1.0 - t, t)), ((1.0, 1.0), (1.0 - t, 1.0 - t)), ((0.0, 1.0), (t, 1.0 - t))] {
                v.push(hairline(p, q));
            }
            Some(v)
        }
        "cube" => {
            let d = a(0, 0.25).clamp(0.02, 0.8);
            Some(vec![
                poly(&[(0.0, d), (d, 0.0), (1.0, 0.0), (1.0, 1.0 - d), (1.0 - d, 1.0), (0.0, 1.0)]),
                hairline((0.0, d), (1.0 - d, d)),
                hairline((1.0 - d, d), (1.0, 0.0)),
                hairline((1.0 - d, d), (1.0 - d, 1.0)),
            ])
        }
        "can" => Some(can_subpaths(adj, 1.0, 0.25)),
        "flowChartMagneticDrum" => Some(drum_subpaths(adj, 1.0)),
        "arc" => {
            // Default angles (adj1 270deg, adj2 0/360deg) sweep the
            // upper-right quadrant only: a quarter sector from the
            // top middle to the right middle, centre at the box
            // centre (the three sites). Pie is the complementary
            // 270deg sector.
            let mut p = vec![(0.5, 0.5)];
            p.extend(arc(0.5, 0.5, 0.5, 0.5, -std::f32::consts::FRAC_PI_2, 0.0, 24));
            one(p)
        }
        "blockArc" => {
            // Default sweep is the upper half annulus (sites at the
            // left/right middles, inner radius 0.5 - adj1).
            let t = a(0, 0.25).clamp(0.02, 0.49);
            let mut p = arc(0.5, 0.5, 0.5, 0.5, std::f32::consts::PI, std::f32::consts::TAU, 40);
            p = join(p, arc(0.5, 0.5, 0.5 - t, 0.5 - t, 0.0, -std::f32::consts::PI, 40));
            one(p)
        }
        "chord" => {
            // Default angles (adj1 45deg, adj2 270deg): arc from the
            // lower-right diagonal clockwise through bottom/left to the
            // top, closed by the straight chord (sites at both ends and
            // the chord midpoint).
            let mut p = arc(0.5, 0.5, 0.5, 0.5, std::f32::consts::FRAC_PI_4, std::f32::consts::PI * 1.5, 40);
            p.push(p[0]);
            one(p)
        }
        "pie" => {
            // Default angles (adj1 0, adj2 270deg): sector from the right
            // middle clockwise through bottom/left to the top middle, so
            // the upper-right quadrant is the missing slice.
            let mut p = vec![(0.5, 0.5)];
            p.extend(arc(0.5, 0.5, 0.5, 0.5, 0.0, std::f32::consts::PI * 1.5, 40));
            one(p)
        }
        "teardrop" => {
            // Point at the upper-right corner: flat top and right
            // edges from the side midpoints to the corner, the rest
            // of the outline is the circle (sites around it, the
            // corner last).
            let mut p = poly(&[(0.5, 0.0), (1.0, 0.0), (1.0, 0.5)]);
            p = join(p, arc(0.5, 0.5, 0.5, 0.5, 0.0, std::f32::consts::PI * 1.5, 40));
            one(p)
        }
        "plaque" => {
            // Concave corners: quarter arcs centred on the box corners.
            let r = a(0, 0.16667).clamp(0.02, 0.49);
            let mut p = poly(&[(r, 0.0), (1.0 - r, 0.0)]);
            p = join(p, arc(1.0, 0.0, r, r, std::f32::consts::PI, std::f32::consts::FRAC_PI_2, 10));
            p.push((1.0, 1.0 - r));
            p = join(p, arc(1.0, 1.0, r, r, -std::f32::consts::FRAC_PI_2, -std::f32::consts::PI, 10));
            p.push((r, 1.0));
            p = join(p, arc(0.0, 1.0, r, r, 0.0, -std::f32::consts::FRAC_PI_2, 10));
            p.push((0.0, r));
            one(join(p, arc(0.0, 0.0, r, r, std::f32::consts::FRAC_PI_2, 0.0, 10)))
        }
        "funnel" => {
            // Elliptical rim (hollow, drawn as a hole subpath) over a
            // cone ending in a rounded point at the bottom centre;
            // no stem and no connection sites.
            let ry = 0.18;
            let mut p = arc(0.5, ry, 0.5, ry, std::f32::consts::PI, std::f32::consts::TAU, 28);
            p = join(p, cubic((1.0, ry), (0.82, 0.62), (0.62, 0.92), (0.5, 1.0), 16));
            p = join(p, cubic((0.5, 1.0), (0.38, 0.92), (0.18, 0.62), (0.0, ry), 16));
            Some(vec![p, ellipse(0.5, ry, 0.45, ry * 0.80)])
        }
        "gear6" | "gear9" => Some(gear_subpaths(name, adj)),
        "round1Rect" | "round2SameRect" | "round2DiagRect" | "snip1Rect" | "snip2SameRect" | "snip2DiagRect" | "snipRoundRect" => {
            // Corner treatments in order top-right, bottom-right,
            // bottom-left, top-left: 0 square, 1 round, 2 snip.
            // snipRoundRect snips the top-right and rounds the
            // bottom-right (adj1 snip, adj2 round radius).
            let kinds: [u8; 4] = match name {
                "round1Rect" => [1, 0, 0, 0],
                "round2SameRect" => [1, 0, 0, 1],
                "round2DiagRect" => [1, 0, 1, 0],
                "snip1Rect" => [2, 0, 0, 0],
                "snip2SameRect" => [2, 0, 0, 2],
                "snip2DiagRect" => [2, 0, 2, 0],
                _ => [2, 1, 0, 0],
            };
            let size = |i: usize| {
                let v = if name == "snipRoundRect" && kinds[i] == 1 { a(1, 0.16667) } else { a(0, 0.16667) };
                v.clamp(0.0, 0.5)
            };
            // Walk the outline corner by corner with no duplicated
            // or retraced start point: the old walk began at (0, 0)
            // and closed back along the top edge, and the stroke's
            // miter at that reversal drew a whisker hairline
            // extending sideways from the rounded corners.
            let mut p: Poly = Vec::new();
            for i in 0..4 {
                let r = size(i);
                // Edge end before the corner, corner exit point, and
                // arc centre/start angle for a round corner.
                let (before, after, centre, a0): (Pt, Pt, Pt, f32) = match i {
                    0 => ((1.0 - r, 0.0), (1.0, r), (1.0 - r, r), -std::f32::consts::FRAC_PI_2),
                    1 => ((1.0, 1.0 - r), (1.0 - r, 1.0), (1.0 - r, 1.0 - r), 0.0),
                    2 => ((r, 1.0), (0.0, 1.0 - r), (r, 1.0 - r), std::f32::consts::FRAC_PI_2),
                    _ => ((0.0, r), (r, 0.0), (r, r), std::f32::consts::PI),
                };
                if kinds[i] == 0 {
                    let corner = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)][i];
                    p.push(corner);
                } else if kinds[i] == 1 {
                    p.push(before);
                    p = join(p, arc(centre.0, centre.1, r, r, a0, a0 + std::f32::consts::FRAC_PI_2, 8));
                } else {
                    p.push(before);
                    p.push(after);
                }
            }
            one(p)
        }
        // ---- Flowchart ----
        "flowChartTerminator" => one(round_rect(0.0, 0.0, 1.0, 1.0, 0.5)),
        "flowChartDocument" => {
            let mut p = poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.82)]);
            p = join(p, cubic((1.0, 0.82), (0.7, 1.05), (0.3, 0.62), (0.0, 0.88), 20));
            one(p)
        }
        "flowChartMultidocument" => {
            let doc = preset_subpaths("flowChartDocument", &[])?.into_iter().next()?;
            let shift = |p: &Poly, dx: f32, dy: f32| map(p, |(x, y)| (x * 0.88 + dx, y * 0.88 + dy));
            Some(vec![shift(&doc, 0.12, 0.0), shift(&doc, 0.06, 0.06), shift(&doc, 0.0, 0.12)])
        }
        "flowChartPredefinedProcess" => {
            let t = a(0, 0.125);
            Some(vec![
                poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
                poly(&[(t, 0.0), (t, 1.0), (t + 0.001, 1.0), (t + 0.001, 0.0)]),
                poly(&[(1.0 - t, 0.0), (1.0 - t, 1.0), (1.0 - t - 0.001, 1.0), (1.0 - t - 0.001, 0.0)]),
            ])
        }
        "flowChartInternalStorage" => {
            let t = a(0, 0.125);
            Some(vec![
                poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
                poly(&[(t, 0.0), (t, 1.0), (t + 0.001, 1.0), (t + 0.001, 0.0)]),
                poly(&[(0.0, t), (1.0, t), (1.0, t + 0.001), (0.0, t + 0.001)]),
            ])
        }
        "flowChartPreparation" => {
            let h = a(0, 0.2);
            one(poly(&[(h, 0.0), (1.0 - h, 0.0), (1.0, 0.5), (1.0 - h, 1.0), (h, 1.0), (0.0, 0.5)]))
        }
        "flowChartManualInput" => one(poly(&[(0.0, 0.2), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])),
        "flowChartOffpageConnector" => one(poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.72), (0.5, 1.0), (0.0, 0.72)])),
        "flowChartPunchedCard" => {
            let h = a(0, 0.2);
            one(poly(&[(h, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, h)]))
        }
        "flowChartPunchedTape" => {
            let mut p = cubic((0.0, 0.12), (0.3, -0.08), (0.7, 0.32), (1.0, 0.12), 20);
            p.push((1.0, 0.88));
            p = join(p, cubic((1.0, 0.88), (0.7, 1.08), (0.3, 0.68), (0.0, 0.88), 20));
            one(p)
        }
        "flowChartSummingJunction" => Some(vec![
            ellipse(0.5, 0.5, 0.5, 0.5),
            poly(&[(0.15, 0.15), (0.85, 0.85), (0.86, 0.84), (0.16, 0.14)]),
            poly(&[(0.85, 0.15), (0.15, 0.85), (0.14, 0.84), (0.84, 0.14)]),
        ]),
        "flowChartOr" => Some(vec![
            ellipse(0.5, 0.5, 0.5, 0.5),
            poly(&[(0.5, 0.02), (0.51, 0.02), (0.51, 0.98), (0.5, 0.98)]),
            poly(&[(0.02, 0.5), (0.98, 0.5), (0.98, 0.51), (0.02, 0.51)]),
        ]),
        "flowChartCollate" => Some(vec![poly(&[(0.0, 0.0), (1.0, 0.0), (0.5, 0.5)]), poly(&[(0.0, 1.0), (1.0, 1.0), (0.5, 0.5)])]),
        "flowChartSort" => {
            Some(vec![poly(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)]), poly(&[(0.02, 0.5), (0.98, 0.5), (0.98, 0.51), (0.02, 0.51)])])
        }
        "flowChartExtract" => one(poly(&[(0.5, 0.0), (1.0, 1.0), (0.0, 1.0)])),
        "flowChartMerge" => one(poly(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)])),
        "flowChartOnlineStorage" => Some(online_storage_subpaths()),
        "flowChartDelay" => {
            let mut p = poly(&[(0.0, 0.0), (0.5, 0.0)]);
            p = join(p, arc(0.5, 0.5, 0.5, 0.5, -std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2, 24));
            p.push((0.0, 1.0));
            one(p)
        }
        "flowChartMagneticDisk" => Some(can_subpaths(adj, 1.0, 1.0 / 3.0)),
        "flowChartDisplay" => {
            let mut p = poly(&[(0.18, 0.0), (0.72, 0.0)]);
            p = join(p, arc(0.72, 0.5, 0.28, 0.5, -std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2, 24));
            p.push((0.18, 1.0));
            p.push((0.0, 0.5));
            one(p)
        }
        // ---- Arrows ----
        "rightArrow" => one(arrow_r(a(1, 0.5), a(0, 0.5))),
        "leftArrow" => one(flip_x(&arrow_r(0.5, 0.5))),
        "upArrow" => one(transpose(&flip_x(&arrow_r(0.5, 0.5)))),
        "downArrow" => one(transpose(&arrow_r(0.5, 0.5))),
        "leftRightArrow" => Some(left_right_arrow_subpaths(adj, 1.0)),
        "upDownArrow" => Some(vec![transpose(&left_right_arrow_subpaths(adj, 1.0)[0])]),
        "quadArrow" => Some(quad_arrow_subpaths(adj, 1.0)),
        "chevron" => {
            let h = a(0, 0.5);
            one(poly(&[(0.0, 0.0), (1.0 - h * 0.5, 0.0), (1.0, 0.5), (1.0 - h * 0.5, 1.0), (0.0, 1.0), (h * 0.5, 0.5)]))
        }
        "notchedRightArrow" => {
            let mut p = arrow_r(0.5, 0.5);
            p.push((0.18, 0.5));
            one(p)
        }
        "stripedRightArrow" => {
            let body = map(&arrow_r(0.55, 0.5), |(x, y)| (x * 0.82 + 0.18, y));
            Some(vec![
                poly(&[(0.0, 0.25), (0.06, 0.25), (0.06, 0.75), (0.0, 0.75)]),
                poly(&[(0.09, 0.25), (0.15, 0.25), (0.15, 0.75), (0.09, 0.75)]),
                body,
            ])
        }
        "bentArrow" | "bentUpArrow" => Some(bent_arrow_subpaths(name, adj, 1.0)),
        "uturnArrow" => Some(uturn_arrow_subpaths(adj, 1.0)),
        "curvedRightArrow" | "curvedLeftArrow" | "curvedUpArrow" | "curvedDownArrow" => Some(curved_arrow_subpaths(name, adj, 1.0)),
        "circularArrow" | "leftRightCircularArrow" => Some(circular_arrow_subpaths(name, adj, 1.0)),
        "swooshArrow" => Some(swoosh_arrow_subpaths()),
        // ---- Stars and banners ----
        "star4" => one(star(4, 0.25, 0.0)),
        "star5" => one(star(5, 0.382, 0.0)),
        "star6" => one(star(6, 0.577, 0.0)),
        "star7" => one(star(7, 0.52, 0.0)),
        "star8" => one(star(8, 0.75, 0.0)),
        "star12" => one(star(12, 0.75, 0.0)),
        "star16" => one(star(16, 0.75, 0.0)),
        "star24" => one(star(24, 0.75, 0.0)),
        "star32" => one(star(32, 0.75, 0.0)),
        "irregularSeal1" => one(star(12, 0.62, 0.35)),
        "irregularSeal2" => one(star(14, 0.58, 0.45)),
        "ribbon" | "ribbon2" => {
            // ECMA-376 outline: centre band over two tails, with the fold
            // lines where the band wraps (adj1 band height, adj2 width).
            let a1 = a(0, 0.16667).clamp(0.0, 0.33333);
            let a2 = a(1, 0.5).clamp(0.25, 0.75);
            let (x2, x9) = (0.5 - a2 / 2.0, 0.5 + a2 / 2.0);
            let (y2, y4) = (a1, 1.0 - a1);
            let y3 = y4 / 2.0;
            let p = poly(&[
                (0.0, 0.0),
                (x2 + 0.094, 0.0),
                (x2 + 0.125, a1 / 4.0),
                (x2 + 0.031, a1 / 2.0),
                (x9 - 0.031, a1 / 2.0),
                (x9 - 0.125, a1 / 4.0),
                (x9 - 0.094, 0.0),
                (1.0, 0.0),
                (0.875, y3),
                (1.0, y4),
                (x9, y4),
                (x9, 1.0 - a1 / 4.0),
                (x9 - 0.031, 1.0),
                (x2 + 0.031, 1.0),
                (x2, 1.0 - a1 / 4.0),
                (x2, y4),
                (0.0, y4),
                (0.125, y3),
            ]);
            let mut v = vec![p];
            // Fold lines: band edges and the wrap notches.
            v.push(hairline((x2, y4), (x2, a1 * 0.75)));
            v.push(hairline((x9, a1 * 0.75), (x9, y4)));
            v.push(hairline((x2 + 0.125, a1 / 4.0), (x2 + 0.125, y2)));
            v.push(hairline((x9 - 0.125, y2), (x9 - 0.125, a1 / 4.0)));
            if name == "ribbon2" {
                v = v.iter().map(flip_y).collect();
            }
            Some(v)
        }
        "ellipseRibbon" | "ellipseRibbon2" => {
            let mut p = cubic((0.0, 0.0), (0.188, 0.094), (0.375, 0.117), (0.375, 0.117), 12);
            p.extend(poly(&[(0.25, 0.219)]));
            p = join(p, quad((0.25, 0.219), (0.5, 0.281), (0.75, 0.219), 12));
            p.extend(poly(&[(0.625, 0.117)]));
            p = join(p, cubic((0.625, 0.117), (0.812, 0.094), (1.0, 0.0), (1.0, 0.0), 12));
            p.extend(poly(&[(0.875, 0.43), (1.0, 0.75)]));
            p = join(p, quad((1.0, 0.75), (0.875, 0.812), (0.75, 0.844), 10));
            p.push((0.75, 0.969));
            p = join(p, quad((0.75, 0.969), (0.5, 1.031), (0.25, 0.969), 12));
            p.push((0.25, 0.844));
            p = join(p, quad((0.25, 0.844), (0.125, 0.812), (0.0, 0.75), 10));
            p.push((0.125, 0.43));
            let mut v = vec![p];
            v.push(hairline((0.25, 0.844), (0.25, 0.219)));
            v.push(hairline((0.75, 0.219), (0.75, 0.844)));
            v.push(hairline((0.375, 0.117), (0.375, 0.242)));
            v.push(hairline((0.625, 0.242), (0.625, 0.117)));
            if name == "ellipseRibbon2" {
                v = v.iter().map(flip_y).collect();
            }
            Some(v)
        }
        "verticalScroll" | "horizontalScroll" => {
            let mut p = poly(&[(0.125, 0.875), (0.125, 0.062)]);
            p = join(p, arc(0.1875, 0.0625, 0.0625, 0.0625, std::f32::consts::PI, 1.5 * std::f32::consts::PI, 10));
            p.push((0.9375, 0.0));
            p = join(p, arc(0.9375, 0.0625, 0.0625, 0.0625, -std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2, 12));
            p.push((0.875, 0.9375));
            p = join(p, arc(0.8125, 0.9375, 0.0625, 0.0625, 0.0, std::f32::consts::FRAC_PI_2, 10));
            p.push((0.0625, 1.0));
            p = join(p, arc(0.0625, 0.9375, 0.0625, 0.0625, std::f32::consts::FRAC_PI_2, std::f32::consts::PI, 10));
            let mut v = vec![p];
            // Roll lines at the top and bottom.
            v.push(hairline((0.1875, 0.125), (0.875, 0.125)));
            v.push(hairline((0.125, 0.875), (0.8125, 0.875)));
            let roll = arc(0.1875, 0.0625, 0.0625, 0.0625, -std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2, 12);
            let mut sliver = roll.clone();
            sliver.extend(roll.iter().rev().map(|&(x, y)| (x - 0.0012, y)));
            v.push(sliver);
            if name == "horizontalScroll" {
                v = v.iter().map(transpose).collect();
            }
            Some(v)
        }
        "wave" | "doubleWave" => {
            let n = if name == "wave" { 1.0 } else { 2.0 };
            let top: Poly = (0..=40)
                .map(|i| {
                    let x = i as f32 / 40.0;
                    (x, 0.22 + 0.14 * (x * n * std::f32::consts::TAU).sin())
                })
                .collect();
            let mut p = top.clone();
            p.extend(top.iter().rev().map(|&(x, y)| (x, y + 0.55)));
            one(p)
        }
        // ---- Callouts ----
        "wedgeRectCallout"
        | "wedgeRoundRectCallout"
        | "wedgeEllipseCallout"
        | "cloudCallout"
        | "borderCallout1"
        | "borderCallout2"
        | "borderCallout3"
        | "accentCallout1"
        | "accentCallout2"
        | "accentCallout3"
        | "accentBorderCallout1"
        | "accentBorderCallout2"
        | "accentBorderCallout3" => callout_subpaths(name, adj),
        _ => None,
    }
}

/// [`preset_subpaths`] for a box of aspect `width / height`. Presets
/// whose guides size parts from the short side (`ss`) — the quad, bent,
/// curved and circular arrows and the cylinders — keep those parts'
/// proportions when the box is stretched, as Excel draws them; the rest
/// stretch with the box.
pub fn preset_subpaths_aspect(name: &str, adj: &[f64], aspect: f32) -> Option<Vec<Poly>> {
    match name {
        "moon" => Some(moon_subpaths(adj, aspect)),
        "can" => Some(can_subpaths(adj, aspect, 0.25)),
        "flowChartMagneticDisk" => Some(can_subpaths(adj, aspect, 1.0 / 3.0)),
        "flowChartMagneticDrum" => Some(drum_subpaths(adj, aspect)),
        "quadArrow" => Some(quad_arrow_subpaths(adj, aspect)),
        "leftRightArrow" => Some(left_right_arrow_subpaths(adj, aspect)),
        "upDownArrow" => Some(vec![transpose(&left_right_arrow_subpaths(adj, 1.0 / aspect)[0])]),
        "bentArrow" | "bentUpArrow" => Some(bent_arrow_subpaths(name, adj, aspect)),
        "curvedRightArrow" | "curvedLeftArrow" | "curvedUpArrow" | "curvedDownArrow" => Some(curved_arrow_subpaths(name, adj, aspect)),
        "circularArrow" | "leftRightCircularArrow" => Some(circular_arrow_subpaths(name, adj, aspect)),
        "uturnArrow" => Some(uturn_arrow_subpaths(adj, aspect)),
        _ => preset_subpaths(name, adj),
    }
}

/// Callout geometry (see the callout arm in [`preset_subpaths`]).
fn callout_subpaths(name: &str, adj: &[f64]) -> Option<Vec<Poly>> {
    let a = |i: usize, d: f32| adj.get(i).map_or(d, |v| (*v as f32).clamp(-2.0, 2.0));
    match name {
        // ---- Callouts ----
        // ECMA-376 form: the body fills the box and the tip/leader points
        // are centre-relative adjustments, usually outside the box
        // (default tip at (-0.20833, +0.625) from the centre).
        "wedgeRectCallout" | "wedgeRoundRectCallout" | "wedgeEllipseCallout" => {
            let tip = (0.5 + a(0, -0.20833), 0.5 + a(1, 0.625));
            // Wedge base on the body edge facing the tip.
            let (dx, dy) = (tip.0 - 0.5, tip.1 - 0.5);
            let base = if name == "wedgeEllipseCallout" {
                // Base points on the ellipse itself, so the wedge
                // overlaps the body instead of hanging below it.
                let cx = tip.0.clamp(0.2, 0.8);
                let on = |x: f32| {
                    let d = ((x - 0.5) / 0.5).clamp(-1.0, 1.0);
                    let y = 0.5 + 0.5 * (1.0 - d * d).sqrt() * if dy >= 0.0 { 1.0 } else { -1.0 };
                    (x, y)
                };
                (on(cx - 0.10), on(cx + 0.10))
            } else if dy.abs() >= dx.abs() {
                let y = if dy >= 0.0 { 1.0 } else { 0.0 };
                let cx = tip.0.clamp(0.17, 0.83);
                ((cx - 0.17, y), (cx + 0.17, y))
            } else {
                let x = if dx >= 0.0 { 1.0 } else { 0.0 };
                let cy = tip.1.clamp(0.17, 0.83);
                ((x, cy - 0.17), (x, cy + 0.17))
            };
            let body = match name {
                "wedgeRoundRectCallout" => round_rect(0.0, 0.0, 1.0, 1.0, a(2, 0.16667)),
                "wedgeEllipseCallout" => ellipse(0.5, 0.5, 0.5, 0.5),
                _ => poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
            };
            Some(vec![body, poly(&[base.0, base.1, tip])])
        }
        "cloudCallout" => {
            let tip = (0.5 + a(0, -0.20833), 0.5 + a(1, 0.625));
            let mut v = preset_subpaths("cloud", &[])?;
            // Three shrinking bubbles from the cloud toward the tip.
            for (t, r) in [(0.62, 0.070), (0.82, 0.048), (0.96, 0.026)] {
                let c = (0.5 + (tip.0 - 0.5) * t, 0.5 + (tip.1 - 0.5) * t);
                v.push(ellipse(c.0, c.1, r, r));
            }
            Some(v)
        }
        "borderCallout1"
        | "borderCallout2"
        | "borderCallout3"
        | "accentCallout1"
        | "accentCallout2"
        | "accentCallout3"
        | "accentBorderCallout1"
        | "accentBorderCallout2"
        | "accentBorderCallout3" => {
            // Leader points are (y, x) adjustment pairs as absolute
            // box fractions (unlike the wedge tip, which is
            // centre-relative): the defaults put the leader outside
            // the box on the left, e.g. borderCallout1 from
            // (-0.083, 0.188) to (-0.383, 1.125).
            let defaults: &[(f32, f32)] = match name {
                n if n.ends_with('1') => &[(0.1875, -0.08333), (1.125, -0.38333)],
                n if n.ends_with('2') => &[(0.1875, -0.08333), (0.1875, -0.16667), (1.125, -0.46667)],
                _ => &[(0.1875, -0.08333), (0.1875, -0.16667), (1.0, -0.16667), (1.12963, -0.08333)],
            };
            let pts: Vec<Pt> = defaults.iter().enumerate().map(|(i, &(dy, dx))| (a(2 * i + 1, dx), a(2 * i, dy))).collect();
            // Line callouts are outline-only in Excel: border variants
            // draw the box border, accent variants only the accent bar,
            // neither fills the box.
            let mut v: Vec<Poly> = Vec::new();
            if name.contains("border") || name.contains("Border") {
                for (a, b) in [((0.0, 0.0), (1.0, 0.0)), ((1.0, 0.0), (1.0, 1.0)), ((1.0, 1.0), (0.0, 1.0)), ((0.0, 1.0), (0.0, 0.0))] {
                    v.push(hairline(a, b));
                }
            }
            if name.starts_with("accent") {
                v.push(hairline((0.0, 0.0), (0.0, 1.0)));
            }
            for w in pts.windows(2) {
                v.push(hairline(w[0], w[1]));
            }
            Some(v)
        }
        _ => None,
    }
}

/// Text-box insets as fractions of the box (left, top, right, bottom) so text
/// stays inside narrow shapes.
pub fn preset_text_insets(name: &str) -> (f32, f32, f32, f32) {
    match name {
        "diamond" | "flowChartDecision" | "flowChartSort" => (0.25, 0.25, 0.25, 0.25),
        "ellipse" | "flowChartConnector" | "flowChartOr" | "flowChartSummingJunction" => (0.15, 0.15, 0.15, 0.15),
        "triangle" | "flowChartExtract" => (0.25, 0.45, 0.25, 0.05),
        "flowChartMerge" => (0.25, 0.05, 0.25, 0.45),
        "pentagon" | "hexagon" | "octagon" | "flowChartPreparation" => (0.12, 0.1, 0.12, 0.1),
        "homePlate" | "chevron" => (0.05, 0.1, 0.22, 0.1),
        "parallelogram" | "flowChartInputOutput" => (0.18, 0.08, 0.18, 0.08),
        "trapezoid" | "flowChartManualOperation" => (0.15, 0.08, 0.15, 0.08),
        "rightArrow" | "leftArrow" | "stripedRightArrow" | "notchedRightArrow" => (0.05, 0.28, 0.3, 0.28),
        "upArrow" | "downArrow" => (0.28, 0.3, 0.28, 0.05),
        "donut" | "frame" | "bevel" => (0.3, 0.3, 0.3, 0.3),
        "flowChartPredefinedProcess" | "flowChartInternalStorage" => (0.16, 0.05, 0.16, 0.05),
        "flowChartDocument" | "flowChartMultidocument" => (0.05, 0.05, 0.05, 0.18),
        "flowChartTerminator" => (0.18, 0.08, 0.18, 0.08),
        "flowChartDisplay" | "flowChartDelay" | "flowChartOnlineStorage" => (0.12, 0.1, 0.2, 0.1),
        "flowChartOffpageConnector" => (0.08, 0.05, 0.08, 0.3),
        "wedgeRectCallout" | "wedgeRoundRectCallout" => (0.05, 0.05, 0.05, 0.05),
        "wedgeEllipseCallout" | "cloudCallout" => (0.15, 0.15, 0.15, 0.15),
        "borderCallout1"
        | "borderCallout2"
        | "borderCallout3"
        | "accentCallout1"
        | "accentCallout2"
        | "accentCallout3"
        | "accentBorderCallout1"
        | "accentBorderCallout2"
        | "accentBorderCallout3" => (0.08, 0.05, 0.05, 0.05),
        n if n.starts_with("star") || n.starts_with("irregularSeal") => (0.25, 0.25, 0.25, 0.25),
        _ => (0.04, 0.04, 0.04, 0.04),
    }
}

/// One connection site of a preset shape: position in the unit box and the
/// outward direction a connector leaves by. The list order is the
/// DrawingML connection-site index (`idx` in `a:stCxn`/`a:endCxn`).
///
/// Counts, order, positions and directions follow the ECMA-376 preset
/// shape definitions (`presetShapeDefinitions.xml`, `cxnLst` with its
/// `ang`), evaluated at the default adjustments in a square box: e.g.
/// the hexagon has its six vertices only (right vertex first), the
/// ellipse runs top, upper-left, left, lower-left, bottom, lower-right,
/// right, upper-right, gears sit on their tooth tips, the oval callout
/// has eight sites with no left midpoint, and the funnel has none.
/// Two exceptions: the gear definitions' left-side guide formulas
/// evaluate to x~0 (an apparent typo in the standard), so those sites
/// are mirrored from the right side; and `upArrow`, which the standard
/// file omits, takes the four side midpoints. Sites whose position an
/// adjustment or the box aspect moves (callout tips, hexagon/octagon
/// insets, left-right/up-down arrow heads) are adjusted after the table
/// lookup; the rest keep their default-adjustment position, which is
/// the stated approximation for non-default adjustments.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConnectionSite {
    pub pos: Pt,
    pub dir: Pt,
}

fn site(pos: Pt, dir: Pt) -> ConnectionSite {
    ConnectionSite { pos, dir }
}
/// The four side midpoints, top, left, bottom, right (fallback for
/// presets outside the catalog, so imported shapes stay glueable).
fn cardinal4() -> Vec<ConnectionSite> {
    vec![site((0.5, 0.0), (0.0, -1.0)), site((0.0, 0.5), (-1.0, 0.0)), site((0.5, 1.0), (0.0, 1.0)), site((1.0, 0.5), (1.0, 0.0))]
}

/// ECMA-376 connection sites per catalog preset: (x, y, direction
/// angle in degrees, 0 = right, 90 = down) in
/// `idx` order at default adjustments in a square box.
type SpecSites = &'static [(&'static str, &'static [(f32, f32, f32)])];
const SPEC_SITES: SpecSites = &[
    ("rect", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("roundRect", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    (
        "ellipse",
        &[
            (0.5, 0.0, 270.0),
            (0.14645, 0.14645, 270.0),
            (0.0, 0.5, 180.0),
            (0.14645, 0.85355, 90.0),
            (0.5, 1.0, 90.0),
            (0.85355, 0.85355, 90.0),
            (1.0, 0.5, 0.0),
            (0.85355, 0.14645, 270.0),
        ],
    ),
    ("triangle", &[(0.5, 0.0, 270.0), (0.25, 0.5, 180.0), (0.0, 1.0, 90.0), (0.5, 1.0, 90.0), (1.0, 1.0, 90.0), (0.75, 0.5, 0.0)]),
    ("rtTriangle", &[(0.0, 0.0, 270.0), (0.0, 0.5, 180.0), (0.0, 1.0, 90.0), (0.5, 1.0, 90.0), (1.0, 1.0, 90.0), (0.5, 0.5, 0.0)]),
    ("diamond", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("pentagon", &[(0.5, 0.0, 270.0), (0.0, 0.38197, 180.0), (0.19098, 1.0, 90.0), (0.5, 1.0, 90.0), (0.80902, 1.0, 90.0), (1.0, 0.38197, 0.0)]),
    ("homePlate", &[(0.25, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("hexagon", &[(1.0, 0.5, 0.0), (0.75, 1.0, 90.0), (0.25, 1.0, 90.0), (0.0, 0.5, 180.0), (0.25, 0.0, 270.0), (0.75, 0.0, 270.0)]),
    (
        "octagon",
        &[
            (1.0, 0.29289, 0.0),
            (1.0, std::f32::consts::FRAC_1_SQRT_2, 0.0),
            (std::f32::consts::FRAC_1_SQRT_2, 1.0, 90.0),
            (0.29289, 1.0, 90.0),
            (0.0, std::f32::consts::FRAC_1_SQRT_2, 180.0),
            (0.0, 0.29289, 180.0),
            (0.29289, 0.0, 270.0),
            (std::f32::consts::FRAC_1_SQRT_2, 0.0, 270.0),
        ],
    ),
    ("parallelogram", &[(0.5, 0.0, 270.0), (0.625, 0.0, 270.0), (0.875, 0.5, 0.0), (0.375, 1.0, 90.0), (0.5, 1.0, 90.0), (0.125, 0.5, 180.0)]),
    ("trapezoid", &[(0.5, 0.0, 270.0), (0.125, 0.5, 180.0), (0.5, 1.0, 90.0), (0.875, 0.5, 0.0)]),
    (
        "donut",
        &[
            (0.5, 0.0, 270.0),
            (0.14645, 0.14645, 270.0),
            (0.0, 0.5, 180.0),
            (0.14645, 0.85355, 90.0),
            (0.5, 1.0, 90.0),
            (0.85355, 0.85355, 90.0),
            (1.0, 0.5, 0.0),
            (0.85355, 0.14645, 270.0),
        ],
    ),
    ("blockArc", &[(0.125, 0.5, 90.0), (0.875, 0.5, 90.0), (0.5, 0.5, 90.0)]),
    ("chord", &[(0.85355, 0.85355, 45.0), (0.5, 0.0, 270.0), (0.67678, 0.42678, 337.5)]),
    (
        "teardrop",
        &[
            (1.0, 0.5, 0.0),
            (0.85355, 0.85355, 90.0),
            (0.5, 1.0, 90.0),
            (0.14645, 0.85355, 90.0),
            (0.0, 0.5, 180.0),
            (0.14645, 0.14645, 270.0),
            (0.5, 0.0, 270.0),
            (1.0, 0.0, 270.0),
        ],
    ),
    ("frame", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("halfFrame", &[(0.83334, 0.16667, 0.0), (0.16667, 0.83334, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("corner", &[(1.0, 0.75, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.25, 0.0, 270.0)]),
    ("diagStripe", &[(0.5, 0.5, 0.0), (0.0, 0.75, 180.0), (0.25, 0.25, 180.0), (0.75, 0.0, 270.0)]),
    ("plus", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("moon", &[(1.0, 0.0, 270.0), (0.0, 0.5, 180.0), (1.0, 1.0, 90.0), (0.5, 0.5, 0.0)]),
    ("sun", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("cloud", &[(0.99917, 0.5, 0.0), (0.5, 0.99894, 90.0), (0.0031, 0.5, 180.0), (0.5, 0.05718, 270.0)]),
    ("heart", &[(0.5, 0.25, 270.0), (0.5, 1.0, 90.0)]),
    (
        "lightningBolt",
        &[
            (0.39222, 0.0, 270.0),
            (0.0, 0.18009, 270.0),
            (0.2325, 0.44931, 180.0),
            (0.46352, 0.69051, 180.0),
            (1.0, 1.0, 90.0),
            (0.76745, 0.55588, 0.0),
            (0.59537, 0.28148, 0.0),
        ],
    ),
    ("foldedCorner", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    (
        "bevel",
        &[
            (1.0, 0.5, 0.0),
            (0.875, 0.5, 0.0),
            (0.5, 1.0, 90.0),
            (0.5, 0.875, 90.0),
            (0.0, 0.5, 180.0),
            (0.125, 0.5, 180.0),
            (0.5, 0.0, 270.0),
            (0.5, 0.125, 270.0),
        ],
    ),
    ("cube", &[(0.625, 0.0, 270.0), (0.375, 0.25, 270.0), (0.0, 0.625, 180.0), (0.375, 1.0, 90.0), (0.75, 0.625, 0.0), (1.0, 0.375, 0.0)]),
    ("can", &[(0.5, 0.25, 270.0), (0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("arc", &[(0.5, 0.0, 180.0), (0.5, 0.5, 135.0), (1.0, 0.5, 90.0)]),
    ("pie", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("plaque", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("funnel", &[]),
    (
        "gear6",
        &[
            (0.92292, 0.25582, 330.0),
            (0.92292, 0.74418, 30.0),
            (0.5, 0.98835, 90.0),
            (0.07708, 0.74418, 150.0),
            (0.07708, 0.25582, 210.0),
            (0.5, 0.01165, 270.0),
        ],
    ),
    (
        "gear9",
        &[
            (0.81866, 0.12024, 310.0),
            (0.98821, 0.41391, 350.0),
            (0.92933, 0.74787, 30.0),
            (0.66955, 0.96585, 70.0),
            (0.33045, 0.96585, 110.0),
            (0.07067, 0.74787, 150.0),
            (0.01179, 0.41391, 190.0),
            (0.18134, 0.12024, 230.0),
            (0.5, 0.00426, 270.0),
        ],
    ),
    ("mathPlus", &[(0.86745, 0.5, 0.0), (0.5, 0.86745, 90.0), (0.13255, 0.5, 180.0), (0.5, 0.13255, 270.0)]),
    ("mathMinus", &[(0.86745, 0.5, 0.0), (0.5, 0.6176, 90.0), (0.13255, 0.5, 180.0), (0.5, 0.3824, 270.0)]),
    ("mathMultiply", &[(0.24018, 0.24017, 180.0), (0.75982, 0.24017, 270.0), (0.75982, 0.75982, 0.0), (0.24018, 0.75982, 90.0)]),
    ("mathDivide", &[(0.86745, 0.5, 0.0), (0.5, 0.8821, 90.0), (0.13255, 0.5, 180.0), (0.5, 0.1179, 270.0)]),
    (
        "mathEqual",
        &[
            (0.86745, 0.3236, 0.0),
            (0.86745, 0.6764, 0.0),
            (0.5, 0.794, 90.0),
            (0.13255, 0.3236, 180.0),
            (0.13255, 0.6764, 180.0),
            (0.5, 0.206, 270.0),
        ],
    ),
    (
        "mathNotEqual",
        &[
            (0.86745, 0.3236, 0.0),
            (0.86745, 0.6764, 0.0),
            (0.33265, 0.95978, 90.0),
            (0.13255, 0.3236, 180.0),
            (0.13255, 0.6764, 180.0),
            (0.66735, 0.04022, 270.0),
        ],
    ),
    ("round1Rect", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("round2SameRect", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("round2DiagRect", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("snip1Rect", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("snip2SameRect", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("snip2DiagRect", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("snipRoundRect", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("flowChartProcess", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartAlternateProcess", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartDecision", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartInputOutput", &[(0.6, 0.0, 270.0), (0.5, 0.0, 270.0), (0.1, 0.5, 180.0), (0.4, 1.0, 90.0), (0.5, 1.0, 90.0), (0.9, 0.5, 0.0)]),
    ("flowChartPredefinedProcess", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartInternalStorage", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartDocument", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 0.93389, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartMultidocument", &[(0.5688, 0.0, 270.0), (0.0, 0.5, 180.0), (0.43046, 0.96213, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartTerminator", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartPreparation", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartManualInput", &[(0.5, 0.1, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartManualOperation", &[(0.5, 0.0, 270.0), (0.1, 0.5, 180.0), (0.5, 1.0, 90.0), (0.9, 0.5, 0.0)]),
    (
        "flowChartConnector",
        &[
            (0.5, 0.0, 270.0),
            (0.14645, 0.14645, 270.0),
            (0.0, 0.5, 180.0),
            (0.14645, 0.85355, 90.0),
            (0.5, 1.0, 90.0),
            (0.85355, 0.85355, 90.0),
            (1.0, 0.5, 0.0),
            (0.85355, 0.14645, 270.0),
        ],
    ),
    ("flowChartOffpageConnector", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartPunchedCard", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartPunchedTape", &[(0.5, 0.1, 270.0), (0.0, 0.5, 180.0), (0.5, 0.9, 90.0), (1.0, 0.5, 0.0)]),
    (
        "flowChartSummingJunction",
        &[
            (0.5, 0.0, 270.0),
            (0.14645, 0.14645, 270.0),
            (0.0, 0.5, 180.0),
            (0.14645, 0.85355, 90.0),
            (0.5, 1.0, 90.0),
            (0.85355, 0.85355, 90.0),
            (1.0, 0.5, 0.0),
            (0.85355, 0.14645, 270.0),
        ],
    ),
    (
        "flowChartOr",
        &[
            (0.5, 0.0, 270.0),
            (0.14645, 0.14645, 270.0),
            (0.0, 0.5, 180.0),
            (0.14645, 0.85355, 90.0),
            (0.5, 1.0, 90.0),
            (0.85355, 0.85355, 90.0),
            (1.0, 0.5, 0.0),
            (0.85355, 0.14645, 270.0),
        ],
    ),
    ("flowChartCollate", &[(0.5, 0.0, 270.0), (0.5, 0.5, 270.0), (0.5, 1.0, 90.0)]),
    ("flowChartSort", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartExtract", &[(0.5, 0.0, 270.0), (0.25, 0.5, 180.0), (0.5, 1.0, 90.0), (0.75, 0.5, 0.0)]),
    ("flowChartMerge", &[(0.5, 0.0, 270.0), (0.25, 0.5, 180.0), (0.5, 1.0, 90.0), (0.75, 0.5, 0.0)]),
    ("flowChartOnlineStorage", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (0.83333, 0.5, 0.0)]),
    ("flowChartDelay", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartMagneticTape", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartMagneticDisk", &[(0.5, 0.33333, 270.0), (0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("flowChartMagneticDrum", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (0.66667, 0.5, 0.0), (1.0, 0.5, 0.0)]),
    ("flowChartDisplay", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("rightArrow", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("leftArrow", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("upArrow", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("downArrow", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("leftRightArrow", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0), (0.5, 0.0, 270.0)]),
    (
        "upDownArrow",
        &[
            (0.5, 0.0, 270.0),
            (0.0, 0.5, 180.0),
            (0.25, 0.5, 180.0),
            (0.0, 0.5, 180.0),
            (0.5, 1.0, 90.0),
            (1.0, 0.5, 0.0),
            (0.75, 0.5, 0.0),
            (1.0, 0.5, 0.0),
        ],
    ),
    ("quadArrow", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("bentArrow", &[(0.75, 0.0, 270.0), (0.75, 0.5, 90.0), (0.125, 1.0, 90.0), (1.0, 0.25, 0.0)]),
    ("bentUpArrow", &[(0.75, 0.0, 270.0), (0.5, 0.25, 180.0), (0.0, 0.875, 180.0), (0.4375, 1.0, 90.0), (0.875, 0.625, 0.0), (1.0, 0.25, 0.0)]),
    ("uturnArrow", &[(0.5, 0.5, 90.0), (0.75, 0.75, 90.0), (1.0, 0.5, 0.0), (0.4375, 0.0, 270.0), (0.125, 1.0, 90.0)]),
    ("curvedRightArrow", &[(0.0, 0.4375, 180.0), (0.75, 0.99008, 90.0), (1.0, 0.75, 0.0), (0.75, 0.49008, 0.0), (1.0, 0.125, 0.0)]),
    ("curvedLeftArrow", &[(0.0, 0.125, 180.0), (0.25, 0.49008, 180.0), (0.0, 0.75, 120.0), (0.25, 0.99008, 90.0), (1.0, 0.4375, 0.0)]),
    ("curvedUpArrow", &[(0.75, 0.0, 270.0), (0.49008, 0.25, 270.0), (0.125, 0.0, 270.0), (0.4375, 1.0, 90.0), (0.99008, 0.25, 0.0)]),
    ("curvedDownArrow", &[(0.4375, 0.0, 270.0), (0.125, 1.0, 90.0), (0.49008, 0.75, 90.0), (0.75, 1.0, 90.0), (0.99008, 0.75, 0.0)]),
    ("stripedRightArrow", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("notchedRightArrow", &[(0.5, 0.0, 270.0), (0.25, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("chevron", &[(0.25, 0.0, 270.0), (0.5, 0.5, 180.0), (0.25, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("circularArrow", &[(0.125, 0.5, 90.0), (0.97949, 0.37767, 0.0), (0.875, 0.5, 90.0), (0.72949, 0.37767, 180.0)]),
    ("swooshArrow", &[(0.0, 1.0, 90.0), (0.81925, 0.0, 270.0), (1.0, 0.2, 0.0), (0.87558, 0.5, 90.0)]),
    (
        "leftRightCircularArrow",
        &[
            (0.125, 0.5, 90.0),
            (0.02051, 0.37767, 180.0),
            (0.97949, 0.37767, 0.0),
            (0.875, 0.5, 90.0),
            (0.72949, 0.37767, 180.0),
            (0.27051, 0.37767, 0.0),
        ],
    ),
    ("star4", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("star5", &[(0.5, 0.0, 270.0), (0.0, 0.38197, 180.0), (0.19098, 1.0, 90.0), (0.80902, 1.0, 90.0), (1.0, 0.38197, 0.0)]),
    ("star6", &[(1.0, 0.25, 0.0), (1.0, 0.75, 0.0), (0.5, 1.0, 90.0), (0.0, 0.75, 180.0), (0.0, 0.25, 180.0), (0.5, 0.0, 270.0)]),
    (
        "star7",
        &[
            (0.90097, 0.19806, 0.0),
            (1.0, 0.64311, 0.0),
            (0.72252, 1.0, 90.0),
            (0.27748, 1.0, 90.0),
            (-0.0, 0.64311, 180.0),
            (0.09903, 0.19806, 180.0),
            (0.5, 0.0, 270.0),
        ],
    ),
    (
        "star8",
        &[
            (1.0, 0.5, 0.0),
            (0.85355, 0.85355, 90.0),
            (0.5, 1.0, 90.0),
            (0.14645, 0.85355, 90.0),
            (0.0, 0.5, 180.0),
            (0.14645, 0.14645, 270.0),
            (0.5, 0.0, 270.0),
            (0.85355, 0.14645, 270.0),
        ],
    ),
    (
        "star12",
        &[
            (0.93301, 0.25, 0.0),
            (1.0, 0.5, 0.0),
            (0.93301, 0.75, 0.0),
            (0.75, 0.93301, 90.0),
            (0.5, 1.0, 90.0),
            (0.25, 0.93301, 90.0),
            (0.06699, 0.75, 180.0),
            (0.0, 0.5, 180.0),
            (0.06699, 0.25, 180.0),
            (0.25, 0.06699, 270.0),
            (0.5, 0.0, 270.0),
            (0.75, 0.06699, 270.0),
        ],
    ),
    (
        "star16",
        &[
            (0.85355, 0.14644, 0.0),
            (0.96194, 0.30866, 0.0),
            (1.0, 0.5, 0.0),
            (0.96194, 0.69134, 0.0),
            (0.85355, 0.85355, 0.0),
            (0.69134, 0.96194, 90.0),
            (0.5, 1.0, 90.0),
            (0.30866, 0.96194, 90.0),
            (0.14644, 0.85355, 180.0),
            (0.03806, 0.69134, 180.0),
            (0.0, 0.5, 180.0),
            (0.03806, 0.30866, 180.0),
            (0.14644, 0.14644, 180.0),
            (0.30866, 0.03806, 270.0),
            (0.5, 0.0, 270.0),
            (0.69134, 0.03806, 270.0),
        ],
    ),
    ("star24", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("star32", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0)]),
    ("irregularSeal1", &[(0.67231, 0.0, 270.0), (0.0, 0.39884, 180.0), (0.39282, 1.0, 90.0), (1.0, 0.61528, 0.0)]),
    ("irregularSeal2", &[(0.45009, 0.08736, 270.0), (0.0, 0.59616, 180.0), (0.53759, 0.87231, 90.0), (1.0, 0.30764, 0.0)]),
    ("ribbon", &[(0.5, 0.16667, 270.0), (0.125, 0.41667, 180.0), (0.5, 1.0, 90.0), (0.875, 0.41667, 0.0)]),
    ("ribbon2", &[(0.5, 0.0, 270.0), (0.125, 0.58334, 180.0), (0.5, 0.83333, 90.0), (0.875, 0.58334, 0.0)]),
    ("ellipseRibbon", &[(0.5, 0.25, 270.0), (0.125, 0.42969, 180.0), (0.5, 1.0, 90.0), (0.875, 0.42969, 0.0)]),
    ("ellipseRibbon2", &[(0.5, 0.0, 270.0), (0.125, 0.57031, 180.0), (0.5, 0.75, 90.0), (0.875, 0.57031, 0.0)]),
    ("verticalScroll", &[(0.5, 0.0, 270.0), (0.125, 0.5, 0.0), (0.5, 1.0, 90.0), (0.875, 0.5, 180.0)]),
    ("horizontalScroll", &[(0.5, 0.125, 90.0), (0.0, 0.5, 180.0), (0.5, 0.875, 270.0), (1.0, 0.5, 0.0)]),
    ("wave", &[(0.5, 0.125, 90.0), (0.0, 0.5, 180.0), (0.5, 0.875, 270.0), (1.0, 0.5, 0.0)]),
    ("doubleWave", &[(0.5, 0.0625, 90.0), (0.0, 0.5, 180.0), (0.5, 0.9375, 270.0), (1.0, 0.5, 0.0)]),
    ("wedgeRectCallout", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0), (0.29167, 1.125, 90.0)]),
    ("wedgeRoundRectCallout", &[(0.5, 0.0, 270.0), (0.0, 0.5, 180.0), (0.5, 1.0, 90.0), (1.0, 0.5, 0.0), (0.29167, 1.125, 90.0)]),
    (
        "wedgeEllipseCallout",
        &[
            (0.5, 0.0, 270.0),
            (0.14645, 0.14645, 270.0),
            (0.14645, 0.85355, 90.0),
            (0.5, 1.0, 90.0),
            (0.85355, 0.85355, 90.0),
            (1.0, 0.5, 0.0),
            (0.85355, 0.14645, 270.0),
            (0.29167, 1.125, 108.43),
        ],
    ),
    ("cloudCallout", &[(0.0031, 0.5, 180.0), (0.5, 0.99894, 90.0), (0.99917, 0.5, 0.0), (0.5, 0.05718, 270.0), (0.29167, 1.125, 108.43)]),
    ("borderCallout1", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("borderCallout2", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("borderCallout3", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("accentCallout1", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("accentCallout2", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("accentCallout3", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("accentBorderCallout1", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("accentBorderCallout2", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
    ("accentBorderCallout3", &[(1.0, 0.5, 0.0), (0.5, 1.0, 90.0), (0.0, 0.5, 180.0), (0.5, 0.0, 270.0)]),
];

/// Connection sites of preset `name` with adjustment fractions `adj`, in
/// DrawingML `idx` order, for a square box. See
/// [`connection_sites_aspect`].
pub fn connection_sites_for(name: &str, adj: &[f64]) -> Vec<ConnectionSite> {
    connection_sites_aspect(name, adj, 1.0)
}

/// Connection sites for a box of aspect `width / height`. A glue index
/// past the end of the list names no site: callers treat such an end as
/// unglued (the endpoint keeps its free position), and the XLSX writer
/// omits the glue, so files saved by older versions whose indices meant
/// different sites degrade to a detached end rather than a repair.
pub fn connection_sites_aspect(name: &str, adj: &[f64], aspect: f32) -> Vec<ConnectionSite> {
    if name == "line" {
        return vec![
            site((0.0, 0.0), (-std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2)),
            site((1.0, 1.0), (std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2)),
        ];
    }
    let Some((_, table)) = SPEC_SITES.iter().find(|(n, _)| *n == name) else {
        return cardinal4();
    };
    let mut v: Vec<ConnectionSite> = table
        .iter()
        .map(|&(x, y, ang)| {
            let r = ang.to_radians();
            let snap = |v: f32| {
                if v.abs() < 1e-6 {
                    0.0
                } else if (v.abs() - 1.0).abs() < 1e-6 {
                    v.signum()
                } else {
                    v
                }
            };
            site((x, y), (snap(r.cos()), snap(r.sin())))
        })
        .collect();
    let a = |i: usize, d: f32| adj.get(i).map_or(d, |v| *v as f32);
    let aspect = if aspect.is_finite() && aspect > 0.0 { aspect } else { 1.0 };
    match name {
        // Callout tip: adjustments are centre-relative and the tip may
        // sit outside the box (default below-left of centre).
        "wedgeRectCallout" | "wedgeRoundRectCallout" | "wedgeEllipseCallout" | "cloudCallout" => {
            if adj.len() >= 2 {
                let tip = (0.5 + a(0, -0.20833), 0.5 + a(1, 0.625));
                if let Some(last) = v.last_mut() {
                    last.pos = tip;
                }
            }
        }
        "hexagon" => {
            let h = a(0, 0.25).clamp(0.0, 0.5);
            let dy = 0.5 * aspect.min(1.0);
            v[1].pos = (1.0 - h, 0.5 + dy);
            v[2].pos = (h, 0.5 + dy);
            v[4].pos = (h, 0.5 - dy);
            v[5].pos = (1.0 - h, 0.5 - dy);
        }
        "octagon" => {
            let h = a(0, 0.29289).clamp(0.0, 0.5);
            v[0].pos.1 = h;
            v[1].pos.1 = 1.0 - h;
            v[2].pos.0 = 1.0 - h;
            v[3].pos.0 = h;
            v[4].pos.1 = 1.0 - h;
            v[5].pos.1 = h;
            v[6].pos.0 = h;
            v[7].pos.0 = 1.0 - h;
        }
        "triangle" => {
            let x = a(0, 0.5).clamp(0.0, 1.0);
            v[0].pos.0 = x;
            v[1].pos.0 = x / 2.0;
            v[5].pos.0 = (x + 1.0) / 2.0;
        }
        "parallelogram" => {
            let h = a(0, 0.25).clamp(0.0, 0.9);
            v[1].pos.0 = (1.0 + h) / 2.0;
            v[2].pos.0 = 1.0 - h / 2.0;
            v[3].pos.0 = (1.0 - h) / 2.0;
            v[5].pos.0 = h / 2.0;
        }
        "trapezoid" | "flowChartManualOperation" => {
            let h = a(0, 0.25).clamp(0.0, 0.5);
            v[1].pos.0 = h / 2.0;
            v[3].pos.0 = 1.0 - h / 2.0;
        }
        "leftRightArrow" => {
            // Head length is a fraction of the short side.
            let x2 = (a(1, 0.5).clamp(0.0, 1.0) / aspect.max(1.0)).min(0.5);
            v[1].pos.0 = 1.0 - x2;
            v[2].pos.0 = x2;
            v[4].pos.0 = x2;
            v[5].pos.0 = 1.0 - x2;
        }
        "upDownArrow" => {
            let y2 = (a(1, 0.5).clamp(0.0, 1.0) * aspect.min(1.0)).min(0.5);
            v[1].pos.1 = y2;
            v[3].pos.1 = 1.0 - y2;
            v[5].pos.1 = 1.0 - y2;
            v[7].pos.1 = y2;
        }
        "can" => {
            v[0].pos.1 = a(0, 0.25).clamp(0.0, 0.5);
        }
        "flowChartMagneticDrum" => {
            // Inner site on the right face's leftmost point: the face
            // is adj (default 1/3) of the short side wide, so on a
            // wide box it sits right of the square table's 2/3.
            let (sx, _) = ss_factors(aspect);
            let rx = (a(0, 1.0 / 3.0).clamp(0.02, 0.98) / 2.0 * sx).min(0.49);
            v[3].pos.0 = 1.0 - 2.0 * rx;
        }
        "curvedRightArrow" | "curvedLeftArrow" | "curvedUpArrow" | "curvedDownArrow" => {
            // Sites follow the elliptical loop at any aspect: head
            // base x and tail height are short-side fractions, so the
            // square table alone misplaces them on a stretched box.
            let vertical = matches!(name, "curvedUpArrow" | "curvedDownArrow");
            let (w, h) = if vertical { (1.0 / aspect, 1.0) } else { (aspect, 1.0) };
            let (cy, base_x, _st, _sb, base_t, base_b, _tip_y, tail_y) = curved_right_guides(adj, w, h);
            let tip_y = 1.0 - adj_at(adj, 1, 0.5).clamp(0.02, 0.98) * w.min(h) / 2.0;
            // Right-form sites in table order: left, head base
            // bottom, tip, head base top, tail.
            let right = [(0.0, cy), (base_x / w, base_b), (1.0, tip_y), (base_x / w, base_t), (1.0, tail_y)];
            let order: [usize; 5] = match name {
                "curvedLeftArrow" => [4, 3, 2, 1, 0],
                "curvedUpArrow" => [2, 3, 4, 0, 1],
                "curvedDownArrow" => [0, 4, 3, 2, 1],
                _ => [0, 1, 2, 3, 4],
            };
            for (i, &src) in order.iter().enumerate() {
                let (x, y) = right[src];
                v[i].pos = match name {
                    "curvedLeftArrow" => (1.0 - x, y),
                    "curvedUpArrow" => (y, 1.0 - x),
                    "curvedDownArrow" => (y, x),
                    _ => (x, y),
                };
            }
        }
        "circularArrow" | "leftRightCircularArrow" => {
            // Arch band: head base corners and tip move with the
            // short-side band thickness and the ellipse axes.
            let (w, h) = (aspect, 1.0);
            let ss = w.min(h);
            let th = a(0, 0.125).clamp(0.01, 0.49) * ss;
            let (cx, cy) = (w / 2.0, h / 2.0);
            let (mx, my) = ((w - th) / 2.0 - th / 2.0, (h - th) / 2.0 - th / 2.0);
            let ang = (-19.04_f32).to_radians();
            let phi = (mx * ang.sin()).atan2(my * ang.cos());
            let centre = (cx + mx * phi.cos(), cy + my * phi.sin());
            let base_o = ((centre.0 + th) / w, centre.1);
            let base_i = ((centre.0 - th) / w, centre.1);
            let tip = ((cx + mx) / w, cy);
            if name == "circularArrow" {
                v[0].pos = (th / w, cy);
                v[1].pos = base_o;
                v[2].pos = tip;
                v[3].pos = base_i;
            } else {
                v[0].pos = (1.0 - tip.0, cy);
                v[1].pos = (1.0 - base_o.0, base_o.1);
                v[2].pos = base_o;
                v[3].pos = tip;
                v[4].pos = base_i;
                v[5].pos = (1.0 - base_i.0, base_i.1);
            }
        }
        "uturnArrow" => {
            // Head and arch follow the short-side guides, so the
            // square table misplaces every site on a stretched box.
            let (th, cx, head_w, head_base, tip_y, arch_cx, _ry, w) = uturn_guides(adj, aspect);
            v[0].pos = ((cx - head_w / 2.0) / w, head_base);
            v[1].pos = (cx / w, tip_y);
            v[2].pos = ((cx + head_w / 2.0) / w, head_base);
            v[3].pos = (arch_cx / w, 0.0);
            v[4].pos = (th / 2.0 / w, 1.0);
        }
        "moon" => {
            // Inner innermost point: adj of the short side.
            v[3].pos.0 = (a(0, 0.5).clamp(0.02, 0.98) * aspect.min(1.0) / aspect).clamp(0.01, 0.99);
        }
        _ => {}
    }
    v
}

/// Outward direction of site `idx` of preset `name`, for painters that only
/// have the glue index. `(0, 0)` when the index names no site.
pub fn site_dir_for(name: &str, adj: &[f64], idx: u8) -> Pt {
    connection_sites_for(name, adj).get(usize::from(idx)).map_or((0.0, 0.0), |s| s.dir)
}

/// [`site_dir_for`] for a box of aspect `width / height`.
pub fn site_dir_aspect(name: &str, adj: &[f64], idx: u8, aspect: f32) -> Pt {
    connection_sites_aspect(name, adj, aspect).get(usize::from(idx)).map_or((0.0, 0.0), |s| s.dir)
}

/// Ear-clipping triangulation of one simple polygon (either winding).
/// Returns index triples into `p`. Holes are handled by [`triangulate_subpaths`].
pub fn triangulate(p: &[Pt]) -> Vec<[usize; 3]> {
    let n = p.len();
    if n < 3 {
        return Vec::new();
    }
    let area: f32 = (0..n)
        .map(|i| {
            let a = p[i];
            let b = p[(i + 1) % n];
            a.0 * b.1 - b.0 * a.1
        })
        .sum();
    let cross = |a: Pt, b: Pt, c: Pt| (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
    // Drop duplicate and collinear vertices first: they stall ear
    // clipping (a bent arrow triangulated from one start vertex and
    // left a white wedge from another).
    let mut idx: Vec<usize> = (0..n).filter(|&i| p[i] != p[(i + 1) % n]).collect();
    if idx.len() < 3 {
        return Vec::new();
    }
    let mut i = 0;
    while idx.len() > 3 && i < idx.len() {
        let m = idx.len();
        let (a, b, c) = (p[idx[(i + m - 1) % m]], p[idx[i]], p[idx[(i + 1) % m]]);
        if cross(a, b, c).abs() <= 1e-9 {
            idx.remove(i);
        } else {
            i += 1;
        }
    }
    if area < 0.0 {
        idx.reverse();
    }
    // Boundary counts as inside: an ear whose edge passes through
    // another vertex (bentUpArrow's shaft corner) is not a valid ear.
    // A vertex coincident with a corner (the duplicated bridge points
    // of a hole) does not block.
    let in_tri = |q: Pt, a: Pt, b: Pt, c: Pt| {
        let coincident = |r: Pt| (q.0 - r.0).abs() < 1e-6 && (q.1 - r.1).abs() < 1e-6;
        !coincident(a) && !coincident(b) && !coincident(c) && cross(a, b, q) >= -1e-9 && cross(b, c, q) >= -1e-9 && cross(c, a, q) >= -1e-9
    };
    let mut out = Vec::new();
    let mut guard = 0;
    while idx.len() > 3 {
        guard += 1;
        if guard > n * n * 4 {
            break;
        }
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, c) = (p[ia], p[ib], p[ic]);
            if cross(a, b, c) <= 1e-12 {
                continue;
            }
            if idx.iter().any(|&j| j != ia && j != ib && j != ic && in_tri(p[j], a, b, c)) {
                continue;
            }
            out.push([ia, ib, ic]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        out.push([idx[0], idx[1], idx[2]]);
    } else if idx.len() > 3 {
        // Ear clipping stalled (self-touching outline): fan the rest so
        // the fill is approximate rather than missing a wedge.
        for i in 1..idx.len() - 1 {
            out.push([idx[0], idx[i], idx[i + 1]]);
        }
    }
    out
}

/// Whether a subpath is a line-only sliver (an internal fold, leader or
/// accent line drawn as a hairline polygon) rather than a filled region.
/// Line subpaths must never act as even-odd holes: bridging one into its
/// outline destroys the fill (ribbon, cube, callouts). Real holes (donut,
/// frame, gear centre) are far larger; callout tips and math dots are
/// compact, so a small area plus a thin bounding box separates the two.
pub fn is_line_subpath(p: &[Pt]) -> bool {
    if p.len() < 3 {
        return true;
    }
    let area = (0..p.len()).map(|i| p[i].0 * p[(i + 1) % p.len()].1 - p[(i + 1) % p.len()].0 * p[i].1).sum::<f32>().abs() / 2.0;
    if area >= 0.02 {
        return false;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for q in p {
        x0 = x0.min(q.0);
        y0 = y0.min(q.1);
        x1 = x1.max(q.0);
        y1 = y1.max(q.1);
    }
    let (w, h) = (x1 - x0, y1 - y0);
    w.min(h) < 0.02 || area < 0.1 * w * h
}

/// Triangulates subpaths with even-odd holes: a subpath inside another is a
/// hole and is bridged into its outer polygon; disjoint subpaths fill alone.
/// Line-only subpaths ([`is_line_subpath`]) are excluded from the fill;
/// painters stroke them separately. Returns (points, triangles) in the
/// subpaths' coordinate space.
pub fn triangulate_subpaths(all_subs: &[Poly]) -> (Vec<Pt>, Vec<[usize; 3]>) {
    let fill_subs: Vec<Poly> = all_subs.iter().filter(|s| !is_line_subpath(s)).cloned().collect();
    let subs = &fill_subs[..];
    let contains = |outer: &[Pt], q: Pt| {
        let mut inside = false;
        for i in 0..outer.len() {
            let (a, b) = (outer[i], outer[(i + 1) % outer.len()]);
            if (a.1 > q.1) != (b.1 > q.1) && q.0 < (b.0 - a.0) * (q.1 - a.1) / (b.1 - a.1) + a.0 {
                inside = !inside;
            }
        }
        inside
    };
    // A hole is smaller than its outer; hairline subpaths for internal
    // lines may touch the outline but never contain it.
    let area = |p: &[Pt]| (0..p.len()).map(|i| p[i].0 * p[(i + 1) % p.len()].1 - p[(i + 1) % p.len()].0 * p[i].1).sum::<f32>().abs() / 2.0;
    let mut pts: Vec<Pt> = Vec::new();
    let mut tris: Vec<[usize; 3]> = Vec::new();
    let mut used = vec![false; subs.len()];
    for i in 0..subs.len() {
        if used[i] || subs[i].len() < 3 {
            continue;
        }
        // Depth: how many other subpaths contain this one. Even depth fills.
        let depth = subs
            .iter()
            .enumerate()
            .filter(|(j, s)| *j != i && s.len() >= 3 && area(s) > area(&subs[i]) && subs[i].iter().all(|&q| contains(s, q)))
            .count();
        if depth % 2 == 1 {
            continue; // a hole: handled with its outer
        }
        used[i] = true;
        let mut merged: Poly = subs[i].clone();
        for j in 0..subs.len() {
            if j == i || used[j] || subs[j].len() < 3 || !subs[j].iter().all(|&q| contains(&subs[i], q)) {
                continue;
            }
            let inner_depth = subs
                .iter()
                .enumerate()
                .filter(|(k, s)| *k != j && s.len() >= 3 && area(s) > area(&subs[j]) && subs[j].iter().all(|&q| contains(s, q)))
                .count();
            if inner_depth % 2 == 0 {
                continue; // an island inside a hole fills on its own pass
            }
            used[j] = true;
            // Bridge: nearest pair of vertices, splicing the hole in reversed.
            let (mut bi, mut bj, mut best) = (0, 0, f32::INFINITY);
            for (x, &a) in merged.iter().enumerate() {
                for (y, &b) in subs[j].iter().enumerate() {
                    let d = (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2);
                    if d < best {
                        best = d;
                        bi = x;
                        bj = y;
                    }
                }
            }
            let hole: Poly = (0..subs[j].len()).map(|k| subs[j][(bj + subs[j].len() - k) % subs[j].len()]).collect();
            let mut next: Poly = merged[..=bi].to_vec();
            next.extend(hole.iter().copied());
            next.push(subs[j][bj]);
            next.push(merged[bi]);
            next.extend(merged[bi + 1..].iter().copied());
            merged = next;
        }
        let base = pts.len();
        pts.extend(merged.iter().copied());
        tris.extend(triangulate(&merged).into_iter().map(|t| [t[0] + base, t[1] + base, t[2] + base]));
    }
    (pts, tris)
}

/// Point-in-subpaths (even-odd over the filled subpaths), for hit-testing
/// a preset shape.
pub fn subpaths_contain(subs: &[Poly], q: Pt) -> bool {
    let mut inside = false;
    for s in subs.iter().filter(|s| !is_line_subpath(s)) {
        for i in 0..s.len() {
            let (a, b) = (s[i], s[(i + 1) % s.len()]);
            if (a.1 > q.1) != (b.1 > q.1) && q.0 < (b.0 - a.0) * (q.1 - a.1) / (b.1 - a.1) + a.0 {
                inside = !inside;
            }
        }
    }
    inside
}

/// How a connector runs between its endpoints.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ConnectorKind {
    #[default]
    Straight,
    Elbow,
    Curved,
}
impl ConnectorKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Straight => "straight",
            Self::Elbow => "elbow",
            Self::Curved => "curved",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "straight" => Some(Self::Straight),
            "elbow" => Some(Self::Elbow),
            "curved" => Some(Self::Curved),
            _ => None,
        }
    }
    /// DrawingML preset for XLSX.
    pub fn prst(self) -> &'static str {
        match self {
            Self::Straight => "straightConnector1",
            Self::Elbow => "bentConnector3",
            Self::Curved => "curvedConnector3",
        }
    }
}
/// Arrowhead style at a connector end (DrawingML `a:headEnd`/`a:tailEnd` types).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ArrowHead {
    #[default]
    None,
    Arrow,
    Triangle,
    Diamond,
    Oval,
    Stealth,
}
impl ArrowHead {
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Arrow => "arrow",
            Self::Triangle => "triangle",
            Self::Diamond => "diamond",
            Self::Oval => "oval",
            Self::Stealth => "stealth",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "none" => Some(Self::None),
            "arrow" => Some(Self::Arrow),
            "triangle" => Some(Self::Triangle),
            "diamond" => Some(Self::Diamond),
            "oval" => Some(Self::Oval),
            "stealth" => Some(Self::Stealth),
            _ => None,
        }
    }
}
/// A connector endpoint glued to shape `id` at connection site `idx`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Glue {
    pub id: u32,
    pub idx: u8,
}
/// Connector data carried by a shape of kind `Connector`: endpoints are the
/// anchor box corners (flips say which), unless glued, when they follow the
/// glued shape's connection site.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Connector {
    pub kind: ConnectorKind,
    pub start: Option<Glue>,
    pub end: Option<Glue>,
    pub flip_h: bool,
    pub flip_v: bool,
    pub head_start: ArrowHead,
    pub head_end: ArrowHead,
    /// Elbow middle-segment position as a fraction along the run; `None` is midway.
    /// Legacy single-bend adjustment (from XLSX `adj1`); manual `waypoints` win.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bend: Option<f32>,
    /// Manual interior route points in sheet points (draw.io-style bends).
    /// Empty means the route is automatic. Segment/waypoint drags fill this
    /// with the whole interior of the route. Bends keep their absolute
    /// positions when a glued shape moves; only the segment next to the
    /// moved endpoint stretches.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waypoints: Vec<Pt>,
    /// Explicit free endpoints in sheet points. The anchor box is the whole
    /// route's bounding box (a loop-around route extends past the endpoints),
    /// so free ends can no longer be read off the anchor corners. `None`
    /// falls back to the anchor corners (older files).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_pt: Option<Pt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_pt: Option<Pt>,
    /// The route as last synced (sheet points), for painters that only have
    /// the shape and its anchor box (print, external SVG/PNG).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub route: Vec<Pt>,
    /// Bounding box of `route` at the last sync; comparing it with the anchor
    /// box tells a copy/move offset from a glued shape having moved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route_box: Option<(f32, f32, f32, f32)>,
}
impl Connector {
    /// Free endpoints from the anchor box (x, y, w, h in sheet points).
    pub fn free_endpoints(&self, b: (f32, f32, f32, f32)) -> (Pt, Pt) {
        let (x, y, w, h) = b;
        let s = self.start_pt.unwrap_or((if self.flip_h { x + w } else { x }, if self.flip_v { y + h } else { y }));
        let e = self.end_pt.unwrap_or((if self.flip_h { x } else { x + w }, if self.flip_v { y } else { y + h }));
        (s, e)
    }
    /// The synced route mapped into a local rect (x, y, w, h), for painters
    /// without the sheet. Falls back to routing between the rect corners.
    pub fn local_route(&self, rect: (f32, f32, f32, f32)) -> Vec<Pt> {
        if self.route.len() >= 2
            && let Some(rb) = self.route_box
        {
            let sx = if rb.2.abs() > 0.001 { rect.2 / rb.2 } else { 0.0 };
            let sy = if rb.3.abs() > 0.001 { rect.3 / rb.3 } else { 0.0 };
            return self.route.iter().map(|q| (rect.0 + (q.0 - rb.0) * sx, rect.1 + (q.1 - rb.1) * sy)).collect();
        }
        let (s, e) = self.free_endpoints(rect);
        // Without the sheet the glued shape's preset is unknown; the first
        // four sites are the cardinals in top/left/bottom/right order for
        // most presets, which is the fallback direction used here. The
        // synced route above is authoritative whenever it exists.
        let approx_dir = |idx: u8| match idx {
            0 => (0.0, -1.0),
            1 => (-1.0, 0.0),
            2 => (0.0, 1.0),
            3 => (1.0, 0.0),
            _ => (0.0, 0.0),
        };
        let sd = self.start.map_or((0.0, 0.0), |g| approx_dir(g.idx));
        let ed = self.end.map_or((0.0, 0.0), |g| approx_dir(g.idx));
        connector_route(self.kind, s, e, sd, ed, self.bend)
    }
    /// Shifts every stored sheet point by (dx, dy): a copy/paste offset.
    pub fn shift(&mut self, dx: f32, dy: f32) {
        for p in self.waypoints.iter_mut().chain(self.route.iter_mut()) {
            p.0 += dx;
            p.1 += dy;
        }
        for p in [&mut self.start_pt, &mut self.end_pt].into_iter().flatten() {
            p.0 += dx;
            p.1 += dy;
        }
        if let Some(rb) = &mut self.route_box {
            rb.0 += dx;
            rb.1 += dy;
        }
    }
}
/// Stub length a glued elbow/curved connector first runs out of its shape.
pub const CONNECTOR_STUB: f32 = 18.0;

/// Most segments an elbow/curved connector may have: Excel's
/// bentConnector5/curvedConnector5 are the largest connector presets, so
/// a sixth segment could not be written to XLSX faithfully. Automatic
/// routes stay within it, and adding a manual bend beyond it is refused.
pub const MAX_CONNECTOR_SEGMENTS: usize = 5;

/// Route points merged down to at most `max_points` by repeatedly dropping
/// the interior point whose removal deviates least from the route (used
/// when a legacy route with more bends is written as a
/// bent/curvedConnector5). Endpoints always stay.
pub fn cap_route_points(route: &[Pt], max_points: usize) -> Vec<Pt> {
    let mut pts: Vec<Pt> = route.to_vec();
    while pts.len() > max_points.max(2) {
        let mut worst = 1usize;
        let mut worst_dev = f32::INFINITY;
        for i in 1..pts.len() - 1 {
            let (a, b, c) = (pts[i - 1], pts[i], pts[i + 1]);
            let (dx, dy) = (c.0 - a.0, c.1 - a.1);
            let len = (dx * dx + dy * dy).sqrt();
            let dev = if len < 0.01 { ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt() } else { ((b.0 - a.0) * dy - (b.1 - a.1) * dx).abs() / len };
            if dev < worst_dev {
                worst_dev = dev;
                worst = i;
            }
        }
        pts.remove(worst);
    }
    pts
}

/// An orthogonal route merged down to at most `max_points` points by
/// repeatedly collapsing its shortest interior segment (the following
/// bend slides onto the previous segment's line), so the result stays
/// orthogonal with the same endpoints. Used when a legacy route with
/// more than five segments is written as a bent/curvedConnector5.
pub fn cap_orthogonal_route(route: &[Pt], max_points: usize) -> Vec<Pt> {
    let mut pts: Vec<Pt> = route.to_vec();
    while pts.len() > max_points.max(2) && pts.len() > 4 {
        // Shortest interior segment (not touching an endpoint).
        let mut seg = 1usize;
        let mut best = f32::INFINITY;
        for i in 1..pts.len() - 2 {
            let len = (pts[i + 1].0 - pts[i].0).abs() + (pts[i + 1].1 - pts[i].1).abs();
            if len < best {
                best = len;
                seg = i;
            }
        }
        let (a, b) = (pts[seg - 1], pts[seg]);
        // Slide the bend after the collapsed segment onto the line of the
        // segment before it, then drop the segment's two bends.
        if (a.1 - b.1).abs() < 0.01 {
            pts[seg + 2].1 = a.1;
        } else {
            pts[seg + 2].0 = a.0;
        }
        pts.drain(seg..=seg + 1);
        pts = simplify_route(pts);
    }
    pts
}

/// Cardinal (axis-aligned) version of an outward direction: corner sites
/// (diagonal) exit along whichever axis leads toward `toward`.
pub fn cardinal_dir(dir: Pt, from: Pt, toward: Pt) -> Pt {
    if dir == (0.0, 0.0) {
        return dir;
    }
    if dir.0 == 0.0 || dir.1 == 0.0 {
        // Not signum(): signum(0.0) is 1.0, which would diagonalise the stub.
        let sgn = |v: f32| {
            if v > 0.0 {
                1.0
            } else if v < 0.0 {
                -1.0
            } else {
                0.0
            }
        };
        return (sgn(dir.0), sgn(dir.1));
    }
    // Diagonal (corner site): prefer the axis on which the other end lies
    // further out, so the stub heads away from the shape toward the target.
    let dx = (toward.0 - from.0) * dir.0.signum();
    let dy = (toward.1 - from.1) * dir.1.signum();
    if dx >= dy { (dir.0.signum(), 0.0) } else { (0.0, dir.1.signum()) }
}

fn simplify_route(mut pts: Vec<Pt>) -> Vec<Pt> {
    pts.dedup_by(|a, b| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01);
    let mut i = 1;
    while i + 1 < pts.len() {
        let (a, b, c) = (pts[i - 1], pts[i], pts[i + 1]);
        let collinear = (((a.0 - b.0).abs() < 0.01 && (b.0 - c.0).abs() < 0.01) || ((a.1 - b.1).abs() < 0.01 && (b.1 - c.1).abs() < 0.01))
            && (b.0 - a.0) * (c.0 - b.0) + (b.1 - a.1) * (c.1 - b.1) >= 0.0;
        // A spike that goes out and straight back along the same line is kept
        // only at the ends (the stub); interior spikes collapse.
        let spike = (a.0 - c.0).abs() < 0.01 && (a.1 - c.1).abs() < 0.01;
        if collinear || spike {
            pts.remove(i);
        } else {
            i += 1;
        }
    }
    pts.dedup_by(|a, b| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01);
    pts
}

/// Whether segment a-b passes through the interior of box (x, y, w, h).
/// Running along an edge or touching a corner does not count.
pub fn segment_crosses_box(a: Pt, b: Pt, bx: (f32, f32, f32, f32)) -> bool {
    let (x, y, w, h) = bx;
    let eps = 0.01;
    if (a.1 - b.1).abs() < eps {
        // Horizontal: strictly inside vertically, overlapping horizontally.
        a.1 > y + eps && a.1 < y + h - eps && a.0.min(b.0) < x + w - eps && a.0.max(b.0) > x + eps
    } else if (a.0 - b.0).abs() < eps {
        a.0 > x + eps && a.0 < x + w - eps && a.1.min(b.1) < y + h - eps && a.1.max(b.1) > y + eps
    } else {
        // Diagonal (straight/curved sampling): sample the middle.
        (1..8).any(|i| {
            let t = i as f32 / 8.0;
            let q = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            q.0 > x + eps && q.0 < x + w - eps && q.1 > y + eps && q.1 < y + h - eps
        })
    }
}

/// Facing sides with at least two stub lengths between them: the crank
/// whose middle segment sits at the midpoint of the gap (the legacy bend
/// fraction slides it between the stub tips instead). `None` when the
/// sides do not face, the gap is smaller (the stubs do not both fit, so
/// the search routes around the side), or the crank would cross a shape.
fn facing_crank(s: Pt, e: Pt, sd: Pt, ed: Pt, bend: Option<f32>, bounds: &[Option<(f32, f32, f32, f32)>; 2]) -> Option<Vec<Pt>> {
    let stub = CONNECTOR_STUB;
    if sd == (0.0, 0.0) || ed != (-sd.0, -sd.1) {
        return None;
    }
    let gap = (e.0 - s.0) * sd.0 + (e.1 - s.1) * sd.1;
    if gap < 2.0 * stub {
        return None;
    }
    let f = bend.unwrap_or(0.5).clamp(0.0, 1.0);
    let along = stub + f * (gap - 2.0 * stub);
    let m1 = (s.0 + sd.0 * along, s.1 + sd.1 * along);
    let m2 = (e.0 + ed.0 * (gap - along), e.1 + ed.1 * (gap - along));
    let route = simplify_route(vec![s, m1, m2, e]);
    let crosses = route.windows(2).any(|w| bounds.iter().flatten().any(|bx| segment_crosses_box(w[0], w[1], *bx)));
    // A crank that would leave the sheet (shape against the top/left
    // edge) falls through to the clamped search instead.
    let on_sheet = route.iter().all(|q| q.0 >= 0.0 && q.1 >= 0.0);
    (!crosses && on_sheet).then_some(route)
}

/// Automatic elbow route: leaves the start along `sd` and enters the end
/// against `ed` (both cardinal, zero for a free end), never crossing the
/// interior of either connected shape's box when an orthogonal route around
/// them exists. `bounds` are the glued shapes' boxes (start, end).
fn auto_elbow(s: Pt, e: Pt, sd: Pt, ed: Pt, bend: Option<f32>, bounds: &[Option<(f32, f32, f32, f32)>; 2]) -> Vec<Pt> {
    let stub = CONNECTOR_STUB;
    // Stub tips clamp to the sheet: a shape against the top/left edge
    // must not push its connector route off the worksheet.
    let on_sheet = |q: Pt| (q.0.max(0.0), q.1.max(0.0));
    let s1 = if sd == (0.0, 0.0) { s } else { on_sheet((s.0 + sd.0 * stub, s.1 + sd.1 * stub)) };
    let e1 = if ed == (0.0, 0.0) { e } else { on_sheet((e.0 + ed.0 * stub, e.1 + ed.1 * stub)) };
    if let Some(route) = facing_crank(s, e, sd, ed, bend, bounds) {
        return route;
    }
    // Candidate grid lines: endpoints, stubs, shape edges with clearance,
    // centres and the midway line (or the legacy bend position).
    let mut xs = vec![s.0, s1.0, e.0, e1.0];
    let mut ys = vec![s.1, s1.1, e.1, e1.1];
    for b in bounds.iter().flatten() {
        xs.extend([b.0 - stub, b.0, b.0 + b.2 / 2.0, b.0 + b.2, b.0 + b.2 + stub]);
        ys.extend([b.1 - stub, b.1, b.1 + b.3 / 2.0, b.1 + b.3, b.1 + b.3 + stub]);
    }
    let f = bend.unwrap_or(0.5).clamp(0.0, 1.0);
    xs.push(s1.0 + (e1.0 - s1.0) * f);
    ys.push(s1.1 + (e1.1 - s1.1) * f);
    let clean = |v: &mut Vec<f32>| {
        v.retain(|x| x.is_finite() && *x >= 0.0);
        v.sort_by(|a, b| a.total_cmp(b));
        v.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    };
    clean(&mut xs);
    clean(&mut ys);
    let node = |x: f32, y: f32, xs: &[f32], ys: &[f32]| -> Option<(usize, usize)> {
        let xi = xs.iter().position(|v| (v - x).abs() < 0.01)?;
        let yi = ys.iter().position(|v| (v - y).abs() < 0.01)?;
        Some((xi, yi))
    };
    let (Some(start), Some(goal)) = (node(s1.0, s1.1, &xs, &ys), node(e1.0, e1.1, &xs, &ys)) else {
        return simplify_route(vec![s, s1, e1, e]);
    };
    let boxes: Vec<(f32, f32, f32, f32)> = bounds.iter().flatten().copied().collect();
    let blocked = |a: Pt, b: Pt| boxes.iter().any(|bx| segment_crosses_box(a, b, *bx));
    // Dijkstra over (grid node, incoming axis 0=none 1=horizontal
    // 2=vertical, segments used so far), costing length plus a bend
    // penalty, so the route prefers few bends and then the shortest clean
    // way around, never exceeding MAX_CONNECTOR_SEGMENTS segments in
    // total (stubs included). A hair of side preference makes the
    // loop-around case (equal left/right) deterministic: left/top by
    // default, with the same-side defaults Excel/draw.io use (N-N loops
    // right, E-E loops below).
    let (nx, ny) = (xs.len(), ys.len());
    let idx = |x: usize, y: usize, d: usize, segs: usize| ((y * nx + x) * 3 + d) * (MAX_CONNECTOR_SEGMENTS + 1) + segs;
    let mut dist = vec![f32::INFINITY; nx * ny * 3 * (MAX_CONNECTOR_SEGMENTS + 1)];
    let mut prev: Vec<Option<usize>> = vec![None; nx * ny * 3 * (MAX_CONNECTOR_SEGMENTS + 1)];
    let start_dir = if sd.0 != 0.0 {
        1
    } else if sd.1 != 0.0 {
        2
    } else {
        0
    };
    let start_segs = usize::from(sd != (0.0, 0.0));
    dist[idx(start.0, start.1, start_dir, start_segs)] = 0.0;
    let mut open: Vec<(f32, usize)> = vec![(0.0, idx(start.0, start.1, start_dir, start_segs))];
    let pref = if sd == ed && sd == (0.0, -1.0) {
        (-1.0, 1.0)
    } else if sd == ed && sd == (1.0, 0.0) {
        (1.0, -1.0)
    } else {
        (1.0, 1.0)
    };
    let bend_x = s1.0 + (e1.0 - s1.0) * f;
    let bend_y = s1.1 + (e1.1 - s1.1) * f;
    while let Some(pos) = open.iter().enumerate().min_by(|a, b| a.1.0.total_cmp(&b.1.0)).map(|(i, _)| i) {
        let (cost, state) = open.swap_remove(pos);
        if cost > dist[state] + 0.001 {
            continue;
        }
        let segs = state % (MAX_CONNECTOR_SEGMENTS + 1);
        let d = (state / (MAX_CONNECTOR_SEGMENTS + 1)) % 3;
        let node_i = state / (MAX_CONNECTOR_SEGMENTS + 1) / 3;
        let (x, y) = (node_i % nx, node_i / nx);
        if (x, y) == goal {
            // The end stub is one more segment unless the route already
            // arrives along its axis.
            let ed_axis = if ed.0 != 0.0 {
                1
            } else if ed.1 != 0.0 {
                2
            } else {
                0
            };
            if segs + usize::from(ed != (0.0, 0.0) && d != ed_axis) <= MAX_CONNECTOR_SEGMENTS {
                // Reconstruct.
                let mut cur = Some(state);
                let mut rev = Vec::new();
                while let Some(st) = cur {
                    let ni = st / (MAX_CONNECTOR_SEGMENTS + 1) / 3;
                    rev.push((xs[ni % nx], ys[ni / nx]));
                    cur = prev[st];
                }
                rev.reverse();
                let mut pts = vec![s];
                pts.extend(rev);
                pts.push(e);
                return simplify_route(pts);
            }
            continue;
        }
        for (dx, dy, nd) in [(-1isize, 0isize, 1usize), (1, 0, 1), (0, -1, 2), (0, 1, 2)] {
            let (qx, qy) = (x as isize + dx, y as isize + dy);
            if qx < 0 || qy < 0 || qx as usize >= nx || qy as usize >= ny {
                continue;
            }
            let (qx, qy) = (qx as usize, qy as usize);
            let (a, b) = ((xs[x], ys[y]), (xs[qx], ys[qy]));
            if blocked(a, b) {
                continue;
            }
            // Never double back out of the start stub, and only arrive at the
            // goal along the end stub's axis (entering perpendicular).
            if (x, y) == start && ((sd.0 != 0.0 && dx as f32 == -sd.0) || (sd.1 != 0.0 && dy as f32 == -sd.1)) {
                continue;
            }
            // Do not pass through an endpoint itself on the way around.
            let near = |u: Pt, v: Pt| (u.0 - v.0).abs() < 0.01 && (u.1 - v.1).abs() < 0.01;
            if (near(b, s) && (qx, qy) != start) || (near(b, e) && (qx, qy) != goal) {
                continue;
            }
            // The first step out of a glued start must continue the stub
            // direction (no immediate doubling back into the shape), and the
            // last step into a glued end must arrive along its stub axis.
            let mut step = (a.0 - b.0).abs() + (a.1 - b.1).abs();
            if d != 0 && d != nd {
                step += 12.0;
            }
            // Keep clear of the shapes: running along an edge is legal but
            // reads as part of the shape, so hug routes cost extra.
            let len = (a.0 - b.0).abs() + (a.1 - b.1).abs();
            if boxes.iter().any(|bx| segment_crosses_box(a, b, (bx.0 - stub / 2.0, bx.1 - stub / 2.0, bx.2 + stub, bx.3 + stub))) {
                step += len * 0.25;
            }
            // Prefer the midway line for the middle segment, as Excel's
            // crank sits halfway rather than against one shape.
            if bend.is_none() {
                let off = if nd == 1 { (a.1 - bend_y).abs() } else { (a.0 - bend_x).abs() };
                step += len * off * 0.0001;
            }
            // Legacy bend: keep the middle segment near its old position.
            if bend.is_some() {
                if nd == 2 && sd.0 != 0.0 {
                    step += (a.0 - bend_x).abs() * 0.5;
                } else if nd == 1 && sd.1 != 0.0 {
                    step += (a.1 - bend_y).abs() * 0.5;
                }
            }
            step += 0.0001 * (pref.0 * b.0 + pref.1 * b.1);
            // A step along the current axis continues the segment (the
            // start stub included); turning starts a new one.
            let nsegs = segs + usize::from(d != nd);
            if nsegs > MAX_CONNECTOR_SEGMENTS {
                continue;
            }
            let ns = idx(qx, qy, nd, nsegs);
            if cost + step < dist[ns] - 0.001 {
                dist[ns] = cost + step;
                prev[ns] = Some(state);
                open.push((dist[ns], ns));
            }
        }
    }
    // No clean route on the candidate grid (shapes overlap): fall back to the
    // simple stub-to-stub crank rather than nothing.
    let mid = if sd.0 != 0.0 || (sd == (0.0, 0.0) && ed.0 != 0.0) {
        vec![s, s1, (s1.0 + (e1.0 - s1.0) * f, s1.1), (s1.0 + (e1.0 - s1.0) * f, e1.1), e1, e]
    } else {
        vec![s, s1, (s1.0, s1.1 + (e1.1 - s1.1) * f), (e1.0, s1.1 + (e1.1 - s1.1) * f), e1, e]
    };
    simplify_route(mid)
}

/// Manual route through `waypoints`: orthogonalised, still leaving/entering
/// glued ends perpendicular to their side (a stub is inserted when the first
/// waypoint would otherwise pull the line sideways out of the shape).
fn manual_elbow(s: Pt, e: Pt, sd: Pt, ed: Pt, waypoints: &[Pt]) -> Vec<Pt> {
    let stub = CONNECTOR_STUB;
    let on_sheet = |q: Pt| (q.0.max(0.0), q.1.max(0.0));
    let mut raw = vec![s];
    if sd != (0.0, 0.0) {
        raw.push(on_sheet((s.0 + sd.0 * stub, s.1 + sd.1 * stub)));
    }
    raw.extend(waypoints.iter().map(|&q| on_sheet(q)));
    if ed != (0.0, 0.0) {
        raw.push(on_sheet((e.0 + ed.0 * stub, e.1 + ed.1 * stub)));
    }
    raw.push(e);
    let mut pts: Vec<Pt> = Vec::new();
    for q in raw {
        if let Some(&a) = pts.last()
            && (a.0 - q.0).abs() > 0.01
            && (a.1 - q.1).abs() > 0.01
        {
            // Diagonal leg: insert the corner that keeps the previous
            // segment's axis first (alternating bends, draw.io style).
            let prev_h = pts.len() >= 2 && (pts[pts.len() - 2].1 - a.1).abs() < 0.01;
            pts.push(if prev_h { (q.0, a.1) } else { (a.0, q.1) });
        }
        pts.push(q);
    }
    simplify_route(pts)
}

/// Whether an adapted route is still geometrically valid: orthogonal,
/// no segment inverted against its old direction, perpendicular
/// exit/entry, no crossing a connected shape, no self-intersection.
fn adapted_route_valid(pts: &[Pt], old_dirs: &[Pt], sd: Pt, ed: Pt, boxes: &[(f32, f32, f32, f32)]) -> bool {
    let eps = 0.01;
    // Validate: orthogonal, no segment inverted against its old direction,
    // perpendicular exit/entry, no crossing a connected shape, and no
    // self-intersection between non-adjacent segments.
    // A route pushed off the sheet by a shape move is invalid: the
    // caller re-routes on the clamped candidate grid instead.
    if pts.iter().any(|q| q.0 < -eps || q.1 < -eps) {
        return false;
    }
    for (i, w) in pts.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let len = (a.0 - b.0).abs() + (a.1 - b.1).abs();
        if len < eps {
            continue;
        }
        if (a.0 - b.0).abs() >= eps && (a.1 - b.1).abs() >= eps {
            return false;
        }
        let sgn = |v: f32| {
            if v > eps {
                1.0
            } else if v < -eps {
                -1.0
            } else {
                0.0
            }
        };
        let dir = (sgn(b.0 - a.0), sgn(b.1 - a.1));
        let old = old_dirs[i];
        if old != (0.0, 0.0) && dir != old {
            return false;
        }
        if boxes.iter().any(|bx| segment_crosses_box(a, b, *bx)) {
            return false;
        }
    }
    if sd != (0.0, 0.0) {
        let Some(first) = pts.windows(2).find(|w| (w[0].0 - w[1].0).abs() + (w[0].1 - w[1].1).abs() >= eps) else { return false };
        if (first[1].0 - first[0].0) * sd.0 + (first[1].1 - first[0].1) * sd.1 <= eps {
            return false;
        }
    }
    if ed != (0.0, 0.0) {
        let Some(last) = pts.windows(2).rev().find(|w| (w[0].0 - w[1].0).abs() + (w[0].1 - w[1].1).abs() >= eps) else { return false };
        if (last[1].0 - last[0].0) * ed.0 + (last[1].1 - last[0].1) * ed.1 >= -eps {
            return false;
        }
    }
    for i in 0..pts.len() - 1 {
        for j in i + 2..pts.len() - 1 {
            let (a, b, c, d) = (pts[i], pts[i + 1], pts[j], pts[j + 1]);
            let cross = |p: Pt, q: Pt, r: Pt| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
            let (d1, d2, d3, d4) = (cross(c, d, a), cross(c, d, b), cross(a, b, c), cross(a, b, d));
            if ((d1 > eps && d2 < -eps) || (d1 < -eps && d2 > eps)) && ((d3 > eps && d4 < -eps) || (d3 < -eps && d4 > eps)) {
                return false;
            }
        }
    }
    true
}

/// Adapt the previous elbow route to moved endpoints, preserving its
/// topology: interior bends keep their absolute positions, only the first
/// and last interior points slide along their segment to stay aligned with
/// the moved endpoints, so adjacent segments stretch or shrink and no bend
/// appears, disappears or flips side. Returns `None` when the old topology
/// is no longer geometrically valid (a segment would invert, cross a
/// connected shape, self-intersect, or leave/enter against its side), in
/// which case the caller re-routes from scratch. With `manual`, bends or
/// segments that a moved shape now covers are first nudged out by shifting
/// the whole segment line to just outside the shape.
pub fn adapt_elbow_route(prev: &[Pt], s: Pt, e: Pt, sd: Pt, ed: Pt, bounds: &[Option<(f32, f32, f32, f32)>; 2], manual: bool) -> Option<Vec<Pt>> {
    if prev.len() < 2 || prev.len() - 1 > MAX_CONNECTOR_SEGMENTS || !prev.iter().all(|p| p.0.is_finite() && p.1.is_finite()) {
        return None;
    }
    let sd = cardinal_dir(sd, s, e);
    let ed = cardinal_dir(ed, e, s);
    let eps = 0.01;
    let axis = |a: Pt, b: Pt| -> Option<bool> {
        // Some(true) = horizontal, Some(false) = vertical.
        if (a.1 - b.1).abs() < eps && (a.0 - b.0).abs() >= eps {
            Some(true)
        } else if (a.0 - b.0).abs() < eps && (a.1 - b.1).abs() >= eps {
            Some(false)
        } else {
            None
        }
    };
    let mut pts: Vec<Pt> = prev.to_vec();
    // The old route must be a proper orthogonal polyline.
    for w in pts.windows(2) {
        if axis(w[0], w[1]).is_none() && (w[0].0 - w[1].0).abs() + (w[0].1 - w[1].1).abs() >= eps {
            return None;
        }
    }
    let old_dirs: Vec<(f32, f32)> = pts
        .windows(2)
        .map(|w| {
            let sgn = |v: f32| {
                if v > eps {
                    1.0
                } else if v < -eps {
                    -1.0
                } else {
                    0.0
                }
            };
            (sgn(w[1].0 - w[0].0), sgn(w[1].1 - w[0].1))
        })
        .collect();
    pts[0] = s;
    if let Some(last) = pts.last_mut() {
        *last = e;
    }
    if pts.len() > 2 {
        // Slide the first interior point along its segment to align with
        // the (possibly moved) start; likewise the last interior point.
        match axis(prev[0], prev[1]) {
            Some(true) => pts[1].1 = s.1,
            Some(false) => pts[1].0 = s.0,
            None => {}
        }
        let n = pts.len();
        match axis(prev[n - 2], prev[n - 1]) {
            Some(true) => pts[n - 2].1 = e.1,
            Some(false) => pts[n - 2].0 = e.0,
            None => {}
        }
        // If a moved endpoint would swallow its stub segment (the bend
        // ends up behind the endpoint, inverting the segment), slide
        // that bend along to restore the stub instead of re-routing:
        // the middle segment moves, but the topology and loop side stay.
        if n > 3 {
            if sd != (0.0, 0.0) && (pts[1].0 - s.0) * sd.0 + (pts[1].1 - s.1) * sd.1 < CONNECTOR_STUB {
                pts[1].0 = s.0 + sd.0 * CONNECTOR_STUB;
                pts[1].1 = s.1 + sd.1 * CONNECTOR_STUB;
                // Keep the next segment orthogonal to the slid bend.
                match axis(prev[1], prev[2]) {
                    Some(true) => pts[2].1 = pts[1].1,
                    Some(false) => pts[2].0 = pts[1].0,
                    None => {}
                }
            }
            if ed != (0.0, 0.0) && (pts[n - 2].0 - e.0) * ed.0 + (pts[n - 2].1 - e.1) * ed.1 < CONNECTOR_STUB {
                pts[n - 2].0 = e.0 + ed.0 * CONNECTOR_STUB;
                pts[n - 2].1 = e.1 + ed.1 * CONNECTOR_STUB;
                match axis(prev[n - 3], prev[n - 2]) {
                    Some(true) => pts[n - 3].1 = pts[n - 2].1,
                    Some(false) => pts[n - 3].0 = pts[n - 2].0,
                    None => {}
                }
            }
        }
    }
    let boxes: Vec<(f32, f32, f32, f32)> = bounds.iter().flatten().copied().collect();
    {
        // Nudge covered bends/segments out of a moved shape by shifting
        // the segment line, keeping every bend and the topology. Manual
        // bends nudge minimally; automatic routes keep stub clearance.
        let clear = if manual { 6.0 } else { CONNECTOR_STUB };
        for _ in 0..16 {
            let mut shifted = false;
            'scan: for bx in &boxes {
                for i in 0..pts.len() - 1 {
                    let (a, b) = (pts[i], pts[i + 1]);
                    if !segment_crosses_box(a, b, *bx) {
                        continue;
                    }
                    // The first/last segment belongs to an endpoint on the
                    // shape's edge; it cannot be shifted away.
                    if i == 0 || i + 2 == pts.len() {
                        continue;
                    }
                    if (a.0 - b.0).abs() < eps {
                        // Vertical segment inside the box's x-range: move
                        // its line to the nearer side.
                        let left = bx.0 - clear;
                        let right = bx.0 + bx.2 + clear;
                        let nx = if (a.0 - left).abs() <= (a.0 - right).abs() { left } else { right };
                        let dx = nx - a.0;
                        pts[i].0 += dx;
                        pts[i + 1].0 += dx;
                    } else {
                        let top = bx.1 - clear;
                        let bottom = bx.1 + bx.3 + clear;
                        let ny = if (a.1 - top).abs() <= (a.1 - bottom).abs() { top } else { bottom };
                        let dy = ny - a.1;
                        pts[i].1 += dy;
                        pts[i + 1].1 += dy;
                    }
                    shifted = true;
                    break 'scan;
                }
            }
            if !shifted {
                break;
            }
        }
    }
    if !adapted_route_valid(&pts, &old_dirs, sd, ed, &boxes) {
        return None;
    }
    Some(simplify_route(pts))
}

/// What a connector route is computed from: endpoints, the outward
/// directions at glued ends (zero for free ends), the glued shapes' boxes,
/// manual bends (empty = automatic route) and the legacy bend fraction.
pub struct RouteSpec<'a> {
    pub kind: ConnectorKind,
    pub s: Pt,
    pub e: Pt,
    pub sd: Pt,
    pub ed: Pt,
    pub bend: Option<f32>,
    pub waypoints: &'a [Pt],
    pub bounds: [Option<(f32, f32, f32, f32)>; 2],
}

/// The orthogonal skeleton a connector's route is built from: the elbow
/// route itself, and for a curved connector the route it smooths (its
/// bends are the curve's control points). Straight connectors have no
/// bends, so the skeleton is the segment itself.
pub fn connector_skeleton(spec: RouteSpec<'_>) -> Vec<Pt> {
    let RouteSpec { kind, s, e, sd, ed, bend, waypoints, bounds } = spec;
    if kind == ConnectorKind::Straight {
        return vec![s, e];
    }
    let sd = cardinal_dir(sd, s, e);
    let ed = cardinal_dir(ed, e, s);
    let route = if waypoints.is_empty() { auto_elbow(s, e, sd, ed, bend, &bounds) } else { manual_elbow(s, e, sd, ed, waypoints) };
    // Belt and braces: no interior point leaves the sheet.
    simplify_route(route.into_iter().map(|q| (q.0.max(0.0), q.1.max(0.0))).collect())
}

/// A curved connector's sampled curve: its elbow skeleton smoothed as
/// quadratic Beziers whose control points are the skeleton bends and
/// whose joins are the skeleton segment midpoints, so the curve cuts
/// inside manual bends instead of passing through them and leaves/enters
/// perpendicular to the glued sides.
fn smooth_skeleton(skeleton: &[Pt]) -> Vec<Pt> {
    if skeleton.len() <= 2 {
        return skeleton.to_vec();
    }
    let bends = &skeleton[1..skeleton.len() - 1];
    let mut out: Vec<Pt> = Vec::new();
    let mut from = skeleton[0];
    for (i, &bend) in bends.iter().enumerate() {
        let to = if i + 1 < bends.len() { ((bend.0 + bends[i + 1].0) / 2.0, (bend.1 + bends[i + 1].1) / 2.0) } else { skeleton[skeleton.len() - 1] };
        let seg = quad(from, bend, to, 16);
        out.extend(if out.is_empty() { seg } else { seg.into_iter().skip(1).collect::<Vec<_>>() });
        from = to;
    }
    out
}

/// The polyline a connector draws, in sheet points.
pub fn connector_route_full(spec: RouteSpec<'_>) -> Vec<Pt> {
    match spec.kind {
        ConnectorKind::Straight => vec![spec.s, spec.e],
        ConnectorKind::Curved => smooth_skeleton(&connector_skeleton(spec)),
        ConnectorKind::Elbow => connector_skeleton(spec),
    }
}

/// The polyline a connector draws, in sheet points. `sd`/`ed` are the outward
/// directions at glued ends (zero for free ends).
pub fn connector_route(kind: ConnectorKind, s: Pt, e: Pt, sd: Pt, ed: Pt, bend: Option<f32>) -> Vec<Pt> {
    connector_route_full(RouteSpec { kind, s, e, sd, ed, bend, waypoints: &[], bounds: [None, None] })
}
/// Arrowhead polygon at `tip`, pointing along unit `dir`, `size` points long.
pub fn arrowhead_poly(head: ArrowHead, tip: Pt, dir: Pt, size: f32) -> Poly {
    let n = (-dir.1, dir.0);
    let w = size * 0.45;
    let at = |along: f32, side: f32| (tip.0 - dir.0 * along + n.0 * side, tip.1 - dir.1 * along + n.1 * side);
    match head {
        ArrowHead::None => Vec::new(),
        ArrowHead::Arrow => vec![tip, at(size, w), at(size * 0.75, 0.0), at(size, -w)],
        ArrowHead::Stealth => vec![tip, at(size, w), at(size * 0.6, 0.0), at(size, -w)],
        ArrowHead::Triangle => vec![tip, at(size, w), at(size, -w)],
        ArrowHead::Diamond => vec![tip, at(size * 0.5, w), at(size, 0.0), at(size * 0.5, -w)],
        ArrowHead::Oval => ellipse(tip.0 - dir.0 * size * 0.5, tip.1 - dir.1 * size * 0.5, size * 0.5, size * 0.5),
    }
}
/// Dash pattern (on, off) in points for a DrawingML `prstDash` name.
pub fn dash_pattern(name: &str) -> Option<(f32, f32)> {
    match name {
        "dash" => Some((6.0, 4.0)),
        "sysDash" => Some((4.0, 3.0)),
        "dot" | "sysDot" => Some((1.5, 3.0)),
        "dashDot" => Some((6.0, 3.0)),
        "lgDash" => Some((10.0, 4.0)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_catalog_preset_has_geometry() {
        for p in PRESETS {
            let subs = preset_subpaths(p.name, &[]).unwrap_or_else(|| panic!("no geometry for {}", p.name));
            assert!(subs.iter().all(|s| s.len() >= 3), "{}", p.name);
            // Callout tips/leaders sit outside the box by design
            // (centre-relative adjustments); everything else is inside.
            let callout = p.name.contains("Callout");
            assert!(
                subs.iter().flatten().all(|q| {
                    q.0.is_finite() && q.1.is_finite() && (callout || ((-0.001..=1.001).contains(&q.0) && (-0.001..=1.001).contains(&q.1)))
                }),
                "geometry outside unit box: {}",
                p.name
            );
            let (pts, tris) = triangulate_subpaths(&subs);
            // Line callouts are outline-only: no fill triangles.
            let line_only = p.name.starts_with("borderCallout") || p.name.starts_with("accent");
            assert!(line_only || !tris.is_empty(), "no triangles for {}", p.name);
            assert!(tris.iter().all(|t| t.iter().all(|&i| i < pts.len())), "{}", p.name);
        }
    }

    #[test]
    fn donut_hole_is_empty_and_ring_fills() {
        let subs = preset_subpaths("donut", &[]).unwrap();
        assert!(!subpaths_contain(&subs, (0.5, 0.5)));
        assert!(subpaths_contain(&subs, (0.5, 0.1)));
        let (_, tris) = triangulate_subpaths(&subs);
        assert!(tris.len() > 20);
    }

    #[test]
    fn diamond_vertices_and_text_insets() {
        let subs = preset_subpaths("flowChartDecision", &[]).unwrap();
        assert_eq!(subs[0][0], (0.5, 0.0));
        assert!(subpaths_contain(&subs, (0.5, 0.5)));
        assert!(!subpaths_contain(&subs, (0.05, 0.05)));
        assert_eq!(preset_text_insets("diamond").0, 0.25);
    }

    #[test]
    fn elbow_route_is_orthogonal_and_bend_slides() {
        let r = connector_route(ConnectorKind::Elbow, (0.0, 0.0), (100.0, 60.0), (1.0, 0.0), (-1.0, 0.0), None);
        assert_eq!(r.first(), Some(&(0.0, 0.0)));
        assert_eq!(r.last(), Some(&(100.0, 60.0)));
        for w in r.windows(2) {
            assert!(w[0].0 == w[1].0 || w[0].1 == w[1].1, "{r:?}");
        }
        let r2 = connector_route(ConnectorKind::Elbow, (0.0, 0.0), (100.0, 60.0), (1.0, 0.0), (-1.0, 0.0), Some(0.25));
        assert!(r2.iter().any(|p| (p.0 - 34.0).abs() < 1.0), "{r2:?}");
    }

    #[test]
    fn elbow_route_respects_sides_and_avoids_connected_shapes() {
        // Two stacked boxes; every side pair routes orthogonally, leaves and
        // enters perpendicular to its side, and never crosses either box.
        let a = (100.0, 40.0, 120.0, 60.0);
        let b = (100.0, 220.0, 120.0, 60.0);
        let site = |bx: (f32, f32, f32, f32), idx: u8| {
            let (fx, fy) = connection_sites_for("rect", &[])[idx as usize].pos;
            (bx.0 + fx * bx.2, bx.1 + fy * bx.3)
        };
        for si in 0..4u8 {
            for ei in 0..4u8 {
                let (s, e) = (site(a, si), site(b, ei));
                let r = connector_route_full(RouteSpec {
                    kind: ConnectorKind::Elbow,
                    s,
                    e,
                    sd: site_dir_for("rect", &[], si),
                    ed: site_dir_for("rect", &[], ei),
                    bend: None,
                    waypoints: &[],
                    bounds: [Some(a), Some(b)],
                });
                assert_eq!(r.first(), Some(&s), "{si}->{ei} {r:?}");
                assert_eq!(r.last(), Some(&e), "{si}->{ei} {r:?}");
                for w in r.windows(2) {
                    assert!(w[0].0 == w[1].0 || w[0].1 == w[1].1, "{si}->{ei} {r:?}");
                    assert!(!segment_crosses_box(w[0], w[1], a), "{si}->{ei} crosses start {r:?}");
                    assert!(!segment_crosses_box(w[0], w[1], b), "{si}->{ei} crosses end {r:?}");
                }
                // First segment along the start side's outward direction,
                // last segment against the end side's.
                let sd = site_dir_for("rect", &[], si);
                let first = (r[1].0 - r[0].0, r[1].1 - r[0].1);
                assert!(first.0 * sd.0 + first.1 * sd.1 > 0.0, "{si}->{ei} first {r:?}");
                let ed = site_dir_for("rect", &[], ei);
                let n = r.len();
                let last = (r[n - 1].0 - r[n - 2].0, r[n - 1].1 - r[n - 2].1);
                assert!(last.0 * ed.0 + last.1 * ed.1 < 0.0, "{si}->{ei} last {r:?}");
            }
        }
        // Toyohide's loop: bottom of the lower box around the left into the
        // top of the upper box.
        let r = connector_route_full(RouteSpec {
            kind: ConnectorKind::Elbow,
            s: site(b, 2),
            e: site(a, 0),
            sd: site_dir_for("rect", &[], 2),
            ed: site_dir_for("rect", &[], 0),
            bend: None,
            waypoints: &[],
            bounds: [Some(b), Some(a)],
        });
        assert!(r.iter().any(|p| p.0 < a.0), "loops around the side: {r:?}");
        assert!(r.iter().any(|p| p.1 > b.1 + b.3), "exits below: {r:?}");
        assert!(r.iter().any(|p| p.1 < a.1), "enters from above: {r:?}");
        // Right side out, down, into the left side.
        let r = connector_route_full(RouteSpec {
            kind: ConnectorKind::Elbow,
            s: site(a, 3),
            e: site(b, 1),
            sd: site_dir_for("rect", &[], 3),
            ed: site_dir_for("rect", &[], 1),
            bend: None,
            waypoints: &[],
            bounds: [Some(a), Some(b)],
        });
        assert!(r.iter().any(|p| p.0 > a.0 + a.2), "{r:?}");
        assert!(r.iter().any(|p| p.0 < b.0), "{r:?}");
    }

    #[test]
    fn adapted_route_keeps_topology_when_shapes_move() {
        // Toyohide's figure: two stacked boxes, three connectors. Moving a
        // box must keep the bend count and the loop side, with interior
        // bends staying put; only end segments stretch.
        let a = (100.0, 40.0, 120.0, 60.0);
        let b = (100.0, 220.0, 120.0, 60.0);
        let site = |bx: (f32, f32, f32, f32), idx: u8| {
            let (fx, fy) = connection_sites_for("rect", &[])[idx as usize].pos;
            (bx.0 + fx * bx.2, bx.1 + fy * bx.3)
        };
        let route = |sb: (f32, f32, f32, f32), si: u8, eb: (f32, f32, f32, f32), ei: u8| {
            connector_route_full(RouteSpec {
                kind: ConnectorKind::Elbow,
                s: site(sb, si),
                e: site(eb, ei),
                sd: site_dir_for("rect", &[], si),
                ed: site_dir_for("rect", &[], ei),
                bend: None,
                waypoints: &[],
                bounds: [Some(sb), Some(eb)],
            })
        };
        // (start box, start site, end box, end site): crank (boxes offset
        // so it starts bent), loop, right-to-left.
        let b_off = (b.0 + 70.0, b.1, b.2, b.3);
        for (sb, si, eb, ei) in [(a, 2u8, b_off, 0u8), (b, 2, a, 0), (a, 3, b, 1)] {
            let r0 = route(sb, si, eb, ei);
            for (dx, dy) in [(30.0, 0.0), (-25.0, 0.0), (0.0, 35.0), (0.0, -20.0), (45.0, 25.0), (-40.0, -15.0)] {
                // Move the end box; then the start box instead.
                for moved_end in [true, false] {
                    let (sb2, eb2) = if moved_end { (sb, (eb.0 + dx, eb.1 + dy, eb.2, eb.3)) } else { ((sb.0 + dx, sb.1 + dy, sb.2, sb.3), eb) };
                    let r = adapt_elbow_route(
                        &r0,
                        site(sb2, si),
                        site(eb2, ei),
                        site_dir_for("rect", &[], si),
                        site_dir_for("rect", &[], ei),
                        &[Some(sb2), Some(eb2)],
                        false,
                    )
                    .unwrap_or_else(|| panic!("{si}->{ei} move ({dx},{dy}) end={moved_end} should adapt {r0:?}"));
                    assert_eq!(r.len(), r0.len(), "{si}->{ei} move ({dx},{dy}) end={moved_end}: {r0:?} -> {r:?}");
                    // The loop side is preserved: bends stay on the same
                    // side of both boxes as before the move.
                    let side = |r: &[Pt]| r.iter().map(|p| p.0).fold(f32::INFINITY, f32::min) < sb.0.min(eb.0);
                    assert_eq!(side(&r), side(&r0), "{si}->{ei} loop side flipped: {r0:?} -> {r:?}");
                    for w in r.windows(2) {
                        assert!(!segment_crosses_box(w[0], w[1], sb2) && !segment_crosses_box(w[0], w[1], eb2), "{r:?}");
                    }
                }
            }
        }
        // A move that would invert the crank refuses adaptation (caller
        // re-routes): end box dragged far past the start box sideways.
        let r0 = route(a, 2, b_off, 0);
        let eb2 = (b.0 - 260.0, b.1, b.2, b.3);
        assert!(
            adapt_elbow_route(
                &r0,
                site(a, 2),
                site(eb2, 0),
                site_dir_for("rect", &[], 2),
                site_dir_for("rect", &[], 0),
                &[Some(a), Some(eb2)],
                false
            )
            .is_none()
        );
        // Manual bends stay absolute; a shape moved over a bend nudges the
        // segment line out instead of adding a kink.
        let manual = vec![(160.0, 100.0), (160.0, 160.0), (60.0, 160.0), (60.0, 22.0), (160.0, 22.0), (160.0, 40.0)];
        let covered = (20.0, 80.0, 80.0, 60.0); // covers the x=60 segment
        let r = adapt_elbow_route(&manual, (160.0, 100.0), (160.0, 40.0), (0.0, 1.0), (0.0, -1.0), &[None, Some(covered)], true).expect("nudged");
        assert_eq!(r.len(), manual.len(), "{r:?}");
        assert!(
            r.iter().all(|p| p.0 <= covered.0 - 6.0 + 0.01
                || p.0 >= covered.0 + covered.2 + 6.0 - 0.01
                || p.1 < covered.1
                || p.1 > covered.1 + covered.3),
            "{r:?}"
        );
        for w in r.windows(2) {
            assert!(!segment_crosses_box(w[0], w[1], covered), "{r:?}");
        }
    }

    #[test]
    fn manual_waypoints_route_orthogonally_through_bends() {
        let r = connector_route_full(RouteSpec {
            kind: ConnectorKind::Elbow,
            s: (160.0, 100.0),
            e: (160.0, 220.0),
            sd: (0.0, 1.0),
            ed: (0.0, -1.0),
            bend: None,
            waypoints: &[(60.0, 160.0), (260.0, 160.0)],
            bounds: [None, None],
        });
        for w in r.windows(2) {
            assert!(w[0].0 == w[1].0 || w[0].1 == w[1].1, "{r:?}");
        }
        assert!(r.contains(&(60.0, 160.0)) && r.contains(&(260.0, 160.0)), "{r:?}");
        assert!(r[1].0 == 160.0 && r[1].1 > 100.0, "stub out of the bottom side: {r:?}");
    }

    #[test]
    fn curved_and_straight_endpoints() {
        let c = connector_route(ConnectorKind::Curved, (0.0, 0.0), (80.0, 40.0), (1.0, 0.0), (-1.0, 0.0), None);
        assert_eq!(c.first(), Some(&(0.0, 0.0)));
        assert_eq!(c.last(), Some(&(80.0, 40.0)));
        assert!(arrowhead_poly(ArrowHead::Triangle, (10.0, 0.0), (1.0, 0.0), 12.0).len() == 3);
    }

    #[test]
    fn connection_sites_match_ecma376() {
        let count = |name: &str| connection_sites_for(name, &[]).len();
        // Rectangles and most flowchart shapes: four sites.
        for name in ["rect", "roundRect", "flowChartProcess", "flowChartDecision", "diamond", "homePlate", "trapezoid"] {
            assert_eq!(count(name), 4, "{name}");
        }
        // Circle-like: eight, in spec order (top, upper-left, left, ...).
        for name in ["ellipse", "donut", "flowChartConnector", "flowChartSummingJunction", "flowChartOr"] {
            assert_eq!(count(name), 8, "{name}");
        }
        let ellipse = connection_sites_for("ellipse", &[]);
        assert_eq!(ellipse[0].pos, (0.5, 0.0));
        assert!(ellipse[1].pos.0 < 0.2 && ellipse[1].pos.1 < 0.2, "upper-left second: {ellipse:?}");
        assert_eq!(ellipse[2].pos, (0.0, 0.5));
        assert_eq!(ellipse[6].pos, (1.0, 0.5));
        // Flowchart exceptions.
        assert_eq!(count("flowChartCollate"), 3);
        assert_eq!(count("flowChartInputOutput"), 6);
        assert_eq!(count("flowChartMagneticDisk"), 5);
        assert_eq!(count("flowChartMagneticDrum"), 5);
        // Hexagon: six vertices only, right vertex first; no top/bottom
        // edge midpoints, so idx 6+ names no site.
        assert_eq!(count("hexagon"), 6);
        let hex = connection_sites_for("hexagon", &[]);
        assert_eq!(hex[0].pos, (1.0, 0.5), "right vertex");
        assert_eq!(hex[1].pos, (0.75, 1.0), "right-bottom vertex");
        assert_eq!(hex[3].pos, (0.0, 0.5), "left vertex");
        assert_eq!(hex[5].pos, (0.75, 0.0), "right-top vertex");
        assert_eq!(count("triangle"), 6);
        assert_eq!(count("pentagon"), 6);
        assert_eq!(count("octagon"), 8);
        assert_eq!(count("parallelogram"), 6);
        // Funnel none; gears one per tooth, on the tooth tips.
        assert_eq!(count("funnel"), 0);
        assert_eq!(count("gear6"), 6);
        assert_eq!(count("gear9"), 9);
        let gear = connection_sites_for("gear6", &[]);
        assert!(gear[0].pos.0 > 0.9 && gear[0].pos.1 < 0.3, "right-upper tooth: {gear:?}");
        assert!(gear[3].pos.0 < 0.1, "mirrored left tooth: {gear:?}");
        assert!((gear[5].pos.0 - 0.5).abs() < 0.01 && gear[5].pos.1 < 0.05, "top tooth: {gear:?}");
        // Callouts: wedge/cloud five including the tip below the box,
        // oval eight with no left midpoint, line callouts four.
        assert_eq!(count("wedgeRectCallout"), 5);
        assert_eq!(count("wedgeRoundRectCallout"), 5);
        assert_eq!(count("cloudCallout"), 5);
        assert_eq!(count("wedgeEllipseCallout"), 8);
        let wedge = connection_sites_for("wedgeRectCallout", &[]);
        assert!(wedge[4].pos.1 > 1.0, "tip outside the box: {wedge:?}");
        let oval = connection_sites_for("wedgeEllipseCallout", &[]);
        assert!(oval.iter().all(|s| s.pos != (0.0, 0.5)), "no left midpoint: {oval:?}");
        for name in ["borderCallout1", "accentCallout2", "accentBorderCallout3"] {
            assert_eq!(count(name), 4, "{name}");
        }
        // Stars per spec (24/32-point have four), every catalog preset
        // has a site list except the funnel.
        assert_eq!(count("star5"), 5);
        assert_eq!(count("star8"), 8);
        assert_eq!(count("star24"), 4);
        for p in PRESETS {
            let sites = connection_sites_for(p.name, &[]);
            assert_eq!(sites.is_empty(), p.name == "funnel", "{}", p.name);
            assert!(sites.iter().all(|s| s.pos.0.is_finite() && s.pos.1.is_finite()), "{}", p.name);
        }
        // Rect order is top, left, bottom, right.
        let rect = connection_sites_for("rect", &[]);
        assert_eq!(rect[0].pos, (0.5, 0.0));
        assert_eq!(rect[1].pos, (0.0, 0.5));
        assert_eq!(rect[2].pos, (0.5, 1.0));
        assert_eq!(rect[3].pos, (1.0, 0.5));
        // Callout tip follows centre-relative adjustments; a wide
        // left-right arrow separates its head sites.
        let tip = connection_sites_for("wedgeRectCallout", &[0.25, -0.75]);
        assert_eq!(tip[4].pos, (0.75, -0.25));
        let wide = connection_sites_aspect("leftRightArrow", &[], 2.0);
        assert!(wide[2].pos.0 < wide[1].pos.0, "head sites apart: {wide:?}");
    }

    #[test]
    fn catalog_names_are_valid_st_shape_types() {
        // ECMA-376 ST_ShapeType enumeration (187 values). A catalog name
        // outside it (flowChartCard for flowChartPunchedCard) makes Excel
        // repair the drawing.
        const ST: &[&str] = &[
            "line",
            "lineInv",
            "triangle",
            "rtTriangle",
            "rect",
            "diamond",
            "parallelogram",
            "trapezoid",
            "nonIsoscelesTrapezoid",
            "pentagon",
            "hexagon",
            "heptagon",
            "octagon",
            "decagon",
            "dodecagon",
            "star4",
            "star5",
            "star6",
            "star7",
            "star8",
            "star10",
            "star12",
            "star16",
            "star24",
            "star32",
            "roundRect",
            "round1Rect",
            "round2SameRect",
            "round2DiagRect",
            "snipRoundRect",
            "snip1Rect",
            "snip2SameRect",
            "snip2DiagRect",
            "plaque",
            "ellipse",
            "teardrop",
            "homePlate",
            "chevron",
            "pieWedge",
            "pie",
            "blockArc",
            "donut",
            "noSmoking",
            "rightArrow",
            "leftArrow",
            "upArrow",
            "downArrow",
            "stripedRightArrow",
            "notchedRightArrow",
            "bentUpArrow",
            "leftRightArrow",
            "upDownArrow",
            "leftUpArrow",
            "leftRightUpArrow",
            "quadArrow",
            "leftArrowCallout",
            "rightArrowCallout",
            "upArrowCallout",
            "downArrowCallout",
            "leftRightArrowCallout",
            "upDownArrowCallout",
            "quadArrowCallout",
            "bentArrow",
            "uturnArrow",
            "circularArrow",
            "leftCircularArrow",
            "leftRightCircularArrow",
            "curvedRightArrow",
            "curvedLeftArrow",
            "curvedUpArrow",
            "curvedDownArrow",
            "swooshArrow",
            "cube",
            "can",
            "lightningBolt",
            "heart",
            "sun",
            "moon",
            "smileyFace",
            "irregularSeal1",
            "irregularSeal2",
            "foldedCorner",
            "bevel",
            "frame",
            "halfFrame",
            "corner",
            "diagStripe",
            "chord",
            "arc",
            "leftBracket",
            "rightBracket",
            "leftBrace",
            "rightBrace",
            "bracketPair",
            "bracePair",
            "straightConnector1",
            "bentConnector2",
            "bentConnector3",
            "bentConnector4",
            "bentConnector5",
            "curvedConnector2",
            "curvedConnector3",
            "curvedConnector4",
            "curvedConnector5",
            "callout1",
            "callout2",
            "callout3",
            "accentCallout1",
            "accentCallout2",
            "accentCallout3",
            "borderCallout1",
            "borderCallout2",
            "borderCallout3",
            "accentBorderCallout1",
            "accentBorderCallout2",
            "accentBorderCallout3",
            "wedgeRectCallout",
            "wedgeRoundRectCallout",
            "wedgeEllipseCallout",
            "cloudCallout",
            "cloud",
            "ribbon",
            "ribbon2",
            "ellipseRibbon",
            "ellipseRibbon2",
            "leftRightRibbon",
            "verticalScroll",
            "horizontalScroll",
            "wave",
            "doubleWave",
            "plus",
            "flowChartProcess",
            "flowChartDecision",
            "flowChartInputOutput",
            "flowChartPredefinedProcess",
            "flowChartInternalStorage",
            "flowChartDocument",
            "flowChartMultidocument",
            "flowChartTerminator",
            "flowChartPreparation",
            "flowChartManualInput",
            "flowChartManualOperation",
            "flowChartConnector",
            "flowChartPunchedCard",
            "flowChartPunchedTape",
            "flowChartSummingJunction",
            "flowChartOr",
            "flowChartCollate",
            "flowChartSort",
            "flowChartExtract",
            "flowChartMerge",
            "flowChartOfflineStorage",
            "flowChartOnlineStorage",
            "flowChartMagneticTape",
            "flowChartMagneticDisk",
            "flowChartMagneticDrum",
            "flowChartDisplay",
            "flowChartDelay",
            "flowChartAlternateProcess",
            "flowChartOffpageConnector",
            "actionButtonBlank",
            "actionButtonHome",
            "actionButtonHelp",
            "actionButtonInformation",
            "actionButtonForwardNext",
            "actionButtonBackPrevious",
            "actionButtonEnd",
            "actionButtonBeginning",
            "actionButtonReturn",
            "actionButtonDocument",
            "actionButtonSound",
            "actionButtonMovie",
            "gear6",
            "gear9",
            "funnel",
            "mathPlus",
            "mathMinus",
            "mathMultiply",
            "mathDivide",
            "mathEqual",
            "mathNotEqual",
            "cornerTabs",
            "squareTabs",
            "plaqueTabs",
            "chartX",
            "chartStar",
            "chartPlus",
        ];
        assert_eq!(PRESETS.len(), 129);
        for p in PRESETS {
            assert!(ST.contains(&p.name), "invalid ST_ShapeType: {}", p.name);
        }
    }

    #[test]
    fn ribbon_and_callout_geometry_have_internal_lines() {
        // Ribbon carries fold lines beyond the outline; the wedge
        // callout body fills the box with the tip outside it.
        assert!(preset_subpaths("ribbon", &[]).unwrap().len() >= 3);
        assert!(preset_subpaths("ellipseRibbon", &[]).unwrap().len() >= 3);
        assert!(preset_subpaths("verticalScroll", &[]).unwrap().len() >= 3);
        let wedge = preset_subpaths("wedgeRectCallout", &[]).unwrap();
        assert!(wedge.iter().flatten().any(|q| q.1 > 1.0), "tip below box: {wedge:?}");
        assert!(subpaths_contain(&wedge, (0.5, 0.5)));
        let cloud = preset_subpaths("cloudCallout", &[]).unwrap();
        assert!(cloud.len() >= 4, "cloud plus bubbles: {}", cloud.len());
        // Oval callout wedge base sits on the ellipse, not below it.
        let oval = preset_subpaths("wedgeEllipseCallout", &[]).unwrap();
        let tip_tri = &oval[1];
        assert!(tip_tri[0].1 < 1.0 && tip_tri[1].1 < 1.0, "wedge base on ellipse: {tip_tri:?}");
        assert!(tip_tri[2].1 > 1.0, "tip below box");
        // Block arc is the upper half annulus; swoosh is a thin band.
        let ba = preset_subpaths("blockArc", &[]).unwrap();
        assert!(subpaths_contain(&ba, (0.5, 0.12)) && !subpaths_contain(&ba, (0.5, 0.88)), "blockArc top only");
        assert!(!subpaths_contain(&ba, (0.5, 0.5)), "blockArc hollow centre");
        let sw = preset_subpaths("swooshArrow", &[]).unwrap();
        assert!(!subpaths_contain(&sw, (0.35, 0.45)), "swoosh band thin above");
        assert!(subpaths_contain(&sw, (0.55, 0.62)), "swoosh band body");
    }

    #[test]
    fn opposing_sides_crank_at_the_gap_midpoint_and_close_gaps_go_around() {
        // S -> N, gap 140 (>= 2 stubs): middle segment at the midpoint.
        let r = connector_route_full(RouteSpec {
            kind: ConnectorKind::Elbow,
            s: (160.0, 100.0),
            e: (300.0, 240.0),
            sd: (0.0, 1.0),
            ed: (0.0, -1.0),
            bend: None,
            waypoints: &[],
            bounds: [Some((100.0, 40.0, 120.0, 60.0)), Some((240.0, 240.0, 120.0, 60.0))],
        });
        assert_eq!(r, vec![(160.0, 100.0), (160.0, 170.0), (300.0, 170.0), (300.0, 240.0)]);
        // Gap 20 (< 2 stubs) with the boxes overlapping sideways: the
        // route goes around a side instead of cranking between them, and
        // stays within five segments.
        let r = connector_route_full(RouteSpec {
            kind: ConnectorKind::Elbow,
            s: (160.0, 100.0),
            e: (220.0, 120.0),
            sd: (0.0, 1.0),
            ed: (0.0, -1.0),
            bend: None,
            waypoints: &[],
            bounds: [Some((100.0, 40.0, 120.0, 60.0)), Some((160.0, 120.0, 120.0, 60.0))],
        });
        assert!(r.len() - 1 <= MAX_CONNECTOR_SEGMENTS, "{r:?}");
        for w in r.windows(2) {
            assert!(!segment_crosses_box(w[0], w[1], (100.0, 40.0, 120.0, 60.0)), "{r:?}");
            assert!(!segment_crosses_box(w[0], w[1], (160.0, 120.0, 120.0, 60.0)), "{r:?}");
        }
        // Aligned facing sides: one straight segment.
        let r = connector_route(ConnectorKind::Elbow, (160.0, 100.0), (160.0, 240.0), (0.0, 1.0), (0.0, -1.0), None);
        assert_eq!(r.len(), 2, "{r:?}");
    }

    #[test]
    fn automatic_routes_never_exceed_five_segments() {
        // Every side pair between two boxes in a few relative positions,
        // including back-to-back loops and same-side U routes.
        let a = (100.0, 100.0, 120.0, 60.0);
        for b in [(100.0, 300.0, 120.0, 60.0), (300.0, 300.0, 120.0, 60.0), (100.0, 40.0, 120.0, 60.0), (260.0, 110.0, 120.0, 60.0)] {
            for si in 0..4u8 {
                for ei in 0..4u8 {
                    let site = |bx: (f32, f32, f32, f32), idx: u8| {
                        let (fx, fy) = connection_sites_for("rect", &[])[idx as usize].pos;
                        (bx.0 + fx * bx.2, bx.1 + fy * bx.3)
                    };
                    let r = connector_route_full(RouteSpec {
                        kind: ConnectorKind::Elbow,
                        s: site(a, si),
                        e: site(b, ei),
                        sd: site_dir_for("rect", &[], si),
                        ed: site_dir_for("rect", &[], ei),
                        bend: None,
                        waypoints: &[],
                        bounds: [Some(a), Some(b)],
                    });
                    assert!(r.len() - 1 <= MAX_CONNECTOR_SEGMENTS, "{si}->{ei} {b:?} {r:?}");
                }
            }
        }
        // Merging a legacy over-long route keeps the endpoints.
        let long: Vec<Pt> = (0..9).map(|i| (i as f32 * 20.0, if i % 2 == 0 { 0.0 } else { 40.0 })).collect();
        let capped = cap_route_points(&long, MAX_CONNECTOR_SEGMENTS + 1);
        assert_eq!(capped.len(), MAX_CONNECTOR_SEGMENTS + 1);
        assert_eq!(capped.first(), long.first());
        assert_eq!(capped.last(), long.last());
    }

    #[test]
    fn curved_smooths_the_skeleton_and_cuts_inside_bends() {
        // Skeleton bends are control points: the curve does not pass
        // through a manual bend, and leaves perpendicular to the side.
        fn spec<'a>(waypoints: &'a [Pt]) -> RouteSpec<'a> {
            RouteSpec {
                kind: ConnectorKind::Curved,
                s: (160.0, 100.0),
                e: (300.0, 240.0),
                sd: (0.0, 1.0),
                ed: (0.0, -1.0),
                bend: None,
                waypoints,
                bounds: [None, None],
            }
        }
        let bend = (160.0, 170.0);
        let bends = [bend, (300.0, 170.0)];
        let r = connector_route_full(spec(&bends));
        assert_eq!(r.first(), Some(&(160.0, 100.0)));
        assert_eq!(r.last(), Some(&(300.0, 240.0)));
        assert!(r.iter().all(|q| (q.0 - bend.0).abs() > 1.0 || (q.1 - bend.1).abs() > 1.0), "curve cuts inside the bend: {r:?}");
        // First sampled step heads down (perpendicular to the bottom side).
        assert!(r[1].1 - r[0].1 > 4.0 * (r[1].0 - r[0].0).abs(), "{r:?}");
        // Automatic curved shares the elbow skeleton (midpoint crank).
        let skel = connector_skeleton(RouteSpec { kind: ConnectorKind::Curved, ..spec(&[]) });
        assert_eq!(skel, vec![(160.0, 100.0), (160.0, 170.0), (300.0, 170.0), (300.0, 240.0)]);
        // Straight connectors never gain bends.
        let r = connector_route_full(RouteSpec {
            kind: ConnectorKind::Straight,
            s: (0.0, 0.0),
            e: (100.0, 50.0),
            sd: (1.0, 0.0),
            ed: (-1.0, 0.0),
            bend: None,
            waypoints: &[(50.0, 90.0)],
            bounds: [None, None],
        });
        assert_eq!(r, vec![(0.0, 0.0), (100.0, 50.0)]);
    }

    #[test]
    fn fill_coverage_matches_even_odd_for_every_preset() {
        // Triangulated fill area vs sampled even-odd area. Overlapping
        // filled subpaths (multidocument stack, mathNotEqual slash)
        // double-fill in the same colour, so their triangle area is
        // legitimately larger; everything else must match, which is
        // what catches line subpaths acting as holes (ribbon, cube,
        // callouts) and self-intersecting outlines (cloud, arrows).
        let area = |p: &[Pt]| (0..p.len()).map(|i| p[i].0 * p[(i + 1) % p.len()].1 - p[(i + 1) % p.len()].0 * p[i].1).sum::<f32>().abs() / 2.0;
        for p in PRESETS {
            let subs = preset_subpaths(p.name, &[]).unwrap();
            let (pts, tris) = triangulate_subpaths(&subs);
            let tri_area: f32 = tris.iter().map(|t| area(&[pts[t[0]], pts[t[1]], pts[t[2]]])).sum();
            let n = 120;
            let mut inside = 0;
            for i in 0..n {
                for j in 0..n {
                    if subpaths_contain(&subs, ((i as f32 + 0.5) / n as f32, (j as f32 + 0.5) / n as f32)) {
                        inside += 1;
                    }
                }
            }
            let sampled = inside as f32 / (n * n) as f32;
            let overlap_ok = matches!(p.name, "flowChartMultidocument" | "mathNotEqual");
            assert!(tri_area >= sampled - 0.04, "{} fill missing: tri {tri_area:.3} sampled {sampled:.3}", p.name);
            assert!(overlap_ok || tri_area <= sampled + 0.04, "{} fill spills: tri {tri_area:.3} sampled {sampled:.3}", p.name);
        }
        // The shapes Toyohide saw inverted fill their centres.
        for name in ["ribbon", "ribbon2", "cube", "bevel", "cloud"] {
            let subs = preset_subpaths(name, &[]).unwrap();
            assert!(subpaths_contain(&subs, (0.5, 0.5)), "{name} centre not filled");
        }
        // Line callouts are outline-only: centre is not filled.
        for name in ["borderCallout1", "accentCallout2", "accentBorderCallout3"] {
            let subs = preset_subpaths(name, &[]).unwrap();
            assert!(!subpaths_contain(&subs, (0.5, 0.5)), "{name} centre filled");
        }
    }

    #[test]
    fn audited_arrow_and_storage_geometry_matches_excel() {
        // Shapes Toyohide compared against Excel 2027-01-02: curved and
        // bent arrows, quad arrow, circular/swoosh arrows, stored data,
        // magnetic disk/drum, can and gears.
        let area = |p: &[Pt]| (0..p.len()).map(|i| p[i].0 * p[(i + 1) % p.len()].1 - p[(i + 1) % p.len()].0 * p[i].1).sum::<f32>().abs() / 2.0;
        let names = [
            "can",
            "flowChartMagneticDisk",
            "flowChartMagneticDrum",
            "flowChartOnlineStorage",
            "gear6",
            "gear9",
            "quadArrow",
            "bentArrow",
            "bentUpArrow",
            "curvedRightArrow",
            "curvedLeftArrow",
            "curvedUpArrow",
            "curvedDownArrow",
            "circularArrow",
            "leftRightCircularArrow",
            "swooshArrow",
        ];
        for name in names {
            for aspect in [1.0, 2.0, 0.5] {
                let subs = preset_subpaths_aspect(name, &[], aspect).unwrap();
                assert!(
                    subs.iter().flatten().all(|q| (-0.001..=1.001).contains(&q.0) && (-0.001..=1.001).contains(&q.1)),
                    "{name} aspect {aspect} outside unit box"
                );
                // Triangulated fill area equals the outline area (line
                // slivers excluded): no white holes, no spill, at any
                // aspect. This is the quadArrow diamond-with-holes check.
                let (pts, tris) = triangulate_subpaths(&subs);
                let tri_area: f32 = tris.iter().map(|t| area(&[pts[t[0]], pts[t[1]], pts[t[2]]])).sum();
                let poly_area: f32 = subs.iter().filter(|s| !is_line_subpath(s)).map(|s| area(s)).sum();
                assert!((tri_area - poly_area).abs() < 0.005, "{name} aspect {aspect}: fill {tri_area:.4} vs outline {poly_area:.4}");
            }
            // Connection sites lie on the drawn outline, except the
            // spec's guide sites that sit on a centreline or at a guide
            // corner (curved-arrow tail, circular-arrow band
            // centreline): those keep their spec
            // position because the index is what interchange stores.
            let subs = preset_subpaths(name, &[]).unwrap();
            let dist_to_outline = |q: Pt| {
                let mut best = f32::INFINITY;
                for s in &subs {
                    for i in 0..s.len() {
                        let (a, b) = (s[i], s[(i + 1) % s.len()]);
                        let d = (b.0 - a.0, b.1 - a.1);
                        let l2 = d.0 * d.0 + d.1 * d.1;
                        let t = if l2 == 0.0 { 0.0 } else { (((q.0 - a.0) * d.0 + (q.1 - a.1) * d.1) / l2).clamp(0.0, 1.0) };
                        best = best.min(((q.0 - a.0 - d.0 * t).powi(2) + (q.1 - a.1 - d.1 * t).powi(2)).sqrt());
                    }
                }
                best
            };
            let guide_sites: &[usize] = match name {
                "circularArrow" => &[0, 2],
                "leftRightCircularArrow" => &[0, 3],
                "curvedRightArrow" => &[4],
                "curvedLeftArrow" => &[0],
                "curvedUpArrow" => &[2],
                "curvedDownArrow" => &[1],
                _ => &[],
            };
            for (i, site) in connection_sites_for(name, &[]).iter().enumerate() {
                if guide_sites.contains(&i) {
                    continue;
                }
                assert!(dist_to_outline(site.pos) < 0.01, "{name} site {i} at {:?} off outline by {:.3}", site.pos, dist_to_outline(site.pos));
            }
        }
        // Quad arrow: 24 vertices (the NW inner corner was missing,
        // cutting that quadrant diagonally), spec proportions, and at
        // aspect 2 the horizontal head length halves in width fraction
        // (0.225 of the short side) while its height stays 0.225.
        let quad = preset_subpaths("quadArrow", &[]).unwrap();
        assert_eq!(quad[0].len(), 24);
        assert!(subpaths_contain(&quad, (0.5, 0.5)) && subpaths_contain(&quad, (0.39, 0.39)));
        assert!(!subpaths_contain(&quad, (0.25, 0.25)), "concave quadrant empty");
        let wide = preset_subpaths_aspect("quadArrow", &[], 2.0).unwrap();
        let head_base_x = wide[0].iter().map(|q| q.0).filter(|&x| x > 0.5 && x < 1.0).fold(0.0_f32, f32::max);
        assert!((head_base_x - (1.0 - 0.225 / 2.0)).abs() < 0.001, "wide head base {head_base_x}");
        // Gears are solid: one subpath, centre filled.
        for name in ["gear6", "gear9"] {
            let subs = preset_subpaths(name, &[]).unwrap();
            assert_eq!(subs.len(), 1, "{name} has a hole subpath");
            assert!(subpaths_contain(&subs, (0.5, 0.5)), "{name} centre empty");
        }
        // Stored data: left convex, right concave.
        let stored = preset_subpaths("flowChartOnlineStorage", &[]).unwrap();
        assert!(subpaths_contain(&stored, (0.05, 0.5)) && subpaths_contain(&stored, (0.85, 0.1)));
        assert!(!subpaths_contain(&stored, (0.95, 0.5)), "right side must indent");
        // Magnetic drum is a horizontal cylinder, disk a vertical can:
        // the drum's left face bulges at mid-height only.
        let drum = preset_subpaths("flowChartMagneticDrum", &[]).unwrap();
        assert!(subpaths_contain(&drum, (0.02, 0.5)) && !subpaths_contain(&drum, (0.02, 0.05)));
        let disk = preset_subpaths("flowChartMagneticDisk", &[]).unwrap();
        assert!(subpaths_contain(&disk, (0.5, 0.05)) && !subpaths_contain(&disk, (0.05, 0.05)));
        // Curved right arrow head at the lower right pointing right;
        // bent-up head base at y = 0.25; swoosh tip at (1, 0.2).
        let curved = preset_subpaths("curvedRightArrow", &[]).unwrap();
        assert!(curved[0].iter().any(|q| (q.0 - 1.0).abs() < 0.001 && (q.1 - 0.74008).abs() < 0.001), "curved tip");
        assert!(subpaths_contain(&curved, (0.05, 0.4375)), "band on the left");
        assert!(!subpaths_contain(&curved, (0.5, 0.4375)), "band centre hollow");
        let bent = preset_subpaths("bentArrow", &[]).unwrap();
        assert!(bent[0].contains(&(1.0, 0.25)) && bent[0].contains(&(0.75, 0.0)), "bent head points right: {:?}", bent[0]);
        let bent_up = preset_subpaths("bentUpArrow", &[]).unwrap();
        assert!(bent_up[0].contains(&(0.5, 0.25)) && bent_up[0].contains(&(1.0, 0.25)), "bent-up head base: {:?}", bent_up[0]);
        let swoosh = preset_subpaths("swooshArrow", &[]).unwrap();
        assert!(swoosh[0].contains(&(1.0, 0.2)), "swoosh tip");
    }

    #[test]
    fn route_stays_on_sheet_at_top_and_left_edges() {
        // Hexagon against the top edge, connector leaving its top site
        // for a shape below: no route point above the sheet.
        let a = (200.0, 0.0, 140.0, 80.0);
        let b = (60.0, 300.0, 140.0, 80.0);
        for kind in [ConnectorKind::Elbow, ConnectorKind::Curved] {
            let r = connector_route_full(RouteSpec {
                kind,
                s: (270.0, 0.0),
                e: (130.0, 300.0),
                sd: (0.0, -1.0),
                ed: (0.0, -1.0),
                bend: None,
                waypoints: &[],
                bounds: [Some(a), Some(b)],
            });
            assert!(r.iter().all(|q| q.0 >= 0.0 && q.1 >= 0.0), "{kind:?} route off sheet: {r:?}");
        }
        // Adapted route pushed above the sheet is rejected, not squashed.
        let prev = vec![(270.0, 40.0), (270.0, 10.0), (130.0, 10.0), (130.0, 300.0)];
        let adapted = adapt_elbow_route(&prev, (270.0, 0.0), (130.0, 300.0), (0.0, -1.0), (0.0, -1.0), &[Some(a), Some(b)], false);
        if let Some(r) = adapted {
            assert!(r.iter().all(|q| q.0 >= 0.0 && q.1 >= 0.0), "adapted off sheet: {r:?}");
        }
    }

    #[test]
    fn unknown_preset_is_none() {
        assert!(preset_subpaths("noSuchShape", &[]).is_none());
    }
}
