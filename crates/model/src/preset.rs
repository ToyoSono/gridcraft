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
            let r = r * (1.0 + jitter * ((i * 37 % 5) as f32 - 2.0) / 2.0);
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
                (0.5 + (dx - dy) * c * 1.2, 0.5 + (dx + dy) * c * 1.2)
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
                (-0.1, 0.72),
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

/// Connection sites in the unit box, in DrawingML `idx` order for the common
/// presets: 0 top, 1 left, 2 bottom, 3 right, then the four corners
/// (4 top-left, 5 top-right, 6 bottom-right, 7 bottom-left). Diamond-like
/// presets put 0..3 on their vertices, which the same fractions give.
pub fn connection_sites() -> [(f32, f32); 8] {
    [(0.5, 0.0), (0.0, 0.5), (0.5, 1.0), (1.0, 0.5), (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
}

/// Outward direction of site `idx` (for elbow routing).
pub fn site_dir(idx: u8) -> (f32, f32) {
    match idx {
        0 => (0.0, -1.0),
        1 => (-1.0, 0.0),
        2 => (0.0, 1.0),
        3 => (1.0, 0.0),
        4 => (-std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2),
        5 => (std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2),
        6 => (std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2),
        _ => (-std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2),
    }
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bend: Option<f32>,
}
impl Connector {
    /// Free endpoints from the anchor box (x, y, w, h in sheet points).
    pub fn free_endpoints(&self, b: (f32, f32, f32, f32)) -> (Pt, Pt) {
        let (x, y, w, h) = b;
        let s = (if self.flip_h { x + w } else { x }, if self.flip_v { y + h } else { y });
        let e = (if self.flip_h { x } else { x + w }, if self.flip_v { y } else { y + h });
        (s, e)
    }
}
/// The polyline a connector draws, in sheet points. `sd`/`ed` are the outward
/// directions at glued ends (zero for free ends).
pub fn connector_route(kind: ConnectorKind, s: Pt, e: Pt, sd: Pt, ed: Pt, bend: Option<f32>) -> Vec<Pt> {
    match kind {
        ConnectorKind::Straight => vec![s, e],
        ConnectorKind::Curved => {
            let d = ((e.0 - s.0).powi(2) + (e.1 - s.1).powi(2)).sqrt().max(1.0);
            let dir = |v: Pt, f: Pt| if v == (0.0, 0.0) { f } else { v };
            let sd = dir(sd, ((e.0 - s.0) / d, (e.1 - s.1) / d));
            let ed = dir(ed, ((s.0 - e.0) / d, (s.1 - e.1) / d));
            let k = d * 0.4;
            cubic(s, (s.0 + sd.0 * k, s.1 + sd.1 * k), (e.0 + ed.0 * k, e.1 + ed.1 * k), e, 24)
        }
        ConnectorKind::Elbow => {
            // Leave each end along its outward direction (dominant axis),
            // then one middle segment; `bend` slides that segment.
            let horiz = |v: Pt| v.0.abs() >= v.1.abs();
            let s_h = if sd == (0.0, 0.0) { (e.0 - s.0).abs() >= (e.1 - s.1).abs() } else { horiz(sd) };
            let e_h = if ed == (0.0, 0.0) { s_h } else { horiz(ed) };
            let f = bend.unwrap_or(0.5).clamp(0.0, 1.0);
            let stub = 18.0;
            let s2 = if sd == (0.0, 0.0) {
                s
            } else if s_h {
                (s.0 + sd.0.signum() * stub, s.1)
            } else {
                (s.0, s.1 + sd.1.signum() * stub)
            };
            let e2 = if ed == (0.0, 0.0) {
                e
            } else if e_h {
                (e.0 + ed.0.signum() * stub, e.1)
            } else {
                (e.0, e.1 + ed.1.signum() * stub)
            };
            let mut pts = vec![s];
            if s2 != s {
                pts.push(s2);
            }
            if s_h && e_h {
                let mx = s2.0 + (e2.0 - s2.0) * f;
                pts.push((mx, s2.1));
                pts.push((mx, e2.1));
            } else if !s_h && !e_h {
                let my = s2.1 + (e2.1 - s2.1) * f;
                pts.push((s2.0, my));
                pts.push((e2.0, my));
            } else if s_h {
                pts.push((e2.0, s2.1));
            } else {
                pts.push((s2.0, e2.1));
            }
            if e2 != e {
                pts.push(e2);
            }
            pts.push(e);
            pts.dedup_by(|a, b| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01);
            pts
        }
    }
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
    fn curved_and_straight_endpoints() {
        let c = connector_route(ConnectorKind::Curved, (0.0, 0.0), (80.0, 40.0), (1.0, 0.0), (-1.0, 0.0), None);
        assert_eq!(c.first(), Some(&(0.0, 0.0)));
        assert_eq!(c.last(), Some(&(80.0, 40.0)));
        assert!(arrowhead_poly(ArrowHead::Triangle, (10.0, 0.0), (1.0, 0.0), 12.0).len() == 3);
    }
    #[test]
    fn unknown_preset_is_none() {
        assert!(preset_subpaths("noSuchShape", &[]).is_none());
    }
}
