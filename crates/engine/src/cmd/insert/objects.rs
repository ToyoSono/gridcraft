use super::{
    Anchor, CellPicture, CellRef, Color, EngineError, Image, Json, MAX_OBJECT_OFFSET, ObjKind, ObjRef, PROTECTED, Result, Session, Shape, ShapeKind,
    Sparkline, SparklineKind, anchor_mode_name, anchor_mode_param, bad, bool_param, cell_param, edit, f64_param, json, locked_cell_error, ok,
    size_cap, str_param, u32_param,
};

#[cfg(test)]
pub(super) fn compiled() -> bool {
    true
}

pub(super) fn insert_sparkline(s: &mut Session, p: &Json) -> Result<Json> {
    let src = str_param(p, "range").ok_or_else(|| bad("insert.sparkline", "missing `range`"))?.to_string();
    let loc = cell_param(s, p, "location")?.ok_or_else(|| bad("insert.sparkline", "missing `location`"))?;
    let kind = match str_param(p, "type") {
        Some("column") => SparklineKind::Column,
        Some("winLoss") => SparklineKind::WinLoss,
        _ => SparklineKind::Line,
    };
    let markers = bool_param(p, "markers").unwrap_or(false);
    let sheet = s.doc()?.wb.active_sheet();
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        sh.sparklines.retain(|x| x.cell != loc);
        sh.sparklines.push(Sparkline { cell: loc, source: src.clone(), kind, color: Color::Theme(4, 0), markers, group: None });
        Ok(Json::Null)
    })
}

pub(super) fn insert_picture(s: &mut Session, p: &Json) -> Result<Json> {
    let placement = str_param(p, "placement").unwrap_or("overCells");
    if !matches!(placement, "cell" | "overCells") {
        return Err(bad("insert.picture", "placement must be cell or overCells"));
    }
    let data = if let Some(b) = str_param(p, "base64") {
        crate::io::base64_decode(b).ok_or_else(|| bad("insert.picture", "invalid base64"))?
    } else if let Some(path) = str_param(p, "path") {
        crate::io::read_file(path)?
    } else {
        s.ui_requests.push(crate::UiRequest::Dialog("insertPicture".into(), json!({"placement": placement})));
        return ok();
    };
    if placement == "cell" {
        let mime = validate_cell_picture(&data)?;
        let d = s.doc()?;
        let sheet = d.wb.active_sheet();
        let sh = d.wb.active().ok_or(EngineError::NoDocument)?;
        let at = match str_param(p, "at") {
            Some(a) => CellRef::parse(a).ok_or_else(|| bad("insert.picture", "invalid cell address"))?,
            None => d.selection.active,
        };
        let at = sh.merge_at(at).map(|r| r.start).unwrap_or(at);
        let style = sh.style_id(at);
        if sh.is_protected() && d.wb.styles.get(style).protection.locked && locked_cell_error(sh, at, &d.unlocked_ranges).is_some() {
            return Err(EngineError::Other("The cell you're trying to change is on a protected sheet.".into()));
        }
        let picture = CellPicture { data, mime: mime.into(), alt: str_param(p, "alt").unwrap_or("").into() };
        return edit(s, |cx| {
            cx.sheet_mut(sheet)?.set_picture(at, std::sync::Arc::new(picture));
            cx.touch(sheet, at);
            Ok(json!({"cell": at.a1(), "placement": "cell"}))
        });
    }
    if data.len() > 64 * 1024 * 1024 {
        return Err(bad("insert.picture", "image larger than 64 MB"));
    }
    // An SVG picture (pasted from another application, or inserted by
    // name): the bytes are untrusted and stored as they arrived, so they
    // are validated first, and the placed size is the drawing's own —
    // millimetres at their true physical size. The content decides, not
    // the caller's mime: SVG bytes under a raster mime would be a broken
    // picture, and a raster under the SVG mime is refused, not stored.
    let claimed_svg = str_param(p, "mime").is_some_and(|m| m.split(';').next().unwrap_or("").trim().eq_ignore_ascii_case("image/svg+xml"));
    let svg_text = std::str::from_utf8(&data).ok().filter(|text| crate::svg_picture::is_svg_document(text));
    let (mime, natural) = if svg_text.is_some() || claimed_svg {
        let size = crate::svg_picture::validate_svg(&data).map_err(|e| bad("insert.picture", e))?;
        ("image/svg+xml".to_string(), size)
    } else {
        let mime = str_param(p, "mime")
            .map(str::to_string)
            .unwrap_or_else(|| if data.starts_with(&[0x89, b'P', b'N', b'G']) { "image/png".into() } else { "image/jpeg".into() });
        let (w, h) = crate::io::image_size(&data).unwrap_or((320, 240));
        (mime, (w as f32, h as f32))
    };
    let d = s.doc()?;
    // Sheet protection locks drawing objects, as for a text box's text.
    if d.wb.active().is_some_and(|sh| sh.is_protected()) {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    let id = s.next_object_id();
    let at = cell_param(s, p, "at")?.unwrap_or(d.selection.active);
    // Placed at its natural size, shrunk to fit 640 points wide and
    // never enlarged, as a raster picture is.
    let scale = (640.0 / natural.0.max(1.0)).min(1.0);
    let img = Image {
        id,
        anchor: Anchor {
            cell: at,
            dx: 0.0,
            dy: 0.0,
            width: f64_param(p, "width").map(|v| v as f32).unwrap_or(natural.0 * scale),
            height: f64_param(p, "height").map(|v| v as f32).unwrap_or(natural.1 * scale),
            // Excel inserts pictures as "Move but don't size with cells" (`editAs="oneCell"`).
            mode: anchor_mode_param(p).unwrap_or(gridcraft_model::AnchorMode::MoveOnly),
        },
        data: data.into(),
        mime,
        alt: str_param(p, "alt").unwrap_or("").into(),
        name: String::new(),
        line: None,
        line_width_pt: None,
    };
    let sheet = d.wb.active_sheet();
    edit(s, |cx| {
        cx.sheet_mut(sheet)?.images.push(img);
        Ok(json!({"image": id}))
    })
}

/// Validate before mutating the workbook; header dimensions alone do not prove the pixels decode.
fn validate_cell_picture(data: &[u8]) -> Result<&'static str> {
    if data.len() > 16 * 1024 * 1024 {
        return Err(bad("insert.picture", "cell pictures must be at most 16 MiB"));
    }
    let format = image::guess_format(data).map_err(|_| bad("insert.picture", "choose a valid PNG or JPEG picture"))?;
    let mime = match format {
        image::ImageFormat::Png => "image/png",
        image::ImageFormat::Jpeg => "image/jpeg",
        _ => return Err(bad("insert.picture", "cell pictures support PNG and JPEG")),
    };
    let (width, height) = image::ImageReader::with_format(std::io::Cursor::new(data), format)
        .into_dimensions()
        .map_err(|_| bad("insert.picture", "invalid image dimensions"))?;
    if width == 0 || height == 0 || width > 8192 || height > 8192 || u64::from(width) * u64::from(height) > 16_000_000 {
        return Err(bad("insert.picture", "cell pictures are limited to 8192 pixels per side and 16 million pixels"));
    }
    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(data), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().map_err(|_| bad("insert.picture", "picture cannot be decoded within the 64 MiB limit"))?;
    Ok(mime)
}

pub(super) fn insert_shape(s: &mut Session, p: &Json) -> Result<Json> {
    let preset = str_param(p, "preset").map(str::to_string);
    if let Some(name) = &preset
        && gridcraft_model::preset::preset_info(name).is_none()
        && gridcraft_model::preset::preset_subpaths(name, &[]).is_none()
    {
        return Err(bad("insert.shape", format!("unknown preset shape `{name}`")));
    }
    let kind = match str_param(p, "kind").unwrap_or("rectangle") {
        "roundedRectangle" => ShapeKind::RoundedRectangle,
        "ellipse" | "oval" => ShapeKind::Ellipse,
        "triangle" => ShapeKind::Triangle,
        "line" => ShapeKind::Line,
        "arrow" => ShapeKind::Arrow,
        "textBox" => ShapeKind::TextBox,
        _ => ShapeKind::Rectangle,
    };
    let d = s.doc()?;
    let id = s.next_object_id();
    let at = cell_param(s, p, "at")?.unwrap_or(d.selection.active);
    let fill = crate::cmd::format::color_param(p.get("fill")).unwrap_or(if kind == ShapeKind::TextBox {
        Color::rgb(255, 255, 255)
    } else {
        Color::Theme(4, 0)
    });
    let line = crate::cmd::format::color_param(p.get("line")).unwrap_or(if kind == ShapeKind::TextBox {
        Color::rgb(0x80, 0x80, 0x80)
    } else {
        Color::Theme(4, -250)
    });
    let (default_w, default_h) =
        preset.as_deref().and_then(gridcraft_model::preset::preset_default_size).unwrap_or((144.0, if kind == ShapeKind::Line { 0.0 } else { 96.0 }));
    let shape = Shape {
        id,
        kind,
        anchor: Anchor {
            cell: at,
            dx: 0.0,
            dy: 0.0,
            width: f64_param(p, "width").unwrap_or(f64::from(default_w)) as f32,
            height: f64_param(p, "height").unwrap_or(f64::from(default_h)) as f32,
            mode: anchor_mode_param(p).unwrap_or_default(),
        },
        fill,
        line,
        text: str_param(p, "text").unwrap_or("").into(),
        format: gridcraft_model::ShapeFormat {
            // Line callouts are outline-only in Excel.
            no_fill: preset
                .as_deref()
                .is_some_and(|n| n.starts_with("borderCallout") || n.starts_with("accentCallout") || n.starts_with("accentBorderCallout")),
            preset: preset.unwrap_or_default(),
            ..Default::default()
        },
        rotation: 0.0,
        math: Default::default(),
    };
    let sheet = d.wb.active_sheet();
    edit(s, |cx| {
        cx.sheet_mut(sheet)?.shapes.push(shape);
        Ok(json!({"shape": id}))
    })
}

fn glue_param(p: &Json, key: &str) -> Option<Option<gridcraft_model::Glue>> {
    match p.get(key) {
        None => None,
        Some(Json::Null) => Some(None),
        Some(v) => {
            let id = v.get("id").and_then(Json::as_u64).and_then(|i| u32::try_from(i).ok())?;
            let idx = v.get("idx").and_then(Json::as_u64).unwrap_or(3).min(255) as u8;
            Some(Some(gridcraft_model::Glue { id, idx }))
        }
    }
}

/// `waypoints: [[x, y], …]` in sheet points, at most 64 bends.
fn waypoints_param(p: &Json) -> Option<Vec<(f32, f32)>> {
    let list = p.get("waypoints")?.as_array()?;
    if list.len() > 64 {
        return None;
    }
    list.iter()
        .map(|v| {
            let a = v.as_array()?;
            Some((a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32))
        })
        .collect()
}

/// A glue target must be a non-connector shape that actually has the
/// named connection site (a funnel has none, a rectangle four, and so on).
fn check_glue(cmd: &str, sh: &gridcraft_model::Sheet, g: gridcraft_model::Glue) -> Result<()> {
    if !sh.shapes.iter().any(|x| x.id == g.id && !x.is_connector()) {
        return Err(bad(cmd, "glued shape does not exist"));
    }
    if usize::from(g.idx) >= sh.site_count(g.id) {
        return Err(bad(cmd, "the glued shape has no such connection site"));
    }
    Ok(())
}

/// Segments the elbow/curved skeleton through `waypoints` would have.
fn skeleton_segments(
    sh: &gridcraft_model::Sheet,
    kind: gridcraft_model::ConnectorKind,
    s: (f32, f32),
    e: (f32, f32),
    start: Option<gridcraft_model::Glue>,
    end: Option<gridcraft_model::Glue>,
    waypoints: &[(f32, f32)],
) -> usize {
    let route = gridcraft_model::preset::connector_skeleton(gridcraft_model::preset::RouteSpec {
        kind,
        s,
        e,
        sd: start.map_or((0.0, 0.0), |g| sh.site_dir(g.id, g.idx)),
        ed: end.map_or((0.0, 0.0), |g| sh.site_dir(g.id, g.idx)),
        bend: None,
        waypoints,
        bounds: [start.and_then(|g| sh.shape_box(g.id)), end.and_then(|g| sh.shape_box(g.id))],
    });
    route.len().saturating_sub(1)
}

/// Manual bends are refused when they would take an elbow/curved
/// connector past five segments (Excel's bent/curvedConnector5 limit),
/// and straight connectors take no bends at all. `allow` is the segment
/// count already present, so a legacy over-long route can still be
/// shortened bend by bend.
fn check_waypoints(cmd: &str, kind: gridcraft_model::ConnectorKind, segments: usize, allow: usize) -> Result<()> {
    if kind == gridcraft_model::ConnectorKind::Straight && segments > 0 {
        return Err(bad(cmd, "straight connectors cannot have bends"));
    }
    if segments > allow.max(gridcraft_model::preset::MAX_CONNECTOR_SEGMENTS) {
        return Err(bad(
            cmd,
            format!("a connector can have at most {} segments (Excel's limit); remove a bend first", gridcraft_model::preset::MAX_CONNECTOR_SEGMENTS),
        ));
    }
    Ok(())
}

/// `insert.connector`: a straight/elbow/curved connector between sheet points
/// `x1,y1` and `x2,y2` (points), optionally glued (`start`/`end`: `{id, idx}`
/// or null). Glued ends take their position from the shape.
pub(super) fn insert_connector(s: &mut Session, p: &Json) -> Result<Json> {
    use gridcraft_model::{ArrowHead, Connector, ConnectorKind};
    let kind = ConnectorKind::parse(str_param(p, "type").unwrap_or("elbow"))
        .ok_or_else(|| bad("insert.connector", "type must be straight, elbow or curved"))?;
    let head = |key: &str, d: ArrowHead| -> Result<ArrowHead> {
        match str_param(p, key) {
            None => Ok(d),
            Some(v) => {
                ArrowHead::parse(v).ok_or_else(|| bad("insert.connector", format!("`{key}` must be none, arrow, triangle, diamond, oval or stealth")))
            }
        }
    };
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    if sh.is_protected() {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    let start = glue_param(p, "start").flatten();
    let end = glue_param(p, "end").flatten();
    for g in [start, end].into_iter().flatten() {
        check_glue("insert.connector", sh, g)?;
    }
    let waypoints = match waypoints_param(p) {
        Some(w) => w,
        None if p.get("waypoints").is_some() => {
            return Err(bad("insert.connector", "`waypoints` must be [[x, y], …] with at most 64 bends"));
        }
        None => Vec::new(),
    };
    if kind == ConnectorKind::Straight && !waypoints.is_empty() {
        return Err(bad("insert.connector", "straight connectors cannot have bends"));
    }
    let at = cell_param(s, p, "at")?.unwrap_or(d.selection.active);
    let (bx, by) = (sh.col_left(at.col) as f32, sh.row_top(at.row) as f32);
    let pt = |kx: &str, ky: &str, dx: f32, dy: f32| (f64_param(p, kx).map_or(bx + dx, |v| v as f32), f64_param(p, ky).map_or(by + dy, |v| v as f32));
    let (mut p1, mut p2) = (pt("x1", "y1", 0.0, 48.0), pt("x2", "y2", 144.0, 48.0));
    if let Some(g) = start {
        p1 = sh.site_pos(g.id, g.idx).unwrap_or(p1);
    }
    if let Some(g) = end {
        p2 = sh.site_pos(g.id, g.idx).unwrap_or(p2);
    }
    check_waypoints("insert.connector", kind, if waypoints.is_empty() { 0 } else { skeleton_segments(sh, kind, p1, p2, start, end, &waypoints) }, 0)?;
    let id = s.next_object_id();
    let mut anchor = Anchor { cell: at, dx: 0.0, dy: 0.0, width: 0.0, height: 0.0, mode: Default::default() };
    sh.set_anchor_box(&mut anchor, (p1.0.min(p2.0), p1.1.min(p2.1), (p2.0 - p1.0).abs(), (p2.1 - p1.1).abs()));
    let shape = Shape {
        id,
        kind: ShapeKind::Connector,
        anchor,
        fill: Color::Auto,
        line: crate::cmd::format::color_param(p.get("line")).unwrap_or(Color::Theme(4, -250)),
        text: str_param(p, "text").unwrap_or("").into(),
        format: gridcraft_model::ShapeFormat {
            connector: Some(Connector {
                kind,
                start,
                end,
                flip_h: p2.0 < p1.0,
                flip_v: p2.1 < p1.1,
                head_start: head("headStart", ArrowHead::None)?,
                head_end: head("headEnd", ArrowHead::Arrow)?,
                bend: f64_param(p, "bend").map(|v| v as f32),
                waypoints,
                start_pt: Some(p1),
                end_pt: Some(p2),
                ..Default::default()
            }),
            dash: str_param(p, "dash").unwrap_or("").into(),
            ..Default::default()
        },
        rotation: 0.0,
        math: Default::default(),
    };
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        sh.shapes.push(shape);
        sh.sync_connectors();
        Ok(json!({"shape": id, "connector": id}))
    })
}

/// `connector.setEnd`: drag one endpoint (`end`: "start"|"end") to sheet point
/// `x,y`, gluing to `glue: {id, idx}` or detaching with `glue: null`.
/// `bend` (0..1 or null) slides an elbow's middle segment.
pub(super) fn connector_set_end(s: &mut Session, p: &Json) -> Result<Json> {
    let id = u32_param(p, "id").ok_or_else(|| bad("connector.setEnd", "missing `id`"))?;
    let which = str_param(p, "end").unwrap_or("end");
    if !matches!(which, "start" | "end") {
        return Err(bad("connector.setEnd", "`end` must be start or end"));
    }
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    let shape = sh.shapes.iter().find(|x| x.id == id && x.is_connector()).ok_or_else(|| bad("connector.setEnd", "no such connector"))?;
    let (cur_s, cur_e) = sh.connector_endpoints(shape).unwrap_or(((0.0, 0.0), (0.0, 0.0)));
    let glue = glue_param(p, "glue");
    if let Some(Some(g)) = glue {
        check_glue("connector.setEnd", sh, g)?;
    }
    let target = match (f64_param(p, "x"), f64_param(p, "y")) {
        (Some(x), Some(y)) => (x as f32, y as f32),
        _ => match glue {
            Some(Some(g)) => sh.site_pos(g.id, g.idx).unwrap_or(cur_e),
            _ => {
                if which == "start" {
                    cur_s
                } else {
                    cur_e
                }
            }
        },
    };
    let bend = p.get("bend").map(|v| v.as_f64().map(|b| b as f32));
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        // Free endpoint position first (anchor box from both ends), then glue.
        let shape = sh.shapes.iter().find(|x| x.id == id).ok_or_else(|| bad("connector.setEnd", "no such connector"))?;
        let (s0, e0) = sh.connector_endpoints(shape).unwrap_or((cur_s, cur_e));
        let (ns, ne) = if which == "start" { (target, e0) } else { (s0, target) };
        let mut anchor = shape.anchor;
        sh.set_anchor_box(&mut anchor, (ns.0.min(ne.0), ns.1.min(ne.1), (ne.0 - ns.0).abs(), (ne.1 - ns.1).abs()));
        let shape = sh.shapes.iter_mut().find(|x| x.id == id).ok_or_else(|| bad("connector.setEnd", "no such connector"))?;
        shape.anchor = anchor;
        if let Some(c) = &mut shape.format.connector {
            c.flip_h = ne.0 < ns.0;
            c.flip_v = ne.1 < ns.1;
            if let Some(g) = glue {
                if which == "start" {
                    c.start = g;
                } else {
                    c.end = g;
                }
                // Reattaching or detaching returns to the automatic route;
                // manual bends belonged to the old attachment.
                c.waypoints.clear();
                c.bend = None;
                c.route.clear();
                c.route_box = None;
            }
            if let Some(b) = bend {
                c.bend = b;
            }
            c.start_pt = Some(ns);
            c.end_pt = Some(ne);
        }
        sh.sync_connectors();
        Ok(json!({"connector": id}))
    })
}

/// `connector.setRoute`: set manual bends (`waypoints: [[x, y], …]` in sheet
/// points), or `reset: true` to return to the automatic side-aware route.
pub(super) fn connector_set_route(s: &mut Session, p: &Json) -> Result<Json> {
    let id = u32_param(p, "id").ok_or_else(|| bad("connector.setRoute", "missing `id`"))?;
    let reset = p.get("reset").and_then(Json::as_bool).unwrap_or(false);
    let waypoints = if reset { Some(Vec::new()) } else { waypoints_param(p) };
    let Some(waypoints) = waypoints else {
        return Err(bad("connector.setRoute", "`waypoints` must be [[x, y], …] with at most 64 bends, or `reset: true`"));
    };
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    if sh.is_protected() {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    let shape = sh.shapes.iter().find(|x| x.id == id && x.is_connector()).ok_or_else(|| bad("connector.setRoute", "no such connector"))?;
    if let Some(c) = &shape.format.connector {
        let (s, e) = sh.connector_endpoints(shape).unwrap_or(((0.0, 0.0), (0.0, 0.0)));
        let current = sh.connector_skeleton(shape).map_or(0, |r| r.len().saturating_sub(1));
        let segments = if waypoints.is_empty() { 0 } else { skeleton_segments(sh, c.kind, s, e, c.start, c.end, &waypoints) };
        check_waypoints("connector.setRoute", c.kind, segments, current)?;
    }
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        let shape = sh.shapes.iter_mut().find(|x| x.id == id).ok_or_else(|| bad("connector.setRoute", "no such connector"))?;
        if let Some(c) = &mut shape.format.connector {
            c.waypoints = waypoints;
            c.bend = None;
            c.route.clear();
            c.route_box = None;
        }
        sh.sync_connectors();
        Ok(json!({"connector": id}))
    })
}

/// A shape's text holds at most as many characters as a cell.
const SHAPE_TEXT_MAX_CHARS: usize = 32_767;

pub(super) fn shape_set_text(s: &mut Session, p: &Json) -> Result<Json> {
    let id =
        p.get("id").and_then(Json::as_u64).and_then(|id| u32::try_from(id).ok()).ok_or_else(|| bad("shape.setText", "`id` must be a shape id"))?;
    let text = str_param(p, "text").ok_or_else(|| bad("shape.setText", "`text` must be a string"))?;
    if text.chars().nth(SHAPE_TEXT_MAX_CHARS).is_some() {
        return Err(bad("shape.setText", "`text` is longer than 32,767 characters"));
    }
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let sh = d.wb.active().ok_or_else(|| bad("shape.setText", "no such shape"))?;
    let shape = sh.shapes.iter().find(|shape| shape.id == id).ok_or_else(|| bad("shape.setText", "no such shape"))?;
    if !shape.kind.holds_text() {
        return Err(bad("shape.setText", "the shape holds no editable text"));
    }
    if shape.kind == ShapeKind::WordArt && text.is_empty() {
        return Err(bad("shape.setText", "WordArt text must not be empty"));
    }
    if shape.kind == ShapeKind::WordArt && text.chars().nth(crate::cmd::wordart::MAX_CHARS).is_some() {
        return Err(bad("shape.setText", format!("`text` is longer than {} characters", crate::cmd::wordart::MAX_CHARS)));
    }
    // Sheet protection locks drawing objects (there is no "edit objects" allowance yet).
    if sh.is_protected() {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    if shape.text == text {
        return ok();
    }
    edit(s, |cx| {
        let shape = cx.sheet_mut(sheet)?.shapes.iter_mut().find(|shape| shape.id == id).ok_or_else(|| bad("shape.setText", "no such shape"))?;
        shape.text = text.into();
        Ok(Json::Null)
    })
}

/// The floating object a `{kind, id}` command names on the active sheet. Unknown kinds and
/// objects are errors, so a stale id never succeeds silently.
fn object_param(s: &Session, p: &Json, cmd: &str) -> Result<(usize, ObjRef)> {
    let id = u32_param(p, "id").ok_or_else(|| bad(cmd, "missing `id`"))?;
    let kind = str_param(p, "kind")
        .and_then(ObjKind::parse)
        .ok_or_else(|| bad(cmd, "kind must be chart, image, shape, slicer, equation, control or group"))?;
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let o = ObjRef::new(kind, id);
    if !d.wb.sheet(sheet).is_some_and(|sh| sh.has_object(o)) {
        return Err(bad(cmd, "no such object"));
    }
    // A locked form control on a protected sheet stays as it is.
    crate::cmd::controls::check_objects_unlocked(s, sheet, kind, &[id])?;
    Ok((sheet, o))
}

/// The objects a command names: `{objects: [{kind, id}, …]}`, or the single `{kind, id}` the
/// object commands have always taken. Repeated references name the object once. Anything else —
/// an empty list, an entry without a kind or an id, an unknown kind — is an error, so a stale or
/// malformed list never acts on part of what it named.
fn objects_param(p: &Json, cmd: &str) -> Result<Vec<ObjRef>> {
    let one = |v: &Json| -> Result<ObjRef> {
        let kind = v
            .get("kind")
            .and_then(Json::as_str)
            .and_then(ObjKind::parse)
            .ok_or_else(|| bad(cmd, "kind must be chart, image, shape, slicer, equation, control or group"))?;
        let id = v.get("id").and_then(Json::as_u64).and_then(|id| u32::try_from(id).ok()).ok_or_else(|| bad(cmd, "missing `id`"))?;
        Ok(ObjRef::new(kind, id))
    };
    let mut out: Vec<ObjRef> = Vec::new();
    match p.get("objects") {
        None => out.push(one(p)?),
        Some(Json::Array(list)) if !list.is_empty() => {
            for v in list {
                let o = one(v)?;
                if !out.contains(&o) {
                    out.push(o);
                }
            }
        }
        Some(_) => return Err(bad(cmd, "`objects` must be a non-empty array of {kind, id}")),
    }
    Ok(out)
}

/// The object `o` names, by identity: an equation named as a `shape`
/// (the alias the single-object commands have always accepted) is the
/// equation, so references to it under both kinds name one object.
fn canonical_ref(sh: &crate::model::Sheet, o: ObjRef) -> ObjRef {
    if o.kind == ObjKind::Shape && sh.shapes.iter().any(|x| x.id == o.id && x.kind == ShapeKind::Equation) {
        ObjRef::new(ObjKind::Equation, o.id)
    } else {
        o
    }
}

/// Checks every object `refs` names on the active sheet before a command changes anything: each
/// must exist under its kind, and a locked form control on a protected sheet stays as it is, as
/// for the single-object commands. Returns the sheet index and the references canonicalised by
/// object identity, deduplicated: an equation named as both `shape` and `equation` is one
/// object, copied, cut, deleted or moved once, never twice.
fn check_objects(s: &Session, refs: &[ObjRef], cmd: &str) -> Result<(usize, Vec<ObjRef>)> {
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    let mut canonical: Vec<ObjRef> = Vec::with_capacity(refs.len());
    for o in refs {
        if !sh.has_object(*o) {
            return Err(bad(cmd, "no such object"));
        }
        let o = canonical_ref(sh, *o);
        if !canonical.contains(&o) {
            canonical.push(o);
        }
    }
    for kind in ObjKind::ALL {
        let ids: Vec<u32> = canonical.iter().filter(|o| o.kind == kind).map(|o| o.id).collect();
        if !ids.is_empty() {
            crate::cmd::controls::check_objects_unlocked(s, sheet, kind, &ids)?;
        }
    }
    Ok((sheet, canonical))
}

/// Clones of the objects `refs` names on `sheet`, in the order named. The caller checks the
/// references first ([`check_objects`]); one that is not there is an error, never left out.
fn clone_objects(s: &Session, sheet: usize, refs: &[ObjRef], cmd: &str) -> Result<Vec<crate::CopiedObject>> {
    use crate::CopiedObject;
    let d = s.doc()?;
    let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    let mut out = Vec::with_capacity(refs.len());
    // A group clones its descendants first, then itself (members by old id,
    // remapped on insert), so paste/duplicate recreate the whole group.
    let mut expanded: Vec<ObjRef> = Vec::new();
    for o in refs {
        if o.kind == ObjKind::Group {
            for d in sh.group_descendants(*o) {
                if !expanded.contains(&d) {
                    expanded.push(d);
                }
            }
        }
        if !expanded.contains(o) {
            expanded.push(*o);
        }
    }
    for o in &expanded {
        let copied = match o.kind {
            ObjKind::Chart => sh.charts.iter().find(|c| c.id == o.id).map(|c| CopiedObject::Chart {
                chart: Box::new(c.clone()),
                preserved: sh.preserved.as_deref().and_then(|p| p.charts.iter().find(|k| k.id == o.id).cloned()),
            }),
            ObjKind::Image => sh.images.iter().find(|c| c.id == o.id).map(|c| CopiedObject::Image(c.clone())),
            ObjKind::Shape => sh.shapes.iter().find(|c| c.id == o.id).map(|c| CopiedObject::Shape(c.clone())),
            ObjKind::Equation => sh.shapes.iter().find(|c| c.id == o.id && c.kind == ShapeKind::Equation).map(|c| CopiedObject::Shape(c.clone())),
            ObjKind::Slicer => sh.slicers.iter().find(|c| c.id == o.id).map(|c| CopiedObject::Slicer(c.clone())),
            ObjKind::Control => sh.controls.iter().find(|c| c.id == o.id).map(|c| CopiedObject::Control(c.clone())),
            ObjKind::Group => sh.groups.iter().find(|c| c.id == o.id).map(|c| CopiedObject::Group(c.clone())),
        };
        out.push(copied.ok_or_else(|| bad(cmd, "no such object"))?);
    }
    Ok(out)
}

/// How far a duplicate or a paste lands from the original when the command gives no offset, in
/// points: enough to see both, as Excel offsets a pasted object.
const DUPLICATE_OFFSET: f64 = 12.0;

/// The offset a duplicate or paste command asks for: `dx`/`dy` in points, each defaulting to
/// [`DUPLICATE_OFFSET`] and held to the range `object.move` accepts for an offset.
fn offset_param(p: &Json) -> (f32, f32) {
    let one = |key: &str| f64_param(p, key).filter(|v| v.is_finite()).unwrap_or(DUPLICATE_OFFSET).clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
    (one("dx"), one("dy"))
}

/// Inserts clones of `objects` on `sheet`, each with a fresh workbook-unique id and its anchor
/// offset by (`dx`, `dy`) points from where it was copied, keeping their relative positions and
/// their order within each kind. One undo step. Returns the new objects in the order given.
fn insert_copies(
    s: &mut Session,
    sheet: usize,
    objects: &[crate::CopiedObject],
    carried: (&[crate::model::Macro], &[String]),
    offset: (f32, f32),
    keep_external_glue: bool,
    cmd: &str,
) -> Result<Vec<ObjRef>> {
    use crate::CopiedObject;
    let (dx, dy) = offset;
    let (macros, missing_macros) = carried;
    // A slicer binds to a table on its own sheet (it holds no source sheet), so one copied
    // to a sheet without that table would be a dead card. Refuse the whole set before
    // anything is inserted; the clipboard keeps the copy for a paste on the right sheet.
    if let Some(dest) = s.doc()?.wb.sheet(sheet) {
        // Sheet protection locks drawing objects: inserting a picture or an equation on a
        // protected sheet is refused, so pasting or duplicating one there is too. The
        // whole set is refused before anything is inserted, and the clipboard keeps it.
        if dest.is_protected()
            && objects.iter().any(|o| match o {
                CopiedObject::Image(_) => true,
                CopiedObject::Shape(shape) => shape.kind == ShapeKind::Equation,
                _ => false,
            })
        {
            return Err(EngineError::Other(PROTECTED.into()));
        }
        for object in objects {
            if let CopiedObject::Slicer(slicer) = object
                && !dest.tables.iter().any(|t| t.name.eq_ignore_ascii_case(&slicer.table) && t.column_index(&slicer.column).is_some())
            {
                return Err(bad(
                    cmd,
                    format!("the slicer for table `{}` can't go on this sheet: paste it on the sheet with that table", slicer.table),
                ));
            }
        }
    }
    // Macros the copied buttons run, carried from another workbook: install each one
    // the destination does not already hold identically, under a fresh name when the
    // destination has a different macro of that name, and point the pasted buttons at
    // the installed copy. A button must never silently run whatever macro of that name
    // the destination happens to hold. Refused whole, before anything is inserted,
    // when the destination has no room for them.
    let mut installs: Vec<crate::model::Macro> = Vec::new();
    let mut renames: Vec<(String, String)> = Vec::new();
    {
        let dest_wb = &s.doc()?.wb;
        let dest_macros = &dest_wb.macros;
        // A name kept in a newer format is taken too: installing a readable macro
        // with it would leave the workbook holding two macros of one name. So is
        // a name an existing button already names but no macro defines:
        // installing under it would silently activate that button, which the
        // person neither pasted nor reassigned, so the carried macro installs
        // under a fresh name and only the pasted buttons point at it.
        let dangling: Vec<&str> = dest_wb
            .sheets
            .iter()
            .flat_map(|sh| sh.controls.iter())
            .filter_map(|c| match &c.action {
                Some(crate::model::ControlAction::Macro { name, .. }) => Some(name.as_str()),
                _ => None,
            })
            .filter(|name| !dest_macros.iter().any(|m| m.name.eq_ignore_ascii_case(name)) && crate::macros::kept_name(dest_wb, name).is_none())
            .collect();
        let taken = |name: &str, installs: &[crate::model::Macro]| {
            dest_macros.iter().chain(installs).any(|m| m.name.eq_ignore_ascii_case(name))
                || crate::macros::kept_name(dest_wb, name).is_some()
                || dangling.iter().any(|d| d.eq_ignore_ascii_case(name))
        };
        for mac in macros {
            // Already held identically, under its own name or a conflict name an
            // earlier paste installed it under: reuse that copy instead of
            // installing another identical macro on every paste.
            if let Some(existing) = dest_macros.iter().chain(&installs).find(|m| {
                let mut same = mac.clone();
                same.name = m.name.clone();
                // The shortcut is not carried (below), so it does not tell
                // an installed copy from the macro it came from.
                same.shortcut = m.shortcut.clone();
                same == **m
            }) {
                if existing.name != mac.name {
                    renames.push((mac.name.clone(), existing.name.clone()));
                }
                continue;
            }
            let mut name = mac.name.clone();
            if taken(&name, &installs) {
                for n in 2.. {
                    let suffix = format!(" ({n})");
                    let base: String = mac.name.chars().take(crate::model::MAX_MACRO_NAME.saturating_sub(suffix.chars().count())).collect();
                    name = format!("{base}{suffix}");
                    if !taken(&name, &installs) {
                        break;
                    }
                }
            }
            if name != mac.name {
                renames.push((mac.name.clone(), name.clone()));
            }
            let mut installed = mac.clone();
            installed.name = name;
            // The button needs the macro's steps, not its keyboard entry
            // point: a shortcut assigned in the source workbook must not
            // become live in this one unassigned, where it could invoke
            // the imported macro from the keyboard.
            installed.shortcut = None;
            // Validate as installed, under its conflict name: a macro that only
            // just fitted under its own name can exceed the size a save can hold
            // once renamed, and installing it would make the next save fail. The
            // whole paste is refused before anything is inserted.
            crate::macros::check(&installed).map_err(|e| bad(cmd, format!("the button's macro `{}` can't come with it: {e}", mac.name)))?;
            installs.push(installed);
        }
        // A copied button whose macro the source workbook did not define
        // brought no definition with it: when this workbook defines that
        // name, keeping it would silently bind the button to this
        // workbook's unrelated macro. Point it at a fresh name no macro
        // defines instead, so the binding stays unresolved, as it was.
        for name in missing_macros {
            if renames.iter().any(|(from, _)| from.eq_ignore_ascii_case(name)) {
                continue;
            }
            if !taken(name, &installs) {
                continue;
            }
            for n in 2.. {
                let suffix = format!(" ({n})");
                let base: String = name.chars().take(crate::model::MAX_MACRO_NAME.saturating_sub(suffix.chars().count())).collect();
                let fresh = format!("{base}{suffix}");
                if !taken(&fresh, &installs) && !renames.iter().any(|(_, to)| to.eq_ignore_ascii_case(&fresh)) {
                    renames.push((name.clone(), fresh));
                    break;
                }
            }
        }
        // Macros kept in a newer format count towards the limit too: a save writes
        // them with the readable ones, and the next open keeps only the limit.
        if crate::macros::count(dest_wb) + installs.len() > crate::model::MAX_MACROS {
            return Err(bad(cmd, "this workbook already holds the most macros it can; the buttons' macros can't come with them"));
        }
    }
    let ids = s.free_object_ids(objects.len());
    if ids.len() < objects.len() {
        return Err(bad(cmd, "no free object ids left in this workbook"));
    }
    let mut made: Vec<ObjRef> = Vec::with_capacity(objects.len());
    let mut copies: Vec<CopiedObject> = objects.to_vec();
    for (copy, id) in copies.iter_mut().zip(&ids) {
        let (kind, anchor) = match copy {
            CopiedObject::Chart { chart, preserved } => {
                chart.id = *id;
                if let Some(k) = preserved {
                    k.id = *id;
                }
                (ObjKind::Chart, &mut chart.anchor)
            }
            CopiedObject::Image(image) => {
                image.id = *id;
                (ObjKind::Image, &mut image.anchor)
            }
            CopiedObject::Shape(shape) => {
                shape.id = *id;
                (if shape.kind == ShapeKind::Equation { ObjKind::Equation } else { ObjKind::Shape }, &mut shape.anchor)
            }
            CopiedObject::Slicer(slicer) => {
                slicer.id = *id;
                (ObjKind::Slicer, &mut slicer.anchor)
            }
            CopiedObject::Group(group) => {
                group.id = *id;
                (ObjKind::Group, &mut group.anchor)
            }
            CopiedObject::Control(control) => {
                control.id = *id;
                if let Some(crate::model::ControlAction::Macro { name, .. }) = &mut control.action
                    && let Some((_, renamed)) = renames.iter().find(|(from, _)| from.eq_ignore_ascii_case(name))
                {
                    *name = renamed.clone();
                }
                (ObjKind::Control, &mut control.anchor)
            }
        };
        anchor.dx += dx;
        anchor.dy += dy;
        made.push(ObjRef::new(kind, *id));
    }
    // Connector glue: to a copied shape follows the copy; to a shape outside
    // the set it stays only for a same-sheet duplicate, else detaches (the
    // endpoint keeps its copied position).
    {
        let id_map: Vec<(u32, u32)> = objects
            .iter()
            .zip(&ids)
            .filter_map(|(o, id)| match o {
                CopiedObject::Shape(shape) => Some((shape.id, *id)),
                _ => None,
            })
            .collect();
        for copy in copies.iter_mut() {
            if let CopiedObject::Shape(shape) = copy
                && let Some(c) = &mut shape.format.connector
            {
                c.shift(dx, dy);
                for end in [&mut c.start, &mut c.end] {
                    if let Some(g) = end {
                        match id_map.iter().find(|(old, _)| *old == g.id) {
                            Some((_, new)) => g.id = *new,
                            None if !keep_external_glue => *end = None,
                            None => {}
                        }
                    }
                }
            }
        }
    }
    // Group members name the copied objects by their old ids; point them at the copies.
    {
        let id_map: Vec<(ObjRef, ObjRef)> = objects
            .iter()
            .zip(&made)
            .map(|(o, new)| {
                let old = match o {
                    CopiedObject::Chart { chart, .. } => ObjRef::new(ObjKind::Chart, chart.id),
                    CopiedObject::Image(i) => ObjRef::new(ObjKind::Image, i.id),
                    CopiedObject::Shape(sh) => ObjRef::new(if sh.kind == ShapeKind::Equation { ObjKind::Equation } else { ObjKind::Shape }, sh.id),
                    CopiedObject::Slicer(x) => ObjRef::new(ObjKind::Slicer, x.id),
                    CopiedObject::Control(x) => ObjRef::new(ObjKind::Control, x.id),
                    CopiedObject::Group(x) => ObjRef::new(ObjKind::Group, x.id),
                };
                (old, *new)
            })
            .collect();
        for copy in copies.iter_mut() {
            if let CopiedObject::Group(group) = copy {
                group.members.retain_mut(|m| {
                    match id_map.iter().find(|(old, _)| {
                        old.id == m.id
                            && (old.kind == m.kind
                                || matches!((old.kind, m.kind), (ObjKind::Equation, ObjKind::Shape) | (ObjKind::Shape, ObjKind::Equation)))
                    }) {
                        Some((_, new)) => {
                            *m = *new;
                            true
                        }
                        None => false,
                    }
                });
            }
        }
        // Only top-level copies are reported (group members ride along).
        let member_ids: Vec<u32> = copies
            .iter()
            .flat_map(|c| match c {
                CopiedObject::Group(g) => g.members.iter().map(|m| m.id).collect::<Vec<_>>(),
                _ => Vec::new(),
            })
            .collect();
        made.retain(|o| !member_ids.contains(&o.id));
    }
    edit(s, |cx| {
        cx.wb.macros.extend(installs);
        let sh = cx.sheet_mut(sheet)?;
        for copy in copies {
            match copy {
                CopiedObject::Chart { chart, preserved } => {
                    // A kept chart part left behind by a removed chart can hold this id:
                    // free ids count live objects only. It is orphaned (the id was free),
                    // and the writer takes the first record with the id, so drop it rather
                    // than let it shadow the copied chart's own record (or be resurrected
                    // for a copied chart that brought none).
                    if let Some(p) = sh.preserved.as_mut().map(std::sync::Arc::make_mut) {
                        p.charts.retain(|k| k.id != chart.id);
                    }
                    if let Some(k) = preserved {
                        std::sync::Arc::make_mut(sh.preserved.get_or_insert_with(Default::default)).charts.push(k);
                    }
                    sh.charts.push(*chart);
                }
                CopiedObject::Image(image) => sh.images.push(image),
                CopiedObject::Shape(shape) => sh.shapes.push(shape),
                CopiedObject::Slicer(slicer) => sh.slicers.push(slicer),
                CopiedObject::Control(control) => sh.controls.push(control),
                CopiedObject::Group(group) => {
                    if group.members.len() >= 2 {
                        sh.groups.push(group);
                    }
                }
            }
        }
        sh.sync_connectors();
        sh.sync_groups();
        Ok(())
    })?;
    Ok(made)
}

/// `object.duplicate`: copies of the named objects on the same sheet, offset by `dx`/`dy` points
/// (12 each by default), as one undo step. Replies `{objects: [{kind, id}, …]}` with the copies.
pub(super) fn duplicate_objects(s: &mut Session, p: &Json) -> Result<Json> {
    let refs = objects_param(p, "object.duplicate")?;
    let (sheet, refs) = check_objects(s, &refs, "object.duplicate")?;
    let copies = clone_objects(s, sheet, &refs, "object.duplicate")?;
    let (dx, dy) = offset_param(p);
    let made = insert_copies(s, sheet, &copies, (&[], &[]), (dx, dy), true, "object.duplicate")?;
    Ok(json!({"objects": made}))
}

/// `object.copy`: holds clones of the named objects on the object clipboard for `object.paste`.
/// With `cut: true` the originals are removed in the same step and the clipboard pastes once.
/// Copying objects replaces any copied cells, as the host clipboard holds one copy at a time.
pub(super) fn copy_objects(s: &mut Session, p: &Json) -> Result<Json> {
    s.check_authored_clipboard_replace("object.copy")?;
    let refs = objects_param(p, "object.copy")?;
    let (sheet, refs) = check_objects(s, &refs, "object.copy")?;
    let copies = clone_objects(s, sheet, &refs, "object.copy")?;
    let cut = bool_param(p, "cut").unwrap_or(false);
    if cut {
        edit(s, |cx| {
            let sh = cx.sheet_mut(sheet)?;
            for o in &refs {
                sh.remove_object(*o);
            }
            sh.prune_groups();
            sh.sync_connectors();
            Ok(())
        })?;
    }
    let (source_doc, trust) = (s.doc()?.uid, s.doc()?.trust);
    // The macros the copied buttons run come with them, so a paste into another
    // workbook can install the very macro each button referred to.
    let mut macros: Vec<crate::model::Macro> = Vec::new();
    let mut missing_macros: Vec<String> = Vec::new();
    for copy in &copies {
        if let crate::CopiedObject::Control(control) = copy
            && let Some(crate::model::ControlAction::Macro { name, .. }) = &control.action
            && !macros.iter().any(|m| m.name.eq_ignore_ascii_case(name))
            && !missing_macros.iter().any(|m| m.eq_ignore_ascii_case(name))
        {
            match s.doc()?.wb.macros.iter().find(|m| m.name.eq_ignore_ascii_case(name)) {
                Some(mac) => macros.push(mac.clone()),
                // No definition to carry: remember the dangling name, so
                // a destination defining it does not capture the button.
                None => missing_macros.push(name.clone()),
            }
        }
    }
    let cut_from = if cut { Some((source_doc, s.next_object_cut_id())) } else { None };
    let id = s.next_clipboard_id();
    s.clipboard_seq = s.clipboard_seq.saturating_add(1);
    s.clipboard = None;
    s.undone_object_cut = None;
    s.recovered_object_cuts.clear();
    s.object_clipboard = Some(crate::ObjectClipboard { id, source_doc, macros, missing_macros, objects: copies, cut, pastes: 0, trust, cut_from });
    if let Some((doc, cut_id)) = cut_from {
        // Recorded now, not read back from the clipboard when the command or
        // group ends: a paste in the same group may consume it first, and the
        // step that removed the originals must still carry the cut event.
        let groups = s.groups_on(doc);
        s.pending_cut_records.push(crate::PendingCut { doc, id: cut_id, seq: s.clipboard_seq, groups });
    }
    Ok(json!({"objects": refs, "cut": cut}))
}

/// `object.paste`: the objects `object.copy` held, inserted on the active sheet with fresh ids,
/// offset from where they were copied. Each paste of a copy lands one step further (`dx`/`dy`
/// points a step, 12 by default); a cut pastes once, at the copied position unless an offset is
/// given, and then the clipboard is empty. Replies `{objects: [{kind, id}, …]}`.
pub(super) fn paste_objects(s: &mut Session, p: &Json) -> Result<Json> {
    let Some(clip) = s.object_clipboard.clone() else {
        return Err(EngineError::Other("Nothing to paste.".into()));
    };
    // A workbook-authored action — a macro step or a command button — pastes
    // only what was copied from its own workbook: the session clipboard may
    // hold another workbook's objects, and approving the macro or button never
    // authorised importing whatever happens to be copied on a later run or
    // press. The copy stays pending for the person to paste themselves.
    if let Some(authored_doc) = s.authored_doc
        && clip.source_doc != authored_doc
    {
        return Err(bad("object.paste", "a macro or button can't paste objects copied from another workbook; copy them in this workbook first"));
    }
    // A cut made inside an undo group that is still open on its source (a
    // paused debugger run, say) is not transferable to another workbook yet:
    // the destination would commit its insertion while stopping the run could
    // still restore the originals, leaving both workbooks holding the group.
    // Pasting it back into its own workbook stays inside the group, and once
    // the group commits the cut pastes anywhere.
    if let Some((source, cut_id)) = clip.cut_from
        && source != s.doc()?.uid
        && s.pending_cut_records.iter().any(|pending| pending.id == cut_id && pending.groups.iter().any(|g| s.groups_on(source).contains(g)))
    {
        return Err(bad("object.paste", "the cut objects are still being edited in their workbook; finish or stop that run, then paste"));
    }
    // A cut whose originals an undo or rollback restored is not pasteable,
    // however its payload reached the clipboard (a group snapshot restored
    // after the source was undone, say): the originals are back.
    if let Some((_, cut_id)) = clip.cut_from
        && s.restored_object_cuts.contains(&cut_id)
    {
        return Err(bad("object.paste", "the cut objects are back in their workbook; cut them again to move them"));
    }
    // A cut a destination already accepted must not paste again,
    // however its payload reached the clipboard again (a discarded
    // destination returning it beside a redirected insertion, say):
    // an insertion still present in a workbook, or saved in a closed
    // destination's file, is the transfer standing. A destination
    // that saved this cut's paste and then undid it still holds the
    // objects in its saved file until that removal is saved:
    // redirecting the re-armed cut into another workbook before then
    // would leave the transfer durably in both. The claim releases
    // when that workbook saves the removal. Closing it without saving
    // the removal instead restores the saved insertion and consumes
    // the cut, so closing is not a way to redirect it. Pasting back
    // into that same workbook recreates its own insertion, so only
    // another workbook's saved claim blocks.
    if let Some((_, cut_id)) = clip.cut_from {
        let here = s.doc()?.uid;
        let mut already_accepted = false;
        let mut claimed = false;
        for (doc, record_clip, inserted, claim) in s.transfer_records() {
            if !record_clip.cut_from.is_some_and(|(_, id)| id == cut_id) {
                continue;
            }
            if claim.is_some() {
                // A retained claim is the transfer standing durably —
                // in a closed destination's file, or in a downloaded
                // copy. Pasting back into that same destination (its
                // insertion undone since the download) recreates its
                // own copy; anywhere else would duplicate it.
                if doc != here {
                    already_accepted = true;
                }
                continue;
            }
            if let Some(d) = s.docs.iter().find(|d| d.uid == doc) {
                let holds = |wb: &crate::model::Workbook| inserted.iter().any(|o| wb.sheets.iter().any(|sh| sh.has_object(*o)));
                if holds(&d.wb) {
                    already_accepted = true;
                } else if doc != here && holds(&d.saved) {
                    claimed = true;
                }
            }
        }
        if already_accepted {
            return Err(bad("object.paste", "the cut objects were already pasted into a workbook; undo that paste before pasting them elsewhere"));
        }
        if claimed {
            return Err(bad(
                "object.paste",
                "the cut objects are still in another workbook's saved file; save that workbook before pasting them elsewhere",
            ));
        }
    }
    let sheet = s.doc()?.wb.active_sheet();
    let step = clip.pastes.saturating_add(1) as f32;
    let (dx, dy) = if clip.cut && p.get("dx").is_none() && p.get("dy").is_none() {
        (0.0, 0.0)
    } else {
        let (dx, dy) = offset_param(p);
        (dx * step, dy * step)
    };
    // Within the source workbook the buttons' macros are already there; into another
    // workbook the carried definitions are installed with the objects.
    let same_workbook = clip.source_doc == s.doc()?.uid;
    let macros: &[crate::model::Macro] = if same_workbook { &[] } else { &clip.macros };
    let missing_macros: &[String] = if same_workbook { &[] } else { &clip.missing_macros };
    let made = insert_copies(s, sheet, &clip.objects, (macros, missing_macros), (dx, dy), false, "object.paste")?;
    // A pasted form button carries its action: from an untrusted file it leaves the
    // destination untrusted, as a non-passive cell paste does. Passive objects (a picture,
    // a shape, a chart) carry nothing that runs and leave the trust alone.
    if clip.objects.iter().any(|o| matches!(o, crate::CopiedObject::Control(c) if c.action.is_some())) {
        let d = s.doc_mut()?;
        d.trust = d.trust.receive(clip.trust);
    }
    s.clipboard_seq = s.clipboard_seq.saturating_add(1);
    if clip.cut {
        s.object_clipboard = None;
        if let Some((_, cut_id)) = clip.cut_from {
            s.committed_object_cuts.insert(cut_id);
            s.mark_cut_spent(cut_id);
        }
        // Kept with the paste's undo step: undoing the paste re-arms the cut, so the
        // move can continue to another destination instead of losing the objects.
        // The record belongs to the groups open on the destination now, so rolling
        // one back discards it with the insertion.
        let doc = s.doc()?.uid;
        let groups = s.groups_on(doc);
        // Kept at session level as well as with the undo step: history is
        // bounded, and closing this workbook without saving must retract
        // every unsaved acceptance, not only those still in its history.
        s.transfer_pastes.push(crate::TransferPaste {
            doc,
            clip: clip.clone(),
            inserted: made.clone(),
            seq: s.clipboard_seq,
            path: None,
            saved_inserted: Vec::new(),
            exported: false,
        });
        s.pending_paste_cuts.push(crate::PendingPaste { doc, clip, inserted: made.clone(), seq: s.clipboard_seq, groups });
    } else if let Some(clip) = &mut s.object_clipboard {
        clip.pastes = clip.pastes.saturating_add(1);
    }
    Ok(json!({"objects": made}))
}

/// `object.copyExternal`: the object clipboard rendered for the system
/// clipboard — an SVG graphic, a PNG rendering, and HTML carrying the
/// objects themselves (for another GridCraft instance) plus the graphic.
/// The host shell publishes the flavours; `text` is the object names, the
/// graphic's alt text and the plain-text flavour the host writes beside
/// them. Replies `{svg, pngBase64, html, token, width, height, payload}`;
/// `payload` is false when the objects were too large to embed and only
/// the graphic travels. A query: it changes nothing.
pub(super) fn copy_external_objects(s: &mut Session, p: &Json) -> Result<Json> {
    if s.authored_doc.is_some() {
        return Err(bad("object.copyExternal", "a macro or button can't publish the copied objects to the system clipboard"));
    }
    let Some(clip) = s.object_clipboard.clone() else {
        return Err(bad("object.copyExternal", "nothing is copied"));
    };
    // Chart data and relative positions resolve against the source
    // workbook and sheet. The sheet is the active one when the copy came
    // from the active workbook (the usual copy-then-publish path); a copy
    // still present in its source workbook names its sheet by holding the
    // objects. A cut published later, from another workbook, falls back to
    // the source's active sheet.
    let (wb, sheet) = match s.documents().iter().find(|d| d.uid == clip.source_doc) {
        Some(source) => {
            let wb = source.wb.clone();
            let sheet = if clip.source_doc == s.doc()?.uid {
                wb.active_sheet()
            } else {
                let first = crate::clip_originals(&clip).into_iter().next();
                first.and_then(|o| wb.sheets.iter().position(|sh| sh.has_object(o))).unwrap_or_else(|| wb.active_sheet())
            };
            (wb, sheet)
        }
        None => (s.doc()?.wb.clone(), s.doc()?.wb.active_sheet()),
    };
    // A token naming this copy across instances: time, process and the
    // copy's own identity, hashed. It only tells copies apart.
    // `elapsed` on the epoch reads the wall clock without the wasm-trapping
    // `SystemTime::now` (see `wall_clock` in cmd.rs); on wasm the process
    // and copy identity still tell copies apart within the page.
    let nanos = if cfg!(target_arch = "wasm32") { 0 } else { std::time::SystemTime::UNIX_EPOCH.elapsed().map(|d| d.as_nanos()).unwrap_or(0) };
    let mut hash = 0xcbf2_9ce4_8422_2325u64 ^ clip.copy_id() ^ (u64::from(std::process::id()) << 32);
    for byte in nanos.to_le_bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let token = format!("{hash:016x}-{}", clip.copy_id());
    let text = str_param(p, "text").unwrap_or("");
    let rendered = crate::object_external::render_external(&wb, sheet, &clip, text, &token);
    Ok(json!({
        "svg": rendered.svg,
        "pngBase64": crate::io::base64_encode(&rendered.png),
        "html": rendered.html,
        "token": token,
        "width": rendered.width,
        "height": rendered.height,
        "payload": rendered.payload,
    }))
}

/// `object.pasteExternal`: pastes the objects another GridCraft instance
/// put on the system clipboard, from the HTML flavour's embedded payload.
/// The payload is untrusted: it is validated and size-capped, the buttons'
/// macros install renamed on conflict as in a cross-workbook paste, and
/// the destination is left untrusted so a pasted button asks before it
/// runs. The pasted set becomes the object clipboard (a copy, never a
/// cut: a system clipboard cannot be spent), so Paste again pastes it
/// again, one step further. Replies `{objects: [{kind, id}, …]}`.
pub(super) fn paste_external_objects(s: &mut Session, p: &Json) -> Result<Json> {
    if s.authored_doc.is_some() {
        return Err(bad("object.pasteExternal", "a macro or button can't paste objects from the system clipboard"));
    }
    let html = str_param(p, "clipboardHtml").ok_or_else(|| bad("object.pasteExternal", "missing `clipboardHtml`"))?;
    let payload = crate::object_external::parse_payload(html).map_err(|e| bad("object.pasteExternal", e))?;
    s.check_authored_clipboard_replace("object.pasteExternal")?;
    let id = s.next_clipboard_id();
    s.clipboard_seq = s.clipboard_seq.saturating_add(1);
    s.clipboard = None;
    s.undone_object_cut = None;
    s.recovered_object_cuts.clear();
    s.object_clipboard = Some(crate::ObjectClipboard {
        id,
        // No document in this session is the source (uids start at 1), so
        // the carried macros install as in a cross-workbook paste.
        source_doc: 0,
        macros: payload.macros,
        missing_macros: payload.missing_macros,
        objects: payload.objects,
        cut: false,
        pastes: 0,
        trust: crate::Trust::FromFile,
        cut_from: None,
    });
    paste_objects(s, p)
}

pub(super) fn delete_object(s: &mut Session, p: &Json) -> Result<Json> {
    let supplied = objects_param(p, "object.delete")?;
    let (sheet, refs) = check_objects(s, &supplied, "object.delete")?;
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        for o in &refs {
            sh.remove_object(*o);
        }
        sh.prune_groups();
        sh.sync_connectors();
        // The single-object reply keeps its shape and the reference as
        // supplied — an equation deleted through its `shape` alias
        // replies `shape`, as it did before references were
        // canonicalised for deletion; several objects reply with the list.
        Ok(if supplied.len() == 1 { json!({"deleted": supplied.first()}) } else { json!({"deleted": refs}) })
    })
}

/// After `object.move`/`object.format` changed anchors: carry each moved
/// connector's stored points with it. A free end moves with the connector; a
/// glued end moves only when its shape is in the moved set (otherwise the
/// endpoint stays glued and the route stretches). Bends keep their absolute
/// positions unless both ends move together, when the whole route travels;
/// `sync_connectors` then adapts the old topology to the moved endpoints.
type AnchorBoxes = Vec<(u32, (f32, f32, f32, f32))>;

pub(crate) fn transform_moved_connectors(sh: &mut crate::model::Sheet, moved: &[u32], before: &AnchorBoxes) {
    for (id, old) in before {
        let Some(shape) = sh.shapes.iter().find(|x| x.id == *id && x.is_connector()) else { continue };
        let new = sh.anchor_box(&shape.anchor);
        let (dx, dy) = (new.0 - old.0, new.1 - old.1);
        let (sx, sy) = (if old.2.abs() > 0.001 { new.2 / old.2 } else { 1.0 }, if old.3.abs() > 0.001 { new.3 / old.3 } else { 1.0 });
        if dx == 0.0 && dy == 0.0 && sx == 1.0 && sy == 1.0 {
            continue;
        }
        let Some(shape) = sh.shapes.iter_mut().find(|x| x.id == *id) else { continue };
        let Some(c) = &mut shape.format.connector else { continue };
        let start_moves = c.start.is_none_or(|g| moved.contains(&g.id));
        let end_moves = c.end.is_none_or(|g| moved.contains(&g.id));
        let scale_pt = |q: (f32, f32)| (old.0 + (q.0 - old.0) * sx, old.1 + (q.1 - old.1) * sy);
        // Both ends travelling together carries the bends and the stored
        // route; a resize scales them; otherwise bends stay absolute and
        // only the segment next to the moved end stretches in sync.
        let carry = start_moves && end_moves;
        for q in c.waypoints.iter_mut().chain(c.route.iter_mut()) {
            if sx != 1.0 || sy != 1.0 {
                *q = scale_pt(*q);
            }
            if carry {
                q.0 += dx;
                q.1 += dy;
            }
        }
        if carry && let Some(rb) = &mut c.route_box {
            rb.0 += dx;
            rb.1 += dy;
        }
        if c.start.is_none()
            && let Some(q) = &mut c.start_pt
        {
            *q = scale_pt(*q);
            q.0 += dx;
            q.1 += dy;
        } else if start_moves && let Some(q) = &mut c.start_pt {
            q.0 += dx;
            q.1 += dy;
        }
        if c.end.is_none()
            && let Some(q) = &mut c.end_pt
        {
            *q = scale_pt(*q);
            q.0 += dx;
            q.1 += dy;
        } else if end_moves && let Some(q) = &mut c.end_pt {
            q.0 += dx;
            q.1 += dy;
        }
    }
}

/// One entry of a multiple `object.move`: the object and the anchor parts it names.
type ObjectMove = (ObjRef, Option<CellRef>, Option<f64>, Option<f64>);

pub(super) fn move_object(s: &mut Session, p: &Json) -> Result<Json> {
    // Several objects at once, each to its own anchor: `{objects: [{kind, id, at?, dx?, dy?}, …]}`.
    // A group drag sends this, so the whole selection moves as one undo step. Size and rotation
    // stay single-object changes.
    if let Some(list) = p.get("objects") {
        let entries = list.as_array().ok_or_else(|| bad("object.move", "`objects` must be a non-empty array of {kind, id}"))?;
        if entries.is_empty() {
            return Err(bad("object.move", "`objects` must be a non-empty array of {kind, id}"));
        }
        // Parse each entry once and validate exactly the references that will move: a nested
        // `objects` list must not smuggle an unvalidated reference past the protection check.
        let mut moves: Vec<ObjectMove> = Vec::with_capacity(entries.len());
        for entry in entries {
            if entry.get("objects").is_some() {
                return Err(bad("object.move", "each entry names one object; nested `objects` lists are not accepted"));
            }
            if entry.get("width").is_some() || entry.get("height").is_some() || entry.get("rotation").is_some() {
                return Err(bad("object.move", "width, height and rotation move one object at a time"));
            }
            let o = objects_param(entry, "object.move")?.into_iter().next().ok_or_else(|| bad("object.move", "missing `kind` and `id`"))?;
            let mv = (o, cell_param(s, entry, "at")?, f64_param(entry, "dx"), f64_param(entry, "dy"));
            // A repeated reference moves once, to the last place it names.
            match moves.iter_mut().find(|m| m.0 == o) {
                Some(slot) => *slot = mv,
                None => moves.push(mv),
            }
        }
        let refs: Vec<ObjRef> = moves.iter().map(|m| m.0).collect();
        let (sheet, _) = check_objects(s, &refs, "object.move")?;
        // Canonicalise by identity and deduplicate again: an equation
        // named as both `shape` and `equation` moves once, to the last
        // place it names.
        if let Some(sh) = s.doc()?.wb.sheet(sheet) {
            let mut deduped: Vec<ObjectMove> = Vec::with_capacity(moves.len());
            for (o, at, dx, dy) in moves {
                let mv = (canonical_ref(sh, o), at, dx, dy);
                match deduped.iter_mut().find(|m| m.0 == mv.0) {
                    Some(slot) => *slot = mv,
                    None => deduped.push(mv),
                }
            }
            moves = deduped;
        }
        return edit(s, |cx| {
            let sh = cx.sheet_mut(sheet)?;
            let before: AnchorBoxes = moves
                .iter()
                .flat_map(|(o, ..)| std::iter::once(*o).chain(sh.group_descendants(*o)))
                .filter_map(|o| sh.shapes.iter().find(|x| x.id == o.id && x.is_connector()).map(|x| (x.id, sh.anchor_box(&x.anchor))))
                .collect();
            for (o, at, dx, dy) in &moves {
                if o.kind == ObjKind::Group {
                    let Some(a0) = sh.object_anchor(*o) else { return Err(bad("object.move", "no such object")) };
                    let old = sh.anchor_box(&a0);
                    let mut na = a0;
                    if let Some(at) = at {
                        na.cell = *at;
                    }
                    if let Some(v) = dx {
                        na.dx = v.clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
                    }
                    if let Some(v) = dy {
                        na.dy = v.clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
                    }
                    let nb = sh.anchor_box(&na);
                    sh.transform_group(o.id, old, (nb.0, nb.1, old.2, old.3));
                    continue;
                }
                let Some(a) = sh.object_anchor_mut(*o) else { return Err(bad("object.move", "no such object")) };
                if let Some(at) = at {
                    a.cell = *at;
                }
                if let Some(v) = dx {
                    a.dx = v.clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
                }
                if let Some(v) = dy {
                    a.dy = v.clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
                }
            }
            let moved: Vec<u32> =
                moves.iter().flat_map(|m| std::iter::once(m.0.id).chain(sh.group_descendants(m.0).into_iter().map(|d| d.id))).collect();
            transform_moved_connectors(sh, &moved, &before);
            sh.sync_connectors();
            sh.sync_groups();
            Ok(Json::Null)
        });
    }
    let (sheet, o) = object_param(s, p, "object.move")?;
    let at = cell_param(s, p, "at")?;
    let rotation = f64_param(p, "rotation").filter(|v| v.is_finite());
    if rotation.is_some() {
        let ink = s.doc()?.wb.sheet(sheet).is_some_and(|sh| sh.shapes.iter().any(|x| x.id == o.id && x.kind == ShapeKind::Ink));
        if o.kind != ObjKind::Shape || ink {
            return Err(bad("object.move", "only shapes other than ink rotate"));
        }
        if s.doc()?.wb.sheet(sheet).is_some_and(|sh| sh.is_protected()) {
            return Err(EngineError::Other(PROTECTED.into()));
        }
    }
    edit(s, |cx| {
        if o.kind == ObjKind::Group {
            let sh = cx.sheet_mut(sheet)?;
            let a0 = sh.object_anchor(o).ok_or_else(|| bad("object.move", "no such object"))?;
            let old = sh.anchor_box(&a0);
            let mut na = a0;
            if let Some(at) = at {
                na.cell = at;
            }
            if let Some(v) = f64_param(p, "dx") {
                na.dx = v.clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
            }
            if let Some(v) = f64_param(p, "dy") {
                na.dy = v.clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
            }
            if let Some(v) = f64_param(p, "width") {
                na.width = v.clamp(1.0, size_cap(na.width)) as f32;
            }
            if let Some(v) = f64_param(p, "height") {
                na.height = v.clamp(0.0, size_cap(na.height)) as f32;
            }
            let nb = sh.anchor_box(&na);
            sh.transform_group(o.id, old, nb);
            return Ok(Json::Null);
        }
        let before: AnchorBoxes = {
            let sh = cx.sheet_mut(sheet)?;
            sh.shapes.iter().find(|x| x.id == o.id && x.is_connector()).map(|x| vec![(x.id, sh.anchor_box(&x.anchor))]).unwrap_or_default()
        };
        let Some(a) = cx.sheet_mut(sheet)?.object_anchor_mut(o) else { return Err(bad("object.move", "no such object")) };
        if let Some(at) = at {
            a.cell = at;
        }
        if let Some(v) = f64_param(p, "dx") {
            a.dx = v.clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
        }
        if let Some(v) = f64_param(p, "dy") {
            a.dy = v.clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
        }
        if let Some(v) = f64_param(p, "width") {
            a.width = v.clamp(1.0, size_cap(a.width)) as f32;
        }
        if let Some(v) = f64_param(p, "height") {
            a.height = v.clamp(0.0, size_cap(a.height)) as f32;
        }
        if let Some(r) = rotation
            && let Some(shape) = cx.sheet_mut(sheet)?.shapes.iter_mut().find(|x| x.id == o.id)
        {
            shape.rotation = r.rem_euclid(360.0) as f32;
        }
        transform_moved_connectors(cx.sheet_mut(sheet)?, &[o.id], &before);
        cx.sheet_mut(sheet)?.sync_connectors();
        cx.sheet_mut(sheet)?.sync_groups();
        Ok(Json::Null)
    })
}

/// `object.group`: groups the named objects (two or more, not already in a
/// group together at this level) into one group, as Excel's Group. Members
/// keep absolute positions; the group anchor is their bounding box.
pub(super) fn group_objects(s: &mut Session, p: &Json) -> Result<Json> {
    let refs = objects_param(p, "object.group")?;
    let (sheet, refs) = check_objects(s, &refs, "object.group")?;
    if refs.len() < 2 {
        return Err(bad("object.group", "select at least two objects to group"));
    }
    {
        let d = s.doc()?;
        let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
        if sh.is_protected() {
            return Err(EngineError::Other(PROTECTED.into()));
        }
        // Only top-level objects group: a member of another group must be
        // ungrouped first (Excel groups the selection as shown).
        let parents: Vec<Option<ObjRef>> = refs.iter().map(|o| sh.parent_group(*o)).collect();
        if parents.iter().any(|p| p.is_some()) && !parents.iter().all(|p| *p == parents[0]) {
            return Err(bad("object.group", "objects from different groups can't be grouped together; ungroup first"));
        }
        // All in one parent group: a nested subgroup (handled on insert).
    }
    let id = s.next_object_id();
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        let b = sh.objects_box(&refs).ok_or_else(|| bad("object.group", "no such object"))?;
        let mut anchor = gridcraft_model::Anchor::default();
        sh.set_anchor_box(&mut anchor, b);
        // Subgrouping inside a parent: the parent swaps the members for the new group.
        if let Some(parent) = sh.parent_group(refs[0]) {
            if let Some(pg) = sh.groups.iter_mut().find(|g| g.id == parent.id) {
                let pos = pg.members.iter().position(|m| refs.contains(m)).unwrap_or(pg.members.len());
                pg.members.retain(|m| !refs.contains(m));
                pg.members.insert(pos.min(pg.members.len()), ObjRef::new(ObjKind::Group, id));
            }
        }
        sh.groups.push(gridcraft_model::ObjectGroup { id, anchor, name: String::new(), members: refs.clone() });
        sh.sync_groups();
        Ok(json!({"objects": [ObjRef::new(ObjKind::Group, id)]}))
    })
}

/// `object.ungroup`: dissolves the named group(s); members stay where they are
/// and become the selection. Nested groups inside stay grouped.
pub(super) fn ungroup_objects(s: &mut Session, p: &Json) -> Result<Json> {
    let refs = objects_param(p, "object.ungroup")?;
    let (sheet, refs) = check_objects(s, &refs, "object.ungroup")?;
    if refs.iter().any(|o| o.kind != ObjKind::Group) {
        return Err(bad("object.ungroup", "only a group can be ungrouped"));
    }
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        let mut members: Vec<ObjRef> = Vec::new();
        for o in &refs {
            if let Some(g) = sh.groups.iter().find(|g| g.id == o.id) {
                members.extend(g.members.iter().copied());
            }
        }
        // A parent group takes the freed members in the dissolved group's place.
        for o in &refs {
            if let Some(parent) = sh.parent_group(*o) {
                let freed: Vec<ObjRef> = sh.groups.iter().find(|g| g.id == o.id).map(|g| g.members.clone()).unwrap_or_default();
                if let Some(pg) = sh.groups.iter_mut().find(|g| g.id == parent.id) {
                    if let Some(pos) = pg.members.iter().position(|m| m == o) {
                        pg.members.splice(pos..=pos, freed);
                    }
                }
            }
        }
        sh.groups.retain(|g| !refs.iter().any(|o| o.id == g.id));
        sh.sync_groups();
        Ok(json!({"objects": members}))
    })
}

/// Sets an object's anchor mode (Excel's "Move and size with cells" / "Move but don't size with
/// cells" / "Don't move or size with cells"), so it follows — or ignores — its rows and columns
/// when the sheet is sorted or edited structurally.
pub(super) fn set_anchor_mode(s: &mut Session, p: &Json) -> Result<Json> {
    let (sheet, o) = object_param(s, p, "object.setAnchorMode")?;
    let mode = anchor_mode_param(p).ok_or_else(|| bad("object.setAnchorMode", "mode must be moveAndSize, moveOnly or absolute"))?;
    edit(s, |cx| {
        let Some(a) = cx.sheet_mut(sheet)?.object_anchor_mut(o) else { return Err(bad("object.setAnchorMode", "no such object")) };
        a.mode = mode;
        Ok(json!({"mode": anchor_mode_name(mode)}))
    })
}

/// Moves `a` so its top-left corner sits at sheet position `x`/`y` (either may stay):
/// the anchor cell becomes the cell containing the position, the offset the rest.
fn set_anchor_xy(sh: &crate::model::Sheet, a: &mut Anchor, x: Option<f64>, y: Option<f64>) {
    if let Some(x) = x {
        let (mut col, mut rest) = (0u32, x);
        while col + 1 < gridcraft_core::MAX_COLS {
            let w = f64::from(sh.col_width(col));
            if rest < w {
                break;
            }
            rest -= w;
            col += 1;
        }
        a.cell = CellRef::new(a.cell.row, col);
        a.dx = rest as f32;
    }
    if let Some(y) = y {
        let (mut row, mut rest) = (0u32, y);
        while row + 1 < gridcraft_core::MAX_ROWS {
            let h = f64::from(sh.row_height(row));
            if rest < h {
                break;
            }
            rest -= h;
            row += 1;
        }
        a.cell = CellRef::new(row, a.cell.col);
        a.dy = rest as f32;
    }
}

/// One colour a format command names: a colour, or "none" (no fill / no line / no border).
enum FormatColor {
    Color(Color),
    None,
}

fn format_color(p: &Json, key: &str) -> Result<Option<FormatColor>> {
    match p.get(key) {
        None => Ok(None),
        Some(Json::String(s)) if s.eq_ignore_ascii_case("none") => Ok(Some(FormatColor::None)),
        Some(v) => crate::cmd::format::color_param(Some(v))
            .map(|c| Some(FormatColor::Color(c)))
            .ok_or_else(|| bad("object.format", format!("`{key}` must be a colour like \"#4472C4\", \"auto\" or \"none\""))),
    }
}

/// Formats shapes and pictures (the Format pane): size, position, rotation, fill, line,
/// text formatting, name, picture alt text and border, as one undo step for every object
/// named. Only the properties named change; a property an object cannot take (fill on a
/// picture, alt text on a shape, rotation on a picture) is an error for the whole command,
/// so nothing is half-formatted.
/// A single group's own size/position/name from `object.format`: the box
/// change scales/translates every descendant (see `Sheet::transform_group`).
fn apply_group_box_change(
    sh: &mut crate::model::Sheet,
    (g, gw, gh, gx, gy, gname): &(ObjRef, Option<f64>, Option<f64>, Option<f64>, Option<f64>, Option<String>),
) -> Result<()> {
    if let Some(n) = gname
        && let Some(gr) = sh.groups.iter_mut().find(|v| v.id == g.id)
    {
        gr.name = n.trim().to_string();
    }
    if gw.is_some() || gh.is_some() || gx.is_some() || gy.is_some() {
        let a0 = sh.object_anchor(*g).ok_or_else(|| bad("object.format", "no such object"))?;
        let old = sh.anchor_box(&a0);
        let nb = (gx.map_or(old.0, |v| v as f32), gy.map_or(old.1, |v| v as f32), gw.map_or(old.2, |v| v as f32), gh.map_or(old.3, |v| v as f32));
        sh.transform_group(g.id, old, nb);
    }
    Ok(())
}

pub(super) fn format_objects(s: &mut Session, p: &Json) -> Result<Json> {
    use gridcraft_model::{ShapeTextAlign, ShapeTextAnchor};
    let refs = objects_param(p, "object.format")?;
    let (sheet, refs) = check_objects(s, &refs, "object.format")?;
    // A group formats as Excel does: size/position/name act on the group
    // (children scale), fill/line/font act on every descendant shape/picture.
    let group_ref: Option<ObjRef> = if refs.len() == 1 && refs[0].kind == ObjKind::Group { Some(refs[0]) } else { None };
    let refs: Vec<ObjRef> = {
        let d = s.doc()?;
        let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
        let mut out: Vec<ObjRef> = Vec::new();
        for o in &refs {
            if o.kind == ObjKind::Group {
                for dsc in sh.group_descendants(*o) {
                    if dsc.kind != ObjKind::Group && !out.contains(&dsc) {
                        out.push(dsc);
                    }
                }
            } else if !out.contains(o) {
                out.push(*o);
            }
        }
        out
    };
    let d = s.doc()?;
    let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    if sh.is_protected() {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    // Parse and validate everything before changing anything.
    let num = |key: &str, lo: f64, hi: f64| -> Result<Option<f64>> {
        match p.get(key) {
            None => Ok(None),
            Some(v) => v
                .as_f64()
                .filter(|n| n.is_finite() && (lo..=hi).contains(n))
                .map(Some)
                .ok_or_else(|| bad("object.format", format!("`{key}` must be a number from {lo} to {hi}"))),
        }
    };
    let mut width = num("width", 0.1, 100_000.0)?;
    let mut height = num("height", 0.0, 100_000.0)?;
    let mut x = num("x", 0.0, 10_000_000.0)?;
    let mut y = num("y", 0.0, 10_000_000.0)?;
    let rotation = num("rotation", -3600.0, 3600.0)?;
    let line_width = match p.get("lineWidthPt") {
        None => None,
        Some(Json::Null) => Some(None),
        Some(_) => Some(num("lineWidthPt", 0.0, 1584.0)?),
    };
    let font_size = match p.get("fontSize") {
        None => None,
        Some(Json::Null) => Some(None),
        Some(_) => Some(num("fontSize", 1.0, 400.0)?.map(|v| v as f32)),
    };
    let fill = format_color(p, "fill")?;
    let line = format_color(p, "line")?;
    let text_color = match p.get("textColor") {
        None => None,
        Some(Json::Null) => Some(None),
        Some(v) => Some(Some(
            crate::cmd::format::color_param(Some(v)).ok_or_else(|| bad("object.format", "`textColor` must be a colour like \"#000000\" or null"))?,
        )),
    };
    let text = |key: &str, max: usize| -> Result<Option<String>> {
        match p.get(key) {
            None => Ok(None),
            Some(Json::Null) => Ok(Some(String::new())),
            Some(Json::String(v)) if v.chars().count() <= max => Ok(Some(v.clone())),
            Some(_) => Err(bad("object.format", format!("`{key}` must be a string of at most {max} characters"))),
        }
    };
    let mut name = text("name", 255)?;
    let alt = text("alt", 32_767)?;
    let font = text("font", 255)?;
    let bold = bool_param(p, "bold");
    let italic = bool_param(p, "italic");
    if (p.get("bold").is_some() && bold.is_none()) || (p.get("italic").is_some() && italic.is_none()) {
        return Err(bad("object.format", "`bold` and `italic` must be true or false"));
    }
    let align = match str_param(p, "align") {
        None if p.get("align").is_none() => None,
        Some("left") => Some(Some(ShapeTextAlign::Left)),
        Some("center") => Some(Some(ShapeTextAlign::Center)),
        Some("right") => Some(Some(ShapeTextAlign::Right)),
        _ if p.get("align") == Some(&Json::Null) => Some(None),
        _ => return Err(bad("object.format", "`align` must be left, center, right or null")),
    };
    let text_anchor = match str_param(p, "textAnchor") {
        None if p.get("textAnchor").is_none() => None,
        Some("top") => Some(Some(ShapeTextAnchor::Top)),
        Some("middle") => Some(Some(ShapeTextAnchor::Middle)),
        Some("bottom") => Some(Some(ShapeTextAnchor::Bottom)),
        _ if p.get("textAnchor") == Some(&Json::Null) => Some(None),
        _ => return Err(bad("object.format", "`textAnchor` must be top, middle, bottom or null")),
    };
    let reset_size = bool_param(p, "resetSize").unwrap_or(false);
    let reset_route = bool_param(p, "resetRoute").unwrap_or(false);
    let preset = match str_param(p, "preset") {
        None if p.get("preset").is_none() => None,
        Some(name) if gridcraft_model::preset::preset_subpaths(name, &[]).is_some() => Some(name.to_string()),
        _ => return Err(bad("object.format", "`preset` must be a DrawingML preset shape name")),
    };
    let conn_type = match str_param(p, "connectorType") {
        None if p.get("connectorType").is_none() => None,
        Some(v) => {
            Some(gridcraft_model::ConnectorKind::parse(v).ok_or_else(|| bad("object.format", "`connectorType` must be straight, elbow or curved"))?)
        }
        _ => return Err(bad("object.format", "`connectorType` must be straight, elbow or curved")),
    };
    let head = |key: &str| -> Result<Option<gridcraft_model::ArrowHead>> {
        match str_param(p, key) {
            None if p.get(key).is_none() => Ok(None),
            Some(v) => gridcraft_model::ArrowHead::parse(v)
                .map(Some)
                .ok_or_else(|| bad("object.format", format!("`{key}` must be none, arrow, triangle, diamond, oval or stealth"))),
            _ => Err(bad("object.format", format!("`{key}` must be an arrowhead name"))),
        }
    };
    let head_start = head("headStart")?;
    let head_end = head("headEnd")?;
    let dash = match str_param(p, "dash") {
        None if p.get("dash").is_none() => None,
        Some(v @ ("" | "solid" | "dash" | "sysDash" | "dot" | "sysDot" | "dashDot" | "lgDash")) => Some(v.to_string()),
        _ => return Err(bad("object.format", "`dash` must be solid, dash, sysDash, dot, sysDot, dashDot or lgDash")),
    };
    if reset_size && (width.is_some() || height.is_some()) {
        return Err(bad("object.format", "`resetSize` cannot be combined with `width` or `height`"));
    }
    let any = width.is_some()
        || height.is_some()
        || x.is_some()
        || y.is_some()
        || rotation.is_some()
        || line_width.is_some()
        || font_size.is_some()
        || fill.is_some()
        || line.is_some()
        || text_color.is_some()
        || name.is_some()
        || alt.is_some()
        || font.is_some()
        || bold.is_some()
        || italic.is_some()
        || align.is_some()
        || text_anchor.is_some()
        || preset.is_some()
        || conn_type.is_some()
        || head_start.is_some()
        || head_end.is_some()
        || dash.is_some()
        || reset_size
        || reset_route;
    if !any {
        return Err(bad("object.format", "name at least one property to change"));
    }
    // Which objects each property can apply to.
    let shape_only = preset.is_some()
        || conn_type.is_some()
        || head_start.is_some()
        || head_end.is_some()
        || dash.is_some()
        || fill.is_some()
        || rotation.is_some()
        || font.is_some()
        || font_size.is_some()
        || bold.is_some()
        || italic.is_some()
        || text_color.is_some()
        || align.is_some()
        || text_anchor.is_some();
    let image_only = alt.is_some() || reset_size;
    for o in &refs {
        match o.kind {
            ObjKind::Shape => {
                if image_only {
                    return Err(bad("object.format", "`alt` and `resetSize` apply to pictures, not shapes"));
                }
                let kind = sh.shapes.iter().find(|v| v.id == o.id).map(|v| v.kind);
                if reset_route && !sh.shapes.iter().any(|v| v.id == o.id && v.is_connector()) {
                    return Err(bad("object.format", "`resetRoute` applies to connectors"));
                }
                if rotation.is_some() && kind == Some(ShapeKind::Ink) {
                    return Err(bad("object.format", "ink cannot be rotated"));
                }
                let text_props = font.is_some()
                    || font_size.is_some()
                    || bold.is_some()
                    || italic.is_some()
                    || text_color.is_some()
                    || align.is_some()
                    || text_anchor.is_some();
                if text_props && !kind.is_some_and(ShapeKind::holds_text) {
                    return Err(bad("object.format", "ink, icons and equations have no text to format"));
                }
            }
            ObjKind::Image => {
                if shape_only {
                    return Err(bad(
                        "object.format",
                        "fill, rotation and text formatting apply to shapes, not pictures (a picture's border is `line`)",
                    ));
                }
            }
            _ => return Err(bad("object.format", "only shapes and pictures can be formatted this way")),
        }
    }
    // A picture's natural size for `resetSize`, read before the edit.
    let natural: Vec<(u32, (f32, f32))> = if reset_size {
        refs.iter()
            .filter_map(|o| sh.images.iter().find(|im| im.id == o.id))
            .map(|im| {
                let size = if im.mime.split(';').next().unwrap_or("").trim().eq_ignore_ascii_case("image/svg+xml") {
                    crate::svg_picture::validate_svg(&im.data).unwrap_or((im.anchor.width, im.anchor.height))
                } else {
                    crate::io::image_size(&im.data).map_or((im.anchor.width, im.anchor.height), |(w, h)| (w as f32, h as f32))
                };
                // As on insert: shrunk to fit 640 points wide, never enlarged.
                let scale = (640.0 / size.0.max(1.0)).min(1.0);
                (im.id, (size.0 * scale, size.1 * scale))
            })
            .collect()
    } else {
        Vec::new()
    };
    // Group size/position/name are consumed by the group itself below.
    let group_box_change = group_ref.map(|g| (g, width, height, x, y, name.clone()));
    if group_ref.is_some() {
        width = None;
        height = None;
        x = None;
        y = None;
        name = None;
    }
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        if let Some(change) = &group_box_change {
            apply_group_box_change(sh, change)?;
        }
        let before: AnchorBoxes = refs
            .iter()
            .filter_map(|o| sh.shapes.iter().find(|x| x.id == o.id && x.is_connector()).map(|x| (x.id, sh.anchor_box(&x.anchor))))
            .collect();
        // Positions first, while the sheet geometry the anchors were read with still holds.
        let mut anchors: Vec<(ObjRef, Anchor)> = Vec::with_capacity(refs.len());
        for o in &refs {
            let mut a = sh.object_anchor(*o).ok_or_else(|| bad("object.format", "no such object"))?;
            if let Some(w) = width {
                a.width = w.min(size_cap(a.width)) as f32;
            }
            if let Some(h) = height {
                a.height = h.min(size_cap(a.height)) as f32;
            }
            if let Some((_, (w, h))) = natural.iter().find(|(id, _)| *id == o.id) {
                a.width = *w;
                a.height = *h;
            }
            set_anchor_xy(sh, &mut a, x, y);
            anchors.push((*o, a));
        }
        for (o, a) in anchors {
            if let Some(slot) = sh.object_anchor_mut(o) {
                *slot = a;
            }
        }
        let moved: Vec<u32> = refs.iter().map(|o| o.id).collect();
        transform_moved_connectors(sh, &moved, &before);
        for o in &refs {
            match o.kind {
                ObjKind::Shape => {
                    let Some(sp) = sh.shapes.iter_mut().find(|v| v.id == o.id) else { continue };
                    if let Some(r) = rotation {
                        sp.rotation = r.rem_euclid(360.0) as f32;
                    }
                    match &fill {
                        Some(FormatColor::None) => {
                            sp.fill = Color::Auto;
                            sp.format.no_fill = true;
                        }
                        Some(FormatColor::Color(c)) => {
                            sp.fill = *c;
                            sp.format.no_fill = false;
                        }
                        None => {}
                    }
                    match &line {
                        Some(FormatColor::None) => sp.format.no_line = true,
                        Some(FormatColor::Color(c)) => {
                            sp.line = *c;
                            sp.format.no_line = false;
                        }
                        None => {}
                    }
                    if let Some(w) = line_width {
                        sp.format.line_width_pt = w;
                        if w.is_some() {
                            sp.format.no_line = false;
                        }
                    }
                    if let Some(n) = &name {
                        sp.format.name = n.trim().to_string();
                    }
                    if let Some(f) = &font {
                        sp.format.font = (!f.trim().is_empty()).then(|| f.trim().to_string());
                    }
                    if let Some(v) = font_size {
                        sp.format.font_size = v;
                    }
                    if let Some(v) = bold {
                        sp.format.bold = v;
                    }
                    if let Some(v) = italic {
                        sp.format.italic = v;
                    }
                    if let Some(v) = text_color {
                        sp.format.text_color = v;
                    }
                    if let Some(v) = align {
                        sp.format.align = v;
                    }
                    if let Some(v) = text_anchor {
                        sp.format.anchor = v;
                    }
                    apply_preset_connector_format(sp, &preset, &dash, conn_type, head_start, head_end);
                    if reset_route && let Some(c) = &mut sp.format.connector {
                        c.waypoints.clear();
                        c.bend = None;
                        c.route.clear();
                        c.route_box = None;
                    }
                }
                ObjKind::Image => {
                    let Some(im) = sh.images.iter_mut().find(|v| v.id == o.id) else { continue };
                    match &line {
                        Some(FormatColor::None) => {
                            im.line = None;
                            im.line_width_pt = None;
                        }
                        Some(FormatColor::Color(c)) => im.line = Some(*c),
                        None => {}
                    }
                    if let Some(w) = line_width {
                        im.line_width_pt = w;
                        if w.is_some() && im.line.is_none() {
                            im.line = Some(Color::Auto);
                        }
                    }
                    if let Some(n) = &name {
                        im.name = n.trim().to_string();
                    }
                    if let Some(a) = &alt {
                        im.alt = a.clone();
                    }
                }
                _ => {}
            }
        }
        sh.sync_connectors();
        sh.sync_groups();
        Ok(json!({"objects": group_ref.map(|g| vec![g]).unwrap_or_else(|| refs.clone())}))
    })
}

/// `object.format`'s preset/connector/dash properties on one shape.
fn apply_preset_connector_format(
    sp: &mut Shape,
    preset: &Option<String>,
    dash: &Option<String>,
    conn_type: Option<gridcraft_model::ConnectorKind>,
    head_start: Option<gridcraft_model::ArrowHead>,
    head_end: Option<gridcraft_model::ArrowHead>,
) {
    if let Some(name) = preset {
        sp.format.preset = name.clone();
        sp.format.adj.clear();
        if sp.kind == ShapeKind::Connector {
            sp.kind = ShapeKind::Rectangle;
            sp.format.connector = None;
        }
    }
    if let Some(v) = dash {
        sp.format.dash = if v == "solid" { String::new() } else { v.clone() };
    }
    if conn_type.is_some() || head_start.is_some() || head_end.is_some() {
        let c = sp.format.connector.get_or_insert_with(Default::default);
        if let Some(t) = conn_type {
            if c.kind != t {
                c.route.clear();
                c.route_box = None;
                // Straight connectors have no bends to keep.
                if t == gridcraft_model::ConnectorKind::Straight {
                    c.waypoints.clear();
                    c.bend = None;
                }
            }
            c.kind = t;
        }
        if let Some(h) = head_start {
            c.head_start = h;
        }
        if let Some(h) = head_end {
            c.head_end = h;
        }
        sp.kind = ShapeKind::Connector;
    }
}
