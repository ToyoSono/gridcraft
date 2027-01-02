//! Floating objects on the system clipboard, for other applications and other
//! GridCraft instances (personal-branch feature, not upstream).
//!
//! Copying objects publishes several flavours of one copy: an SVG graphic
//! (vector, for Word/WordCraft), a PNG rendering, HTML carrying an embedded
//! object payload plus the graphic as an `<img>`, and the object names as
//! plain text. This module renders the graphic flavours from the object
//! clipboard and builds/validates the payload; the host shell owns putting
//! the flavours on the OS clipboard.
//!
//! The payload is untrusted input on paste: it is size-capped, every object
//! is validated field by field, macros are installed renamed on conflict by
//! the usual cross-workbook paste path, and the destination is left
//! untrusted (`Trust::FromFile`) so a pasted button asks before it runs.
//! A chart's preserved (unmodelled) chart XML is deliberately not carried:
//! the model chart travels, raw package parts from a clipboard do not.

use std::fmt::Write as _;

use gridcraft_chart::Prim;
use gridcraft_model::{Anchor, Chart, Color, FormControl, Image, Macro, Shape, ShapeKind, ShapeTextAlign, ShapeTextAnchor, Slicer, Workbook};
use serde_json::{Value as Json, json};

use crate::io::{base64_decode, base64_encode, esc};
use crate::{CopiedObject, ObjectClipboard};

/// Marker that opens the payload comment inside the HTML flavour:
/// `<!--gridcraft-objects:v1:<token>:<base64 payload>-->`. The token names
/// the copy that published it, so a window can tell its own copy (whose
/// internal clipboard, cut custody included, stays authoritative) from
/// another instance's.
const MARKER: &str = "<!--gridcraft-objects:v1:";
/// Largest HTML flavour accepted on paste.
const MAX_HTML_BYTES: usize = 32 * 1024 * 1024;
/// Largest decoded payload JSON accepted on paste.
const MAX_PAYLOAD_BYTES: usize = 24 * 1024 * 1024;
/// Most objects one payload may carry.
const MAX_OBJECTS: usize = 512;
/// Most macros one payload may carry.
const MAX_PAYLOAD_MACROS: usize = 64;
/// Largest single non-picture object (serialized) in a payload.
const MAX_OBJECT_BYTES: usize = 1024 * 1024;
/// Largest picture bytes in a payload, each and in total.
const MAX_IMAGE_BYTES: usize = 16 * 1024 * 1024;
const MAX_IMAGES_TOTAL: usize = 20 * 1024 * 1024;
/// Longest shape/control/slicer text in a payload.
const MAX_TEXT_BYTES: usize = 256 * 1024;
/// Largest SVG published; past it the HTML flavour carries the PNG instead
/// and the SVG flavour is dropped by the host.
const MAX_SVG_BYTES: usize = 16 * 1024 * 1024;

/// The flavours of one object copy, ready for the host clipboard.
pub(crate) struct ExternalCopy {
    pub svg: String,
    pub png: Vec<u8>,
    pub html: String,
    /// Size of the graphic in points.
    pub width: f32,
    pub height: f32,
    /// Whether the HTML flavour carries the object payload (it is left out
    /// when the payload would pass the size cap; the graphic still pastes).
    pub payload: bool,
}

/// A validated payload read back from the HTML flavour.
pub(crate) struct ExternalPayload {
    pub objects: Vec<CopiedObject>,
    pub macros: Vec<Macro>,
    pub missing_macros: Vec<String>,
}

/// The copy token in `html`'s payload marker, if it carries one. A front
/// end compares it with the token of the copy it last published: its own
/// copy pastes from the internal clipboard, another instance's from the
/// payload.
pub fn external_object_token(html: &str) -> Option<String> {
    // The marker opens the HTML flavour; only the head is scanned, so
    // checking a large foreign HTML clipboard stays cheap.
    let head = html.get(..1024 * 1024).unwrap_or(html);
    let rest = head.split(MARKER).nth(1)?;
    let token = rest.split(':').next()?;
    (!token.is_empty() && token.len() <= 64 && token.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')).then(|| token.to_string())
}

/// One object's rectangle in sheet points: (x, y, width, height).
type Rect = (f32, f32, f32, f32);

fn anchor_of(object: &CopiedObject) -> &Anchor {
    match object {
        CopiedObject::Chart { chart, .. } => &chart.anchor,
        CopiedObject::Image(image) => &image.anchor,
        CopiedObject::Shape(shape) => &shape.anchor,
        CopiedObject::Slicer(slicer) => &slicer.anchor,
        CopiedObject::Control(control) => &control.anchor,
        CopiedObject::Group(group) => &group.anchor,
    }
}

fn rect_of(wb: &Workbook, sheet: usize, object: &CopiedObject) -> Rect {
    let a = anchor_of(object);
    let (x, y) = match wb.sheet(sheet) {
        Some(sh) => ((sh.col_left(a.cell.col) + f64::from(a.dx)) as f32, (sh.row_top(a.cell.row) + f64::from(a.dy)) as f32),
        None => (a.dx, a.dy),
    };
    (x, y, a.width.max(1.0), a.height.max(1.0))
}

/// Renders `clip` (copied from sheet `sheet` of `wb`, for chart data and
/// relative positions) into the external flavours. `text` is the object
/// names, used as the graphic's alt text; `token` names this copy.
pub(crate) fn render_external(wb: &Workbook, sheet: usize, clip: &ObjectClipboard, text: &str, token: &str) -> ExternalCopy {
    let rects: Vec<Rect> = clip.objects.iter().map(|o| rect_of(wb, sheet, o)).collect();
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, y, w, h) in &rects {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x + w);
        max_y = max_y.max(y + h);
    }
    if rects.is_empty() || !min_x.is_finite() {
        (min_x, min_y, max_x, max_y) = (0.0, 0.0, 1.0, 1.0);
    }
    let pad = 2.0;
    let (width, height) = ((max_x - min_x + pad * 2.0).clamp(1.0, 8192.0), (max_y - min_y + pad * 2.0).clamp(1.0, 8192.0));
    let placed: Vec<Rect> = rects.iter().map(|&(x, y, w, h)| (x - min_x + pad, y - min_y + pad, w, h)).collect();

    // A single SVG picture copies as itself: the original bytes are the
    // SVG flavour, so a paste into Word (or back here) gets the drawing
    // that was pasted in, not a re-rendering of it. Its placed size in
    // the sheet is not in those bytes, so a resized picture copies at
    // its natural size; in a multi-object copy it is embedded at its
    // placed size instead (see `render_svg`). There is no PNG flavour:
    // the engine does not rasterise SVG, and a blank or placeholder PNG
    // would paste as a wrong picture where the SVG is refused.
    let single_svg = match clip.objects.as_slice() {
        [CopiedObject::Image(image)] => svg_image(image).map(str::to_string),
        _ => None,
    };
    let (width, height) = match (&single_svg, placed.first()) {
        (Some(_), Some(&(_, _, w, h))) => (w, h),
        _ => (width, height),
    };
    let mut svg = match &single_svg {
        Some(original) => original.clone(),
        None => render_svg(wb, sheet, &clip.objects, &placed, width, height),
    };
    if svg.len() > MAX_SVG_BYTES {
        // A graphic past the cap (a huge embedded picture, say) is replaced
        // by a labelled placeholder; the PNG flavour still carries it.
        svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\"><rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"#f2f2f2\" stroke=\"#8a94a6\"/><text x=\"6\" y=\"16\" font-size=\"11\" font-family=\"Helvetica,Arial,sans-serif\" fill=\"#222222\">{}</text></svg>",
            num(width * 96.0 / 72.0),
            num(height * 96.0 / 72.0),
            num(width),
            num(height),
            num(width),
            num(height),
            esc(text)
        );
    }
    let png = if single_svg.is_some() { Vec::new() } else { render_png(wb, sheet, &clip.objects, &placed, width, height) };
    let payload = payload_json(clip, token).filter(|p| p.len() <= MAX_PAYLOAD_BYTES);
    let html = render_html(&svg, &png, text, token, payload.as_deref(), width, height);
    ExternalCopy { svg, png, html, width, height, payload: payload.is_some() }
}

/// The payload JSON for `clip`, or `None` when it cannot be serialized.
fn payload_json(clip: &ObjectClipboard, token: &str) -> Option<String> {
    let objects: Vec<Json> = clip
        .objects
        .iter()
        .map(|o| match o {
            // The preserved chart part stays behind (see the module note).
            CopiedObject::Chart { chart, .. } => json!({"kind": "chart", "chart": chart}),
            CopiedObject::Image(image) => json!({"kind": "image", "image": image}),
            CopiedObject::Shape(shape) => json!({"kind": "shape", "shape": shape}),
            CopiedObject::Slicer(slicer) => json!({"kind": "slicer", "slicer": slicer}),
            CopiedObject::Control(control) => json!({"kind": "control", "control": control}),
            CopiedObject::Group(group) => json!({"kind": "group", "group": group}),
        })
        .collect();
    serde_json::to_string(&json!({
        "v": 1,
        "token": token,
        "objects": objects,
        "macros": clip.macros,
        "missingMacros": clip.missing_macros,
    }))
    .ok()
}

/// The HTML flavour: the payload marker (when it fits) and the graphic as
/// an `<img>`, SVG preferred, PNG when the SVG is too large to embed.
fn render_html(svg: &str, png: &[u8], text: &str, token: &str, payload: Option<&str>, width: f32, height: f32) -> String {
    let mut html = String::new();
    if let Some(payload) = payload {
        let _ = write!(html, "{MARKER}{token}:{}-->", base64_encode(payload.as_bytes()));
    }
    // Points to CSS pixels at 96 dpi, as the SVG flavour's own size.
    let (w, h) = ((width * 96.0 / 72.0).round().max(1.0), (height * 96.0 / 72.0).round().max(1.0));
    if svg.len() <= MAX_SVG_BYTES {
        let _ = write!(
            html,
            "<img src=\"data:image/svg+xml;base64,{}\" alt=\"{}\" width=\"{w:.0}\" height=\"{h:.0}\">",
            base64_encode(svg.as_bytes()),
            esc(text)
        );
    } else if !png.is_empty() {
        let _ = write!(html, "<img src=\"data:image/png;base64,{}\" alt=\"{}\" width=\"{w:.0}\" height=\"{h:.0}\">", base64_encode(png), esc(text));
    } else {
        let _ = write!(html, "<p>{}</p>", esc(text));
    }
    html
}

/// A colour as `#rrggbb`, `None` for automatic (no fill / no line).
fn hex_of(color: Color, wb: &Workbook) -> Option<String> {
    color.resolve(&wb.theme).map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}"))
}

fn rgba_of(color: Color, wb: &Workbook) -> Option<[u8; 4]> {
    color.resolve(&wb.theme).map(|[r, g, b]| [r, g, b, 255])
}

/// A coordinate with two decimals; a non-finite value is 0.
fn num(v: f32) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Fill/stroke attributes for a shape, following the print renderer:
/// automatic fill or line means none, `no_fill`/`no_line` force none.
fn paint_attrs(shape: &Shape, wb: &Workbook) -> String {
    let fill = if shape.format.no_fill { None } else { hex_of(shape.fill, wb) };
    let line = if shape.format.no_line { None } else { hex_of(shape.line, wb) };
    let width = shape.format.stroke_width_pt().unwrap_or(0.75).clamp(0.1, 100.0);
    match (fill, line) {
        (Some(f), Some(l)) => format!(" fill=\"{f}\" stroke=\"{l}\" stroke-width=\"{}\"", num(width as f32)),
        (Some(f), None) => format!(" fill=\"{f}\""),
        (None, Some(l)) => format!(" fill=\"none\" stroke=\"{l}\" stroke-width=\"{}\"", num(width as f32)),
        (None, None) => " fill=\"none\"".to_string(),
    }
}

/// The shape's text as SVG `<text>` lines inside its rect (local coords).
/// WordArt and equations are approximations: styled text, not the laid-out
/// forms the sheet draws.
fn shape_text_svg(shape: &Shape, wb: &Workbook, w: f32, h: f32) -> String {
    if shape.text.is_empty() || matches!(shape.kind, ShapeKind::Icon | ShapeKind::Ink) {
        return String::new();
    }
    let fm = &shape.format;
    let text_box = shape.kind == ShapeKind::TextBox;
    let size = fm.font_size.unwrap_or(if shape.kind == ShapeKind::WordArt { 32.0 } else { 11.0 }).clamp(1.0, 400.0);
    let color = fm.text_color.and_then(|c| hex_of(c, wb)).unwrap_or_else(|| match shape.kind {
        ShapeKind::Equation => hex_of(shape.line, wb).unwrap_or_else(|| "#000000".into()),
        _ => "#000000".into(),
    });
    let align = fm.align.unwrap_or(if text_box { ShapeTextAlign::Left } else { ShapeTextAlign::Center });
    let anchor = fm.anchor.unwrap_or(if text_box { ShapeTextAnchor::Top } else { ShapeTextAnchor::Middle });
    let (x, text_anchor) = match align {
        ShapeTextAlign::Left => (4.0, "start"),
        ShapeTextAlign::Center => (w / 2.0, "middle"),
        ShapeTextAlign::Right => (w - 4.0, "end"),
    };
    let lines: Vec<&str> = shape.text.lines().take(200).collect();
    let block_h = lines.len().max(1) as f32 * size * 1.2;
    let top = match anchor {
        ShapeTextAnchor::Top => 2.0,
        ShapeTextAnchor::Middle => (h - block_h) / 2.0,
        ShapeTextAnchor::Bottom => h - 2.0 - block_h,
    };
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        let y = top + size * 0.9 + i as f32 * size * 1.2;
        let _ = write!(out, "<text x=\"{}\" y=\"{}\" font-size=\"{}\" text-anchor=\"{text_anchor}\" fill=\"{color}\"", num(x), num(y), num(size));
        if fm.bold || shape.kind == ShapeKind::WordArt {
            out.push_str(" font-weight=\"bold\"");
        }
        if fm.italic || shape.kind == ShapeKind::Equation {
            out.push_str(" font-style=\"italic\"");
        }
        if let Some(font) = &fm.font {
            let _ = write!(out, " font-family=\"{}\"", esc(font));
        }
        let _ = write!(out, ">{}</text>", esc(line));
    }
    out
}

/// One shape as SVG in local coordinates (its rect is `w`×`h` at 0,0).
fn shape_svg(shape: &Shape, wb: &Workbook, w: f32, h: f32) -> String {
    let paint = paint_attrs(shape, wb);
    let mut out = String::new();
    if let Some(c) = &shape.format.connector {
        if !shape.format.no_line {
            let color = hex_of(shape.line, wb).unwrap_or_else(|| "#000000".into());
            let width = shape.format.stroke_width_pt().unwrap_or(1.5).clamp(0.1, 100.0);
            let route = c.local_route((0.0, 0.0, w, h));
            let (s, e) = (route.first().copied().unwrap_or((0.0, 0.0)), route.last().copied().unwrap_or((w, h)));
            let points: Vec<String> = route.iter().map(|q| format!("{},{}", num(q.0), num(q.1))).collect();
            let dash = gridcraft_model::preset::dash_pattern(&shape.format.dash)
                .map_or(String::new(), |(a, b)| format!(" stroke-dasharray=\"{},{}\"", num(a), num(b)));
            let _ = write!(
                out,
                "<polyline points=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{}\"{dash}/>",
                points.join(" "),
                num(width as f32)
            );
            for (head, tip, from) in [
                (c.head_end, e, route.get(route.len().saturating_sub(2)).copied().unwrap_or(s)),
                (c.head_start, s, route.get(1).copied().unwrap_or(e)),
            ] {
                let d = (tip.0 - from.0, tip.1 - from.1);
                let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(0.001);
                let poly = gridcraft_model::preset::arrowhead_poly(head, tip, (d.0 / l, d.1 / l), 12.0);
                if poly.len() >= 3 {
                    let pts: Vec<String> = poly.iter().map(|q| format!("{},{}", num(q.0), num(q.1))).collect();
                    let _ = write!(out, "<polygon points=\"{}\" fill=\"{color}\"/>", pts.join(" "));
                }
            }
        }
        out.push_str(&shape_text_svg(shape, wb, w, h));
        return out;
    }
    if !shape.format.preset.is_empty() {
        match gridcraft_model::preset::preset_subpaths_aspect(&shape.format.preset, &shape.format.adj, w / h.max(0.01)) {
            Some(subs) => {
                // Line-only subpaths (fold/leader/accent lines) stroke
                // separately; inside the even-odd fill path they would
                // punch sliver holes in the shape.
                let path_of = |want_line: bool| {
                    let mut d = String::new();
                    for sub in subs.iter().filter(|s| gridcraft_model::preset::is_line_subpath(s) == want_line) {
                        for (i, q) in sub.iter().enumerate() {
                            let _ = write!(d, "{}{},{} ", if i == 0 { "M" } else { "L" }, num(q.0 * w), num(q.1 * h));
                        }
                        d.push_str("Z ");
                    }
                    d
                };
                let dash = gridcraft_model::preset::dash_pattern(&shape.format.dash)
                    .map_or(String::new(), |(a, b)| format!(" stroke-dasharray=\"{},{}\"", num(a), num(b)));
                let _ = write!(out, "<path d=\"{}\" fill-rule=\"evenodd\"{paint}{dash}/>", path_of(false));
                let lines = path_of(true);
                if !lines.is_empty() && !shape.format.no_line {
                    let color = hex_of(shape.line, wb).unwrap_or_else(|| "#000000".into());
                    let width = shape.format.stroke_width_pt().unwrap_or(0.75).clamp(0.1, 100.0);
                    let _ = write!(out, "<path d=\"{lines}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{}\"{dash}/>", num(width as f32));
                }
            }
            None => {
                let _ = write!(out, "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\"{paint}/>", num(w), num(h));
            }
        }
        out.push_str(&shape_text_svg(shape, wb, w, h));
        return out;
    }
    match shape.kind {
        ShapeKind::Ellipse => {
            let _ = write!(out, "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"{paint}/>", num(w / 2.0), num(h / 2.0), num(w / 2.0), num(h / 2.0));
        }
        ShapeKind::Triangle => {
            let _ = write!(out, "<polygon points=\"{},0 {w},{h} 0,{h}\"{paint}/>", num(w / 2.0), w = num(w), h = num(h));
        }
        ShapeKind::RoundedRectangle => {
            let r = (w.min(h) * 0.15).max(1.0);
            let _ = write!(out, "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"{}\"{paint}/>", num(w), num(h), num(r));
        }
        ShapeKind::Line | ShapeKind::Arrow => {
            if !shape.format.no_line {
                let color = hex_of(shape.line, wb).or_else(|| hex_of(shape.fill, wb)).unwrap_or_else(|| "#000000".into());
                let width = shape.format.stroke_width_pt().unwrap_or(1.0).clamp(0.1, 100.0);
                let _ = write!(
                    out,
                    "<line x1=\"0\" y1=\"0\" x2=\"{}\" y2=\"{}\" stroke=\"{color}\" stroke-width=\"{}\"/>",
                    num(w),
                    num(h),
                    num(width as f32)
                );
                if shape.kind == ShapeKind::Arrow {
                    let ang = h.atan2(w);
                    let al = 10.0f32.min(w.max(h));
                    let p = |da: f32| format!("{},{}", num(w - al * (ang + da).cos()), num(h - al * (ang + da).sin()));
                    let _ = write!(out, "<polygon points=\"{},{} {} {}\" fill=\"{color}\"/>", num(w), num(h), p(0.42), p(-0.42));
                }
            }
        }
        ShapeKind::Ink => {
            let color = hex_of(shape.line, wb).unwrap_or_else(|| "#000000".into());
            let width = shape.format.stroke_width_pt().unwrap_or(2.0).clamp(0.1, 100.0);
            let points: Vec<String> = shape
                .text
                .split(';')
                .take(10_000)
                .filter_map(|p| {
                    let (x, y) = p.split_once(',')?;
                    let (x, y) = (x.trim().parse::<f32>().ok()?, y.trim().parse::<f32>().ok()?);
                    (x.is_finite() && y.is_finite()).then_some(format!("{},{}", num(x), num(y)))
                })
                .collect();
            if points.len() > 1 {
                let _ = write!(
                    out,
                    "<polyline points=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
                    points.join(" "),
                    num(width as f32)
                );
            }
        }
        ShapeKind::Icon => {
            // The icon glyphs live in the UI crate; the graphic carries a
            // labelled box instead (the payload keeps the real icon).
            let _ = write!(out, "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"#eef2f7\" stroke=\"#8a94a6\"/>", num(w), num(h));
            let _ = write!(
                out,
                "<text x=\"{}\" y=\"{}\" font-size=\"11\" text-anchor=\"middle\" fill=\"#333333\">{}</text>",
                num(w / 2.0),
                num(h / 2.0 + 4.0),
                esc(&shape.text)
            );
        }
        ShapeKind::Rectangle | ShapeKind::TextBox | ShapeKind::WordArt | ShapeKind::Equation | ShapeKind::Connector => {
            let _ = write!(out, "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\"{paint}/>", num(w), num(h));
        }
    }
    out.push_str(&shape_text_svg(shape, wb, w, h));
    out
}

/// A labelled box for objects with no graphic form of their own here
/// (slicers, form controls): caption text over a light rect.
fn labelled_svg(label: &str, sub: Option<&str>, w: f32, h: f32) -> String {
    let mut out = format!("<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"#f2f2f2\" stroke=\"#8a94a6\"/>", num(w), num(h));
    let _ = write!(out, "<text x=\"{}\" y=\"16\" font-size=\"11\" font-weight=\"bold\" fill=\"#222222\">{}</text>", num(6.0), esc(label));
    if let Some(sub) = sub.filter(|s| !s.is_empty()) {
        let _ = write!(out, "<text x=\"6\" y=\"32\" font-size=\"11\" fill=\"#444444\">{}</text>", esc(sub));
    }
    out
}

fn control_label(control: &FormControl) -> (String, Option<String>) {
    let sub = match control.kind {
        gridcraft_model::ControlKind::Button => None,
        _ => Some(format!("{} ({}\u{2013}{})", control.value, control.min, control.max)),
    };
    let label = if control.text.trim().is_empty() { control.display_name() } else { control.text.clone() };
    (label, sub)
}

/// Whether a picture's bytes may be embedded in the SVG/HTML graphic:
/// raster formats only, never SVG (which could carry script).
fn embeddable_image(image: &Image) -> bool {
    matches!(image.mime.as_str(), "image/png" | "image/jpeg" | "image/gif" | "image/bmp") && image.data.len() <= MAX_IMAGE_BYTES
}

/// An SVG picture's markup, when it is safe to publish or accept: the
/// same validation a pasted SVG picture passes, so a picture that
/// arrived in a workbook file with a script or an external reference is
/// never put on the clipboard as a graphic. (It still travels in the
/// object payload only when it passes; see `parse_object`.)
fn svg_image(image: &Image) -> Option<&str> {
    if !image.mime.split(';').next().unwrap_or("").trim().eq_ignore_ascii_case("image/svg+xml") {
        return None;
    }
    crate::svg_picture::validate_svg(&image.data).ok()?;
    std::str::from_utf8(&image.data).ok()
}

fn render_svg(wb: &Workbook, sheet: usize, objects: &[CopiedObject], placed: &[Rect], width: f32, height: f32) -> String {
    let mut out = String::new();
    let _ = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\" font-family=\"Helvetica,Arial,sans-serif\">",
        num(width * 96.0 / 72.0),
        num(height * 96.0 / 72.0),
        num(width),
        num(height)
    );
    for (object, &(x, y, w, h)) in objects.iter().zip(placed) {
        match object {
            CopiedObject::Chart { chart, .. } => {
                out.push_str(&crate::chart_svg::chart_svg_at(wb, sheet, chart, x, y));
            }
            CopiedObject::Image(image) => {
                if svg_image(image).is_some() {
                    // Embedded as a data: image at its placed size, not
                    // inlined: its ids cannot collide with the composite's,
                    // and a reader that will not run it shows nothing
                    // rather than half a drawing.
                    let _ = write!(
                        out,
                        "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\" href=\"data:image/svg+xml;base64,{}\"/>",
                        num(x),
                        num(y),
                        num(w),
                        num(h),
                        base64_encode(&image.data)
                    );
                } else if embeddable_image(image) {
                    let _ = write!(
                        out,
                        "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\" href=\"data:{};base64,{}\"/>",
                        num(x),
                        num(y),
                        num(w),
                        num(h),
                        image.mime,
                        base64_encode(&image.data)
                    );
                } else {
                    let _ = write!(out, "<g transform=\"translate({} {})\">{}</g>", num(x), num(y), labelled_svg("Picture", Some(&image.alt), w, h));
                }
            }
            CopiedObject::Shape(shape) => {
                let rotate = if shape.rotation.is_finite() && shape.rotation != 0.0 {
                    format!(" rotate({} {} {})", num(shape.rotation), num(w / 2.0), num(h / 2.0))
                } else {
                    String::new()
                };
                let _ = write!(out, "<g transform=\"translate({} {}){rotate}\">{}</g>", num(x), num(y), shape_svg(shape, wb, w, h));
            }
            CopiedObject::Slicer(slicer) => {
                let label = if slicer.caption.trim().is_empty() { slicer.column.clone() } else { slicer.caption.clone() };
                let sub = slicer.selected.as_ref().map(|v| v.join(", "));
                let _ = write!(out, "<g transform=\"translate({} {})\">{}</g>", num(x), num(y), labelled_svg(&label, sub.as_deref(), w, h));
            }
            CopiedObject::Group(_) => {} // members render themselves
            CopiedObject::Control(control) => {
                let (label, sub) = control_label(control);
                let _ = write!(out, "<g transform=\"translate({} {})\">{}</g>", num(x), num(y), labelled_svg(&label, sub.as_deref(), w, h));
            }
        }
    }
    out.push_str("</svg>");
    out
}

/// Moves/scales chart primitives into the composite graphic.
fn place_prims(prims: Vec<Prim>, dx: f32, dy: f32, scale: f32) -> Vec<Prim> {
    let pt = |p: [f32; 2]| [dx + p[0] * scale, dy + p[1] * scale];
    prims
        .into_iter()
        .map(|p| match p {
            Prim::Rect { x, y, w, h, fill, stroke, radius } => Prim::Rect {
                x: dx + x * scale,
                y: dy + y * scale,
                w: w * scale,
                h: h * scale,
                fill,
                stroke: stroke.map(|(c, s)| (c, s * scale)),
                radius: radius * scale,
            },
            Prim::Line { pts, color, width, dash } => Prim::Line { pts: pts.into_iter().map(pt).collect(), color, width: width * scale, dash },
            Prim::Polygon { pts, fill, stroke } => {
                Prim::Polygon { pts: pts.into_iter().map(pt).collect(), fill, stroke: stroke.map(|(c, s)| (c, s * scale)) }
            }
            Prim::Wedge { cx, cy, r_outer, r_inner, a0, a1, fill, stroke } => Prim::Wedge {
                cx: dx + cx * scale,
                cy: dy + cy * scale,
                r_outer: r_outer * scale,
                r_inner: r_inner * scale,
                a0,
                a1,
                fill,
                stroke: stroke.map(|(c, s)| (c, s * scale)),
            },
            Prim::Circle { cx, cy, r, fill, stroke } => {
                Prim::Circle { cx: dx + cx * scale, cy: dy + cy * scale, r: r * scale, fill, stroke: stroke.map(|(c, s)| (c, s * scale)) }
            }
            Prim::Text { x, y, text, size, color, bold, align, valign, rotation } => {
                Prim::Text { x: dx + x * scale, y: dy + y * scale, text, size: size * scale, color, bold, align, valign, rotation }
            }
        })
        .collect()
}

/// A shape as raster primitives in composite coordinates. Text is not
/// rasterised (the chart rasteriser skips text primitives), so the PNG is
/// the shapes/charts/pictures without captions; the SVG carries the text.
fn shape_prims(shape: &Shape, wb: &Workbook, rect: Rect, scale: f32) -> Vec<Prim> {
    let (x, y, w, h) = (rect.0 * scale, rect.1 * scale, rect.2 * scale, rect.3 * scale);
    let fill = if shape.format.no_fill { None } else { rgba_of(shape.fill, wb) };
    let line = if shape.format.no_line { None } else { rgba_of(shape.line, wb) };
    let stroke = line.map(|c| (c, (shape.format.stroke_width_pt().unwrap_or(0.75).clamp(0.1, 100.0) as f32) * scale));
    let angle = if shape.rotation.is_finite() { shape.rotation.to_radians() } else { 0.0 };
    let (sn, cs) = angle.sin_cos();
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let turn = |[px, py]: [f32; 2]| {
        let (dx, dy) = (px - cx, py - cy);
        [cx + dx * cs - dy * sn, cy + dx * sn + dy * cs]
    };
    let polygon = |pts: Vec<[f32; 2]>, fill: Option<[u8; 4]>| match fill {
        Some(f) => vec![Prim::Polygon { pts, fill: f, stroke }],
        None => vec![Prim::Line {
            pts: pts.iter().copied().chain(pts.first().copied()).collect(),
            color: line.unwrap_or([0, 0, 0, 0]),
            width: stroke.map(|(_, s)| s).unwrap_or(0.0),
            dash: false,
        }],
    };
    if let Some(c) = &shape.format.connector {
        if shape.format.no_line {
            return Vec::new();
        }
        let color = line.or(fill).unwrap_or([0, 0, 0, 255]);
        let width = (shape.format.stroke_width_pt().unwrap_or(1.5).clamp(0.1, 100.0) as f32) * scale;
        let route = c.local_route((x, y, w, h));
        let (s, e) = (route.first().copied().unwrap_or((x, y)), route.last().copied().unwrap_or((x + w, y + h)));
        let mut prims = vec![Prim::Line {
            pts: route.iter().map(|q| [q.0, q.1]).collect(),
            color,
            width,
            dash: gridcraft_model::preset::dash_pattern(&shape.format.dash).is_some(),
        }];
        for (head, tip, from) in
            [(c.head_end, e, route.get(route.len().saturating_sub(2)).copied().unwrap_or(s)), (c.head_start, s, route.get(1).copied().unwrap_or(e))]
        {
            let d = (tip.0 - from.0, tip.1 - from.1);
            let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(0.001);
            let poly = gridcraft_model::preset::arrowhead_poly(head, tip, (d.0 / l, d.1 / l), 12.0 * scale);
            if poly.len() >= 3 {
                prims.push(Prim::Polygon { pts: poly.iter().map(|q| [q.0, q.1]).collect(), fill: color, stroke: None });
            }
        }
        return prims;
    }
    if !shape.format.preset.is_empty()
        && let Some(subs) = gridcraft_model::preset::preset_subpaths_aspect(&shape.format.preset, &shape.format.adj, w / h.max(0.01))
    {
        let (pts, tris) = gridcraft_model::preset::triangulate_subpaths(&subs);
        let mut prims: Vec<Prim> = Vec::new();
        if let Some(f) = fill {
            for t in &tris {
                prims.push(Prim::Polygon { pts: t.iter().map(|&i| turn([x + pts[i].0 * w, y + pts[i].1 * h])).collect(), fill: f, stroke: None });
            }
        }
        for sub in &subs {
            let mut line_pts: Vec<[f32; 2]> = sub.iter().map(|q| turn([x + q.0 * w, y + q.1 * h])).collect();
            if let Some(first) = line_pts.first().copied() {
                line_pts.push(first);
            }
            prims.push(Prim::Line {
                pts: line_pts,
                color: line.unwrap_or([0, 0, 0, 0]),
                width: stroke.map(|(_, s)| s).unwrap_or(0.0),
                dash: gridcraft_model::preset::dash_pattern(&shape.format.dash).is_some(),
            });
        }
        return prims;
    }
    match shape.kind {
        ShapeKind::Ellipse => {
            let pts: Vec<[f32; 2]> = (0..48)
                .map(|i| {
                    let a = i as f32 / 48.0 * std::f32::consts::TAU;
                    turn([cx + w / 2.0 * a.cos(), cy + h / 2.0 * a.sin()])
                })
                .collect();
            polygon(pts, fill)
        }
        ShapeKind::Triangle => polygon(vec![turn([x + w / 2.0, y]), turn([x + w, y + h]), turn([x, y + h])], fill),
        ShapeKind::Line | ShapeKind::Arrow => {
            if shape.format.no_line {
                return Vec::new();
            }
            let color = line.or(fill).unwrap_or([0, 0, 0, 255]);
            let width = (shape.format.stroke_width_pt().unwrap_or(1.0).clamp(0.1, 100.0) as f32) * scale;
            let mut prims = vec![Prim::Line { pts: vec![turn([x, y]), turn([x + w, y + h])], color, width, dash: false }];
            if shape.kind == ShapeKind::Arrow {
                let ang = h.atan2(w);
                let al = 10.0 * scale;
                let p = |da: f32| turn([x + w - al * (ang + da).cos(), y + h - al * (ang + da).sin()]);
                prims.push(Prim::Polygon { pts: vec![turn([x + w, y + h]), p(0.42), p(-0.42)], fill: color, stroke: None });
            }
            prims
        }
        ShapeKind::Ink => {
            let pts: Vec<[f32; 2]> = shape
                .text
                .split(';')
                .take(10_000)
                .filter_map(|p| {
                    let (px, py) = p.split_once(',')?;
                    let (px, py) = (px.trim().parse::<f32>().ok()?, py.trim().parse::<f32>().ok()?);
                    (px.is_finite() && py.is_finite()).then_some([(rect.0 + px) * scale, (rect.1 + py) * scale])
                })
                .collect();
            if pts.len() > 1 {
                vec![Prim::Line {
                    pts,
                    color: line.unwrap_or([0, 0, 0, 255]),
                    width: (shape.format.stroke_width_pt().unwrap_or(2.0).clamp(0.1, 100.0) as f32) * scale,
                    dash: false,
                }]
            } else {
                Vec::new()
            }
        }
        ShapeKind::RoundedRectangle if angle == 0.0 => {
            vec![Prim::Rect { x, y, w, h, fill, stroke, radius: (w.min(h) * 0.15).max(1.0) }]
        }
        _ => polygon(vec![turn([x, y]), turn([x + w, y]), turn([x + w, y + h]), turn([x, y + h])], fill),
    }
}

/// The PNG flavour: shapes and charts rasterised (chart text included in
/// the primitives but skipped by the rasteriser), pictures composited over
/// them. A single PNG picture pastes as its own bytes.
fn render_png(wb: &Workbook, sheet: usize, objects: &[CopiedObject], placed: &[Rect], width: f32, height: f32) -> Vec<u8> {
    if let [CopiedObject::Image(image)] = objects
        && image.mime == "image/png"
        && image.data.len() <= MAX_IMAGE_BYTES
    {
        return (*image.data).clone();
    }
    // 144 dpi (2 px per point), capped so a huge selection stays bounded.
    let scale = (2.0f32).min(4096.0 / width).min(4096.0 / height).max(0.05);
    let (pw, ph) = (((width * scale).ceil() as u32).max(1), ((height * scale).ceil() as u32).max(1));
    if u64::from(pw) * u64::from(ph) > 16 * 1024 * 1024 {
        return Vec::new();
    }
    let mut prims: Vec<Prim> = Vec::new();
    for (object, &rect) in objects.iter().zip(placed) {
        match object {
            CopiedObject::Chart { chart, .. } => {
                prims.extend(place_prims(crate::chart_svg::chart_prims(wb, sheet, chart), rect.0 * scale, rect.1 * scale, scale));
            }
            CopiedObject::Shape(shape) => prims.extend(shape_prims(shape, wb, rect, scale)),
            CopiedObject::Slicer(_) | CopiedObject::Control(_) => {
                prims.push(Prim::Rect {
                    x: rect.0 * scale,
                    y: rect.1 * scale,
                    w: rect.2 * scale,
                    h: rect.3 * scale,
                    fill: Some([242, 242, 242, 255]),
                    stroke: Some(([138, 148, 166, 255], scale)),
                    radius: 0.0,
                });
            }
            CopiedObject::Image(_) | CopiedObject::Group(_) => {}
        }
    }
    let mut rgba = gridcraft_chart::rasterize(&prims, pw, ph, [0, 0, 0, 0]);
    if rgba.len() != (pw as usize) * (ph as usize) * 4 {
        return Vec::new();
    }
    // Pictures over the rasterised shapes (z-order between pictures and
    // shapes is approximated; the SVG keeps the true order).
    for (object, &rect) in objects.iter().zip(placed) {
        if let CopiedObject::Image(image) = object
            && embeddable_image(image)
            && let Ok(decoded) = image::load_from_memory(&image.data)
        {
            let (tw, th) = (((rect.2 * scale).round() as u32).max(1), ((rect.3 * scale).round() as u32).max(1));
            let resized = decoded.resize_exact(tw, th, image::imageops::FilterType::Triangle).to_rgba8();
            let (ox, oy) = ((rect.0 * scale).round() as i64, (rect.1 * scale).round() as i64);
            for (px, py, pixel) in resized.enumerate_pixels() {
                let (dx, dy) = (ox + i64::from(px), oy + i64::from(py));
                if dx < 0 || dy < 0 || dx >= i64::from(pw) || dy >= i64::from(ph) {
                    continue;
                }
                let i = ((dy as usize) * (pw as usize) + dx as usize) * 4;
                let a = u32::from(pixel.0[3]);
                for c in 0..3 {
                    rgba[i + c] = ((u32::from(pixel.0[c]) * a + u32::from(rgba[i + c]) * (255 - a)) / 255) as u8;
                }
                rgba[i + 3] = rgba[i + 3].max(pixel.0[3]);
            }
        }
    }
    let mut png = Vec::new();
    match image::RgbaImage::from_raw(pw, ph, rgba) {
        Some(img) if img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).is_ok() => png,
        _ => Vec::new(),
    }
}

/// Reads and validates the payload in `html`. Everything here is untrusted:
/// sizes are capped before parsing, and each object is checked field by
/// field before it may enter a workbook.
pub(crate) fn parse_payload(html: &str) -> Result<ExternalPayload, String> {
    if html.len() > MAX_HTML_BYTES {
        return Err("the copied objects are too large to paste".into());
    }
    let rest = html.split(MARKER).nth(1).ok_or("the clipboard holds no GridCraft objects")?;
    let (_token, rest) = rest.split_once(':').ok_or("the copied objects can't be read")?;
    let encoded = rest.split("-->").next().unwrap_or("");
    let encoded: String = encoded.chars().filter(|c| !c.is_whitespace()).collect();
    if encoded.len() > MAX_PAYLOAD_BYTES / 3 * 4 + 4 {
        return Err("the copied objects are too large to paste".into());
    }
    let bytes = base64_decode(&encoded).ok_or("the copied objects can't be read")?;
    if bytes.len() > MAX_PAYLOAD_BYTES {
        return Err("the copied objects are too large to paste".into());
    }
    let value: Json = serde_json::from_slice(&bytes).map_err(|_| "the copied objects can't be read".to_string())?;
    if value.get("v").and_then(Json::as_u64) != Some(1) {
        return Err("the copied objects are from a newer GridCraft and can't be pasted here".into());
    }
    let entries = value.get("objects").and_then(Json::as_array).ok_or("the copied objects can't be read")?;
    if entries.is_empty() || entries.len() > MAX_OBJECTS {
        return Err("the copied objects can't be read".into());
    }
    let mut objects = Vec::with_capacity(entries.len());
    let mut images_total = 0usize;
    for entry in entries {
        objects.push(parse_object(entry, &mut images_total)?);
    }
    let macros = parse_macros(&value)?;
    let missing_macros = parse_missing_macros(&value)?;
    Ok(ExternalPayload { objects, macros, missing_macros })
}

fn parse_object(entry: &Json, images_total: &mut usize) -> Result<CopiedObject, String> {
    let kind = entry.get("kind").and_then(Json::as_str).unwrap_or("");
    let body = entry.get(kind).ok_or("the copied objects can't be read")?;
    let serialized = body.to_string().len();
    let object = match kind {
        "chart" => {
            let chart: Chart = serde_json::from_value(body.clone()).map_err(|_| "a copied chart can't be read".to_string())?;
            if chart.series.len() > 256 {
                return Err("a copied chart has too many series".into());
            }
            check_anchor(&chart.anchor)?;
            CopiedObject::Chart { chart: Box::new(chart), preserved: None }
        }
        "image" => {
            let image: Image = serde_json::from_value(body.clone()).map_err(|_| "a copied picture can't be read".to_string())?;
            if !(embeddable_image(&image) || svg_image(&image).is_some()) || image.data.is_empty() || image.alt.len() > MAX_TEXT_BYTES {
                return Err("a copied picture can't be pasted".into());
            }
            *images_total += image.data.len();
            if *images_total > MAX_IMAGES_TOTAL {
                return Err("the copied pictures are too large to paste".into());
            }
            check_anchor(&image.anchor)?;
            CopiedObject::Image(image)
        }
        "shape" => {
            let shape: Shape = serde_json::from_value(body.clone()).map_err(|_| "a copied shape can't be read".to_string())?;
            if shape.text.len() > MAX_TEXT_BYTES || shape.format.font.as_ref().is_some_and(|f| f.len() > 256) || !shape.rotation.is_finite() {
                return Err("a copied shape can't be pasted".into());
            }
            check_anchor(&shape.anchor)?;
            CopiedObject::Shape(shape)
        }
        "slicer" => {
            let slicer: Slicer = serde_json::from_value(body.clone()).map_err(|_| "a copied slicer can't be read".to_string())?;
            if slicer.table.len() > 1024
                || slicer.column.len() > 1024
                || slicer.caption.len() > MAX_TEXT_BYTES
                || slicer.columns == 0
                || slicer.columns > 100
                || slicer.selected.as_ref().is_some_and(|v| v.len() > 10_000 || v.iter().any(|s| s.len() > MAX_TEXT_BYTES))
            {
                return Err("a copied slicer can't be pasted".into());
            }
            check_anchor(&slicer.anchor)?;
            CopiedObject::Slicer(slicer)
        }
        "control" => {
            let control: FormControl = serde_json::from_value(body.clone()).map_err(|_| "a copied control can't be read".to_string())?;
            control.check_numbers().map_err(|e| format!("a copied control can't be pasted: {e}"))?;
            if control.name.len() > MAX_TEXT_BYTES || control.text.len() > MAX_TEXT_BYTES || control.link.as_ref().is_some_and(|l| l.len() > 4096) {
                return Err("a copied control can't be pasted".into());
            }
            check_anchor(&control.anchor)?;
            CopiedObject::Control(control)
        }
        "group" => {
            let group: gridcraft_model::ObjectGroup = serde_json::from_value(body.clone()).map_err(|_| "a copied group can't be read".to_string())?;
            if group.members.len() > 4096 || group.name.len() > MAX_TEXT_BYTES {
                return Err("a copied group can't be pasted".into());
            }
            check_anchor(&group.anchor)?;
            CopiedObject::Group(group)
        }
        _ => return Err("the copied objects can't be read".into()),
    };
    if kind != "image" && serialized > MAX_OBJECT_BYTES {
        return Err("a copied object is too large to paste".into());
    }
    Ok(object)
}

fn check_anchor(anchor: &Anchor) -> Result<(), String> {
    let ok = anchor.cell.col < gridcraft_core::MAX_COLS
        && anchor.cell.row < gridcraft_core::MAX_ROWS
        && [anchor.dx, anchor.dy].iter().all(|v| v.is_finite() && v.abs() <= 100_000.0)
        && [anchor.width, anchor.height].iter().all(|v| v.is_finite() && (0.0..=100_000.0).contains(v));
    if ok { Ok(()) } else { Err("a copied object is placed outside the sheet".into()) }
}

fn parse_macros(value: &Json) -> Result<Vec<Macro>, String> {
    let entries = match value.get("macros") {
        None => return Ok(Vec::new()),
        Some(v) => v.as_array().ok_or("the copied objects can't be read")?,
    };
    if entries.len() > MAX_PAYLOAD_MACROS {
        return Err("the copied buttons carry too many macros".into());
    }
    let mut macros = Vec::with_capacity(entries.len());
    for entry in entries {
        if entry.to_string().len() > MAX_OBJECT_BYTES {
            return Err("a copied button's macro is too large to paste".into());
        }
        let mac: Macro = serde_json::from_value(entry.clone()).map_err(|_| "a copied button's macro can't be read".to_string())?;
        crate::macros::check(&mac).map_err(|e| format!("a copied button's macro can't be pasted: {e}"))?;
        macros.push(mac);
    }
    Ok(macros)
}

fn parse_missing_macros(value: &Json) -> Result<Vec<String>, String> {
    let entries = match value.get("missingMacros") {
        None => return Ok(Vec::new()),
        Some(v) => v.as_array().ok_or("the copied objects can't be read")?,
    };
    if entries.len() > MAX_OBJECTS {
        return Err("the copied objects can't be read".into());
    }
    entries
        .iter()
        .map(|v| {
            v.as_str()
                .filter(|s| !s.is_empty() && s.chars().count() <= gridcraft_model::MAX_MACRO_NAME)
                .map(str::to_string)
                .ok_or_else(|| "the copied objects can't be read".to_string())
        })
        .collect()
}
