//! DrawingML spreadsheet drawings (`xl/drawings/drawingN.xml`): anchors, pictures, shapes,
//! equations and chart frames.
//!
//! An equation is written as `mc:AlternateContent`: the `a14` choice is a text box holding the
//! equation as Office Math (`a14:m`), the fallback the same text box holding the LaTeX as plain
//! text. Both carry the source in `descr="gridcraft:latex:…"`, which wins on reading; without it,
//! Office Math in the subset `omml` reads is converted back to LaTeX.

use std::fmt::Write as _;

use craft_xlsx::{Anchor as CraftAnchor, Drawing as CraftDrawing, Item as CraftItem, Marker as CraftMarker, Placement as CraftPlacement};
use gridcraft_core::{CellRef, MAX_COLS, MAX_ROWS};
use gridcraft_model::{
    Anchor, AnchorMode, ArrowHead, Color, Connector, ConnectorKind, Glue, Image, ObjKind, ObjRef, ObjectGroup, Shape, ShapeFormat, ShapeKind,
    ShapeTextAlign, ShapeTextAnchor, Sheet, Theme,
};

use crate::IoError;
use crate::read::Ctx;
use crate::tables::EMU_PER_PX;
use crate::xml::{El, esc, esc_attr};

mod ink;
mod outline;

pub(crate) use outline::OutlineTheme;

// ---------------------------------------------------------------- reading

fn emu_px(v: Option<i64>) -> f32 {
    v.map(|e| (e as f64 / EMU_PER_PX).clamp(-1e7, 1e7) as f32).unwrap_or(0.0)
}

fn emu_to_px(v: i64) -> f32 {
    (v as f64 / EMU_PER_PX).clamp(-1e7, 1e7) as f32
}

/// A drawing object's saved name as a custom name: the positional names the writer
/// generates (`Shape 3`, `Picture 3`) are the default, not a name the user chose, so
/// they read back as empty and the object keeps its default name.
fn custom_name(name: Option<&str>) -> String {
    generated_custom_name(name, &["Shape ", "Picture "])
}

/// A group's saved name as a custom name: `Group {n}` is the default.
fn custom_group_name(name: Option<&str>) -> String {
    generated_custom_name(name, &["Group "])
}

fn generated_custom_name(name: Option<&str>, prefixes: &[&str]) -> String {
    let name = name.unwrap_or("").trim();
    let generated =
        prefixes.iter().any(|prefix| name.strip_prefix(prefix).is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())));
    if generated { String::new() } else { name.to_string() }
}

pub(crate) fn marker(e: &El) -> (CellRef, f32, f32) {
    let num = |n: &str| e.child(n).and_then(|c| c.text.trim().parse::<i64>().ok());
    let col = num("col").unwrap_or(0).clamp(0, MAX_COLS as i64 - 1) as u32;
    let row = num("row").unwrap_or(0).clamp(0, MAX_ROWS as i64 - 1) as u32;
    (CellRef::new(row, col), emu_px(num("colOff")).max(0.0), emu_px(num("rowOff")).max(0.0))
}

fn craft_marker(m: CraftMarker) -> (CellRef, f32, f32) {
    let col = m.col.min(MAX_COLS - 1);
    let row = m.row.min(MAX_ROWS - 1);
    (CellRef::new(row, col), emu_to_px(m.col_off).max(0.0), emu_to_px(m.row_off).max(0.0))
}

fn placement_to_anchor(p: &CraftPlacement, sheet: &Sheet) -> Anchor {
    match p {
        CraftPlacement::TwoCell { from, to, edit_as } => {
            let (cell, dx, dy) = craft_marker(*from);
            let (to, tdx, tdy) = craft_marker(*to);
            let x1 = sheet.col_left(cell.col) + dx as f64;
            let y1 = sheet.row_top(cell.row) + dy as f64;
            let x2 = sheet.col_left(to.col) + tdx as f64;
            let y2 = sheet.row_top(to.row) + tdy as f64;
            let mode = match edit_as.as_deref() {
                Some("absolute") => AnchorMode::Absolute,
                Some("oneCell") => AnchorMode::MoveOnly,
                _ => AnchorMode::MoveAndSize,
            };
            Anchor { cell, dx, dy, width: (x2 - x1).max(0.0) as f32, height: (y2 - y1).max(0.0) as f32, mode }
        }
        CraftPlacement::OneCell { from, cx, cy } => {
            let (cell, dx, dy) = craft_marker(*from);
            Anchor { cell, dx, dy, width: emu_to_px(*cx).max(0.0), height: emu_to_px(*cy).max(0.0), mode: AnchorMode::MoveOnly }
        }
        CraftPlacement::Absolute { x, y, cx, cy } => {
            let x = emu_to_px(*x).max(0.0) as f64;
            let y = emu_to_px(*y).max(0.0) as f64;
            let col = sheet.col_at(x);
            let row = sheet.row_at(y);
            Anchor {
                cell: CellRef::new(row, col),
                dx: (x - sheet.col_left(col)).max(0.0) as f32,
                dy: (y - sheet.row_top(row)).max(0.0) as f32,
                width: emu_to_px(*cx).max(0.0),
                height: emu_to_px(*cy).max(0.0),
                mode: AnchorMode::Absolute,
            }
        }
    }
}

fn from_craft_el(e: &craft_xml::El) -> El {
    let name = e.name.split_once(':').map_or(e.name.as_str(), |(_, local)| local).to_string();
    let attrs = e.attrs.iter().map(|(k, v)| (k.split_once(':').map_or(k.as_str(), |(_, local)| local).to_string(), v.clone())).collect();
    let mut children = Vec::new();
    let mut text = String::new();
    for node in &e.children {
        match node {
            craft_xml::Node::El(c) => children.push(from_craft_el(c)),
            craft_xml::Node::Text(t) | craft_xml::Node::CData(t) => text.push_str(t),
            craft_xml::Node::Pi { .. } | craft_xml::Node::Comment(_) => {}
        }
    }
    El { name, attrs, children, text, ..El::default() }
}

/// Colour of a DrawingML colour choice inside `e` (e.g. a `solidFill`).
pub fn dml_color(e: &El) -> Option<Color> {
    if let Some(c) = e.child("srgbClr").and_then(|c| c.attr("val")) {
        return Color::from_hex(c);
    }
    if let Some(c) = e.child("sysClr").and_then(|c| c.attr("lastClr")) {
        return Color::from_hex(c);
    }
    if let Some(c) = e.child("schemeClr").and_then(|c| c.attr("val")) {
        let i = match c {
            "bg1" | "lt1" => 0,
            "tx1" | "dk1" => 1,
            "bg2" | "lt2" => 2,
            "tx2" | "dk2" => 3,
            "accent1" => 4,
            "accent2" => 5,
            "accent3" => 6,
            "accent4" => 7,
            "accent5" => 8,
            "accent6" => 9,
            "hlink" => 10,
            "folHlink" => 11,
            _ => return None,
        };
        return Some(Color::Theme(i, 0));
    }
    None
}

fn mime_for(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" | "jpe" => "image/jpeg",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        "svg" => "image/svg+xml",
        "emf" => "image/x-emf",
        "wmf" => "image/x-wmf",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

/// The `cNvPr` id a drawing object was saved with, under its
/// non-visual properties element (`nvPicPr`, `nvGraphicFramePr` or
/// `nvSpPr`): the writer stores the model id plus one there, so
/// reopening keeps the object's identity (see
/// [`Ctx::drawing_object_id`]).
fn saved_object_id(obj: &El, nv: &str) -> Option<u64> {
    obj.path(&[nv, "cNvPr"]).and_then(|c| c.attr("id")).and_then(|v| v.trim().parse().ok())
}

/// The objects an `mc:AlternateContent` holds: its choice when that is a
/// chart frame, a group, or an equation text box (the forms whose choice
/// carries what the fallback cannot), else its fallback. Any other
/// element holds itself.
fn alternate_objects(obj: &El) -> Vec<&El> {
    if obj.name != "AlternateContent" {
        return vec![obj];
    }
    obj.child("Choice")
        .filter(|c| {
            c.child("graphicFrame").is_some()
                || c.child("grpSp").is_some()
                || c.child("sp").and_then(|sp| sp.child("txBody")).and_then(crate::omml::equation_source).is_some()
        })
        .or_else(|| obj.child("Fallback"))
        .map(|c| c.children.iter().collect())
        .unwrap_or_default()
}

/// An object's transform box (`a:off`/`a:ext`, in pixels) in its parent
/// coordinate space: the sheet for a top-level object, the group's child
/// space for a group member. `None` when it carries no transform.
fn object_xfrm_box(obj: &El) -> Option<(f32, f32, f32, f32)> {
    let xfrm = match obj.name.as_str() {
        "graphicFrame" => obj.child("xfrm"),
        "grpSp" => obj.path(&["grpSpPr", "xfrm"]),
        "AlternateContent" => return alternate_objects(obj).first().and_then(|o| object_xfrm_box(o)),
        _ => obj.path(&["spPr", "xfrm"]),
    }?;
    let off = xfrm.child("off")?;
    let ext = xfrm.child("ext")?;
    Some((emu_px(off.attr_i64("x")), emu_px(off.attr_i64("y")), emu_px(ext.attr_i64("cx")).max(0.0), emu_px(ext.attr_i64("cy")).max(0.0)))
}

/// Whether a connector's transform is quarter-turned (`rot` 90/270): its
/// `a:off`/`a:ext` then name the unrotated frame, while the anchor a
/// connector is read with is the placed (endpoint-to-endpoint) frame,
/// the same box with its sides swapped around the centre.
fn connector_quarter_turn(obj: &El) -> bool {
    let is_cxn = obj.name == "cxnSp" || obj.path(&["spPr", "prstGeom"]).and_then(|g| g.attr("prst")).is_some_and(|p| p.contains("Connector"));
    is_cxn
        && obj.path(&["spPr", "xfrm"]).and_then(|x| x.attr("rot")).and_then(|r| r.parse::<f64>().ok()).is_some_and(|r| {
            let d = (r / 60000.0).rem_euclid(360.0);
            (d - 90.0).abs() < 1.0 || (d - 270.0).abs() < 1.0
        })
}

/// Reads one drawing part's objects into a sheet, groups included:
/// members land in the sheet's own lists at absolute sheet positions and
/// the group records them. `saved_ids` collects every shape's saved
/// `cNvPr` id beside the id it was given, grouped shapes included, so
/// connector glue can be remapped once the whole part is read.
struct DrawingReader<'a, 'cx> {
    cx: &'a mut Ctx<'cx>,
    rels: &'a [crate::package::Rel],
    part: &'a str,
    /// The top-level anchor being read, for warnings.
    n: usize,
    saved_ids: Vec<(u64, u32)>,
}

impl DrawingReader<'_, '_> {
    fn read_object(&mut self, sheet: &mut Sheet, obj: &El, anchor: Anchor, depth: usize) -> Result<Option<ObjRef>, IoError> {
        match obj.name.as_str() {
            "pic" => self.read_picture(sheet, obj, anchor),
            "graphicFrame" => self.read_chart(sheet, obj, anchor),
            "sp" | "cxnSp" => Ok(self.read_shape_obj(sheet, obj, anchor, depth > 0)),
            "grpSp" => self.read_group(sheet, obj, anchor, depth),
            _ => Ok(None),
        }
    }

    fn read_picture(&mut self, sheet: &mut Sheet, obj: &El, anchor: Anchor) -> Result<Option<ObjRef>, IoError> {
        // An SVG picture as Excel writes it: the blip embeds a
        // raster fallback and an `asvg:svgBlip` extension the
        // vector. The vector is the picture; the fallback is
        // for readers without SVG.
        let blip = obj.path(&["blipFill", "blip"]);
        let svg_rid = blip
            .and_then(|b| b.child("extLst"))
            .and_then(|x| x.children.iter().find(|e| e.name == "ext" && e.attr("uri") == Some("{96DAC541-7B7A-43D3-8B79-37D633B846F1}")))
            .and_then(|e| e.child("svgBlip"))
            .and_then(|svg| svg.attr("embed"));
        let Some(rid) = svg_rid.or_else(|| blip.and_then(|b| b.attr("embed"))) else { return Ok(None) };
        let Some(rel) = self.rels.iter().find(|r| r.id == rid && !r.external) else {
            self.cx.warn("a linked (not embedded) picture was skipped");
            return Ok(None);
        };
        let target = rel.target.clone();
        let Some(data) = self.cx.pkg.read(&target)? else {
            self.cx.warn(format!("missing picture {target}"));
            return Ok(None);
        };
        let alt = obj.path(&["nvPicPr", "cNvPr"]).and_then(|c| c.attr("descr")).unwrap_or("").to_string();
        let name = custom_name(obj.path(&["nvPicPr", "cNvPr"]).and_then(|c| c.attr("name")));
        // The picture border: `a:ln` in its `spPr`, as a shape's outline.
        let border = outline::read(obj.path(&["spPr", "ln"]), None, self.cx.shape_outline_theme.as_ref());
        let (line, line_width_pt) = if border.no_line { (None, None) } else { (Some(border.color), border.width_pt) };
        let id = self.cx.drawing_object_id(saved_object_id(obj, "nvPicPr"));
        sheet.images.push(Image { id, anchor, data: data.into(), mime: mime_for(&target).to_string(), alt, name, line, line_width_pt });
        Ok(Some(ObjRef::new(ObjKind::Image, id)))
    }

    fn read_chart(&mut self, sheet: &mut Sheet, obj: &El, anchor: Anchor) -> Result<Option<ObjRef>, IoError> {
        let Some(gd) = obj.path(&["graphic", "graphicData"]) else { return Ok(None) };
        let uri = gd.attr("uri").unwrap_or("");
        if let Some(rid) = gd.child("chart").and_then(|c| c.attr("id")) {
            let Some(rel) = self.rels.iter().find(|r| r.id == rid) else {
                self.cx.warn(format!("a chart without its chart part was skipped ({}, object {})", self.part, self.n));
                return Ok(None);
            };
            let target = rel.target.clone();
            if let Some(cx_xml) = self.cx.optional_xml(&target)? {
                let chartex = uri.contains("chartex");
                let was_exceeded = self.cx.chart_budget.exceeded;
                let read = if chartex {
                    crate::chartex::read_chartex(&cx_xml).map(|c| (c, Vec::new()))
                } else {
                    crate::chart::read_chart_with_budget(&cx_xml, &mut self.cx.chart_budget)
                };
                match read {
                    Some((mut ch, caches)) => {
                        ch.id = self.cx.drawing_object_id(saved_object_id(obj, "nvGraphicFramePr"));
                        ch.anchor = anchor;
                        if !was_exceeded && self.cx.chart_budget.exceeded {
                            self.cx.warn("cached chart points were dropped after the workbook's chart import budget was exceeded");
                        }
                        if !caches.is_empty() {
                            self.cx.pivot_charts.push((ch.id, caches));
                        }
                        if !chartex {
                            self.cx.chart_parts.push((ch.id, target.clone()));
                        }
                        let id = ch.id;
                        sheet.charts.push(ch);
                        return Ok(Some(ObjRef::new(ObjKind::Chart, id)));
                    }
                    None => self.cx.warn(format!("chart {target} has no supported plot and was skipped")),
                }
            } else {
                self.cx.warn(format!("chart {target} is missing from the package and was skipped ({}, object {})", self.part, self.n));
            }
        } else if uri.contains("chartex") || uri.contains("chartEx") {
            self.cx.warn(format!("a histogram, waterfall, treemap… chart without its chart part was skipped ({}, object {})", self.part, self.n));
        } else {
            self.cx.warn(format!("an embedded object (SmartArt, OLE…) was skipped ({}, object {})", self.part, self.n));
        }
        Ok(None)
    }

    fn read_shape_obj(&mut self, sheet: &mut Sheet, obj: &El, anchor: Anchor, grouped: bool) -> Option<ObjRef> {
        let s = read_shape(obj, anchor, self.cx.shape_outline_theme.as_ref(), grouped)?;
        let nv = if obj.name == "cxnSp" { "nvCxnSpPr" } else { "nvSpPr" };
        let saved = saved_object_id(obj, nv);
        let id = self.cx.drawing_object_id(saved);
        if let Some(saved) = saved {
            self.saved_ids.push((saved, id));
        }
        let kind = if s.kind == ShapeKind::Equation { ObjKind::Equation } else { ObjKind::Shape };
        sheet.shapes.push(Shape { id, ..s });
        Some(ObjRef::new(kind, id))
    }

    /// A group (`xdr:grpSp`): each child's transform box is in the child
    /// space `a:chOff`/`a:chExt` name, mapped onto the group's sheet box
    /// (`a:off`/`a:ext` at the top level is the anchor's box; a nested
    /// group's box was itself mapped by its parent, so the transforms
    /// compose). A group left with fewer than two readable members
    /// dissolves: the member, if any, stands in its place.
    fn read_group(&mut self, sheet: &mut Sheet, obj: &El, anchor: Anchor, depth: usize) -> Result<Option<ObjRef>, IoError> {
        if depth >= 32 {
            self.cx.warn(format!("a group nested too deeply was skipped ({}, object {})", self.part, self.n));
            return Ok(None);
        }
        let group_box = sheet.anchor_box(&anchor);
        let xfrm = obj.path(&["grpSpPr", "xfrm"]);
        let ch_off =
            xfrm.and_then(|x| x.child("chOff")).map(|c| (emu_px(c.attr_i64("x")), emu_px(c.attr_i64("y")))).unwrap_or((group_box.0, group_box.1));
        let ch_ext = xfrm
            .and_then(|x| x.child("chExt"))
            .map(|c| (emu_px(c.attr_i64("cx")).max(0.0), emu_px(c.attr_i64("cy")).max(0.0)))
            .unwrap_or((group_box.2, group_box.3));
        let sx = if ch_ext.0 > 0.0 { f64::from(group_box.2) / f64::from(ch_ext.0) } else { 1.0 };
        let sy = if ch_ext.1 > 0.0 { f64::from(group_box.3) / f64::from(ch_ext.1) } else { 1.0 };
        let id = self.cx.drawing_object_id(saved_object_id(obj, "nvGrpSpPr"));
        let name = custom_group_name(obj.path(&["nvGrpSpPr", "cNvPr"]).and_then(|c| c.attr("name")));
        let mut members: Vec<ObjRef> = Vec::new();
        for child in &obj.children {
            if child.name == "nvGrpSpPr" || child.name == "grpSpPr" {
                continue;
            }
            for inner in alternate_objects(child) {
                let (cx, cy, cw, ch) = object_xfrm_box(inner).unwrap_or((ch_off.0, ch_off.1, ch_ext.0, ch_ext.1));
                let mut sheet_box = (
                    (f64::from(group_box.0) + (f64::from(cx) - f64::from(ch_off.0)) * sx) as f32,
                    (f64::from(group_box.1) + (f64::from(cy) - f64::from(ch_off.1)) * sy) as f32,
                    (f64::from(cw) * sx).abs() as f32,
                    (f64::from(ch) * sy).abs() as f32,
                );
                if connector_quarter_turn(inner) {
                    let (x, y, w, h) = sheet_box;
                    sheet_box = (x + (w - h) / 2.0, y + (h - w) / 2.0, h, w);
                }
                let mut child_anchor = anchor;
                sheet.set_anchor_box(&mut child_anchor, sheet_box);
                if let Some(member) = self.read_object(sheet, inner, child_anchor, depth + 1)?
                    && !members.contains(&member)
                {
                    members.push(member);
                }
            }
        }
        if members.len() >= 2 {
            sheet.groups.push(ObjectGroup { id, anchor, name, members });
            Ok(Some(ObjRef::new(ObjKind::Group, id)))
        } else {
            Ok(members.into_iter().next())
        }
    }
}

pub fn read_drawing(cx: &mut Ctx<'_>, part: &str, sheet: &mut Sheet) -> Result<(), IoError> {
    let Some(bytes) = cx.pkg.read(part)? else {
        cx.warn(format!("missing part {part}"));
        return Ok(());
    };
    let opts = craft_xml::Options::canonical(&craft_xlsx::ns::CANONICAL).with_limits(craft_xml::Limits {
        max_input: crate::package::MAX_PART as usize,
        max_depth: crate::xml::MAX_DEPTH,
        max_nodes: crate::xml::MAX_XML_NODES,
        ..craft_xml::Limits::DEFAULT
    });
    let root = match opts.parse(&bytes) {
        Ok(r) => r,
        Err(e) if e.is_limit() => return Err(IoError::TooLarge(format!("{part}: {e}"))),
        Err(e) => {
            cx.warn(format!("skipped {part}: {e}"));
            return Ok(());
        }
    };
    let dr = CraftDrawing::read(&root);
    let rels = cx.pkg.rels(part)?;
    let mut anchors: Vec<&CraftAnchor> = Vec::new();
    let mut alt_anchors: Vec<CraftAnchor> = Vec::new();
    for item in &dr.items {
        match item {
            CraftItem::Anchor(a) => anchors.push(a),
            CraftItem::Other(e) if e.name == "mc:AlternateContent" => {
                alt_anchors.extend(CraftDrawing::alternate_anchors(e));
            }
            CraftItem::Other(_) => {}
        }
    }
    let mut reader = DrawingReader { cx, rels: &rels, part, n: 0, saved_ids: Vec::new() };
    for (n, craft_a) in anchors.into_iter().chain(alt_anchors.iter()).enumerate() {
        let anchor = placement_to_anchor(&craft_a.placement, sheet);
        reader.n = n + 1;
        let obj_el = from_craft_el(&craft_a.object);
        for obj in alternate_objects(&obj_el) {
            reader.read_object(sheet, obj, anchor, 0)?;
        }
    }
    let saved_ids = reader.saved_ids;
    // Connector glue names shapes by their saved `cNvPr` id; remap to the
    // ids this workbook gave them, detaching glue to shapes not read.
    for sh in &mut sheet.shapes {
        if let Some(c) = &mut sh.format.connector {
            for end in [&mut c.start, &mut c.end] {
                if let Some(g) = end {
                    match saved_ids.iter().find(|(saved, _)| *saved == u64::from(g.id)) {
                        Some((_, internal)) => g.id = *internal,
                        None => *end = None,
                    }
                }
            }
        }
    }
    reconstruct_connector_routes(sheet);
    // Group anchors are their members' bounding boxes; the members'
    // boxes are final only once connector routes are reconstructed.
    sheet.sync_groups();
    Ok(())
}
/// Reconstruct elbow/curved routes from preset + adjustments + flips +
/// rotation inside the placement box. Simple routes that match the
/// automatic side-aware route stay automatic (they reroute when a glued
/// shape moves); bentConnector4/5 and differing routes become manual
/// waypoints so the file's bends survive.
fn reconstruct_connector_routes(sheet: &mut Sheet) {
    type Reconstructed = (u32, Vec<(f32, f32)>, u32);
    let mut reconstructed: Vec<Reconstructed> = Vec::new();
    for sh in &sheet.shapes {
        let Some(c) = &sh.format.connector else { continue };
        if c.kind == ConnectorKind::Straight {
            continue;
        }
        let units = connector_preset_units(&sh.format.preset, &sh.format.adj);
        let pts = connector_units_to_sheet(&units, sheet.anchor_box(&sh.anchor), c.flip_h, c.flip_v, sh.rotation);
        let segments = sh.format.preset.chars().last().and_then(|ch| ch.to_digit(10)).unwrap_or(3);
        reconstructed.push((sh.id, pts, segments));
    }
    for sh in &mut sheet.shapes {
        if sh.format.connector.is_some() {
            sh.rotation = 0.0;
        }
    }
    sheet.sync_connectors();
    let mut changed = false;
    for (id, pts, segments) in reconstructed {
        let Some(sh) = sheet.shapes.iter().find(|x| x.id == id) else { continue };
        let auto = sheet.connector_skeleton(sh).unwrap_or_default();
        let auto_interior: Vec<(f32, f32)> = if auto.len() > 2 { auto[1..auto.len() - 1].to_vec() } else { Vec::new() };
        let differs =
            pts.len() != auto_interior.len() || pts.iter().zip(&auto_interior).any(|(a, b)| (a.0 - b.0).abs() > 3.0 || (a.1 - b.1).abs() > 3.0);
        if segments >= 4 || differs {
            let (s, e) = sheet.connector_endpoints(sh).unwrap_or(((0.0, 0.0), (0.0, 0.0)));
            let mut waypoints: Vec<(f32, f32)> = Vec::new();
            for q in pts {
                let near = |u: (f32, f32)| (q.0 - u.0).abs() < 0.5 && (q.1 - u.1).abs() < 0.5;
                if !near(s) && !near(e) && !waypoints.last().is_some_and(|last| near(*last)) {
                    waypoints.push(q);
                }
            }
            if let Some(sh) = sheet.shapes.iter_mut().find(|x| x.id == id)
                && let Some(c) = &mut sh.format.connector
            {
                c.waypoints = waypoints;
                c.bend = None;
                c.route.clear();
                c.route_box = None;
                changed = true;
            }
        }
    }
    if changed {
        sheet.sync_connectors();
    }
}

/// Interior unit points of a bent/curved connector preset, from its
/// adjustment values (defaults 0.5). Segment counts 2..=5.
fn connector_preset_units(prst: &str, adj: &[f64]) -> Vec<(f32, f32)> {
    let a = |i: usize| adj.get(i).copied().unwrap_or(0.5) as f32;
    let n: u32 = prst.chars().last().and_then(|c| c.to_digit(10)).unwrap_or(3);
    match n {
        2 => vec![(a(0), 0.0)],
        4 => vec![(a(0), 0.0), (a(0), a(1)), (1.0, a(1))],
        5 => vec![(a(0), 0.0), (a(0), a(1)), (a(2), a(1)), (a(2), 1.0)],
        _ => vec![(a(0), 0.0), (a(0), 1.0)],
    }
}

/// Maps preset unit points into sheet points inside placement box
/// (x, y, w, h), honouring flips and rotation (0/90/180/270 for connectors).
fn connector_units_to_sheet(units: &[(f32, f32)], bx: (f32, f32, f32, f32), flip_h: bool, flip_v: bool, rotation: f32) -> Vec<(f32, f32)> {
    let rot = rotation.rem_euclid(360.0);
    let (lw, lh) = if (rot - 90.0).abs() < 1.0 || (rot - 270.0).abs() < 1.0 { (bx.3, bx.2) } else { (bx.2, bx.3) };
    let (cx, cy) = (bx.0 + bx.2 / 2.0, bx.1 + bx.3 / 2.0);
    let a = rot.to_radians();
    units
        .iter()
        .map(|(ux, uy)| {
            let px = if flip_h { lw * (1.0 - ux) } else { lw * ux };
            let py = if flip_v { lh * (1.0 - uy) } else { lh * uy };
            let (dx, dy) = (px - lw / 2.0, py - lh / 2.0);
            (cx + dx * a.cos() - dy * a.sin(), cy + dx * a.sin() + dy * a.cos())
        })
        .collect()
}

/// The XLSX form of a connector route, as Excel stores it: the frame is
/// the box from the start point to the end point (so the preset's corners
/// land on the glued sites), mirrored by `flipH`/`flipV` when the end lies
/// west/north of the start and turned by `rot` 90/270 when the route
/// leaves vertically (the preset's first segment is horizontal in its own
/// frame). Bend positions are adjustment ratios in that frame, so a route
/// that loops outside the endpoint box takes adj values below 0 or above
/// 100000, exactly as a segment dragged past an end does in Excel. The
/// earlier form framed the whole route's bounding box and rotated by the
/// first segment's direction (180 included); the preset corners then sat
/// at the route box's corners, away from the sites, and Excel drew the
/// connector ending in empty space instead of snapping it to the glue.
struct ConnectorForm {
    name: String,
    adj: Vec<f64>,
    flip_h: bool,
    flip_v: bool,
    rotation: f32,
    /// Placed frame in sheet points (x, y, w, h): the two-cell anchor.
    placed: (f32, f32, f32, f32),
    /// `a:off` in sheet points (the unrotated frame's top-left).
    off: (f32, f32),
    /// `a:ext` in sheet points (the unrotated frame's size; swapped
    /// against `placed` for a quarter turn).
    ext: (f32, f32),
}

fn connector_xlsx_form(kind: ConnectorKind, route: &[(f32, f32)]) -> ConnectorForm {
    let s = route[0];
    let e = route[route.len() - 1];
    let (dx, dy) = (e.0 - s.0, e.1 - s.1);
    if kind == ConnectorKind::Straight {
        let placed = (s.0.min(e.0), s.1.min(e.1), dx.abs(), dy.abs());
        return ConnectorForm {
            name: "straightConnector1".to_string(),
            adj: Vec::new(),
            flip_h: dx < 0.0,
            flip_v: dy < 0.0,
            rotation: 0.0,
            placed,
            off: (placed.0, placed.1),
            ext: (placed.2, placed.3),
        };
    }
    // A frame axis with no span (ends level on it) gets a sliver, so a
    // bend off that axis still has a finite adj ratio; the end corner
    // then sits a sliver from its site and the glue snaps it.
    const SLIVER: f32 = 0.25;
    let pw = dx.abs().max(SLIVER);
    let ph = dy.abs().max(SLIVER);
    let placed = (s.0.min(e.0), s.1.min(e.1), pw, ph);
    let first = if route.len() > 2 { (route[1].0 - s.0, route[1].1 - s.1) } else { (dx, dy) };
    let vertical_first = first.1.abs() > first.0.abs();
    let rotation: f32 = if !vertical_first {
        0.0
    } else if first.1 >= 0.0 {
        90.0
    } else {
        270.0
    };
    // Sheet point to preset unit coordinates (inverse of the reader map):
    // normalise into the placed frame, undo the quarter turn, then undo
    // the flips. The flips are chosen so the start lands on unit (0, 0)
    // and the end on (1, 1).
    let unrotated = |q: (f32, f32)| {
        let (x, y) = ((q.0 - placed.0) / pw, (q.1 - placed.1) / ph);
        match rotation {
            90.0 => (y, 1.0 - x),
            270.0 => (1.0 - y, x),
            _ => (x, y),
        }
    };
    let (flip_h, flip_v) = if rotation == 0.0 {
        (dx < 0.0, dy < 0.0)
    } else {
        let (a, b) = unrotated(s);
        (a > 0.5, b > 0.5)
    };
    let unit = |q: (f32, f32)| {
        let (a, b) = unrotated(q);
        (if flip_h { 1.0 - a } else { a }, if flip_v { 1.0 - b } else { b })
    };
    let prefix = if kind == ConnectorKind::Curved { "curvedConnector" } else { "bentConnector" };
    let (name, adj) = if route.len() == 2 {
        // An elbow/curved connector whose route happens to be straight
        // still writes as bent/curvedConnector3, so Excel keeps it an elbow.
        (format!("{prefix}3"), vec![0.5])
    } else {
        // Interior points, merged down to the four a bentConnector5 can
        // hold when a legacy route has more bends (least-deviation bends
        // go first; the glue below is unaffected).
        let capped = gridcraft_model::preset::cap_orthogonal_route(route, gridcraft_model::preset::MAX_CONNECTOR_SEGMENTS + 1);
        let interior: Vec<(f32, f32)> = capped[1..capped.len() - 1].to_vec();
        let segments = interior.len() + 1;
        let units: Vec<(f32, f32)> = interior.iter().map(|q| unit(*q)).collect();
        let adj: Vec<f64> = match segments {
            4 => vec![f64::from(units[0].0), f64::from(units[1].1)],
            5 => vec![f64::from(units[0].0), f64::from(units[1].1), f64::from(units[2].0)],
            _ => vec![f64::from(units[0].0)],
        };
        // A one-bend (2-segment) route writes as bent/curvedConnector3,
        // not Connector2: Excel repaired every Connector2 file in the
        // ribbon bisect (curved adj 100000 and 50000, elbow adj 100000;
        // the no-rotation Connector3 variant carried an extra adj2,
        // which Connector3 does not define). Connector3 with adj1 at
        // the bend ratio draws the same L (the second bend degenerates
        // onto the end corner) and is the form Excel itself uses for
        // elbow/curved connectors. Glue is unaffected.
        (format!("{prefix}{}", segments.clamp(3, 5)), adj)
    };
    let (off, ext) =
        if rotation == 0.0 { ((placed.0, placed.1), (pw, ph)) } else { ((placed.0 + pw / 2.0 - ph / 2.0, placed.1 + ph / 2.0 - pw / 2.0), (ph, pw)) };
    ConnectorForm { name, adj, flip_h, flip_v, rotation, placed, off, ext }
}

/// The XLSX form for a connector shape and its skeleton route (for a
/// curved connector, the bends its curve smooths around).
fn connector_form_for(c: &Connector, route: &[(f32, f32)]) -> ConnectorForm {
    connector_xlsx_form(c.kind, route)
}

fn read_shape(obj: &El, anchor: Anchor, theme: Option<&OutlineTheme>, grouped: bool) -> Option<Shape> {
    let sp = obj.child("spPr")?;
    if let Some(shape) = ink::read(obj, anchor, grouped) {
        return Some(shape);
    }
    let prst = sp.child("prstGeom").and_then(|g| g.attr("prst")).unwrap_or("rect");
    let tx_box = obj.path(&["nvSpPr", "cNvSpPr"]).is_some_and(|c| c.flag("txBox", false));
    let ln = sp.child("ln");
    let arrow = ln.is_some_and(|l| l.child("tailEnd").or_else(|| l.child("headEnd")).is_some_and(|t| t.attr("type").is_some_and(|v| v != "none")));
    // WordArt: our marker, a text body with the non-warping text warp `textNoShape`, on a rectangle
    // that is a text box (as the writer saves it) or has no fill and no outline of its own (as
    // WordArt usually comes). `textNoShape` is the standard "no warp" value, so on an ordinary
    // shape (an ellipse, a filled rectangle) it, like any other warp, leaves the shape what its
    // geometry says.
    let word_art = prst == "rect"
        && (tx_box || (sp.child("noFill").is_some() && ln.is_none_or(|l| l.child("solidFill").is_none())))
        && obj.path(&["txBody", "bodyPr", "prstTxWarp"]).is_some_and(|w| w.attr("prst") == Some("textNoShape"));
    let is_cxn = obj.name == "cxnSp"
        || matches!(
            prst,
            "straightConnector1"
                | "bentConnector2"
                | "bentConnector3"
                | "bentConnector4"
                | "bentConnector5"
                | "curvedConnector2"
                | "curvedConnector3"
                | "curvedConnector4"
                | "curvedConnector5"
        );
    let kind = match prst {
        _ if word_art => ShapeKind::WordArt,
        _ if tx_box => ShapeKind::TextBox,
        _ if is_cxn => ShapeKind::Connector,
        "roundRect" => ShapeKind::RoundedRectangle,
        "ellipse" => ShapeKind::Ellipse,
        "triangle" => ShapeKind::Triangle,
        "line" if arrow => ShapeKind::Arrow,
        "line" => ShapeKind::Line,
        _ => ShapeKind::Rectangle,
    };
    // An equation: GridCraft's own source while the marker in the description still matches the
    // body (another application that edits the Office Math, or the text of a box without Office
    // Math, leaves the description alone, as Excel does), else the Office Math converted back to
    // LaTeX. A box without Office Math whose text was edited is a text box with the edited text,
    // not the stale source, which the next save would write over the edit; as the marker joins
    // run text across paragraphs, such a box must also hold the paragraphs the writer wrote.
    let descr = obj.path(&["nvSpPr", "cNvPr"]).and_then(|c| c.attr("descr")).unwrap_or("");
    let tb = obj.child("txBody");
    let has_math = tb.is_some_and(|tb| crate::omml::find_math(tb, 0).is_some());
    // The description's source is GridCraft's own only while its marker matches; the saved frame
    // ink belongs to that body alone, not to Office Math another application rewrote.
    let mut own = false;
    let source = match (has_math, described_source(descr)) {
        (_, Some((marker, src))) if tb.is_some_and(|tb| crate::omml::body_marker(tb) == marker && (has_math || holds_written_text(tb, src))) => {
            own = true;
            Some(src.to_string())
        }
        (true, _) => tb.and_then(crate::omml::equation_source),
        (false, _) => None,
    };
    if let Some(text) = source {
        let ink = equation_ink(tb, &text, own, has_math);
        return Some(Shape {
            id: 0,
            kind: ShapeKind::Equation,
            anchor,
            fill: Color::Auto,
            line: ink,
            text,
            format: Default::default(),
            rotation: 0.0,
            math: Default::default(),
        });
    }
    let fill = sp.child("solidFill").and_then(dml_color).unwrap_or_default();
    let outline = outline::read(ln, obj.path(&["style", "lnRef"]), theme);
    let text = tb.map(|tb| if has_math { math_body_text(tb) } else { body_text(tb) }).unwrap_or_default();
    let mut format = read_text_format(obj.child("txBody"));
    format.name = custom_name(obj.path(&["nvSpPr", "cNvPr"]).and_then(|c| c.attr("name")));
    format.no_fill = sp.child("noFill").is_some();
    format.no_line = outline.no_line;
    format.line_width_pt = outline.width_pt;
    // Preset geometry beyond the legacy kinds, with its adjustments; an
    // unknown preset keeps its name and draws as a bounding-box placeholder.
    if !matches!(prst, "rect" | "roundRect" | "ellipse" | "triangle" | "line") && !is_cxn && !word_art && !tx_box {
        format.preset = prst.to_string();
    }
    if let Some(av) = sp.child("prstGeom").and_then(|g| g.child("avLst")) {
        format.adj = av
            .kids("gd")
            .filter_map(|gd| {
                let f = gd.attr("fmla")?;
                f.strip_prefix("val ")?.trim().parse::<f64>().ok().map(|v| v / 100000.0)
            })
            .collect();
        if format.preset.is_empty() && matches!(prst, "roundRect") {
            format.preset = prst.to_string();
        }
    }
    format.dash = ln.and_then(|l| l.child("prstDash")).and_then(|d| d.attr("val")).unwrap_or("").to_string();
    if format.dash == "solid" {
        format.dash.clear();
    }
    if is_cxn {
        let head = |tag: &str| ln.and_then(|l| l.child(tag)).and_then(|t| t.attr("type")).and_then(ArrowHead::parse).unwrap_or(ArrowHead::None);
        let glue = |tag: &str| {
            obj.path(&["nvCxnSpPr", "cNvCxnSpPr", tag]).and_then(|c| {
                let id = c.attr("id")?.trim().parse::<u32>().ok()?;
                let idx = c.attr("idx").and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(0).min(255) as u8;
                Some(Glue { id, idx })
            })
        };
        let xfrm = sp.child("xfrm");
        format.connector = Some(Connector {
            kind: if prst.starts_with("bent") {
                ConnectorKind::Elbow
            } else if prst.starts_with("curved") {
                ConnectorKind::Curved
            } else {
                ConnectorKind::Straight
            },
            start: glue("stCxn"),
            end: glue("endCxn"),
            flip_h: xfrm.is_some_and(|x| x.flag("flipH", false)),
            flip_v: xfrm.is_some_and(|x| x.flag("flipV", false)),
            head_start: head("headEnd"),
            head_end: head("tailEnd"),
            bend: None,
            ..Default::default()
        });
        format.preset = prst.to_string();
    }
    let rotation = sp
        .child("xfrm")
        .and_then(|x| x.attr("rot"))
        .and_then(|r| r.parse::<f64>().ok())
        .filter(|r| r.is_finite())
        .map_or(0.0, |r| ((r / 60000.0).rem_euclid(360.0)) as f32);
    Some(Shape { id: 0, kind, anchor, fill, line: outline.color, text, format, rotation, math: Default::default() })
}

/// A shape's text formatting: vertical anchor (`a:bodyPr anchor`), the first paragraph's
/// alignment and direction (`a:pPr algn`, `rtl`) and the first run's properties (`a:rPr`: size,
/// bold, italic, fill, outline, `a:latin` typeface).
fn read_text_format(body: Option<&El>) -> ShapeFormat {
    let mut f = ShapeFormat::default();
    let Some(body) = body else { return f };
    f.anchor = body.child("bodyPr").and_then(|b| b.attr("anchor")).map(|a| match a {
        "ctr" => ShapeTextAnchor::Middle,
        "b" => ShapeTextAnchor::Bottom,
        _ => ShapeTextAnchor::Top,
    });
    let ppr = body.kids("p").next().and_then(|p| p.child("pPr"));
    f.align = ppr.and_then(|p| p.attr("algn")).map(|a| match a {
        "ctr" => ShapeTextAlign::Center,
        "r" => ShapeTextAlign::Right,
        _ => ShapeTextAlign::Left,
    });
    f.rtl = ppr.is_some_and(|p| p.flag("rtl", false));
    let rpr = body.kids("p").flat_map(|p| p.kids("r")).find_map(|r| r.child("rPr"));
    if let Some(r) = rpr {
        // `sz` is in hundredths of a point (100..=400000 in the schema).
        f.font_size = r.attr_f64("sz").filter(|v| v.is_finite()).map(|v| (v / 100.0).clamp(1.0, 4000.0) as f32);
        f.bold = r.flag("b", false);
        f.italic = r.flag("i", false);
        f.font = r.child("latin").and_then(|l| l.attr("typeface")).filter(|t| !t.is_empty() && !t.starts_with('+')).map(str::to_string);
        f.text_color = r.child("solidFill").and_then(dml_color);
        f.text_shadow = r.child("effectLst").and_then(|e| e.child("outerShdw")).and_then(dml_color);
        f.text_outline = r.child("ln").and_then(|l| {
            let c = l.child("solidFill").and_then(dml_color)?;
            // Width in EMU (12700 per point); Excel's default hairline is 0.75 pt.
            let w = l.attr_f64("w").filter(|w| w.is_finite()).map_or(0.75, |w| (w / 12700.0).clamp(0.0, 100.0)) as f32;
            Some((c, w))
        });
    }
    f
}

/// The `descr` prefix that carries an equation's LaTeX source, as
/// `gridcraft:latex:<marker>:<source>`: the marker is [`crate::omml::body_marker`] of the text
/// body written beside it, 16 hex digits.
const LATEX_DESCR: &str = "gridcraft:latex:";

/// The marker and source of a `gridcraft:latex:<marker>:<source>` description; `None` for any
/// other description, a malformed marker or a blank source.
fn described_source(descr: &str) -> Option<(&str, &str)> {
    let rest = descr.strip_prefix(LATEX_DESCR)?;
    let (marker, src) = (rest.get(..16)?, rest.get(17..)?);
    (rest.as_bytes().get(16) == Some(&b':') && marker.bytes().all(|b| b.is_ascii_hexdigit()) && !src.trim().is_empty()).then_some((marker, src))
}

/// The colour an equation's frame carries (its "ink": the colour of everything the source does
/// not colour itself). GridCraft saves it on its own Office Math paragraph's `a:endParaRPr`;
/// another writer's paragraph-end formatting is not that convention, so its first run's colour
/// stands in, as do the runs of a body without Office Math (one colour throughout: the plain-text
/// box of an equation outside the subset). The runs of GridCraft's own Office Math cannot stand
/// in when the source colours some of them (`{\color{green}a}+d` would read back green), so such
/// a source with no saved ink reads as Automatic, unless every run carries the same colour: that
/// is how earlier versions saved an explicit ink (on each run, with no paragraph-end fill).
fn equation_ink(tb: Option<&El>, source: &str, own: bool, has_math: bool) -> Color {
    let Some(tb) = tb else { return Color::default() };
    if own && has_math {
        if let Some(c) = tb.kids("p").find_map(|p| p.child("endParaRPr")).and_then(|e| e.child("solidFill")).and_then(dml_color) {
            return c;
        }
        if source.contains("\\color") || source.contains("\\textcolor") {
            return uniform_run_color(tb).unwrap_or_default();
        }
    }
    first_run_color(tb, 0).unwrap_or_default()
}

/// The colour every run under `e` carries, or `None` when there is no run, a run has no fill or
/// the runs differ.
fn uniform_run_color(e: &El) -> Option<Color> {
    let mut found: Option<Color> = None;
    let mut mixed = false;
    collect_run_colors(e, 0, &mut found, &mut mixed);
    if mixed { None } else { found }
}

fn collect_run_colors(e: &El, depth: usize, found: &mut Option<Color>, mixed: &mut bool) {
    if depth > 12 || *mixed {
        return;
    }
    if e.name == "rPr" {
        // Office Math's own run style (`m:rPr`: bold, plain, script) sits beside the DrawingML one
        // that carries the fill, and the parser drops the prefix that tells them apart
        if is_math_run_style(e) {
            return;
        }
        match (e.child("solidFill").and_then(dml_color), *found) {
            (None, _) => *mixed = true,
            (Some(c), None) => *found = Some(c),
            (Some(c), Some(f)) if c != f => *mixed = true,
            _ => {}
        }
        return;
    }
    for c in &e.children {
        collect_run_colors(c, depth + 1, found, mixed);
    }
}

/// Whether `e` is an Office Math `m:rPr` (only style children such as `m:sty`), not the DrawingML
/// `a:rPr` of the run, which holds the fill and the font.
fn is_math_run_style(e: &El) -> bool {
    const MATH_STYLE: [&str; 6] = ["nor", "sty", "scr", "lit", "aln", "brk"];
    !e.children.is_empty() && e.children.iter().all(|c| MATH_STYLE.contains(&c.name.as_str()))
}

/// The colour of the first run (DrawingML `rPr` with a fill) under `e`.
fn first_run_color(e: &El, depth: usize) -> Option<Color> {
    if depth > 12 {
        return None;
    }
    if e.name == "rPr"
        && let Some(c) = e.child("solidFill").and_then(dml_color)
    {
        return Some(c);
    }
    e.children.iter().find_map(|c| first_run_color(c, depth + 1))
}

// ---------------------------------------------------------------- writing

/// The size, in points, of the plain-text box that stands in for an equation.
const PLAIN_TEXT_PT: f32 = 11.0;

/// An equation shape (inside the anchor): Office Math with a plain-text fallback when the source
/// is in the subset OMML covers, else the plain-text box alone. Both carry the source.
fn write_equation(s: &mut String, sh: &Shape, id: u64, name: usize, theme: &Theme) {
    // The font size the equation is drawn at (it scales with its frame), in points.
    let size_pt = sh
        .math
        .get(&sh.text)
        .and_then(Result::ok)
        .map(|l| {
            let (w, h) = (l.width.max(0.01), l.total_height().max(0.01));
            ((sh.anchor.width - 8.0) / w).min((sh.anchor.height - 8.0) / h) * 72.0 / 96.0
        })
        .filter(|v| v.is_finite() && *v >= 1.0)
        .unwrap_or(11.0)
        .min(409.0);
    let fill = srgb(&sh.line, theme).map(|c| format!("<a:solidFill>{c}</a:solidFill>")).unwrap_or_default();
    let sz = (size_pt * 100.0).round() as u32;
    // Each box carries the marker of its own body beside the source in its description, the
    // Office Math box and the plain-text fallback alike; the reader takes the source only while
    // the body it reads still matches its marker.
    let tx = |body: &str| {
        format!(
            "<xdr:txBody><a:bodyPr wrap=\"none\" lIns=\"0\" tIns=\"0\" rIns=\"0\" bIns=\"0\" rtlCol=\"0\" anchor=\"ctr\" anchorCtr=\"1\"/><a:lstStyle/>{body}</xdr:txBody>"
        )
    };
    let marker = |tx: &str| crate::xml::parse(tx.as_bytes()).map(|e| crate::omml::body_marker(&e)).unwrap_or_else(|_| "0".repeat(16));
    let sp = |tx: &str, marker: &str| {
        format!(
            "<xdr:sp macro=\"\" textlink=\"\"><xdr:nvSpPr><xdr:cNvPr id=\"{id}\" name=\"Equation {}\" descr=\"{}\"/><xdr:cNvSpPr txBox=\"1\"/></xdr:nvSpPr><xdr:spPr>{}<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/></xdr:spPr>{tx}</xdr:sp>",
            name,
            esc_attr(&format!("{LATEX_DESCR}{marker}:{}", sh.text)),
            xfrm(&sh.anchor, "a:xfrm")
        )
    };
    // The plain text is the LaTeX source, much wider than the typeset equation: at the equation's
    // size it would overflow the frame in Excel, so it uses a normal text size (11 pt, Excel's
    // default for a text box), smaller only when the frame itself is.
    let plain_sz = (size_pt.min(PLAIN_TEXT_PT) * 100.0).round() as u32;
    let plain = plain_paragraphs(&sh.text, &format!("<a:rPr lang=\"en-US\" sz=\"{plain_sz}\">{fill}</a:rPr>"));
    match gridcraft_math::to_omml(&sh.text, size_pt, sh.line.resolve(theme)) {
        Ok(omml) => {
            let math = format!(
                "<a:p><a:pPr algn=\"ctr\"/><a14:m><m:oMathPara xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:oMathParaPr><m:jc m:val=\"centerGroup\"/></m:oMathParaPr>{omml}</m:oMathPara></a14:m><a:endParaRPr lang=\"en-US\" sz=\"{sz}\">{fill}</a:endParaRPr></a:p>"
            );
            let _ = write!(
                s,
                "<mc:AlternateContent xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\"><mc:Choice xmlns:a14=\"http://schemas.microsoft.com/office/drawing/2010/main\" Requires=\"a14\">{}</mc:Choice><mc:Fallback>{}</mc:Fallback></mc:AlternateContent>",
                sp(&tx(&math), &marker(&tx(&math))),
                sp(&tx(&plain), &marker(&tx(&plain)))
            );
        }
        Err(_) => s.push_str(&sp(&tx(&plain), &marker(&tx(&plain)))),
    }
}

/// The paragraphs of an equation's plain text, one per line of `text`, each a run with `rpr` as
/// its properties: the fallback body, and the body of an equation outside the Office Math subset.
fn plain_paragraphs(text: &str, rpr: &str) -> String {
    text.split('\n').map(|line| format!("<a:p><a:pPr algn=\"ctr\"/><a:r>{rpr}<a:t>{}</a:t></a:r></a:p>", esc(line))).collect()
}

/// The text of a text body: the runs of each paragraph, paragraphs joined with newlines.
fn body_text(tb: &El) -> String {
    tb.kids("p").map(|p| p.kids("r").filter_map(|r| r.child("t")).map(|t| t.text.as_str()).collect::<String>()).collect::<Vec<_>>().join("\n")
}

/// A rejected Office Math box still needs its visible run text. Do not reinterpret
/// that text as LaTeX. Keep traversal and output bounded independently of conversion.
fn math_body_text(tb: &El) -> String {
    const MAX_BYTES: usize = 1 << 20;
    fn append(text: &str, out: &mut String) {
        let mut end = text.len().min(MAX_BYTES.saturating_sub(out.len()));
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        out.push_str(&text[..end]);
    }
    fn visit(e: &El, depth: usize, left: &mut usize, out: &mut String) {
        if depth > 64 || *left == 0 || out.len() >= MAX_BYTES {
            return;
        }
        *left -= 1;
        if e.name.ends_with("Pr") {
            return;
        }
        if e.name == "t" {
            append(&e.text, out);
        } else if e.name == "AlternateContent" {
            // Choice and fallback describe the same content, not two text runs.
            if let Some(c) = e.child("Fallback").or_else(|| e.child("Choice")) {
                visit(c, depth + 1, left, out);
            }
        } else {
            for child in &e.children {
                visit(child, depth + 1, left, out);
                if *left == 0 || out.len() >= MAX_BYTES {
                    break;
                }
            }
        }
    }
    let mut out = String::new();
    let mut left = 100_000;
    for (i, p) in tb.kids("p").enumerate() {
        if left == 0 || out.len() >= MAX_BYTES {
            break;
        }
        if i > 0 {
            append("\n", &mut out);
        }
        visit(p, 0, &mut left, &mut out);
    }
    out
}

/// Whether a body without Office Math still holds the text the writer wrote for `src`: the same
/// paragraphs, read back through the same parser. The marker joins run text across paragraphs,
/// so a paragraph split that changes no character passes it; the text does not.
fn holds_written_text(tb: &El, src: &str) -> bool {
    let written = format!("<xdr:txBody xmlns:xdr=\"x\" xmlns:a=\"a\">{}</xdr:txBody>", plain_paragraphs(src, ""));
    crate::xml::parse(written.as_bytes()).is_ok_and(|w| body_text(&w) == body_text(tb))
}

fn to_placement(sheet: &Sheet, a: &Anchor) -> CraftPlacement {
    let px = |v: f64| ((v.max(0.0)) * EMU_PER_PX).round() as i64;
    let x1 = sheet.col_left(a.cell.col) + a.dx as f64;
    let y1 = sheet.row_top(a.cell.row) + a.dy as f64;
    let x2 = x1 + a.width.max(0.0) as f64;
    let y2 = y1 + a.height.max(0.0) as f64;
    let tc = sheet.col_at(x2);
    let tr = sheet.row_at(y2);
    let tdx = x2 - sheet.col_left(tc);
    let tdy = y2 - sheet.row_top(tr);
    let edit_as = match a.mode {
        AnchorMode::MoveAndSize => None,
        AnchorMode::MoveOnly => Some("oneCell".to_string()),
        AnchorMode::Absolute => Some("absolute".to_string()),
    };
    CraftPlacement::TwoCell {
        from: CraftMarker { col: a.cell.col, col_off: px(a.dx as f64), row: a.cell.row, row_off: px(a.dy as f64) },
        to: CraftMarker { col: tc, col_off: px(tdx), row: tr, row_off: px(tdy) },
        edit_as,
    }
}

fn parse_craft_fragment(xml: &str) -> Option<craft_xml::El> {
    let opts = craft_xml::Options::default().with_limits(craft_xml::Limits {
        max_input: crate::package::MAX_PART as usize,
        max_depth: crate::xml::MAX_DEPTH,
        max_nodes: crate::xml::MAX_XML_NODES,
        ..craft_xml::Limits::DEFAULT
    });
    opts.parse(xml.as_bytes()).ok()
}

fn xfrm(a: &Anchor, tag: &str) -> String {
    xfrm_rot(a, tag, 0.0)
}

/// `deg` is written as `rot`, in 60000ths of a degree.
fn xfrm_rot(a: &Anchor, tag: &str, deg: f32) -> String {
    let e = |v: f32| ((v.max(0.0) as f64) * EMU_PER_PX).round() as i64;
    let rot = (f64::from(deg.rem_euclid(360.0)) * 60000.0).round() as i64;
    let rot = if rot > 0 { format!(" rot=\"{rot}\"") } else { String::new() };
    format!("<{tag}{rot}><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{}\" cy=\"{}\"/></{tag}>", e(a.width), e(a.height))
}

pub fn srgb(c: &Color, theme: &Theme) -> Option<String> {
    let [r, g, b] = c.resolve(theme)?;
    Some(format!("<a:srgbClr val=\"{r:02X}{g:02X}{b:02X}\"/>"))
}

/// One drawing object to write.
pub enum Obj<'a> {
    Image(&'a Image, String),
    Chart(&'a gridcraft_model::Chart, String),
    Shape(&'a Shape),
}

/// One object rendered for writing: its element (without an anchor, so
/// it can stand alone or inside a group), where it anchors when it does
/// stand alone, and its sheet box.
struct Rendered {
    object: craft_xml::El,
    placement: CraftPlacement,
    id: u32,
    kind: ObjKind,
    box_: (f32, f32, f32, f32),
    /// A connector's transform already names its endpoint frame in sheet
    /// coordinates, so grouping leaves it alone; every other object's
    /// transform is patched to its sheet box when it enters a group.
    connector: bool,
    /// The shapes its connector glue names, if it is a connector.
    glue: Vec<u32>,
}

/// Renders one object; `name` is its positional name number. The
/// `cNvPr` id carries the model id plus one, so reopening the file
/// keeps each object's identity instead of renumbering it by position;
/// the name stays positional.
fn render_obj(sheet: &Sheet, theme: &Theme, o: &Obj<'_>, name: usize) -> Option<Rendered> {
    let model_id = match o {
        Obj::Image(img, _) => img.id,
        Obj::Chart(ch, _) => ch.id,
        Obj::Shape(sh) => sh.id,
    };
    let id = u64::from(model_id) + 1;
    match o {
        Obj::Image(img, rid) => {
            let placement = to_placement(sheet, &img.anchor);
            let pic_name = if img.name.trim().is_empty() { format!("Picture {name}") } else { img.name.clone() };
            let mut anchor = CraftAnchor::picture(placement.clone(), u32::try_from(id).unwrap_or(u32::MAX), &pic_name, &img.alt, rid);
            if let Some(border) = img.line
                && let Some(sp) = anchor.object.child_mut("xdr:spPr")
            {
                let width = craft_drawingml::pt_to_emu(img.line_width_pt.filter(|w| w.is_finite()).map_or(0.75, |w| w.clamp(0.0, 1584.0)));
                let fill = srgb(&border, theme).map_or_else(String::new, |c| format!("<a:solidFill>{c}</a:solidFill>"));
                if let Some(ln) = parse_craft_fragment(&format!("<a:ln w=\"{width}\">{fill}</a:ln>")) {
                    sp.children.push(craft_xml::Node::El(ln));
                }
            }
            if let Some(ext) = anchor.object.child_mut("xdr:spPr").and_then(|sp| sp.child_mut("a:xfrm")).and_then(|x| x.child_mut("a:ext")) {
                let e = |v: f32| ((v.max(0.0) as f64) * EMU_PER_PX).round() as i64;
                ext.set_attr("cx", e(img.anchor.width));
                ext.set_attr("cy", e(img.anchor.height));
            }
            // An SVG picture needs the `asvg:svgBlip` extension for
            // Excel to show it as a vector; a plain blip embedding an
            // SVG part is not a picture Excel draws. Excel's own
            // files embed a raster fallback in the blip and the SVG
            // in the extension; here both name the SVG part, as
            // there is no raster rendering to fall back to, so a
            // reader without SVG shows a placeholder instead.
            if img.mime.split(';').next().unwrap_or("").trim().eq_ignore_ascii_case("image/svg+xml")
                && let Some(blip) = anchor.object.child_mut("xdr:blipFill").and_then(|fill| fill.child_mut("a:blip"))
            {
                blip.children.push(craft_xml::Node::El(
                    craft_xml::El::new("a:extLst").with_child(
                        craft_xml::El::new("a:ext").with_attr("uri", "{96DAC541-7B7A-43D3-8B79-37D633B846F1}").with_child(
                            craft_xml::El::new("asvg:svgBlip")
                                .with_attr("xmlns:asvg", "http://schemas.microsoft.com/office/drawing/2016/SVG/main")
                                .with_attr("r:embed", rid.as_str()),
                        ),
                    ),
                ));
            }
            Some(Rendered {
                object: anchor.object,
                placement,
                id: model_id,
                kind: ObjKind::Image,
                box_: sheet.anchor_box(&img.anchor),
                connector: false,
                glue: Vec::new(),
            })
        }
        Obj::Chart(ch, rid) if crate::chartex::is_chartex(ch.kind) => {
            let placement = to_placement(sheet, &ch.anchor);
            let (prefix, ns) = crate::chartex::requires(ch.kind);
            let xml = format!(
                "<mc:AlternateContent xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\"><mc:Choice xmlns:{prefix}=\"{ns}\" Requires=\"{prefix}\"><xdr:graphicFrame macro=\"\"><xdr:nvGraphicFramePr><xdr:cNvPr id=\"{id}\" name=\"Chart {}\"/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr>{}<a:graphic><a:graphicData uri=\"http://schemas.microsoft.com/office/drawing/2014/chartex\"><cx:chart xmlns:cx=\"http://schemas.microsoft.com/office/drawing/2014/chartex\" r:id=\"{rid}\"/></a:graphicData></a:graphic></xdr:graphicFrame></mc:Choice><mc:Fallback><xdr:sp macro=\"\" textlink=\"\"><xdr:nvSpPr><xdr:cNvPr id=\"0\" name=\"\"/><xdr:cNvSpPr><a:spLocks noTextEdit=\"1\"/></xdr:cNvSpPr></xdr:nvSpPr><xdr:spPr>{}<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></xdr:spPr><xdr:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang=\"en-US\"/><a:t>This chart type can't be shown by this application.</a:t></a:r></a:p></xdr:txBody></xdr:sp></mc:Fallback></mc:AlternateContent>",
                name,
                xfrm(&ch.anchor, "xdr:xfrm"),
                xfrm(&ch.anchor, "a:xfrm")
            );
            parse_craft_fragment(&xml).map(|object| Rendered {
                object,
                placement,
                id: model_id,
                kind: ObjKind::Chart,
                box_: sheet.anchor_box(&ch.anchor),
                connector: false,
                glue: Vec::new(),
            })
        }
        Obj::Chart(ch, rid) => {
            let placement = to_placement(sheet, &ch.anchor);
            let mut anchor = CraftAnchor::chart(placement.clone(), u32::try_from(id).unwrap_or(u32::MAX), &format!("Chart {name}"), rid);
            if let Some(ext) = anchor.object.child_mut("xdr:xfrm").and_then(|x| x.child_mut("a:ext")) {
                let e = |v: f32| ((v.max(0.0) as f64) * EMU_PER_PX).round() as i64;
                ext.set_attr("cx", e(ch.anchor.width));
                ext.set_attr("cy", e(ch.anchor.height));
            }
            Some(Rendered {
                object: anchor.object,
                placement,
                id: model_id,
                kind: ObjKind::Chart,
                box_: sheet.anchor_box(&ch.anchor),
                connector: false,
                glue: Vec::new(),
            })
        }
        Obj::Shape(sh) if sh.kind == ShapeKind::Equation => {
            let placement = to_placement(sheet, &sh.anchor);
            let mut xml = String::new();
            write_equation(&mut xml, sh, id, name, theme);
            parse_craft_fragment(&xml).map(|object| Rendered {
                object,
                placement,
                id: model_id,
                kind: ObjKind::Equation,
                box_: sheet.anchor_box(&sh.anchor),
                connector: false,
                glue: Vec::new(),
            })
        }
        Obj::Shape(sh) => {
            let route = sheet.connector_skeleton(sh);
            let ink_xml = ink::write(sh, theme, id, name);
            // A connector anchors on its endpoint-to-endpoint frame,
            // not the route bounding box its model anchor holds, so
            // the anchor, `a:off`/`a:ext` and the preset corners all
            // agree on where the glued ends are.
            let placement = match (&ink_xml, &sh.format.connector, &route) {
                (None, Some(c), Some(r)) if r.len() >= 2 => {
                    let mut a = sh.anchor;
                    sheet.set_anchor_box(&mut a, connector_form_for(c, r).placed);
                    to_placement(sheet, &a)
                }
                _ => to_placement(sheet, &sh.anchor),
            };
            let connector = ink_xml.is_none() && sh.format.connector.is_some();
            let glue = sh.format.connector.as_ref().map(|c| [c.start, c.end].into_iter().flatten().map(|g| g.id).collect()).unwrap_or_default();
            let xml = if let Some(xml) = ink_xml {
                xml
            } else {
                let mut s = String::new();
                write_plain_shape(&mut s, sheet, sh, id, name, theme, route);
                s
            };
            parse_craft_fragment(&xml).map(|object| Rendered {
                object,
                placement,
                id: model_id,
                kind: ObjKind::Shape,
                box_: sheet.anchor_box(&sh.anchor),
                connector,
                glue,
            })
        }
    }
}

/// An order of `0..deps.len()` where every entry follows the entries it
/// depends on, moving entries as little as possible from their given
/// order. A dependency cycle keeps the remaining given order.
fn dep_order(deps: &[Vec<usize>]) -> Vec<usize> {
    let mut order: Vec<usize> = Vec::with_capacity(deps.len());
    let mut placed = vec![false; deps.len()];
    while order.len() < deps.len() {
        let mut progressed = false;
        for (i, d) in deps.iter().enumerate() {
            if !placed[i] && d.iter().all(|&j| j == i || placed[j]) {
                placed[i] = true;
                order.push(i);
                progressed = true;
            }
        }
        if !progressed {
            // Glue cycle (a connector glued to itself or to another
            // connector in a loop): keep the remaining model order.
            for (i, done) in placed.iter().enumerate() {
                if !done {
                    order.push(i);
                }
            }
            break;
        }
    }
    order
}

/// A built element ready to stand at the top level or inside a group:
/// a leaf object, or a whole `xdr:grpSp`. `patch` is the sheet box a
/// leaf's transform must name once it sits inside a group (the group's
/// child space is the sheet, identity); it is applied only when a group
/// actually wraps the leaf, so a leaf that ends up standing alone keeps
/// the transform a top-level object carries.
struct Built {
    el: craft_xml::El,
    box_: (f32, f32, f32, f32),
    patch: Option<(f32, f32, f32, f32)>,
    /// The rendered object this is, for a leaf; `None` for a group.
    rendered: Option<usize>,
    /// Rendered leaves under this element.
    leaves: usize,
}

/// Names a group child's transform box in sheet coordinates.
fn patch_child_xfrm(el: &mut craft_xml::El, box_: (f32, f32, f32, f32)) {
    fn set_off_ext(xfrm: &mut craft_xml::El, box_: (f32, f32, f32, f32)) {
        let emu = |v: f32| (f64::from(v) * EMU_PER_PX).round() as i64;
        if let Some(off) = xfrm.child_mut("a:off") {
            off.set_attr("x", emu(box_.0));
            off.set_attr("y", emu(box_.1));
        }
        if let Some(ext) = xfrm.child_mut("a:ext") {
            ext.set_attr("cx", emu(box_.2.max(0.0)));
            ext.set_attr("cy", emu(box_.3.max(0.0)));
        }
    }
    match el.name.as_str() {
        // An equation or a chartex chart: both branches name the box.
        "mc:AlternateContent" => {
            for branch in el.elements_mut() {
                for child in branch.elements_mut() {
                    patch_child_xfrm(child, box_);
                }
            }
        }
        "xdr:graphicFrame" => {
            if let Some(xfrm) = el.child_mut("xdr:xfrm") {
                set_off_ext(xfrm, box_);
            }
        }
        _ => {
            if let Some(xfrm) = el.child_mut("xdr:spPr").and_then(|sp| sp.child_mut("a:xfrm")) {
                set_off_ext(xfrm, box_);
            }
        }
    }
}

/// Builds groups (`xdr:grpSp`) from the rendered objects, marking each
/// rendered leaf emitted once. A group whose members render to fewer
/// than two leaves (a member the drawing does not hold, such as a
/// slicer, or one already emitted through another group) dissolves:
/// its leaves stand in its place.
struct GroupWriter<'a> {
    sheet: &'a Sheet,
    rendered: &'a [Rendered],
    by_id: &'a std::collections::HashMap<u32, usize>,
    emitted: std::collections::HashSet<usize>,
    stack: Vec<u32>,
}

impl GroupWriter<'_> {
    /// The rendered object a member names, if the drawing holds it.
    /// Equations are shapes in the drawing, so the two kinds match.
    fn rendered_of(&self, member: ObjRef) -> Option<usize> {
        let idx = *self.by_id.get(&member.id)?;
        let kind = self.rendered[idx].kind;
        (kind == member.kind || matches!((kind, member.kind), (ObjKind::Shape, ObjKind::Equation) | (ObjKind::Equation, ObjKind::Shape)))
            .then_some(idx)
    }

    /// The rendered leaves under a member (itself, or a group's
    /// descendants).
    fn leaves_of(&self, member: ObjRef) -> Vec<usize> {
        if member.kind == ObjKind::Group {
            self.sheet.group_descendants(member).into_iter().filter(|d| d.kind != ObjKind::Group).filter_map(|d| self.rendered_of(d)).collect()
        } else {
            self.rendered_of(member).into_iter().collect()
        }
    }

    fn build_member(&mut self, member: ObjRef) -> Vec<Built> {
        if member.kind == ObjKind::Group {
            return self.build_group(member.id);
        }
        match self.rendered_of(member) {
            Some(idx) if self.emitted.insert(idx) => {
                let r = &self.rendered[idx];
                vec![Built {
                    el: r.object.clone(),
                    box_: r.box_,
                    patch: if r.connector { None } else { Some(r.box_) },
                    rendered: Some(idx),
                    leaves: 1,
                }]
            }
            _ => Vec::new(),
        }
    }

    fn build_group(&mut self, gid: u32) -> Vec<Built> {
        if self.stack.len() >= 32 || self.stack.contains(&gid) {
            return Vec::new();
        }
        let Some(group) = self.sheet.groups.iter().find(|g| g.id == gid) else { return Vec::new() };
        let members = group.members.clone();
        let name = if group.name.trim().is_empty() { format!("Group {gid}") } else { group.name.clone() };
        // Children in member order, except that a connector's glue
        // target inside the group is written before the connector:
        // Excel repairs a drawing whose glue names a shape that
        // appears later in the part, dropping that connector and
        // everything after it.
        let member_leaves: Vec<Vec<usize>> = members.iter().map(|m| self.leaves_of(*m)).collect();
        let deps: Vec<Vec<usize>> = member_leaves
            .iter()
            .enumerate()
            .map(|(i, leaves)| {
                let mut deps = Vec::new();
                for &leaf in leaves {
                    for target in &self.rendered[leaf].glue {
                        if let Some(&t) = self.by_id.get(target)
                            && let Some(j) = member_leaves.iter().position(|ls| ls.contains(&t))
                            && j != i
                            && !deps.contains(&j)
                        {
                            deps.push(j);
                        }
                    }
                }
                deps
            })
            .collect();
        self.stack.push(gid);
        let mut children: Vec<Built> = Vec::new();
        for i in dep_order(&deps) {
            children.extend(self.build_member(members[i]));
        }
        self.stack.pop();
        let leaves: usize = children.iter().map(|c| c.leaves).sum();
        if leaves < 2 || (children.len() < 2 && children[0].el.name != "xdr:grpSp") {
            return children;
        }
        let box_ = children.iter().map(|c| c.box_).fold(None::<(f32, f32, f32, f32)>, |acc, b| match acc {
            None => Some((b.0, b.1, b.0 + b.2, b.1 + b.3)),
            Some((x0, y0, x1, y1)) => Some((x0.min(b.0), y0.min(b.1), x1.max(b.0 + b.2), y1.max(b.1 + b.3))),
        });
        let Some((x0, y0, x1, y1)) = box_ else { return children };
        let box_ = (x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0));
        // The child space is the sheet itself (`chOff`/`chExt` name the
        // same box as `off`/`ext`), so children keep their sheet
        // coordinates inside the group.
        let emu = |v: f32| (f64::from(v) * EMU_PER_PX).round() as i64;
        let off = || craft_xml::El::new("a:off").with_attr("x", emu(box_.0)).with_attr("y", emu(box_.1));
        let ext = || craft_xml::El::new("a:ext").with_attr("cx", emu(box_.2)).with_attr("cy", emu(box_.3));
        let ch_off = || craft_xml::El::new("a:chOff").with_attr("x", emu(box_.0)).with_attr("y", emu(box_.1));
        let ch_ext = || craft_xml::El::new("a:chExt").with_attr("cx", emu(box_.2)).with_attr("cy", emu(box_.3));
        let mut grp = craft_xml::El::new("xdr:grpSp")
            .with_child(
                craft_xml::El::new("xdr:nvGrpSpPr")
                    .with_child(craft_xml::El::new("xdr:cNvPr").with_attr("id", u64::from(gid) + 1).with_attr("name", name))
                    .with_child(craft_xml::El::new("xdr:cNvGrpSpPr")),
            )
            .with_child(
                craft_xml::El::new("xdr:grpSpPr")
                    .with_child(craft_xml::El::new("a:xfrm").with_child(off()).with_child(ext()).with_child(ch_off()).with_child(ch_ext())),
            );
        for mut child in children {
            if let Some(patch) = child.patch {
                patch_child_xfrm(&mut child.el, patch);
            }
            grp.push(child.el);
        }
        vec![Built { el: grp, box_, patch: None, rendered: None, leaves }]
    }
}

/// The drawing part for a sheet's objects (relationship ids already assigned).
pub fn write_drawing(sheet: &Sheet, theme: &Theme, objs: &[Obj<'_>]) -> String {
    let rendered: Vec<Rendered> = objs.iter().enumerate().filter_map(|(i, o)| render_obj(sheet, theme, o, i + 1)).collect();
    let mut by_id: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
    for (i, r) in rendered.iter().enumerate() {
        by_id.entry(r.id).or_insert(i);
    }
    // The top level is a list of units: a top-level group (emitted once,
    // at its first member's position, its other members nested inside
    // it) or a single ungrouped object.
    enum Unit {
        Obj(usize),
        Group(u32),
    }
    struct UnitInfo {
        unit: Unit,
        key: usize,
        leaves: Vec<usize>,
    }
    let probe = GroupWriter { sheet, rendered: &rendered, by_id: &by_id, emitted: Default::default(), stack: Vec::new() };
    let mut units: Vec<UnitInfo> = Vec::new();
    let mut grouped: std::collections::HashSet<usize> = Default::default();
    let mut seen_groups: Vec<u32> = Vec::new();
    for group in &sheet.groups {
        if seen_groups.contains(&group.id) || sheet.parent_group(ObjRef::new(ObjKind::Group, group.id)).is_some() {
            continue;
        }
        seen_groups.push(group.id);
        let leaves = probe.leaves_of(ObjRef::new(ObjKind::Group, group.id));
        if leaves.len() < 2 {
            continue;
        }
        grouped.extend(leaves.iter().copied());
        let key = leaves.iter().min().copied().unwrap_or(0);
        units.push(UnitInfo { unit: Unit::Group(group.id), key, leaves });
    }
    for i in 0..rendered.len() {
        if !grouped.contains(&i) {
            units.push(UnitInfo { unit: Unit::Obj(i), key: i, leaves: vec![i] });
        }
    }
    units.sort_by_key(|u| u.key);
    // Excel repairs a drawing whose connector glue (`a:stCxn`/`a:endCxn`)
    // names a shape that appears later in the part: it drops that
    // connector and everything after it. A connector can precede its
    // target in model (z) order when an endpoint is reattached to a
    // newer shape, and the target may sit inside a group, so write
    // units in an order where every glued target's unit precedes its
    // connector's unit, moving units as little as possible.
    let mut unit_of: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    for (u, info) in units.iter().enumerate() {
        for &leaf in &info.leaves {
            unit_of.entry(leaf).or_insert(u);
        }
    }
    let deps: Vec<Vec<usize>> = units
        .iter()
        .enumerate()
        .map(|(u, info)| {
            let mut deps = Vec::new();
            for &leaf in &info.leaves {
                for target in &rendered[leaf].glue {
                    if let Some(&t) = by_id.get(target)
                        && let Some(&v) = unit_of.get(&t)
                        && v != u
                        && !deps.contains(&v)
                    {
                        deps.push(v);
                    }
                }
            }
            deps
        })
        .collect();
    let mut writer = GroupWriter { sheet, rendered: &rendered, by_id: &by_id, emitted: Default::default(), stack: Vec::new() };
    let mut items = Vec::with_capacity(units.len());
    for u in dep_order(&deps) {
        match units[u].unit {
            Unit::Obj(idx) => {
                if writer.emitted.insert(idx) {
                    items.push(CraftItem::Anchor(CraftAnchor {
                        placement: rendered[idx].placement.clone(),
                        object: rendered[idx].object.clone(),
                        client_data: None,
                    }));
                }
            }
            Unit::Group(gid) => {
                for built in writer.build_group(gid) {
                    let placement = match built.rendered {
                        Some(idx) => rendered[idx].placement.clone(),
                        None => {
                            // The group's anchor, sized to the box its
                            // members were written with.
                            let mut anchor = sheet.groups.iter().find(|g| g.id == gid).map(|g| g.anchor).unwrap_or_default();
                            sheet.set_anchor_box(&mut anchor, built.box_);
                            to_placement(sheet, &anchor)
                        }
                    };
                    items.push(CraftItem::Anchor(CraftAnchor { placement, object: built.el, client_data: None }));
                }
            }
        }
    }
    // Anything no unit emitted (a member of a group that is itself
    // unreachable, through a cycle or a missing parent) still stands.
    for (idx, r) in rendered.iter().enumerate() {
        if writer.emitted.insert(idx) {
            items.push(CraftItem::Anchor(CraftAnchor { placement: r.placement.clone(), object: r.object.clone(), client_data: None }));
        }
    }
    let dr = CraftDrawing { items, attrs: Vec::new() };
    String::from_utf8_lossy(&dr.to_xml()).into_owned()
}
/// A shape's `a:ln`: colour, width, dash and connector/arrow heads.
fn write_shape_line(s: &mut String, sh: &Shape, theme: &Theme) {
    let line_c = srgb(&sh.line, theme);
    let line_width = sh.format.stroke_width_pt();
    if sh.format.no_line {
        s.push_str("<a:ln><a:noFill/></a:ln>");
    } else if line_c.is_some() || line_width.is_some() || sh.kind == ShapeKind::Arrow || sh.format.connector.is_some() || !sh.format.dash.is_empty() {
        // The grid paints a line or arrow with no stored width 2 px thick (1.5 pt), so that is the
        // width saved for it; it then looks the same after reopening.
        let default_width = if matches!(sh.kind, ShapeKind::Line | ShapeKind::Arrow | ShapeKind::Connector) { 1.5 } else { 0.75 };
        let width = craft_drawingml::pt_to_emu(line_width.unwrap_or(default_width));
        let _ = write!(s, "<a:ln w=\"{width}\">");
        match line_c {
            Some(c) => {
                let _ = write!(s, "<a:solidFill>{c}</a:solidFill>");
            }
            None if sh.kind == ShapeKind::Arrow => s.push_str("<a:solidFill><a:srgbClr val=\"000000\"/></a:solidFill>"),
            None => {}
        }
        if !sh.format.dash.is_empty() {
            let _ = write!(s, "<a:prstDash val=\"{}\"/>", esc_attr(&sh.format.dash));
        }
        if let Some(c) = &sh.format.connector {
            if c.head_start != ArrowHead::None {
                let _ = write!(s, "<a:headEnd type=\"{}\"/>", c.head_start.name());
            }
            if c.head_end != ArrowHead::None {
                let _ = write!(s, "<a:tailEnd type=\"{}\"/>", c.head_end.name());
            }
        } else if sh.kind == ShapeKind::Arrow {
            s.push_str("<a:tailEnd type=\"triangle\"/>");
        }
        s.push_str("</a:ln>");
    }
}

fn write_plain_shape(s: &mut String, sheet: &Sheet, sh: &Shape, id: u64, name: usize, theme: &Theme, route: Option<Vec<(f32, f32)>>) {
    let (prst, tx) = match sh.kind {
        ShapeKind::Rectangle => ("rect", false),
        ShapeKind::RoundedRectangle => ("roundRect", false),
        ShapeKind::Ellipse => ("ellipse", false),
        ShapeKind::Triangle => ("triangle", false),
        ShapeKind::Line | ShapeKind::Arrow => ("line", false),
        // Equations are written by `write_equation`; this arm keeps the match whole.
        ShapeKind::TextBox | ShapeKind::WordArt | ShapeKind::Equation => ("rect", true),
        ShapeKind::Icon | ShapeKind::Ink => ("rect", false),
        ShapeKind::Connector => (sh.format.connector.as_ref().map_or("straightConnector1", |c| c.kind.prst()), false),
    };
    let prst = if sh.format.preset.is_empty() || sh.format.connector.is_some() { prst } else { sh.format.preset.as_str() };
    let shape_name = if sh.format.name.trim().is_empty() { format!("Shape {name}") } else { sh.format.name.clone() };
    // A connector's preset/adjustments/flips/rotation come from its route,
    // framed endpoint-to-endpoint as Excel stores it.
    let conn_form = sh.format.connector.as_ref().map(|c| {
        let fallback;
        let route = match &route {
            Some(r) if r.len() >= 2 => r,
            _ => {
                fallback = c.local_route((0.0, 0.0, sh.anchor.width, sh.anchor.height));
                &fallback
            }
        };
        connector_form_for(c, route)
    });
    let prst_owned;
    let prst = match &conn_form {
        Some(form) => {
            prst_owned = form.name.clone();
            prst_owned.as_str()
        }
        None => prst,
    };
    let adj_values: &[f64] = match &conn_form {
        Some(form) => &form.adj,
        None => &sh.format.adj,
    };
    let av = if adj_values.is_empty() {
        "<a:avLst/>".to_string()
    } else {
        let gds: String = adj_values
            .iter()
            .enumerate()
            .map(|(i, v)| format!("<a:gd name=\"adj{}\" fmla=\"val {}\"/>", i + 1, (v * 100000.0).round() as i64))
            .collect();
        format!("<a:avLst>{gds}</a:avLst>")
    };
    if let Some(c) = &sh.format.connector {
        // A connector: `xdr:cxnSp` with glue (`a:stCxn`/`a:endCxn` name the
        // shape by its written `cNvPr` id, model id + 1) and flips.
        // Glue is written faithfully (shape id + site index) so Excel
        // keeps the connector attached when the shape moves. Glue naming
        // a site the target preset does not have (a funnel has none) is
        // omitted rather than written as an index Excel would resolve
        // to a different point.
        let glue = |tag: &str, g: Option<Glue>| match g {
            Some(g) if usize::from(g.idx) < sheet.site_count(g.id) => {
                format!("<a:{tag} id=\"{}\" idx=\"{}\"/>", u64::from(g.id) + 1, g.idx)
            }
            _ => String::new(),
        };
        // `a:off`/`a:ext` name the same endpoint frame the anchor does
        // (a real position, not 0,0), so every reader that trusts the
        // transform over the anchor still lands the ends on their sites.
        let emu = |v: f32| (f64::from(v) * EMU_PER_PX).round() as i64;
        let xfrm = match &conn_form {
            Some(form) => {
                let flips = format!("{}{}", if form.flip_h { " flipH=\"1\"" } else { "" }, if form.flip_v { " flipV=\"1\"" } else { "" });
                let rot = (f64::from(form.rotation.rem_euclid(360.0)) * 60000.0).round() as i64;
                let rot = if rot > 0 { format!(" rot=\"{rot}\"") } else { String::new() };
                format!(
                    "<a:xfrm{flips}{rot}><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm>",
                    emu(form.off.0),
                    emu(form.off.1),
                    emu(form.ext.0.max(0.0)),
                    emu(form.ext.1.max(0.0))
                )
            }
            None => xfrm_rot(&sh.anchor, "a:xfrm", sh.rotation),
        };
        let _ = write!(
            s,
            "<xdr:cxnSp macro=\"\"><xdr:nvCxnSpPr><xdr:cNvPr id=\"{id}\" name=\"{}\"/><xdr:cNvCxnSpPr>{}{}</xdr:cNvCxnSpPr></xdr:nvCxnSpPr><xdr:spPr>{xfrm}<a:prstGeom prst=\"{prst}\">{av}</a:prstGeom>",
            esc_attr(&shape_name),
            glue("stCxn", c.start),
            glue("endCxn", c.end),
        );
    } else {
        let _ = write!(
            s,
            "<xdr:sp macro=\"\" textlink=\"\"><xdr:nvSpPr><xdr:cNvPr id=\"{id}\" name=\"{}\"/><xdr:cNvSpPr{}/></xdr:nvSpPr><xdr:spPr>{}<a:prstGeom prst=\"{prst}\">{av}</a:prstGeom>",
            esc_attr(&shape_name),
            if tx { " txBox=\"1\"" } else { "" },
            xfrm_rot(&sh.anchor, "a:xfrm", sh.rotation)
        );
    }
    // Line callouts are outline-only: noFill + line, or Excel fills
    // the box solid and the leader disappears into it. An explicit
    // no_fill likewise wins over the stored fill colour.
    let line_callout = matches!(
        prst,
        "borderCallout1"
            | "borderCallout2"
            | "borderCallout3"
            | "accentCallout1"
            | "accentCallout2"
            | "accentCallout3"
            | "accentBorderCallout1"
            | "accentBorderCallout2"
            | "accentBorderCallout3"
    );
    if sh.format.connector.is_some() || line_callout || sh.format.no_fill {
        s.push_str("<a:noFill/>");
    } else if let Some(c) = srgb(&sh.fill, theme) {
        let _ = write!(s, "<a:solidFill>{c}</a:solidFill>");
    }
    write_shape_line(s, sh, theme);
    s.push_str("</xdr:spPr>");
    // A WordArt with no text still writes its body, which carries the WordArt marker.
    if !sh.text.is_empty() || sh.kind == ShapeKind::WordArt {
        let f = &sh.format;
        let anchor = match f.anchor {
            Some(ShapeTextAnchor::Top) => " anchor=\"t\"",
            Some(ShapeTextAnchor::Middle) => " anchor=\"ctr\"",
            Some(ShapeTextAnchor::Bottom) => " anchor=\"b\"",
            None if sh.kind == ShapeKind::TextBox => " anchor=\"t\"",
            // A shape's text defaults to the middle (as painted); DrawingML's own default is
            // the top, so the middle is written out or Excel would move the text up.
            None => " anchor=\"ctr\"",
        };
        if sh.kind == ShapeKind::WordArt {
            // Our WordArt marker: a (non-warping) text warp, which the reader maps back to WordArt.
            let _ = write!(
                s,
                "<xdr:txBody><a:bodyPr wrap=\"square\" rtlCol=\"0\"{anchor}><a:prstTxWarp prst=\"textNoShape\"><a:avLst/></a:prstTxWarp></a:bodyPr><a:lstStyle/>"
            );
        } else {
            let _ = write!(s, "<xdr:txBody><a:bodyPr wrap=\"square\" rtlCol=\"0\"{anchor}/><a:lstStyle/>");
        }
        let algn = match f.align {
            // A shape's text defaults to centred (as painted); DrawingML's own default is
            // left, so the centre is written out. A text box defaults to left, unwritten.
            None if sh.kind == ShapeKind::TextBox => "",
            None => " algn=\"ctr\"",
            Some(ShapeTextAlign::Left) => " algn=\"l\"",
            Some(ShapeTextAlign::Center) => " algn=\"ctr\"",
            Some(ShapeTextAlign::Right) => " algn=\"r\"",
        };
        let rtl = if f.rtl { " rtl=\"1\"" } else { "" };
        let ppr = if algn.is_empty() && rtl.is_empty() { String::new() } else { format!("<a:pPr{algn}{rtl}/>") };
        let (rpr_attrs, rpr_body) = run_props(f, theme);
        for line in sh.text.split('\n') {
            if line.is_empty() {
                let _ = write!(s, "<a:p>{ppr}<a:endParaRPr lang=\"en-US\"{rpr_attrs}/></a:p>");
            } else if rpr_body.is_empty() {
                let _ = write!(s, "<a:p>{ppr}<a:r><a:rPr lang=\"en-US\"{rpr_attrs}/><a:t>{}</a:t></a:r></a:p>", esc(line));
            } else {
                let _ = write!(s, "<a:p>{ppr}<a:r><a:rPr lang=\"en-US\"{rpr_attrs}>{rpr_body}</a:rPr><a:t>{}</a:t></a:r></a:p>", esc(line));
            }
        }
        s.push_str("</xdr:txBody>");
    }
    s.push_str(if sh.format.connector.is_some() { "</xdr:cxnSp>" } else { "</xdr:sp>" });
}

/// A text run's `a:rPr` attributes (size, bold, italic) and children in schema order (outline,
/// fill, typeface).
fn run_props(f: &ShapeFormat, theme: &Theme) -> (String, String) {
    let mut attrs = String::new();
    if let Some(sz) = f.font_size.filter(|v| v.is_finite()) {
        let _ = write!(attrs, " sz=\"{}\"", (sz.clamp(1.0, 4000.0) * 100.0).round() as u32);
    }
    if f.bold {
        attrs.push_str(" b=\"1\"");
    }
    if f.italic {
        attrs.push_str(" i=\"1\"");
    }
    let mut body = String::new();
    if let Some((c, w)) = &f.text_outline
        && let Some(c) = srgb(c, theme)
    {
        let emu = (w.clamp(0.0, 100.0) * 12700.0).round() as u32;
        let _ = write!(body, "<a:ln w=\"{emu}\"><a:solidFill>{c}</a:solidFill></a:ln>");
    }
    if let Some(c) = f.text_color.as_ref().and_then(|c| srgb(c, theme)) {
        let _ = write!(body, "<a:solidFill>{c}</a:solidFill>");
    }
    if let Some(c) = f.text_shadow.as_ref().and_then(|c| srgb(c, theme)) {
        let _ = write!(
            body,
            "<a:effectLst><a:outerShdw blurRad=\"38100\" dist=\"38100\" dir=\"2700000\" algn=\"tl\" rotWithShape=\"0\">{c}</a:outerShdw></a:effectLst>"
        );
    }
    if let Some(font) = &f.font {
        let _ = write!(body, "<a:latin typeface=\"{}\"/>", esc_attr(font));
    }
    (attrs, body)
}

/// File extension for an image MIME type.
pub fn image_ext(mime: &str, data: &[u8]) -> &'static str {
    match mime.to_ascii_lowercase().as_str() {
        "image/png" => "png",
        "image/jpeg" | "image/jpg" => "jpeg",
        "image/gif" => "gif",
        "image/bmp" => "bmp",
        "image/tiff" => "tiff",
        "image/svg+xml" => "svg",
        "image/x-emf" => "emf",
        "image/x-wmf" => "wmf",
        "image/webp" => "webp",
        _ => {
            if data.starts_with(b"\x89PNG") {
                "png"
            } else if data.starts_with(&[0xFF, 0xD8]) {
                "jpeg"
            } else if data.starts_with(b"GIF8") {
                "gif"
            } else {
                "png"
            }
        }
    }
}

pub fn image_content_type(ext: &str) -> &'static str {
    match ext {
        "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "tiff" => "image/tiff",
        "svg" => "image/svg+xml",
        "emf" => "image/x-emf",
        "wmf" => "image/x-wmf",
        "webp" => "image/webp",
        _ => "image/png",
    }
}

#[cfg(test)]
mod math_fallback_tests {
    use super::*;

    #[test]
    fn fallback_uses_one_alternative_and_ignores_properties() {
        let tb = crate::xml::parse(br#"<txBody><p><rPr><t>hidden</t></rPr><r><t>before </t></r><AlternateContent><Choice><r><t>choice</t></r></Choice><Fallback><r><t>fallback</t></r></Fallback></AlternateContent><r><t> after</t></r></p><p><r><t>next</t></r></p></txBody>"#).unwrap();
        assert_eq!(math_body_text(&tb), "before fallback after\nnext");
    }

    #[test]
    fn fallback_output_cap_keeps_utf8_intact() {
        let xml = format!("<txBody><p><r><t>a{}</t></r></p></txBody>", "λ".repeat(1 << 19));
        let tb = crate::xml::parse(xml.as_bytes()).unwrap();
        let text = math_body_text(&tb);
        assert_eq!(text.len(), (1 << 20) - 1);
        assert!(text.starts_with('a') && text.ends_with('λ'));
    }
}
