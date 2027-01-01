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
    ("Flowchart", "flowChartCard", "Card"),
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
            let h = a(0, 0.2);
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
            let t = a(0, 0.25).clamp(0.01, 0.9);
            one(poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (1.0 - t, 1.0), (1.0 - t, t), (0.0, t)]))
        }
        "corner" => {
            let t = a(0, 0.5).clamp(0.05, 0.95);
            one(poly(&[(0.0, 0.0), (t, 0.0), (t, 1.0 - t), (1.0, 1.0 - t), (1.0, 1.0), (0.0, 1.0)]))
        }
        "diagStripe" => {
            let t = a(0, 0.5).clamp(0.05, 0.95);
            one(poly(&[(0.0, 1.0 - t), (1.0 - t, 0.0), (1.0, 0.0), (1.0, t), (t, 1.0), (0.0, 1.0)]))
        }
        "plus" | "mathPlus" => {
            let t = a(0, 0.25).clamp(0.02, 0.49);
            let (l, r) = (0.5 - t, 0.5 + t);
            one(poly(&[(l, 0.0), (r, 0.0), (r, l), (1.0, l), (1.0, r), (r, r), (r, 1.0), (l, 1.0), (l, r), (0.0, r), (0.0, l), (l, l)]))
        }
        "mathMinus" => one(poly(&[(0.0, 0.375), (1.0, 0.375), (1.0, 0.625), (0.0, 0.625)])),
        "mathMultiply" => {
            let p = preset_subpaths("plus", &[0.18])?.into_iter().next()?;
            one(map(&p, |(x, y)| {
                let (dx, dy) = (x - 0.5, y - 0.5);
                let c = std::f32::consts::FRAC_1_SQRT_2;
                (0.5 + (dx - dy) * c * 1.04, 0.5 + (dx + dy) * c * 1.04)
            }))
        }
        "mathDivide" => {
            Some(vec![ellipse(0.5, 0.18, 0.13, 0.13), poly(&[(0.0, 0.42), (1.0, 0.42), (1.0, 0.58), (0.0, 0.58)]), ellipse(0.5, 0.82, 0.13, 0.13)])
        }
        "mathEqual" => {
            Some(vec![poly(&[(0.0, 0.28), (1.0, 0.28), (1.0, 0.44), (0.0, 0.44)]), poly(&[(0.0, 0.56), (1.0, 0.56), (1.0, 0.72), (0.0, 0.72)])])
        }
        "mathNotEqual" => {
            let mut v = preset_subpaths("mathEqual", &[])?;
            v.push(poly(&[(0.62, 0.0), (0.82, 0.0), (0.38, 1.0), (0.18, 1.0)]));
            Some(v)
        }
        "moon" => {
            let outer = arc(0.5, 0.5, 0.5, 0.5, std::f32::consts::FRAC_PI_2, 1.5 * std::f32::consts::PI, 32);
            one(join(outer, arc(0.72, 0.5, 0.42, 0.5, 1.5 * std::f32::consts::PI, 0.5 * std::f32::consts::PI, 32)))
        }
        "sun" => {
            let mut v = vec![ellipse(0.5, 0.5, 0.3, 0.3)];
            for i in 0..8 {
                let a0 = i as f32 * std::f32::consts::FRAC_PI_4;
                let tip = (0.5 + 0.5 * a0.cos(), 0.5 + 0.5 * a0.sin());
                let b = |d: f32| (0.5 + 0.3 * (a0 + d).cos(), 0.5 + 0.3 * (a0 + d).sin());
                v.push(poly(&[b(-0.32), tip, b(0.32)]));
            }
            Some(v)
        }
        "cloud" | "cloudCallout" => {
            let bumps = [(0.30, 0.62, 0.24), (0.48, 0.40, 0.27), (0.68, 0.48, 0.24), (0.76, 0.68, 0.20), (0.55, 0.74, 0.24), (0.34, 0.76, 0.20)];
            let mut p = Vec::new();
            for (i, &(cx, cy, r)) in bumps.iter().enumerate() {
                let a0 = std::f32::consts::PI * (0.9 - i as f32 * 0.33);
                p = join(p, arc(cx, cy, r, r * 0.85, a0, a0 - std::f32::consts::PI * 0.75, 10));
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
        "lightningBolt" => one(poly(&[(0.55, 0.0), (0.15, 0.55), (0.42, 0.55), (0.30, 1.0), (0.85, 0.42), (0.55, 0.42), (0.78, 0.0)])),
        "foldedCorner" => {
            let f = a(0, 0.25).clamp(0.02, 0.9);
            Some(vec![poly(&[(0.0, 0.0), (1.0 - f, 0.0), (1.0, f), (1.0, 1.0), (0.0, 1.0)]), poly(&[(1.0 - f, 0.0), (1.0 - f, f), (1.0, f)])])
        }
        "bevel" => {
            let t = a(0, 0.125).clamp(0.01, 0.49);
            Some(vec![poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), poly(&[(t, t), (1.0 - t, t), (1.0 - t, 1.0 - t), (t, 1.0 - t)])])
        }
        "cube" => {
            let d = a(0, 0.25).clamp(0.02, 0.8);
            Some(vec![
                poly(&[(0.0, d), (1.0 - d, d), (1.0 - d, 1.0), (0.0, 1.0)]),
                poly(&[(0.0, d), (d, 0.0), (1.0, 0.0), (1.0 - d, d)]),
                poly(&[(1.0 - d, d), (1.0, 0.0), (1.0, 1.0 - d), (1.0 - d, 1.0)]),
            ])
        }
        "can" | "flowChartMagneticDrum" => {
            let ry = a(0, 0.25).clamp(0.02, 0.49) / 2.0;
            let mut p = arc(0.5, ry, 0.5, ry, std::f32::consts::PI, std::f32::consts::TAU, 24);
            p.push((1.0, 1.0 - ry));
            p = join(p, arc(0.5, 1.0 - ry, 0.5, ry, 0.0, std::f32::consts::PI, 24));
            Some(vec![p, ellipse(0.5, ry, 0.5, ry)])
        }
        "arc" => {
            let t = 0.25;
            let mut p = arc(0.5, 0.5, 0.5, 0.5, -std::f32::consts::FRAC_PI_2, std::f32::consts::PI, 36);
            p = join(p, arc(0.5, 0.5, 0.5 - t, 0.5 - t, std::f32::consts::PI, -std::f32::consts::FRAC_PI_2, 36));
            one(p)
        }
        "blockArc" => {
            let t = a(0, 0.25).clamp(0.02, 0.49);
            let mut p = arc(0.5, 0.5, 0.5, 0.5, -std::f32::consts::FRAC_PI_2, std::f32::consts::PI * 0.75, 40);
            p = join(p, arc(0.5, 0.5, 0.5 - t, 0.5 - t, std::f32::consts::PI * 0.75, -std::f32::consts::FRAC_PI_2, 40));
            one(p)
        }
        "chord" => {
            let mut p = arc(0.5, 0.5, 0.5, 0.5, -0.6, std::f32::consts::PI + 0.6, 40);
            p.push(p[0]);
            one(p)
        }
        "pie" => {
            let mut p = vec![(0.5, 0.5)];
            p.extend(arc(0.5, 0.5, 0.5, 0.5, -std::f32::consts::FRAC_PI_2, std::f32::consts::PI * 0.75, 40));
            one(p)
        }
        "teardrop" => {
            let p = cubic((0.5, 0.0), (0.95, 0.35), (1.0, 0.65), (0.85, 0.85), 20);
            let p = join(p, arc(0.5, 0.62, 0.42, 0.38, 0.6, std::f32::consts::PI + 0.9, 24));
            one(join(p, quad((0.08, 0.45), (0.15, 0.15), (0.5, 0.0), 12)))
        }
        "plaque" => {
            let r = a(0, 0.25).clamp(0.02, 0.49);
            let mut p = Vec::new();
            for (cx, cy, a0) in [
                (r, r, std::f32::consts::PI),
                (1.0 - r, r, 1.5 * std::f32::consts::PI),
                (1.0 - r, 1.0 - r, 0.0),
                (r, 1.0 - r, std::f32::consts::FRAC_PI_2),
            ] {
                // Concave corner: arc bulging into the box.
                p = join(p, arc(cx, cy, r, r, a0, a0 + std::f32::consts::FRAC_PI_2, 10));
            }
            one(p)
        }
        "funnel" => one(poly(&[(0.0, 0.0), (1.0, 0.0), (0.62, 0.55), (0.62, 1.0), (0.38, 1.0), (0.38, 0.55)])),
        "gear6" | "gear9" => {
            let n = if name == "gear6" { 6 } else { 9 };
            let mut p = Vec::new();
            for i in 0..n {
                let a0 = i as f32 * std::f32::consts::TAU / n as f32;
                let w = std::f32::consts::TAU / n as f32;
                for (da, r) in [(0.0, 0.38), (0.18 * w, 0.38), (0.30 * w, 0.5), (0.62 * w, 0.5), (0.74 * w, 0.38)] {
                    p.push((0.5 + r * (a0 + da).cos(), 0.5 + r * (a0 + da).sin()));
                }
            }
            Some(vec![p, ellipse(0.5, 0.5, 0.18, 0.18)])
        }
        "round1Rect" | "round2SameRect" | "round2DiagRect" | "snip1Rect" | "snip2SameRect" | "snip2DiagRect" | "snipRoundRect" => {
            let r = a(0, 0.16667).clamp(0.0, 0.5);
            let round = |cx: f32, cy: f32, a0: f32| arc(cx, cy, r, r, a0, a0 + std::f32::consts::FRAC_PI_2, 8);
            let snip = |x: f32, y: f32| vec![(x, y)];
            // Corners in order: top-right, bottom-right, bottom-left, top-left.
            let corners: [bool; 4] = match name {
                "round1Rect" | "snip1Rect" | "snipRoundRect" => [true, false, false, false],
                "round2SameRect" | "snip2SameRect" => [true, false, false, true],
                _ => [true, false, true, false],
            };
            let is_round = name.starts_with("round") || name == "snipRoundRect";
            let mut p = poly(&[(0.0, 0.0)]);
            let starts = [(1.0 - r, 0.0), (1.0, 1.0 - r), (r, 1.0), (0.0, r)];
            for i in 0..4 {
                if corners[i] && (is_round && !(name == "snipRoundRect" && i == 0)) {
                    let (cx, cy, a0) = [
                        (1.0 - r, r, -std::f32::consts::FRAC_PI_2),
                        (1.0 - r, 1.0 - r, 0.0),
                        (r, 1.0 - r, std::f32::consts::FRAC_PI_2),
                        (r, r, std::f32::consts::PI),
                    ][i];
                    p = join(p, round(cx, cy, a0));
                } else if corners[i] {
                    p = join(p, snip(starts[i].0, starts[i].1));
                    let (x, y) = [(1.0, r), (1.0 - r, 1.0), (0.0, 1.0 - r), (r, 0.0)][i];
                    p.push((x, y));
                } else {
                    let (x, y) = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)][i];
                    p.push((x, y));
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
        "flowChartCard" => {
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
        "flowChartOnlineStorage" => {
            let mut p = poly(&[(0.0, 0.0), (0.82, 0.0)]);
            p = join(p, arc(0.82, 0.5, 0.18, 0.5, -std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2, 20));
            p.push((0.0, 1.0));
            p = join(p, arc(0.18, 0.5, 0.18, 0.5, std::f32::consts::FRAC_PI_2, 1.5 * std::f32::consts::PI, 20));
            one(p)
        }
        "flowChartDelay" => {
            let mut p = poly(&[(0.0, 0.0), (0.5, 0.0)]);
            p = join(p, arc(0.5, 0.5, 0.5, 0.5, -std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2, 24));
            p.push((0.0, 1.0));
            one(p)
        }
        "flowChartMagneticDisk" => preset_subpaths("can", adj),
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
        "leftRightArrow" => {
            let (h, t) = (0.28, 0.25);
            one(poly(&[
                (0.0, 0.5),
                (h, 0.0),
                (h, t),
                (1.0 - h, t),
                (1.0 - h, 0.0),
                (1.0, 0.5),
                (1.0 - h, 1.0),
                (1.0 - h, 1.0 - t),
                (h, 1.0 - t),
                (h, 1.0),
            ]))
        }
        "upDownArrow" => one(transpose(&preset_subpaths("leftRightArrow", &[])?.into_iter().next()?)),
        "quadArrow" => {
            let (h, t) = (0.3, 0.36);
            one(poly(&[
                (0.5, 0.0),
                (1.0 - h, t),
                (1.0 - t, t),
                (1.0 - t, h),
                (1.0, 0.5),
                (1.0 - t, 1.0 - h),
                (1.0 - t, 1.0 - t),
                (1.0 - h, 1.0 - t),
                (0.5, 1.0),
                (h, 1.0 - t),
                (t, 1.0 - t),
                (t, 1.0 - h),
                (0.0, 0.5),
                (t, h),
                (t, t),
                (h, t),
            ]))
        }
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
        "bentArrow" => {
            one(poly(&[(0.0, 0.62), (0.62, 0.62), (0.62, 0.38), (0.42, 0.38), (0.81, 0.0), (1.0, 0.38), (0.81, 0.38), (0.81, 1.0), (0.0, 1.0)]))
        }
        "bentUpArrow" => {
            one(poly(&[(0.0, 1.0), (0.0, 0.62), (0.62, 0.62), (0.62, 0.38), (0.42, 0.38), (0.81, 0.0), (1.0, 0.38), (0.81, 0.38), (0.81, 1.0)]))
        }
        "uturnArrow" => {
            let mut p = arc(0.5, 0.42, 0.42, 0.42, std::f32::consts::PI, std::f32::consts::TAU, 24);
            p.extend(poly(&[(0.92, 1.0), (0.68, 1.0), (0.68, 0.42)]));
            p = join(p, arc(0.5, 0.42, 0.18, 0.18, 0.0, -std::f32::consts::PI, 16));
            p.extend(poly(&[(0.32, 0.72), (0.14, 0.72), (0.32, 1.0), (0.5, 0.72), (0.32, 0.72)]));
            // Simplify: outer U plus arrowhead at lower left.
            let _ = p;
            one(poly(&[
                (0.08, 1.0),
                (0.08, 0.42),
                (0.5, 0.0),
                (0.92, 0.42),
                (0.92, 1.0),
                (0.68, 1.0),
                (0.68, 0.42),
                (0.5, 0.24),
                (0.32, 0.42),
                (0.32, 0.72),
                (0.5, 0.72),
                (0.2, 1.0),
                (0.0, 0.72),
                (0.08, 0.72),
            ]))
        }
        "curvedRightArrow" | "curvedLeftArrow" | "curvedUpArrow" | "curvedDownArrow" => {
            let mut p = arc(0.5, 0.55, 0.5, 0.45, std::f32::consts::PI, std::f32::consts::TAU * 0.92, 28);
            p.extend(poly(&[(1.0, 0.55), (0.72, 0.30), (0.74, 0.62)]));
            p = join(p, arc(0.5, 0.55, 0.26, 0.22, std::f32::consts::TAU * 0.9, std::f32::consts::PI, 24));
            p.push((0.0, 1.0));
            p.push((0.24, 1.0));
            let p = match name {
                "curvedLeftArrow" => flip_x(&p),
                "curvedUpArrow" => transpose(&flip_x(&p)),
                "curvedDownArrow" => transpose(&p),
                _ => p,
            };
            one(p)
        }
        "circularArrow" | "leftRightCircularArrow" => {
            let mut p = arc(0.5, 0.5, 0.5, 0.5, -0.4, std::f32::consts::TAU - 1.1, 40);
            p.extend(poly(&[(0.98, 0.18), (0.66, 0.02), (0.72, 0.34)]));
            p = join(p, arc(0.5, 0.5, 0.26, 0.26, std::f32::consts::TAU - 1.2, -0.3, 32));
            if name == "leftRightCircularArrow" {
                let q = flip_x(&flip_y(&p));
                return Some(vec![p, q]);
            }
            one(p)
        }
        "swooshArrow" => {
            let mut p = cubic((0.0, 0.85), (0.45, 0.75), (0.7, 0.45), (0.82, 0.18), 20);
            p.extend(poly(&[(1.0, 0.0), (0.88, 0.42), (0.74, 0.30)]));
            p = join(p, cubic((0.74, 0.30), (0.55, 0.62), (0.3, 0.92), (0.0, 1.0), 20));
            one(p)
        }
        // ---- Stars and banners ----
        "star4" => one(star(4, 0.32, 0.0)),
        "star5" => one(star(5, 0.42, 0.0)),
        "star6" => one(star(6, 0.58, 0.0)),
        "star7" => one(star(7, 0.55, 0.0)),
        "star8" => one(star(8, 0.55, 0.0)),
        "star12" => one(star(12, 0.65, 0.0)),
        "star16" => one(star(16, 0.7, 0.0)),
        "star24" => one(star(24, 0.75, 0.0)),
        "star32" => one(star(32, 0.8, 0.0)),
        "irregularSeal1" => one(star(12, 0.62, 0.35)),
        "irregularSeal2" => one(star(14, 0.58, 0.45)),
        "ribbon" | "ribbon2" => {
            let p = poly(&[
                (0.0, 0.25),
                (0.18, 0.25),
                (0.18, 0.0),
                (0.82, 0.0),
                (0.82, 0.25),
                (1.0, 0.25),
                (0.9, 0.55),
                (1.0, 0.85),
                (0.82, 0.85),
                (0.82, 0.62),
                (0.18, 0.62),
                (0.18, 0.85),
                (0.0, 0.85),
                (0.1, 0.55),
            ]);
            one(if name == "ribbon2" { flip_y(&p) } else { p })
        }
        "ellipseRibbon" | "ellipseRibbon2" => {
            let mut p = cubic((0.18, 0.15), (0.4, 0.0), (0.6, 0.0), (0.82, 0.15), 16);
            p.extend(poly(&[(1.0, 0.3), (0.9, 0.6), (1.0, 0.9), (0.82, 0.9), (0.82, 0.55)]));
            p = join(p, cubic((0.82, 0.55), (0.6, 0.42), (0.4, 0.42), (0.18, 0.55), 16));
            p.extend(poly(&[(0.18, 0.9), (0.0, 0.9), (0.1, 0.6), (0.0, 0.3), (0.18, 0.15)]));
            one(if name == "ellipseRibbon2" { flip_y(&p) } else { p })
        }
        "verticalScroll" | "horizontalScroll" => {
            let mut p = poly(&[(0.15, 0.0), (0.85, 0.0)]);
            p = join(p, arc(0.85, 0.12, 0.15, 0.12, -std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2, 14));
            p.push((0.85, 0.88));
            p = join(p, arc(0.7, 0.88, 0.15, 0.12, 0.0, std::f32::consts::PI, 14));
            p.push((0.15, 1.0));
            p = join(p, arc(0.15, 0.88, 0.15, 0.12, std::f32::consts::FRAC_PI_2, 1.5 * std::f32::consts::PI, 14));
            p.push((0.15, 0.12));
            p = join(p, arc(0.3, 0.12, 0.15, 0.12, std::f32::consts::PI, std::f32::consts::TAU, 14));
            one(if name == "horizontalScroll" { transpose(&p) } else { p })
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
        "wedgeRectCallout" | "wedgeRoundRectCallout" | "wedgeEllipseCallout" => {
            // Box in the top-left, wedge tip toward the lower right (adj1/adj2 move it).
            let (tx, ty) = (a(0, 0.75).clamp(0.0, 1.5), a(1, 1.0).clamp(0.0, 1.5));
            let tip = (tx.min(1.0), ty.min(1.0));
            let body = match name {
                "wedgeRoundRectCallout" => round_rect(0.0, 0.0, 0.85, 0.72, 0.12),
                "wedgeEllipseCallout" => ellipse(0.42, 0.36, 0.42, 0.36),
                _ => poly(&[(0.0, 0.0), (0.85, 0.0), (0.85, 0.72), (0.0, 0.72)]),
            };
            Some(vec![body, poly(&[(0.45, 0.68), (0.62, 0.68), tip])])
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
            let mut v = vec![poly(&[(0.0, 0.0), (0.8, 0.0), (0.8, 0.7), (0.0, 0.7)])];
            if name.starts_with("accent") {
                v.push(poly(&[(0.0, 0.0), (0.04, 0.0), (0.04, 0.7), (0.0, 0.7)]));
            }
            // Leader line as a thin triangle to the lower right.
            v.push(poly(&[(0.8, 0.5), (0.8, 0.53), (1.0, 0.92)]));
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
        "wedgeRectCallout" | "wedgeRoundRectCallout" | "wedgeEllipseCallout" => (0.05, 0.05, 0.2, 0.32),
        "borderCallout1"
        | "borderCallout2"
        | "borderCallout3"
        | "accentCallout1"
        | "accentCallout2"
        | "accentCallout3"
        | "accentBorderCallout1"
        | "accentBorderCallout2"
        | "accentBorderCallout3" => (0.05, 0.05, 0.25, 0.35),
        n if n.starts_with("star") || n.starts_with("irregularSeal") => (0.25, 0.25, 0.25, 0.25),
        _ => (0.04, 0.04, 0.04, 0.04),
    }
}

/// One connection site of a preset shape: position in the unit box and the
/// outward direction a connector leaves by (zero for a centre site, where
/// routing treats the end as free-facing). The list order is the DrawingML
/// connection-site index (`idx` in `a:stCxn`/`a:endCxn`): the cardinal
/// sites come first in top, left, bottom, right order where a preset has
/// them, then the preset's extra sites. Counts and positions follow the
/// Excel preset definitions as surveyed on the real application
/// (2026-12-30/31): flowchart shapes are the four side midpoints except
/// the circle-like connector/summing-junction/or (eight, on the circle),
/// collate (top, bottom and the centre crossing), data (six, the slanted
/// parallelogram set), magnetic disk/drum (five, including the cylinder
/// face); rectangles are the four side midpoints; circle-like shapes have
/// eight; polygons sit on their vertices (hexagon also the top/bottom edge
/// midpoints); the funnel has none; gears have one per tooth, offset from
/// the teeth; wedge/cloud callouts add the tip as a fifth site, the oval
/// callout has the eight oval sites plus the tip, and line callouts are
/// the four side midpoints of the text box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConnectionSite {
    pub pos: Pt,
    pub dir: Pt,
}

fn site(pos: Pt, dir: Pt) -> ConnectionSite {
    ConnectionSite { pos, dir }
}
/// Site whose outward direction points away from the box centre.
fn radial(pos: Pt) -> ConnectionSite {
    let d = (pos.0 - 0.5, pos.1 - 0.5);
    let l = (d.0 * d.0 + d.1 * d.1).sqrt();
    site(pos, if l < 1e-6 { (0.0, 0.0) } else { (d.0 / l, d.1 / l) })
}
/// The four side midpoints, top, left, bottom, right.
fn cardinal4() -> Vec<ConnectionSite> {
    vec![site((0.5, 0.0), (0.0, -1.0)), site((0.0, 0.5), (-1.0, 0.0)), site((0.5, 1.0), (0.0, 1.0)), site((1.0, 0.5), (1.0, 0.0))]
}
/// Eight sites on an ellipse: cardinals, then the four diagonals
/// (top-left, top-right, bottom-right, bottom-left).
fn ellipse8(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<ConnectionSite> {
    let d = std::f32::consts::FRAC_1_SQRT_2;
    let at = |ux: f32, uy: f32| site((cx + rx * ux, cy + ry * uy), (ux, uy));
    vec![at(0.0, -1.0), at(-1.0, 0.0), at(0.0, 1.0), at(1.0, 0.0), at(-d, -d), at(d, -d), at(d, d), at(-d, d)]
}
/// `n` sites evenly around the centre starting at the top, clockwise,
/// turned by `turn` radians (gears sit between their teeth).
fn around(n: usize, radius: f32, turn: f32) -> Vec<ConnectionSite> {
    (0..n)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + turn + i as f32 * std::f32::consts::TAU / n as f32;
            site((0.5 + radius * a.cos(), 0.5 + radius * a.sin()), (a.cos(), a.sin()))
        })
        .collect()
}

/// Connection sites of preset `name` with adjustment fractions `adj`, in
/// DrawingML `idx` order. Unknown presets fall back to the four side
/// midpoints so imported shapes stay glueable; `funnel` has none.
pub fn connection_sites_for(name: &str, adj: &[f64]) -> Vec<ConnectionSite> {
    let a = |i: usize, d: f32| adj.get(i).map_or(d, |v| (*v as f32).clamp(-1.0, 2.0));
    match name {
        "funnel" => Vec::new(),
        "line" => vec![radial((0.0, 0.0)), radial((1.0, 1.0))],
        // ---- Flowchart exceptions (the rest are the four side midpoints) ----
        "flowChartConnector" | "flowChartSummingJunction" | "flowChartOr" => ellipse8(0.5, 0.5, 0.5, 0.5),
        "flowChartCollate" => vec![site((0.5, 0.0), (0.0, -1.0)), site((0.5, 1.0), (0.0, 1.0)), site((0.5, 0.5), (0.0, 0.0))],
        "flowChartInputOutput" | "parallelogram" => {
            let h = a(0, 0.25).clamp(0.0, 0.9);
            vec![
                site((0.5, 0.0), (0.0, -1.0)),
                site((h / 2.0, 0.5), (-1.0, 0.0)),
                site((0.5, 1.0), (0.0, 1.0)),
                site((1.0 - h / 2.0, 0.5), (1.0, 0.0)),
                site(((1.0 + h) / 2.0, 0.0), (0.0, -1.0)),
                site(((1.0 - h) / 2.0, 1.0), (0.0, 1.0)),
            ]
        }
        "flowChartMagneticDisk" => vec![
            site((0.5, 0.0), (0.0, -1.0)),
            site((0.0, 0.5), (-1.0, 0.0)),
            site((0.5, 1.0), (0.0, 1.0)),
            site((1.0, 0.5), (1.0, 0.0)),
            // The inner edge of the disk face (the ellipse's left point).
            site((0.78, 0.5), (1.0, 0.0)),
        ],
        "flowChartMagneticDrum" | "can" => {
            let ry = a(0, 0.25).clamp(0.02, 0.49) / 2.0;
            let mut v = cardinal4();
            // The centre of the top face.
            v.push(site((0.5, ry), (0.0, -1.0)));
            v
        }
        n if n.starts_with("flowChart") => cardinal4(),
        // ---- Basic ----
        "ellipse" | "donut" | "teardrop" => ellipse8(0.5, 0.5, 0.5, 0.5),
        "triangle" => {
            let x = a(0, 0.5).clamp(0.0, 1.0);
            vec![
                site((x, 0.0), (0.0, -1.0)),
                radial((x / 2.0, 0.5)),
                site((0.5, 1.0), (0.0, 1.0)),
                radial(((x + 1.0) / 2.0, 0.5)),
                radial((0.0, 1.0)),
                radial((1.0, 1.0)),
            ]
        }
        "rtTriangle" => vec![
            radial((0.0, 0.0)),
            site((0.0, 0.5), (-1.0, 0.0)),
            site((0.5, 1.0), (0.0, 1.0)),
            radial((0.5, 0.5)),
            radial((0.0, 1.0)),
            radial((1.0, 1.0)),
        ],
        "pentagon" => {
            let v = regular(5, -std::f32::consts::FRAC_PI_2);
            vec![radial(v[0]), radial(v[4]), site((0.5, 1.0), (0.0, 1.0)), radial(v[1]), radial(v[3]), radial(v[2])]
        }
        "hexagon" => {
            let h = a(0, 0.25).clamp(0.0, 0.5);
            let mut v = cardinal4();
            v.extend([(h, 0.0), (1.0 - h, 0.0), (1.0 - h, 1.0), (h, 1.0)].into_iter().map(radial));
            v
        }
        "octagon" => {
            let h = a(0, 0.29289).clamp(0.0, 0.5);
            [(h, 0.0), (1.0 - h, 0.0), (1.0, h), (1.0, 1.0 - h), (1.0 - h, 1.0), (h, 1.0), (0.0, 1.0 - h), (0.0, h)].into_iter().map(radial).collect()
        }
        "trapezoid" => {
            let h = a(0, 0.2).clamp(0.0, 0.5);
            vec![
                site((0.5, 0.0), (0.0, -1.0)),
                site((h / 2.0, 0.5), (-1.0, 0.0)),
                site((0.5, 1.0), (0.0, 1.0)),
                site((1.0 - h / 2.0, 0.5), (1.0, 0.0)),
            ]
        }
        "bevel" => {
            let mut v = cardinal4();
            v.extend([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].into_iter().map(radial));
            v
        }
        "chord" => {
            let mut v = cardinal4();
            v.push(radial((0.85, 0.15)));
            v
        }
        "pie" => {
            let mut v = cardinal4();
            v.push(site((0.5, 0.5), (0.0, 0.0)));
            v.push(radial((0.85, 0.85)));
            v
        }
        "arc" => vec![site((0.0, 0.5), (-1.0, 0.0)), site((0.5, 1.0), (0.0, 1.0)), site((1.0, 0.5), (1.0, 0.0))],
        "corner" => {
            let t = a(0, 0.5).clamp(0.05, 0.95);
            vec![
                site((t / 2.0, 0.0), (0.0, -1.0)),
                site((0.0, 0.5), (-1.0, 0.0)),
                site((0.5, 1.0), (0.0, 1.0)),
                site((1.0, 1.0 - t / 2.0), (1.0, 0.0)),
            ]
        }
        "diagStripe" => {
            let t = a(0, 0.5).clamp(0.05, 0.95);
            vec![
                site((1.0 - t / 2.0, 0.0), (0.0, -1.0)),
                site((0.0, 1.0 - t / 2.0), (-1.0, 0.0)),
                site((t / 2.0, 1.0), (0.0, 1.0)),
                site((1.0, t / 2.0), (1.0, 0.0)),
            ]
        }
        "moon" => vec![site((0.5, 0.0), (0.0, -1.0)), site((0.0, 0.5), (-1.0, 0.0)), site((0.5, 1.0), (0.0, 1.0)), site((0.72, 0.5), (1.0, 0.0))],
        "heart" => vec![site((0.5, 0.25), (0.0, -1.0)), site((0.5, 1.0), (0.0, 1.0))],
        "lightningBolt" => {
            [(0.55, 0.0), (0.15, 0.55), (0.42, 0.55), (0.30, 1.0), (0.85, 0.42), (0.55, 0.42), (0.78, 0.0)].into_iter().map(radial).collect()
        }
        "cube" => {
            let d = a(0, 0.25).clamp(0.02, 0.8);
            vec![
                site(((1.0 - d) / 2.0 + d / 2.0, d / 2.0), (0.0, -1.0)),
                site((0.0, (1.0 + d) / 2.0), (-1.0, 0.0)),
                site(((1.0 - d) / 2.0, 1.0), (0.0, 1.0)),
                site((1.0, (1.0 - d) / 2.0), (1.0, 0.0)),
                radial((1.0 - d, d)),
                radial((1.0, 0.0)),
            ]
        }
        "gear6" => around(6, 0.44, std::f32::consts::PI / 6.0),
        "gear9" => around(9, 0.44, std::f32::consts::PI / 9.0),
        "mathMinus" => {
            vec![site((0.5, 0.375), (0.0, -1.0)), site((0.0, 0.5), (-1.0, 0.0)), site((0.5, 0.625), (0.0, 1.0)), site((1.0, 0.5), (1.0, 0.0))]
        }
        "mathMultiply" => [(0.15, 0.15), (0.15, 0.85), (0.85, 0.85), (0.85, 0.15)].into_iter().map(radial).collect(),
        "mathDivide" => {
            vec![site((0.5, 0.05), (0.0, -1.0)), site((0.0, 0.5), (-1.0, 0.0)), site((0.5, 0.95), (0.0, 1.0)), site((1.0, 0.5), (1.0, 0.0))]
        }
        "mathEqual" | "mathNotEqual" => vec![
            site((0.5, 0.28), (0.0, -1.0)),
            site((0.0, 0.36), (-1.0, 0.0)),
            site((0.5, 0.72), (0.0, 1.0)),
            site((1.0, 0.36), (1.0, 0.0)),
            site((0.0, 0.64), (-1.0, 0.0)),
            site((1.0, 0.64), (1.0, 0.0)),
        ],
        // ---- Arrows (cardinal order: top, left, bottom, right) ----
        "rightArrow" | "stripedRightArrow" | "notchedRightArrow" => {
            let head = a(1, 0.5).clamp(0.05, 0.95);
            vec![
                site((1.0 - head, 0.0), (0.0, -1.0)),
                site((0.0, 0.5), (-1.0, 0.0)),
                site((1.0 - head, 1.0), (0.0, 1.0)),
                site((1.0, 0.5), (1.0, 0.0)),
            ]
        }
        "leftArrow" => vec![site((0.5, 0.0), (0.0, -1.0)), site((0.0, 0.5), (-1.0, 0.0)), site((0.5, 1.0), (0.0, 1.0)), site((1.0, 0.5), (1.0, 0.0))],
        "upArrow" => vec![site((0.5, 0.0), (0.0, -1.0)), site((0.0, 0.5), (-1.0, 0.0)), site((0.5, 1.0), (0.0, 1.0)), site((1.0, 0.5), (1.0, 0.0))],
        "downArrow" => cardinal4(),
        "leftRightArrow" => {
            let mut v = cardinal4();
            v.push(site((0.28, 0.0), (0.0, -1.0)));
            v.push(site((0.72, 0.0), (0.0, -1.0)));
            v
        }
        "upDownArrow" => {
            let mut v = cardinal4();
            v.push(site((0.0, 0.28), (-1.0, 0.0)));
            v.push(site((0.0, 0.72), (-1.0, 0.0)));
            v
        }
        "chevron" => {
            vec![site((0.375, 0.0), (0.0, -1.0)), site((0.25, 0.5), (-1.0, 0.0)), site((0.375, 1.0), (0.0, 1.0)), site((1.0, 0.5), (1.0, 0.0))]
        }
        "bentArrow" | "bentUpArrow" => {
            vec![site((0.81, 0.0), (0.0, -1.0)), site((0.0, 0.81), (-1.0, 0.0)), site((0.4, 1.0), (0.0, 1.0)), site((1.0, 0.38), (1.0, 0.0))]
        }
        "uturnArrow" => {
            vec![site((0.5, 0.0), (0.0, -1.0)), site((0.08, 1.0), (0.0, 1.0)), site((0.2, 1.0), (0.0, 1.0)), site((0.92, 1.0), (0.0, 1.0))]
        }
        // ---- Stars and banners: one site per outer point ----
        "star4" => around(4, 0.5, 0.0),
        "star5" => around(5, 0.5, 0.0),
        "star6" => around(6, 0.5, 0.0),
        "star7" => around(7, 0.5, 0.0),
        "star8" => around(8, 0.5, 0.0),
        "star12" => around(12, 0.5, 0.0),
        "star16" => around(16, 0.5, 0.0),
        "star24" => around(24, 0.5, 0.0),
        "star32" => around(32, 0.5, 0.0),
        "irregularSeal1" | "irregularSeal2" => around(5, 0.5, 0.0),
        // ---- Callouts ----
        "wedgeRectCallout" | "wedgeRoundRectCallout" => {
            let tip = (a(0, 0.75).clamp(0.0, 1.0), a(1, 1.0).clamp(0.0, 1.0));
            vec![
                site((0.425, 0.0), (0.0, -1.0)),
                site((0.0, 0.36), (-1.0, 0.0)),
                site((0.425, 0.72), (0.0, 1.0)),
                site((0.85, 0.36), (1.0, 0.0)),
                radial(tip),
            ]
        }
        "wedgeEllipseCallout" => {
            let tip = (a(0, 0.75).clamp(0.0, 1.0), a(1, 1.0).clamp(0.0, 1.0));
            let mut v = ellipse8(0.42, 0.36, 0.42, 0.36);
            v.push(radial(tip));
            v
        }
        "cloudCallout" => {
            let mut v = cardinal4();
            v.push(site((0.32, 0.98), (0.0, 1.0)));
            v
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
            vec![site((0.4, 0.0), (0.0, -1.0)), site((0.0, 0.35), (-1.0, 0.0)), site((0.4, 0.7), (0.0, 1.0)), site((0.8, 0.35), (1.0, 0.0))]
        }
        // Rectangles and everything else (round/snip variants, diamond,
        // homePlate, frame, halfFrame, plus, sun, cloud, foldedCorner,
        // plaque, blockArc, quad/curved/circular/swoosh arrows, ribbons,
        // scrolls, waves, and unknown presets): the four side midpoints,
        // which for diamond/homePlate/quadArrow are the vertices.
        _ => cardinal4(),
    }
}

/// Outward direction of site `idx` of preset `name`, for painters that only
/// have the glue index. `(0, 0)` when the index names no site.
pub fn site_dir_for(name: &str, adj: &[f64], idx: u8) -> Pt {
    connection_sites_for(name, adj).get(usize::from(idx)).map_or((0.0, 0.0), |s| s.dir)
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
    let mut idx: Vec<usize> = (0..n).collect();
    if area < 0.0 {
        idx.reverse();
    }
    let cross = |a: Pt, b: Pt, c: Pt| (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
    let in_tri = |q: Pt, a: Pt, b: Pt, c: Pt| cross(a, b, q) > 1e-9 && cross(b, c, q) > 1e-9 && cross(c, a, q) > 1e-9;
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
    }
    out
}

/// Triangulates subpaths with even-odd holes: a subpath inside another is a
/// hole and is bridged into its outer polygon; disjoint subpaths fill alone.
/// Returns (points, triangles) in the subpaths' coordinate space.
pub fn triangulate_subpaths(subs: &[Poly]) -> (Vec<Pt>, Vec<[usize; 3]>) {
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
    let mut pts: Vec<Pt> = Vec::new();
    let mut tris: Vec<[usize; 3]> = Vec::new();
    let mut used = vec![false; subs.len()];
    for i in 0..subs.len() {
        if used[i] || subs[i].len() < 3 {
            continue;
        }
        // Depth: how many other subpaths contain this one. Even depth fills.
        let depth = subs.iter().enumerate().filter(|(j, s)| *j != i && s.len() >= 3 && contains(s, subs[i][0])).count();
        if depth % 2 == 1 {
            continue; // a hole: handled with its outer
        }
        used[i] = true;
        let mut merged: Poly = subs[i].clone();
        for j in 0..subs.len() {
            if j == i || used[j] || subs[j].len() < 3 || !contains(&subs[i], subs[j][0]) {
                continue;
            }
            let inner_depth = subs.iter().enumerate().filter(|(k, s)| *k != j && s.len() >= 3 && contains(s, subs[j][0])).count();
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

/// Point-in-subpaths (even-odd), for hit-testing a preset shape.
pub fn subpaths_contain(subs: &[Poly], q: Pt) -> bool {
    let mut inside = false;
    for s in subs {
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
    (!crosses).then_some(route)
}

/// Automatic elbow route: leaves the start along `sd` and enters the end
/// against `ed` (both cardinal, zero for a free end), never crossing the
/// interior of either connected shape's box when an orthogonal route around
/// them exists. `bounds` are the glued shapes' boxes (start, end).
fn auto_elbow(s: Pt, e: Pt, sd: Pt, ed: Pt, bend: Option<f32>, bounds: &[Option<(f32, f32, f32, f32)>; 2]) -> Vec<Pt> {
    let stub = CONNECTOR_STUB;
    let s1 = if sd == (0.0, 0.0) { s } else { (s.0 + sd.0 * stub, s.1 + sd.1 * stub) };
    let e1 = if ed == (0.0, 0.0) { e } else { (e.0 + ed.0 * stub, e.1 + ed.1 * stub) };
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
        v.retain(|x| x.is_finite());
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
    let mut raw = vec![s];
    if sd != (0.0, 0.0) {
        raw.push((s.0 + sd.0 * stub, s.1 + sd.1 * stub));
    }
    raw.extend(waypoints.iter().copied());
    if ed != (0.0, 0.0) {
        raw.push((e.0 + ed.0 * stub, e.1 + ed.1 * stub));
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
    if waypoints.is_empty() { auto_elbow(s, e, sd, ed, bend, &bounds) } else { manual_elbow(s, e, sd, ed, waypoints) }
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
            assert!(
                subs.iter()
                    .flatten()
                    .all(|q| q.0.is_finite() && q.1.is_finite() && (-0.001..=1.001).contains(&q.0) && (-0.001..=1.001).contains(&q.1)),
                "geometry outside unit box: {}",
                p.name
            );
            let (pts, tris) = triangulate_subpaths(&subs);
            assert!(!tris.is_empty(), "no triangles for {}", p.name);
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
    fn connection_site_counts_match_the_excel_survey() {
        let count = |name: &str| connection_sites_for(name, &[]).len();
        // Rectangles and flowchart shapes: four side midpoints.
        for name in [
            "rect",
            "roundRect",
            "round1Rect",
            "snip2DiagRect",
            "flowChartProcess",
            "flowChartDecision",
            "flowChartDocument",
            "flowChartMagneticTape",
            "diamond",
            "homePlate",
            "trapezoid",
        ] {
            assert_eq!(count(name), 4, "{name}");
        }
        // Circle-like: eight. Flowchart exceptions.
        for name in ["ellipse", "donut", "flowChartConnector", "flowChartSummingJunction", "flowChartOr"] {
            assert_eq!(count(name), 8, "{name}");
        }
        assert_eq!(count("flowChartCollate"), 3);
        assert_eq!(count("flowChartInputOutput"), 6);
        assert_eq!(count("flowChartMagneticDisk"), 5);
        assert_eq!(count("flowChartMagneticDrum"), 5);
        // Polygons on vertices (hexagon also top/bottom midpoints).
        assert_eq!(count("triangle"), 6);
        assert_eq!(count("pentagon"), 6);
        assert_eq!(count("hexagon"), 8);
        assert_eq!(count("octagon"), 8);
        assert_eq!(count("parallelogram"), 6);
        // Funnel none; gears one per tooth, offset from the teeth.
        assert_eq!(count("funnel"), 0);
        assert_eq!(count("gear6"), 6);
        assert_eq!(count("gear9"), 9);
        let gear = connection_sites_for("gear6", &[]);
        assert!(gear.iter().all(|s| (s.pos.0 - 0.5).abs() > 0.01 || s.pos.1 > 0.2), "no site on the top tooth: {gear:?}");
        // Callouts: wedge/cloud five including the tip, oval eight plus
        // tip, line callouts four.
        assert_eq!(count("wedgeRectCallout"), 5);
        assert_eq!(count("wedgeRoundRectCallout"), 5);
        assert_eq!(count("cloudCallout"), 5);
        assert_eq!(count("wedgeEllipseCallout"), 9);
        for name in ["borderCallout1", "accentCallout2", "accentBorderCallout3"] {
            assert_eq!(count(name), 4, "{name}");
        }
        // Stars: one per point. Every catalog preset has a site list.
        assert_eq!(count("star5"), 5);
        assert_eq!(count("star8"), 8);
        for p in PRESETS {
            let sites = connection_sites_for(p.name, &[]);
            assert_eq!(sites.is_empty(), p.name == "funnel", "{}", p.name);
            assert!(sites.iter().all(|s| s.pos.0.is_finite() && s.pos.1.is_finite()), "{}", p.name);
        }
        // Cardinal order is top, left, bottom, right where present, so a
        // glued idx means the same side in Excel.
        let rect = connection_sites_for("rect", &[]);
        assert_eq!(rect[0].pos, (0.5, 0.0));
        assert_eq!(rect[1].pos, (0.0, 0.5));
        assert_eq!(rect[2].pos, (0.5, 1.0));
        assert_eq!(rect[3].pos, (1.0, 0.5));
        let hex = connection_sites_for("hexagon", &[]);
        assert_eq!(hex[1].pos, (0.0, 0.5), "left vertex");
        assert_eq!(hex[3].pos, (1.0, 0.5), "right vertex");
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
    fn unknown_preset_is_none() {
        assert!(preset_subpaths("noSuchShape", &[]).is_none());
    }
}
