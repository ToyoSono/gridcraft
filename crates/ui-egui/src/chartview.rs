//! Floating objects on the sheet: charts (rendered by `gridcraft-chart` into primitives that
//! we paint with egui), pictures, shapes, equations, slicers and form controls (`form_controls.rs`).

use std::sync::Arc;

use egui::epaint::{PathShape, PathStroke};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, pos2, vec2};
use gridcraft_chart::{ChartLabels, HAlign, Prim, VAlign};
use gridcraft_engine::model::{Anchor, ObjKind, ObjRef, ShapeKind, Sheet, Workbook};

use crate::SheetApp;
use crate::grid::Geo;
use crate::theme::{self, Tokens};

fn rgba(c: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

struct EguiMeasure<'a> {
    painter: &'a Painter,
    z: f32,
}

impl gridcraft_chart::Measure for EguiMeasure<'_> {
    fn text_width(&self, text: &str, size: f32, bold: bool) -> f32 {
        let font = if bold { theme::ui_bold(size * self.z) } else { theme::ui_font(size * self.z) };
        self.painter.layout_no_wrap(text.to_string(), font, Color32::BLACK).size().x / self.z.max(0.01)
    }

    fn pixels_per_unit(&self) -> f32 {
        self.z * self.painter.ctx().pixels_per_point()
    }
}

/// Paints `chart` (not necessarily on the sheet: the Recommended Charts preview) scaled to fit
/// `rect`.
pub fn paint_chart(p: &Painter, rect: Rect, wb: &Workbook, sheet: usize, chart: &gridcraft_engine::model::Chart) {
    let (w, h) = (chart.anchor.width.max(1.0), chart.anchor.height.max(1.0));
    let z = (rect.width() / w).min(rect.height() / h);
    if !(z.is_finite() && z > 0.0) {
        return;
    }
    let origin = rect.center() - vec2(w * z, h * z) / 2.0;
    let data = gridcraft_chart::resolve(wb, sheet, chart);
    let m = EguiMeasure { painter: p, z };
    let labels = ChartLabels { cumulative: crate::i18n::current(p.ctx()).tr("Cumulative %") };
    let prims = gridcraft_chart::render_with_labels(chart, &data, w, h, &m, &labels);
    paint_prims(&p.with_clip_rect(rect.intersect(p.clip_rect())), origin, &prims, z);
}

/// Paints chart primitives at `origin`, scaled by `z`.
pub fn paint_prims(p: &Painter, origin: Pos2, prims: &[Prim], z: f32) {
    let pt = |x: f32, y: f32| pos2(origin.x + x * z, origin.y + y * z);
    for prim in prims {
        match prim {
            Prim::Rect { x, y, w, h, fill, stroke, radius } => {
                let r = Rect::from_min_size(pt(*x, *y), vec2(w * z, h * z));
                if let Some(f) = fill {
                    p.rect_filled(r, radius * z, rgba(*f));
                }
                if let Some((c, wd)) = stroke {
                    p.rect_stroke(r, radius * z, Stroke::new(wd * z.max(0.5), rgba(*c)), StrokeKind::Inside);
                }
            }
            Prim::Line { pts, color, width, dash } => {
                let v: Vec<Pos2> = pts.iter().map(|q| pt(q[0], q[1])).collect();
                if v.len() < 2 {
                    continue;
                }
                if *dash {
                    p.extend(egui::Shape::dashed_line(&v, Stroke::new(width * z.max(0.5), rgba(*color)), 4.0 * z, 3.0 * z));
                } else {
                    p.add(PathShape::line(v, PathStroke::new(width * z.max(0.5), rgba(*color))));
                }
            }
            Prim::Polygon { pts, fill, stroke } => {
                let v: Vec<Pos2> = pts.iter().map(|q| pt(q[0], q[1])).collect();
                if v.len() < 3 {
                    continue;
                }
                // Polygons may be concave (areas): triangulate as a fan from the first point
                // when convex, else draw through a mesh of the closed path.
                let shape = PathShape { points: v.clone(), closed: true, fill: rgba(*fill), stroke: PathStroke::NONE };
                if is_convex(&v) {
                    p.add(shape);
                } else {
                    p.add(egui::Shape::mesh(area_mesh(&v, rgba(*fill))));
                }
                if let Some((c, w)) = stroke {
                    p.add(PathShape::closed_line(v, PathStroke::new(w * z.max(0.5), rgba(*c))));
                }
            }
            Prim::Wedge { cx, cy, r_outer, r_inner, a0, a1, fill, stroke } => {
                let c = pt(*cx, *cy);
                let steps = (((a1 - a0).abs() / 0.05).ceil() as usize).clamp(2, 400);
                let at = |a: f32, r: f32| pos2(c.x + r * z * a.sin(), c.y - r * z * a.cos());
                let mut mesh = egui::Mesh::default();
                let col = rgba(*fill);
                for i in 0..=steps {
                    let a = a0 + (a1 - a0) * i as f32 / steps as f32;
                    mesh.colored_vertex(at(a, *r_outer), col);
                    mesh.colored_vertex(if *r_inner > 0.0 { at(a, *r_inner) } else { c }, col);
                }
                for i in 0..steps as u32 {
                    let b = i * 2;
                    mesh.add_triangle(b, b + 1, b + 2);
                    mesh.add_triangle(b + 1, b + 3, b + 2);
                }
                p.add(egui::Shape::mesh(mesh));
                if let Some((sc, w)) = stroke {
                    let mut outline: Vec<Pos2> = (0..=steps).map(|i| at(a0 + (a1 - a0) * i as f32 / steps as f32, *r_outer)).collect();
                    if *r_inner > 0.0 {
                        outline.extend((0..=steps).rev().map(|i| at(a0 + (a1 - a0) * i as f32 / steps as f32, *r_inner)));
                    } else {
                        outline.push(c);
                    }
                    p.add(PathShape::closed_line(outline, PathStroke::new(w * z.max(0.5), rgba(*sc))));
                }
            }
            Prim::Circle { cx, cy, r, fill, stroke } => {
                if let Some(f) = fill {
                    p.circle_filled(pt(*cx, *cy), r * z, rgba(*f));
                }
                if let Some((c, w)) = stroke {
                    p.circle_stroke(pt(*cx, *cy), r * z, Stroke::new(w * z.max(0.5), rgba(*c)));
                }
            }
            Prim::Text { x, y, text, size, color, bold, align, valign, rotation } => {
                let font: FontId = if *bold { theme::ui_bold(size * z) } else { theme::ui_font(size * z) };
                let galley = p.layout_no_wrap(text.clone(), font, rgba(*color));
                let sz = galley.size();
                let ax = match align {
                    HAlign::Left => 0.0,
                    HAlign::Center => 0.5,
                    HAlign::Right => 1.0,
                };
                let ay = match valign {
                    VAlign::Top => 0.0,
                    VAlign::Middle => 0.5,
                    VAlign::Bottom => 1.0,
                };
                let anchor = pt(*x, *y);
                if *rotation == 0.0 {
                    p.galley(pos2(anchor.x - sz.x * ax, anchor.y - sz.y * ay), galley, rgba(*color));
                } else {
                    // Rotate about the anchor: offset the galley origin by the rotated alignment.
                    let (s, c) = rotation.sin_cos();
                    let off = vec2(-sz.x * ax, -sz.y * ay);
                    let rot = vec2(off.x * c - off.y * s, off.x * s + off.y * c);
                    let mut shape = egui::epaint::TextShape::new(anchor + rot, galley, rgba(*color));
                    shape.angle = *rotation;
                    p.add(shape);
                }
            }
        }
    }
}

fn is_convex(v: &[Pos2]) -> bool {
    let n = v.len();
    let mut sign = 0.0f32;
    for i in 0..n {
        let a = v[i];
        let b = v[(i + 1) % n];
        let c = v[(i + 2) % n];
        let cross = (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x);
        if cross.abs() > 1e-3 {
            if sign == 0.0 {
                sign = cross.signum();
            } else if cross.signum() != sign {
                return false;
            }
        }
    }
    true
}

/// Area charts produce "mountain" polygons whose bottom edge is a straight baseline: fill them
/// as vertical strips (exact for such shapes, acceptable for others).
fn area_mesh(v: &[Pos2], col: Color32) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    let n = v.len();
    if n < 3 {
        return mesh;
    }
    let half = n / 2;
    for i in 0..half.saturating_sub(1) {
        let a = v[i];
        let b = v[i + 1];
        let c = v[n - 2 - i];
        let d = v[n - 1 - i];
        let base = mesh.vertices.len() as u32;
        for q in [a, b, c, d] {
            mesh.colored_vertex(q, col);
        }
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    }
    mesh
}

/// The rectangle a shape's text is laid out in, inside its frame `r` at zoom `z`: Excel's
/// small insets, narrowed to the inscribed rectangle for an ellipse, to the wide lower half
/// for a triangle, and given a line's height about its middle for a line or arrow (whose
/// frame may be flat). Painting and the in-place editor share it, so text does not jump
/// when editing starts or ends.
pub(crate) fn shape_text_rect_preset(preset: &str, kind: ShapeKind, r: Rect, z: f32) -> Rect {
    if !preset.is_empty() {
        let (l, t, rr, b) = gridcraft_engine::model::preset::preset_text_insets(preset);
        let inner = Rect::from_min_max(
            pos2(r.left() + l * r.width(), r.top() + t * r.height()),
            pos2(r.right() - rr * r.width(), r.bottom() - b * r.height()),
        );
        if inner.is_positive() {
            return inner;
        }
    }
    shape_text_rect(kind, r, z)
}

pub(crate) fn shape_text_rect(kind: ShapeKind, r: Rect, z: f32) -> Rect {
    let inset = vec2(7.2, 3.6) * z;
    let inner = Rect::from_min_max(r.min + inset, r.max - inset);
    let inner = if inner.is_positive() { inner } else { r };
    match kind {
        ShapeKind::Ellipse => Rect::from_center_size(inner.center(), inner.size() * std::f32::consts::FRAC_1_SQRT_2),
        ShapeKind::Triangle => Rect::from_min_max(
            pos2(inner.center().x - inner.width() / 4.0, inner.center().y),
            pos2(inner.center().x + inner.width() / 4.0, inner.bottom()),
        ),
        ShapeKind::Line | ShapeKind::Arrow => Rect::from_center_size(r.center(), vec2(inner.width().max(1.0), (20.0 * z).max(inner.height()))),
        _ => inner,
    }
}

/// A shape's text with its formatting: size, bold/italic, typeface, colour, outline, horizontal
/// alignment and vertical anchor. Shapes other than text boxes default to white text centred in
/// the shape; text boxes to black text at the top left.
fn paint_shape_text(p: &Painter, wb: &Workbook, sp: &gridcraft_engine::model::Shape, r: Rect, z: f32) {
    use gridcraft_engine::model::{ShapeTextAlign, ShapeTextAnchor};
    let f = &sp.format;
    let word_art = sp.kind == ShapeKind::WordArt;
    let text_box = sp.kind == ShapeKind::TextBox;
    let align = f.align.unwrap_or(if text_box { ShapeTextAlign::Left } else { ShapeTextAlign::Center });
    let anchor = f.anchor.unwrap_or(if text_box { ShapeTextAnchor::Top } else { ShapeTextAnchor::Middle });
    let default_color = if text_box || word_art { Color32::BLACK } else { Color32::WHITE };
    let color = f.text_color.and_then(|c| c.resolve(&wb.theme)).map(theme::color32).unwrap_or(default_color);
    // Default 14 px (as before); a set size is in points.
    let size = f.font_size.map_or(14.0, |pt| pt * 96.0 / 72.0).clamp(1.0, 2000.0) * z;
    let family = theme::cell_family(f.font.as_deref().unwrap_or(""), f.bold, f.italic);
    let tr = shape_text_rect_preset(&sp.format.preset, sp.kind, r, z);
    let width = tr.width().max(1.0);
    let mut job = egui::text::LayoutJob::simple(sp.text.clone(), FontId::new(size, family), color, width);
    job.halign = match align {
        ShapeTextAlign::Left => egui::Align::LEFT,
        ShapeTextAlign::Center => egui::Align::Center,
        ShapeTextAlign::Right => egui::Align::RIGHT,
    };
    let g = p.layout_job(job);
    let x = match align {
        ShapeTextAlign::Left => tr.left(),
        ShapeTextAlign::Center => tr.center().x,
        ShapeTextAlign::Right => tr.right(),
    };
    let y = match anchor {
        ShapeTextAnchor::Top => tr.top(),
        ShapeTextAnchor::Middle => tr.center().y - g.size().y / 2.0,
        ShapeTextAnchor::Bottom => tr.bottom() - g.size().y,
    };
    let pos = pos2(x, y);
    let clip = p.with_clip_rect(r.union(tr).intersect(p.clip_rect()));
    // WordArt's drop shadow: the text again, offset down and right, under everything else.
    if let Some(sc) = f.text_shadow.and_then(|c| c.resolve(&wb.theme)).map(theme::color32) {
        let d = (size * 0.05).clamp(1.0, 24.0);
        clip.galley_with_override_text_color(pos + vec2(d, d), g.clone(), sc);
    }
    // egui has no stroked text: the outline is the text drawn in the outline colour, offset in
    // eight directions by the outline width, under the filled text.
    if let Some((c, w)) = f.text_outline
        && let Some(oc) = c.resolve(&wb.theme).map(theme::color32)
    {
        let d = (w * 96.0 / 72.0 * z / 2.0).clamp(0.5, 20.0);
        for (dx, dy) in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] {
            clip.galley_with_override_text_color(pos + vec2(dx * d, dy * d), g.clone(), oc);
        }
    }
    clip.galley(pos, g, color);
}

/// Resolves and renders `ch` (chart `ci` of sheet `si`), at zoom `z`.
fn render_chart(p: &Painter, z: f32, wb: &Workbook, si: usize, ch: &gridcraft_engine::model::Chart) -> Vec<Prim> {
    #[cfg(test)]
    tests::RENDERS.with(|c| c.set(c.get() + 1));
    let data = gridcraft_chart::resolve(wb, si, ch);
    let m = EguiMeasure { painter: p, z };
    let labels = ChartLabels { cumulative: crate::i18n::current(p.ctx()).tr("Cumulative %") };
    gridcraft_chart::render_with_labels(ch, &data, ch.anchor.width, ch.anchor.height, &m, &labels)
}

/// The primitives of chart `ci` of sheet `si`: from the frame cache when the workbook, zoom and
/// screen scale are those it was rendered for, else rendered now (see [`crate::chartcache`]).
fn chart_prims(app: &SheetApp, p: &Painter, z: f32, wb: &Arc<Workbook>, si: usize, ci: usize, ch: &gridcraft_engine::model::Chart) -> Arc<[Prim]> {
    // Only the active document's own workbook is cached: anything else cannot be tied to a uid.
    let Some(d) = app.session.active().filter(|d| Arc::ptr_eq(&d.wb, wb)) else {
        return render_chart(p, z, wb, si, ch).into();
    };
    // A series that calls NOW or RAND, directly or through a defined name, must be evaluated
    // again on every paint.
    let mut names = || app.name_volatility.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(wb);
    if gridcraft_chart::has_volatile_series_with(wb, si, ch, &mut names) {
        return render_chart(p, z, wb, si, ch).into();
    }
    let mut cache = app.chart_cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    cache.get(d.uid, wb, si, ci, (z, p.ctx().pixels_per_point()), || render_chart(p, z, wb, si, ch))
}

pub(crate) fn anchor_rect(geo: &Geo, sh: &Sheet, a: &Anchor) -> Rect {
    let x = geo.x(sh, a.cell.col) + a.dx * geo.z;
    let y = geo.y(sh, a.cell.row) + a.dy * geo.z;
    Rect::from_min_size(pos2(x, y), vec2(a.width * geo.z, a.height.max(1.0) * geo.z))
}

/// The shapes one floating object painted (indices into the painter's layer) and its logical
/// rectangle, so a right-to-left sheet can move it as a whole instead of mirroring it.
pub(crate) struct PaintedObject {
    pub shapes: std::ops::Range<usize>,
    pub rect: Rect,
}

/// Ctrl+6 (Options › Advanced › "For objects, show: Nothing"): objects are neither drawn nor
/// clickable. Placeholders, which Excel no longer offers, show the objects.
pub(crate) fn objects_hidden(wb: &Workbook) -> bool {
    wb.show_objects == gridcraft_engine::model::ShowObjects::None
}

/// Paints a preset shape (triangulated fill, even-odd holes, dashed outline)
/// or a connector (routed polyline, arrowheads, dash). Unknown presets draw
/// a bounding-box placeholder.
#[allow(clippy::too_many_arguments)]
fn paint_preset_or_connector(
    p: &Painter,
    geo: &Geo,
    sh: &Sheet,
    sp: &gridcraft_engine::model::Shape,
    r: Rect,
    fill: Color32,
    line: Color32,
    line_width: Option<f32>,
    outline: Stroke,
) {
    use gridcraft_engine::model::preset;
    let z = geo.z;
    if let Some(c) = &sp.format.connector {
        if sp.format.no_line {
            return;
        }
        let (s, e) = sh.connector_endpoints(sp).unwrap_or_else(|| c.free_endpoints((0.0, 0.0, 0.0, 0.0)));
        let to_screen = |q: (f32, f32)| {
            // Sheet points to screen: r is the anchor box on screen.
            let (bx, by, _, _) = sh.anchor_box(&sp.anchor);
            pos2(r.left() + (q.0 - bx) * z, r.top() + (q.1 - by) * z)
        };
        let route = sh.connector_route(sp).unwrap_or_else(|| vec![s, e]);
        let pts: Vec<Pos2> = route.iter().map(|&q| to_screen(q)).collect();
        let w = line_width.unwrap_or(2.0 * z);
        let dash = preset::dash_pattern(&sp.format.dash);
        for seg in pts.windows(2) {
            match dash {
                None => {
                    p.line_segment([seg[0], seg[1]], Stroke::new(w, line));
                }
                Some((on, off)) => {
                    let d = seg[1] - seg[0];
                    let len = d.length().max(0.001);
                    let dir = d / len;
                    let mut t = 0.0;
                    while t < len {
                        let t2 = (t + on * z).min(len);
                        p.line_segment([seg[0] + dir * t, seg[0] + dir * t2], Stroke::new(w, line));
                        t += (on + off) * z;
                    }
                }
            }
        }
        for (head, tip, from) in
            [(c.head_end, e, route.get(route.len().saturating_sub(2)).copied().unwrap_or(s)), (c.head_start, s, route.get(1).copied().unwrap_or(e))]
        {
            let d = (tip.0 - from.0, tip.1 - from.1);
            let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(0.001);
            let poly = preset::arrowhead_poly(head, tip, (d.0 / l, d.1 / l), 12.0);
            if poly.len() >= 3 {
                let pts: Vec<Pos2> = poly.iter().map(|&q| to_screen(q)).collect();
                let (pts2, tris) = preset::triangulate_subpaths(&[poly]);
                let _ = pts2;
                let mut mesh = egui::Mesh::default();
                for &q in &pts {
                    mesh.colored_vertex(q, line);
                }
                for t in tris {
                    mesh.add_triangle(t[0] as u32, t[1] as u32, t[2] as u32);
                }
                p.add(egui::Shape::mesh(mesh));
            }
        }
        return;
    }
    match preset::preset_subpaths_aspect(&sp.format.preset, &sp.format.adj, r.width() / r.height().max(0.01)) {
        Some(subs) => {
            let to_screen = |q: (f32, f32)| pos2(r.left() + q.0 * r.width(), r.top() + q.1 * r.height());
            let (pts, tris) = preset::triangulate_subpaths(&subs);
            if fill != Color32::TRANSPARENT {
                let mut mesh = egui::Mesh::default();
                for &q in &pts {
                    mesh.colored_vertex(to_screen(q), fill);
                }
                for t in tris {
                    mesh.add_triangle(t[0] as u32, t[1] as u32, t[2] as u32);
                }
                p.add(egui::Shape::mesh(mesh));
            }
            if line != Color32::TRANSPARENT {
                let dash = preset::dash_pattern(&sp.format.dash);
                for sub in &subs {
                    let pts: Vec<Pos2> = sub.iter().map(|&q| to_screen(q)).collect();
                    match dash {
                        None => {
                            p.add(PathShape::closed_line(pts, PathStroke::new(outline.width, line)));
                        }
                        Some((on, off)) => {
                            let n = pts.len();
                            for i in 0..n {
                                let (a, b) = (pts[i], pts[(i + 1) % n]);
                                let d = b - a;
                                let len = d.length().max(0.001);
                                let dir = d / len;
                                let mut t = 0.0;
                                while t < len {
                                    let t2 = (t + on * z).min(len);
                                    p.line_segment([a + dir * t, a + dir * t2], outline);
                                    t += (on + off) * z;
                                }
                            }
                        }
                    }
                }
            }
        }
        None => {
            // Unknown preset from a file: bounding-box placeholder.
            p.rect_filled(r, 0.0, fill);
            p.rect_stroke(r, 0.0, outline, StrokeKind::Inside);
        }
    }
}

/// Sheet points to logical screen position.
pub(crate) fn sheet_to_screen(geo: &Geo, sh: &Sheet, q: (f32, f32)) -> Pos2 {
    let col = sh.col_at(f64::from(q.0.max(0.0)));
    let row = sh.row_at(f64::from(q.1.max(0.0)));
    pos2(geo.x(sh, col) + (q.0 - sh.col_left(col) as f32) * geo.z, geo.y(sh, row) + (q.1 - sh.row_top(row) as f32) * geo.z)
}
/// Logical screen position to sheet points.
pub(crate) fn screen_to_sheet(geo: &Geo, sh: &Sheet, p: Pos2) -> (f32, f32) {
    let c = geo.cell_at(sh, p);
    (sh.col_left(c.col) as f32 + (p.x - geo.x(sh, c.col)) / geo.z, sh.row_top(c.row) as f32 + (p.y - geo.y(sh, c.row)) / geo.z)
}
/// The connection site nearest sheet point `q` within `reach` screen px.
pub(crate) fn snap_site(geo: &Geo, sh: &Sheet, q: (f32, f32), reach: f32) -> Option<gridcraft_engine::model::Glue> {
    let mut best: Option<(f32, gridcraft_engine::model::Glue)> = None;
    for sp in sh.shapes.iter().filter(|s| !s.is_connector() && s.kind != ShapeKind::Ink && s.kind != ShapeKind::Icon) {
        for idx in 0..sh.site_count(sp.id).min(256) {
            let idx = idx as u8;
            if let Some(site) = sh.site_pos(sp.id, idx) {
                let d = ((site.0 - q.0).powi(2) + (site.1 - q.1).powi(2)).sqrt() * geo.z;
                if d <= reach && best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, gridcraft_engine::model::Glue { id: sp.id, idx }));
                }
            }
        }
    }
    best.map(|(_, g)| g)
}

/// Connector snap points and selected-connector endpoint/bend handles.
fn paint_connector_handles(app: &SheetApp, p: &Painter, geo: &Geo, sh: &Sheet) {
    // Connector snap points: while drawing a connector, dragging an endpoint,
    // or with a connector selected, shapes near the pointer show their sites;
    // a selected connector shows endpoint (and elbow bend) handles.
    let conn_selected = app.selected_objects.iter().any(|o| sh.shapes.iter().any(|s| s.id == o.id && s.is_connector()));
    if app.grid.connector_tool.is_some()
        || conn_selected
        || matches!(
            app.grid.drag,
            crate::grid::Drag::ConnectorEnd { .. } | crate::grid::Drag::ConnectorSegment { .. } | crate::grid::Drag::ConnectorWaypoint { .. }
        )
    {
        let hover = p.ctx().input(|i| i.pointer.hover_pos()).map(|h| geo.mirror_pos(h));
        let accent = Tokens::get(p.ctx()).accent;
        for sp in sh.shapes.iter().filter(|s| !s.is_connector() && s.kind != ShapeKind::Ink && s.kind != ShapeKind::Icon) {
            let r = anchor_rect(geo, sh, &sp.anchor);
            if hover.is_some_and(|h| !r.expand(28.0).contains(h)) {
                continue;
            }
            for idx in 0..sh.site_count(sp.id).min(256) {
                if let Some(site) = sh.site_pos(sp.id, idx as u8) {
                    let c = sheet_to_screen(geo, sh, site);
                    p.circle_filled(c, 4.0, Color32::WHITE);
                    p.circle_stroke(c, 4.0, Stroke::new(1.5, accent));
                }
            }
        }
        for o in &app.selected_objects {
            if let Some(sp) = sh.shapes.iter().find(|s| s.id == o.id && s.is_connector())
                && let Some(c) = &sp.format.connector
                && let Some((a, b)) = sh.connector_endpoints(sp)
            {
                for q in [a, b] {
                    let cpos = sheet_to_screen(geo, sh, q);
                    p.circle_filled(cpos, 5.0, accent);
                    p.circle_stroke(cpos, 5.0, Stroke::new(1.5, Color32::WHITE));
                }
                if c.kind != gridcraft_engine::model::ConnectorKind::Straight
                    && let Some(route) = sh.connector_skeleton(sp)
                {
                    // Every segment carries a drag handle at its midpoint
                    // (dragging it moves the segment and makes bends), and
                    // every bend point a small circle (drag to move,
                    // double-click to remove). At the five-segment Excel
                    // limit the end segments show no handle: dragging one
                    // would add a sixth segment, which is refused.
                    let segments = route.len().saturating_sub(1);
                    for (i, seg) in route.windows(2).enumerate() {
                        if segments >= gridcraft_engine::model::preset::MAX_CONNECTOR_SEGMENTS && (i == 0 || i + 1 == segments) {
                            continue;
                        }
                        let mid = sheet_to_screen(geo, sh, ((seg[0].0 + seg[1].0) / 2.0, (seg[0].1 + seg[1].1) / 2.0));
                        p.rect_filled(Rect::from_center_size(mid, vec2(9.0, 9.0)), 2.0, Color32::WHITE);
                        p.rect_stroke(Rect::from_center_size(mid, vec2(9.0, 9.0)), 2.0, Stroke::new(1.5, accent), StrokeKind::Inside);
                    }
                    for q in route.iter().skip(1).take(route.len().saturating_sub(2)) {
                        let cpos = sheet_to_screen(geo, sh, *q);
                        p.circle_filled(cpos, 4.0, Color32::WHITE);
                        p.circle_stroke(cpos, 4.0, Stroke::new(1.5, accent));
                    }
                }
            }
        }
    }
}

pub(crate) fn paint_objects(app: &SheetApp, p: &Painter, geo: &Geo, wb: &Arc<Workbook>, si: usize, sh: &Sheet) -> Vec<PaintedObject> {
    let mut painted = Vec::new();
    if objects_hidden(wb) {
        return painted;
    }
    // Source outlines stay in cell space beneath every floating object.
    if let Some((_, data)) = selected_chart_data(app, geo, wb, si, sh, p.clip_rect()) {
        paint_chart_data(p, geo, sh, &data);
    } else if let Some(ch) = sh.charts.iter().find(|ch| app.selected_chart() == Some(ch.id))
        && anchor_rect(geo, sh, &ch.anchor).intersects(p.clip_rect())
    {
        // Series that are not one block of cells: each series' values on this sheet.
        for s in &ch.series {
            if let Ok(gridcraft_engine::formula::Expr::Ref(rf)) = gridcraft_engine::formula::parse(&s.values)
                && rf.sheet_name().is_none_or(|n| n.eq_ignore_ascii_case(&sh.name))
            {
                let rr = geo.range_rect(sh, rf.range());
                let color = Tokens::get(p.ctx()).ref_color(0, true);
                for pane in geo.range_panes(rf.range()) {
                    let pp = p.with_clip_rect(pane.intersect(p.clip_rect()));
                    pp.rect_stroke(rr, 0.0, Stroke::new(1.5, color), StrokeKind::Inside);
                }
            }
        }
    }
    let mut done = |start: egui::layers::ShapeIdx, rect: Rect| painted.push(PaintedObject { shapes: start.0..p.add(egui::Shape::Noop).0, rect });
    // The grid paints the active workbook: its pictures are cached under it.
    let doc = app.session.active().map_or(0, |d| d.uid);
    for sp in &sh.shapes {
        let r = anchor_rect(geo, sh, &sp.anchor);
        if !r.intersects(p.clip_rect()) {
            continue;
        }
        let start = p.add(egui::Shape::Noop);
        let mut label = true;
        let fill = sp.fill.resolve(&wb.theme).map(theme::color32).unwrap_or(Color32::TRANSPARENT);
        let line =
            if sp.format.no_line { Color32::TRANSPARENT } else { sp.line.resolve(&wb.theme).map(theme::color32).unwrap_or(Color32::DARK_GRAY) };
        // DrawingML zero width is a device hairline (MS-OI29500, Part 1, 20.1.2.2.24).
        let line_width = if sp.format.stroke_width_pt() == Some(0.0) {
            Some(p.pixels_per_point().recip())
        } else {
            sp.format.stroke_width_pt().map(|width| width as f32 * (4.0 / 3.0) * geo.z)
        };
        let outline = Stroke::new(line_width.unwrap_or(1.0), line);
        if sp.format.connector.is_some() || !sp.format.preset.is_empty() {
            paint_preset_or_connector(p, geo, sh, sp, r, fill, line, line_width, outline);
        } else {
            match sp.kind {
                // WordArt is only its text (no fill or outline of its own).
                ShapeKind::WordArt => {}
                ShapeKind::Rectangle | ShapeKind::TextBox => {
                    p.rect_filled(r, 0.0, fill);
                    p.rect_stroke(r, 0.0, outline, StrokeKind::Inside);
                }
                ShapeKind::RoundedRectangle => {
                    p.rect_filled(r, 10.0 * geo.z, fill);
                    p.rect_stroke(r, 10.0 * geo.z, outline, StrokeKind::Inside);
                }
                ShapeKind::Ellipse => {
                    let pts: Vec<Pos2> = (0..64)
                        .map(|i| {
                            let a = i as f32 / 64.0 * std::f32::consts::TAU;
                            pos2(r.center().x + r.width() / 2.0 * a.cos(), r.center().y + r.height() / 2.0 * a.sin())
                        })
                        .collect();
                    p.add(PathShape::convex_polygon(pts, fill, outline));
                }
                ShapeKind::Triangle => {
                    p.add(PathShape::convex_polygon(vec![pos2(r.center().x, r.top()), r.right_bottom(), r.left_bottom()], fill, outline));
                }
                ShapeKind::Ink => {
                    let pt = gridcraft_engine::cmd::draw::ink_width(sp);
                    let w = pt * geo.z;
                    let pts: Vec<Pos2> =
                        gridcraft_engine::cmd::draw::ink_points(sp).iter().map(|q| pos2(r.left() + q[0] * geo.z, r.top() + q[1] * geo.z)).collect();
                    if pts.len() >= 2 {
                        let col = ink_color(line, pt);
                        p.add(PathShape::line(pts, PathStroke::new(w, col)));
                    }
                    label = false;
                }
                ShapeKind::Icon => {
                    if let Some(icon) = crate::icons::from_name(&sp.text) {
                        let t = Tokens::get(p.ctx());
                        crate::icons::paint_on_sheet(p, r, icon, if fill == Color32::TRANSPARENT { t.cell_text } else { fill });
                    }
                    label = false;
                }
                ShapeKind::Equation => {
                    crate::equation::paint_shape(p, r, sp, wb, geo.z);
                    label = false;
                }
                ShapeKind::Line | ShapeKind::Arrow => {
                    p.line_segment([r.left_top(), r.right_bottom()], Stroke::new(line_width.unwrap_or(2.0), line));
                    if sp.kind == ShapeKind::Arrow {
                        let d = (r.right_bottom() - r.left_top()).normalized();
                        let n = vec2(-d.y, d.x);
                        let tip = r.right_bottom();
                        p.add(PathShape::convex_polygon(vec![tip, tip - d * 10.0 + n * 5.0, tip - d * 10.0 - n * 5.0], line, Stroke::NONE));
                    }
                }
                ShapeKind::Connector => {}
            }
        }
        if label && !sp.text.is_empty() && !app.editing_text_box(sp.id) {
            paint_shape_text(p, wb, sp, r, geo.z);
        }
        if sp.rotation != 0.0 {
            turn_painted(p, start, r.center(), sp.rotation);
        }
        done(start, r);
    }
    for im in &sh.images {
        let r = anchor_rect(geo, sh, &im.anchor);
        if !r.intersects(p.clip_rect()) {
            continue;
        }
        let start = p.add(egui::Shape::Noop);
        if let Some(tex) = crate::floating_pictures::texture(p.ctx(), doc, im, r) {
            p.image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        } else {
            p.rect_filled(r, 0.0, Tokens::get(p.ctx()).sheet_track);
        }
        if let Some(border) = im.line {
            let col = border.resolve(&wb.theme).map(theme::color32).unwrap_or(Color32::BLACK);
            let w = im.line_width_pt.filter(|w| w.is_finite()).map_or(1.0, |w| (w.clamp(0.0, 1584.0) as f32) * (4.0 / 3.0) * geo.z);
            p.rect_stroke(r, 0.0, Stroke::new(w, col), StrokeKind::Inside);
        }
        done(start, r);
    }
    for (ci, ch) in sh.charts.iter().enumerate() {
        let r = anchor_rect(geo, sh, &ch.anchor);
        if !r.intersects(p.clip_rect()) {
            continue;
        }
        let start = p.add(egui::Shape::Noop);
        // Soft shadow + white card.
        p.rect_filled(r.translate(vec2(0.0, 1.5)), 2.0, Color32::from_black_alpha(18));
        p.rect_filled(r, 0.0, Tokens::get(p.ctx()).grid_bg);
        let prims = chart_prims(app, p, geo.z, wb, si, ci, ch);
        paint_prims(&p.with_clip_rect(r.intersect(p.clip_rect())), r.min, &prims, geo.z);
        done(start, r);
    }
    paint_slicers(p, geo, wb, si, sh);
    // Form controls sit above every other object.
    let hover = p.ctx().input(|i| i.pointer.hover_pos()).map(|h| geo.mirror_pos(h)).filter(|h| geo.in_cells(*h));
    for c in &sh.controls {
        let r = anchor_rect(geo, sh, &c.anchor);
        // A slider's value shows beside it while it is dragged.
        if !r.expand(24.0).intersects(p.clip_rect()) {
            continue;
        }
        let start = p.add(egui::Shape::Noop);
        crate::form_controls::paint(p, r, c, geo.z, crate::form_controls::look(app, geo, c, r, hover));
        done(start, r);
    }
    // Every selected object's frame goes over every object, and moves with it on a right-to-left
    // sheet. Every selected object shows its handles, so a multi-selection stays visible; the
    // rotation handle shows only for a single selection.
    let single = app.selected_objects.len() == 1;
    for o in &app.selected_objects {
        // A selected connector shows no outer frame or bounding box, as
        // in Excel: only its line and the endpoint/bend handles painted
        // below.
        if sh.shapes.iter().any(|s| s.id == o.id && s.is_connector()) {
            continue;
        }
        let Some(r) = object_rect(geo, sh, *o).filter(|r| r.intersects(p.clip_rect())) else { continue };
        let start = p.add(egui::Shape::Noop);
        let (deg, rotates, resizes) = frame_of(sh, *o);
        crate::frame::paint(p, r, deg, single && rotates, resizes);
        done(start, r);
    }
    paint_connector_handles(app, p, geo, sh);
    painted
}

/// Geometry of a slicer's parts within its screen rect.
pub struct SlicerLayout {
    pub header: Rect,
    /// Clear-filter button in the header.
    pub clear: Rect,
    /// One rect per value tile, in order.
    pub tiles: Vec<Rect>,
}

pub fn slicer_layout(rect: Rect, z: f32, n: usize, columns: u32) -> SlicerLayout {
    let header_h = 26.0 * z;
    let pad = 6.0 * z;
    let gap = 3.0 * z;
    let tile_h = 22.0 * z;
    let header = Rect::from_min_size(rect.min, vec2(rect.width(), header_h));
    let cb = 16.0 * z;
    let clear = Rect::from_min_size(pos2(header.right() - pad - cb, header.top() + (header_h - cb) / 2.0), vec2(cb, cb));
    let cols = columns.max(1) as f32;
    let inner_left = rect.left() + pad;
    let inner_top = header.bottom() + pad;
    let inner_w = (rect.width() - 2.0 * pad).max(1.0);
    let tile_w = ((inner_w - (cols - 1.0) * gap) / cols).max(1.0);
    let mut tiles = Vec::with_capacity(n);
    for i in 0..n {
        let col = (i as f32) % cols;
        let row = (i as f32 / cols).floor();
        let x = inner_left + col * (tile_w + gap);
        let y = inner_top + row * (tile_h + gap);
        tiles.push(Rect::from_min_size(pos2(x, y), vec2(tile_w, tile_h)));
    }
    SlicerLayout { header, clear, tiles }
}

fn paint_slicers(p: &Painter, geo: &Geo, wb: &Workbook, si: usize, sh: &Sheet) {
    let tk = theme::Tokens::get(p.ctx());
    for sl in &sh.slicers {
        let r = anchor_rect(geo, sh, &sl.anchor);
        if !r.intersects(p.clip_rect()) {
            continue;
        }
        let items = gridcraft_engine::cmd::slicer::slicer_items(wb, si, sl);
        let lay = slicer_layout(r, geo.z, items.len(), sl.columns);
        let radius = 4.0 * geo.z;
        // Card + soft shadow.
        p.rect_filled(r.translate(vec2(0.0, 1.5)), radius, Color32::from_black_alpha(18));
        p.rect_filled(r, radius, tk.window);
        p.rect_stroke(r, radius, Stroke::new(1.0, tk.separator), StrokeKind::Inside);
        // Header.
        p.rect_filled(lay.header, radius, tk.accent_soft);
        p.rect_filled(Rect::from_min_max(pos2(lay.header.left(), lay.header.bottom() - radius), lay.header.max), 0.0, tk.accent_soft);
        let cap = if sl.caption.is_empty() { sl.column.clone() } else { sl.caption.clone() };
        p.text(lay.header.left_center() + vec2(8.0 * geo.z, 0.0), Align2::LEFT_CENTER, cap, theme::ui_bold(12.5 * geo.z), tk.accent_dark);
        // Clear-filter button (tinted when a filter is active).
        let filtered = sl.selected.is_some();
        if let Some(icon) = crate::icons::from_name("filter") {
            crate::icons::paint(p, lay.clear, icon, if filtered { tk.accent } else { tk.text_dim });
        }
        // Value tiles.
        for ((val, on), tr) in items.iter().zip(&lay.tiles) {
            if !r.contains(tr.left_top()) {
                continue; // overflowed the card; skip (no scroll yet)
            }
            let (fill, fg) = if *on { (tk.accent, tk.on_accent) } else { (tk.hover, tk.text_dim) };
            p.rect_filled(*tr, 3.0 * geo.z, fill);
            let cp = p.with_clip_rect(tr.intersect(p.clip_rect()));
            cp.text(tr.left_center() + vec2(6.0 * geo.z, 0.0), Align2::LEFT_CENTER, val, theme::ui_font(12.0 * geo.z), fg);
        }
    }
}

/// What a click inside a slicer hit.
pub enum SlicerAction {
    Toggle(String),
    Clear,
}

/// A click on a slicer's value tile or clear button, if any. A click elsewhere in a slicer returns
/// `None` so the caller can treat it as a select/drag on the object.
pub fn slicer_click(geo: &Geo, sh: &Sheet, wb: &Workbook, si: usize, p: Pos2) -> Option<(u32, SlicerAction)> {
    if !geo.cells.contains(p) || objects_hidden(wb) {
        return None;
    }
    for sl in sh.slicers.iter().rev() {
        let r = anchor_rect(geo, sh, &sl.anchor);
        if !r.contains(p) {
            continue;
        }
        let items = gridcraft_engine::cmd::slicer::slicer_items(wb, si, sl);
        let lay = slicer_layout(r, geo.z, items.len(), sl.columns);
        if lay.clear.contains(p) {
            return Some((sl.id, SlicerAction::Clear));
        }
        for ((val, _on), tr) in items.iter().zip(&lay.tiles) {
            if r.contains(tr.left_top()) && tr.contains(p) {
                return Some((sl.id, SlicerAction::Toggle(val.clone())));
            }
        }
        return None; // inside this (topmost) slicer, but on its header/background → select/drag
    }
    None
}

/// The selected object's turn in degrees, and whether its frame shows a rotation handle and
/// resize handles (an ink stroke shows neither).
pub fn frame_of(sh: &Sheet, o: ObjRef) -> (f32, bool, bool) {
    match sh.shapes.iter().find(|s| o.kind == ObjKind::Shape && s.id == o.id) {
        // Connectors have no frame, rotation or resize handles; their
        // endpoints and bends are dragged directly.
        Some(s) if s.is_connector() => (0.0, false, false),
        Some(s) => (s.rotation, s.kind != ShapeKind::Ink, s.kind != ShapeKind::Ink),
        None => (0.0, false, true),
    }
}

/// How far from a corner of a selected chart's values outline a press still grabs it.
const DATA_HANDLE_REACH: f32 = 6.0;
/// The corners of a values outline, which drag it (#4389).
const DATA_HANDLES: [crate::objects::Handle; 4] =
    [crate::objects::Handle::TopLeft, crate::objects::Handle::TopRight, crate::objects::Handle::BottomLeft, crate::objects::Handle::BottomRight];

/// The selected chart and its data as blocks on sheet `si` (`sh`), while the chart lies on screen
/// within `clip`: the blocks a drag of its values outline previews, else where they are. `None`
/// when no chart is selected, its data is on another sheet or its series are not one block.
pub(crate) fn selected_chart_data(
    app: &SheetApp,
    geo: &Geo,
    wb: &Workbook,
    si: usize,
    sh: &Sheet,
    clip: Rect,
) -> Option<(u32, gridcraft_engine::chart_data::ChartData)> {
    if objects_hidden(wb) {
        return None;
    }
    let id = app.selected_chart()?;
    let ch = sh.charts.iter().find(|ch| ch.id == id)?;
    let dragged = match app.grid.drag {
        crate::grid::Drag::ChartData { chart, to, .. } if chart == id => Some(to),
        _ => None,
    };
    // A drag that scrolls the chart away keeps its preview: the block is still being dragged.
    if dragged.is_none() && !anchor_rect(geo, sh, &ch.anchor).intersects(clip) {
        return None;
    }
    let data = gridcraft_engine::chart_data::chart_data(wb, si, ch).filter(|d| d.sheet == si)?;
    Some((id, dragged.flatten().map_or(data, |to| data.moved(to))))
}

/// Where the handle on corner `h` of the values outline `rr` is painted.
fn data_handle_rect(h: crate::objects::Handle, rr: Rect) -> Rect {
    Rect::from_center_size(h.pos(rr), vec2(7.0, 7.0))
}

/// Outlines a chart's data as Excel does: series names in red, category labels in purple and
/// values in blue (#4390), with a handle on each corner of the values (#4389). Each pane clips
/// its own part, so frozen panes show the block once.
fn paint_chart_data(p: &Painter, geo: &Geo, sh: &Sheet, data: &gridcraft_engine::chart_data::ChartData) {
    let t = Tokens::get(p.ctx());
    let blocks = [(data.names, 1, false), (data.categories, 2, false), (Some(data.values), 0, true)];
    for (range, color, handles) in blocks.into_iter().filter_map(|(r, c, h)| r.map(|r| (r, t.ref_color(c, true), h))) {
        let rr = geo.range_rect(sh, range);
        for pane in geo.range_panes(range) {
            let pp = p.with_clip_rect(pane.intersect(p.clip_rect()));
            pp.rect_stroke(rr, 0.0, Stroke::new(1.5, color), StrokeKind::Inside);
            if handles {
                for h in DATA_HANDLES {
                    pp.rect_filled(data_handle_rect(h, rr), 0.0, Color32::WHITE);
                    pp.rect_filled(data_handle_rect(h, rr).shrink(1.0), 0.0, color);
                }
            }
        }
    }
}

/// The corner of the selected chart's values outline under `p`, with the chart and its values
/// block. Like [`hit`], only over the cell area and while objects show; the caller asks
/// [`hit`] first, since objects paint over the outline.
pub fn chart_data_handle(app: &SheetApp, geo: &Geo, sh: &Sheet, p: Pos2) -> Option<(u32, gridcraft_engine::core::RangeRef, crate::objects::Handle)> {
    if !geo.cells.contains(p) {
        return None;
    }
    let wb = &app.session.active()?.wb;
    let (id, data) = selected_chart_data(app, geo, wb, wb.active_sheet(), sh, geo.cells)?;
    let rr = geo.range_rect(sh, data.values);
    // Only a corner some pane paints: with frozen panes, a corner scrolled under the frozen band
    // is hidden, and the frozen cells it lies under keep the press.
    let panes = geo.range_panes(data.values);
    DATA_HANDLES
        .into_iter()
        .filter(|h| panes.iter().any(|pane| pane.intersects(data_handle_rect(*h, rr))))
        .map(|h| (h, h.pos(rr).distance(p)))
        .filter(|(_, d)| *d <= DATA_HANDLE_REACH)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(h, _)| (id, data.values, h))
}

/// Where object `o` sits on the sheet (logical coordinates), when it exists on `sh`.
pub fn object_rect(geo: &Geo, sh: &Sheet, o: ObjRef) -> Option<Rect> {
    sh.object_anchor(o).map(|a| anchor_rect(geo, sh, &a))
}

/// The resize handle of a selected object under `p`, with the object and its rect. Handles
/// reach a little outside their object, so they win over [`hit`], but like it only over the cell
/// area: a handle that lies under the headers, the formula bar or a scroll bar leaves the press
/// to them. Nothing while objects are hidden.
pub fn selected_handle(app: &SheetApp, geo: &Geo, sh: &Sheet, p: Pos2) -> Option<(ObjRef, Rect, crate::objects::Handle)> {
    if !geo.cells.contains(p) || app.session.active().is_some_and(|d| objects_hidden(&d.wb)) {
        return None;
    }
    // Handles show on every selected object, so every one is hit-tested: dragging a handle
    // resizes that object, while dragging a body moves the whole selection.
    for o in app.selected_objects.iter().rev() {
        let Some(r) = object_rect(geo, sh, *o) else { continue };
        let (deg, _, resizes) = frame_of(sh, *o);
        if !resizes {
            continue;
        }
        if let Some(h) = crate::objects::handle_at(r, crate::frame::turn(p, r.center(), -deg)) {
            return Some((*o, r, h));
        }
    }
    None
}

/// The selected object and its rect when `p` is on its rotation handle.
pub fn selected_rotate(app: &SheetApp, geo: &Geo, sh: &Sheet, p: Pos2) -> Option<(ObjRef, Rect)> {
    if !geo.cells.contains(p) || app.session.active().is_some_and(|d| objects_hidden(&d.wb)) {
        return None;
    }
    let o = app.selected_object()?;
    let r = object_rect(geo, sh, o)?;
    let (deg, rotates, _) = frame_of(sh, o);
    (rotates && matches!(crate::frame::grab_at(r, deg, true, p), Some(crate::frame::Grab::Rotate))).then_some((o, r))
}

/// The topmost object under `p` and its rect: form controls paint on top, so they are hit first,
/// then slicers, charts, pictures and shapes (equations included), each from the top of its stack.
/// Nothing is hit outside the cell area or while objects are hidden.
pub fn hit(app: &SheetApp, geo: &Geo, sh: &Sheet, p: Pos2) -> Option<(ObjRef, Rect)> {
    let (o, r) = hit_raw(app, geo, sh, p)?;
    // A hit on a grouped member selects the outermost group (Excel); a
    // selected member itself stays selected. Stepping into the group is a
    // click behaviour (see `hit_child`), so dragging a selected group
    // still moves the whole group.
    if sh.parent_group(o).is_none() || app.selected_objects.contains(&o) {
        return Some((o, r));
    }
    let top = sh.top_group(o);
    Some((top, object_rect(geo, sh, top).unwrap_or(r)))
}

/// The child of `parent` under `p`: clicking a member of an already
/// selected group steps one level in and selects that child (Excel).
pub fn hit_child(app: &SheetApp, geo: &Geo, sh: &Sheet, p: Pos2, parent: ObjRef) -> Option<ObjRef> {
    let (o, _) = hit_raw(app, geo, sh, p)?;
    let mut path = vec![o];
    let mut cur = o;
    while let Some(par) = sh.parent_group(cur) {
        path.push(par);
        cur = par;
    }
    path.reverse();
    let i = path.iter().position(|x| *x == parent)?;
    path.get(i + 1).copied()
}

fn hit_raw(app: &SheetApp, geo: &Geo, sh: &Sheet, p: Pos2) -> Option<(ObjRef, Rect)> {
    if !geo.cells.contains(p) || app.session.active().is_some_and(|d| objects_hidden(&d.wb)) {
        return None;
    }
    let grouped = |o: ObjRef, r: Rect| (o, r);
    for c in sh.controls.iter().rev() {
        let r = anchor_rect(geo, sh, &c.anchor);
        if r.contains(p) {
            return Some(grouped(ObjRef::new(ObjKind::Control, c.id), r));
        }
    }
    for sl in sh.slicers.iter().rev() {
        let r = anchor_rect(geo, sh, &sl.anchor);
        if r.contains(p) {
            return Some(grouped(ObjRef::new(ObjKind::Slicer, sl.id), r));
        }
    }
    for ch in sh.charts.iter().rev() {
        let r = anchor_rect(geo, sh, &ch.anchor);
        if r.expand(4.0).contains(p) {
            return Some(grouped(ObjRef::new(ObjKind::Chart, ch.id), r));
        }
    }
    for im in sh.images.iter().rev() {
        let r = anchor_rect(geo, sh, &im.anchor);
        if r.contains(p) {
            return Some(grouped(ObjRef::new(ObjKind::Image, im.id), r));
        }
    }
    for s in sh.shapes.iter().rev() {
        let r = anchor_rect(geo, sh, &s.anchor);
        let q = crate::frame::turn(p, r.center(), -s.rotation);
        let hit = if let Some(c) = &s.format.connector {
            // Near the routed line (within 6 px), not just the box.
            let route = sh.connector_route(s).unwrap_or_default();
            let _ = c;
            let (bx, by, _, _) = sh.anchor_box(&s.anchor);
            let sp = pos2(bx + (q.x - r.left()) / geo.z.max(0.01), by + (q.y - r.top()) / geo.z.max(0.01));
            route.windows(2).any(|seg| {
                let (u, v) = (seg[0], seg[1]);
                let d = (v.0 - u.0, v.1 - u.1);
                let l2 = d.0 * d.0 + d.1 * d.1;
                let t = if l2 == 0.0 { 0.0 } else { (((sp.x - u.0) * d.0 + (sp.y - u.1) * d.1) / l2).clamp(0.0, 1.0) };
                let (dx, dy) = (sp.x - (u.0 + d.0 * t), sp.y - (u.1 + d.1 * t));
                (dx * dx + dy * dy).sqrt() * geo.z <= 6.0
            })
        } else if !s.format.preset.is_empty() {
            match gridcraft_engine::model::preset::preset_subpaths_aspect(&s.format.preset, &s.format.adj, r.width() / r.height().max(0.01)) {
                Some(subs) if r.width() > 0.0 && r.height() > 0.0 => {
                    let u = ((q.x - r.left()) / r.width(), (q.y - r.top()) / r.height());
                    // Callouts hit on their whole box: line callouts
                    // are outline-only (no fill to contain the point),
                    // and Excel selects any callout by its body box.
                    gridcraft_engine::model::preset::subpaths_contain(&subs, u)
                        || r.expand(3.0).contains(q) && (!s.text.is_empty() || s.format.preset.contains("Callout"))
                }
                _ => r.expand(3.0).contains(q),
            }
        } else {
            r.expand(3.0).contains(q)
        };
        if hit {
            let kind = if s.kind == ShapeKind::Equation { ObjKind::Equation } else { ObjKind::Shape };
            return Some(grouped(ObjRef::new(kind, s.id), r));
        }
    }
    None
}

/// The colour ink is painted in: a highlighter (a stroke over 8 pt wide) is translucent, by its
/// width in points, so the live pen stroke and the committed ink agree at every zoom.
pub(crate) fn ink_color(line: Color32, width_pt: f32) -> Color32 {
    if width_pt > 8.0 { line.gamma_multiply(0.45) } else { line }
}

/// Turn everything painted on `p`'s layer since `start` by `deg` clockwise about `c`.
fn turn_painted(p: &Painter, start: egui::layers::ShapeIdx, c: Pos2, deg: f32) {
    let end = p.add(egui::Shape::Noop).0;
    let clip = p.clip_rect();
    p.ctx().graphics_mut(|g| {
        let list = g.entry(p.layer_id());
        for i in start.0..end {
            list.mutate_shape(egui::layers::ShapeIdx(i), |cs| {
                // A turned shape reaches past its own box: clip it to the sheet only.
                cs.clip_rect = clip;
                turn_shape(&mut cs.shape, c, deg);
            });
        }
    });
}

fn turn_shape(shape: &mut egui::Shape, c: Pos2, deg: f32) {
    use egui::Shape;
    let t = |q: &mut Pos2| *q = crate::frame::turn(*q, c, deg);
    match shape {
        Shape::Noop | Shape::Callback(_) | Shape::Band(_) => {}
        Shape::Vec(v) => v.iter_mut().for_each(|s| turn_shape(s, c, deg)),
        Shape::PaintChunk(chunk) => std::sync::Arc::make_mut(chunk).iter_mut().for_each(|clipped| turn_shape(&mut clipped.shape, c, deg)),
        Shape::Circle(k) => t(&mut k.center),
        Shape::Ellipse(e) => {
            let pts = (0..64)
                .map(|i| {
                    let a = i as f32 / 64.0 * std::f32::consts::TAU;
                    crate::frame::turn(e.center + vec2(e.radius.x * a.cos(), e.radius.y * a.sin()), c, deg)
                })
                .collect();
            *shape = Shape::Path(PathShape::convex_polygon(pts, e.fill, e.stroke));
        }
        Shape::LineSegment { points, .. } => points.iter_mut().for_each(t),
        Shape::Path(path) => path.points.iter_mut().for_each(t),
        Shape::Rect(r) => {
            let pts = rounded_rect_points(r.rect, f32::from(r.corner_radius.nw)).into_iter().map(|q| crate::frame::turn(q, c, deg)).collect();
            *shape = Shape::Path(PathShape::convex_polygon(pts, r.fill, r.stroke));
        }
        Shape::Text(text) => {
            t(&mut text.pos);
            text.angle += deg.to_radians();
        }
        Shape::Mesh(m) => std::sync::Arc::make_mut(m).vertices.iter_mut().for_each(|v| t(&mut v.pos)),
        Shape::QuadraticBezier(b) => b.points.iter_mut().for_each(t),
        Shape::CubicBezier(b) => b.points.iter_mut().for_each(t),
    }
}

/// The outline of `r` with corners rounded by `radius`, clockwise from the top left.
fn rounded_rect_points(r: Rect, radius: f32) -> Vec<Pos2> {
    let rad = radius.min(r.width() / 2.0).min(r.height() / 2.0).max(0.0);
    if rad < 0.5 {
        return vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()];
    }
    let corners = [
        (pos2(r.left() + rad, r.top() + rad), 180.0_f32),
        (pos2(r.right() - rad, r.top() + rad), 270.0),
        (pos2(r.right() - rad, r.bottom() - rad), 0.0),
        (pos2(r.left() + rad, r.bottom() - rad), 90.0),
    ];
    corners
        .into_iter()
        .flat_map(|(o, from)| (0..=8).map(move |i| (from + i as f32 * 90.0 / 8.0).to_radians()).map(move |a| o + vec2(a.cos(), a.sin()) * rad))
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::cell::Cell;

    use gridcraft_chart::Measure;

    use super::*;

    thread_local! {
        /// Charts resolved and rendered on this thread (a test runs on its own thread).
        pub(crate) static RENDERS: Cell<usize> = const { Cell::new(0) };
    }

    /// The production measure is not monotone for labels with a line break: egui lays the text out
    /// line by line, so ending a prefix with `\n…` can be narrower than the shorter `iii…`. The
    /// chart's label fitting must not assume otherwise (#1152).
    #[test]
    fn egui_measure_shrinks_when_a_prefix_ends_in_a_line_break() {
        let ctx = egui::Context::default();
        ctx.set_fonts(theme::pinned_font_definitions());
        let mut checked = false;
        // Fonts are ready from the second pass on.
        for _ in 0..2 {
            let mut out = ctx.run_ui(Default::default(), |ui| {
                let m = EguiMeasure { painter: ui.painter(), z: 1.0 };
                let (short, long) = (m.text_width("iii…", 11.0, false), m.text_width("iiii\n…", 11.0, false));
                checked = long < short;
            });
            out.textures_delta.clear();
        }
        assert!(checked);
    }
}
