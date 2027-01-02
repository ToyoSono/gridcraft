use gridcraft_model::{ObjKind, ObjRef};

use super::chart::format_series;
use super::{Color, EngineError, Json, Result, Session, Shape, ShapeKind, anchor_mode_name, bad, bool_param, edit, json, str_param, u32_param};

/// The kind of object a `kind` parameter names: `shape` when the parameter is absent; one that
/// is present but not one of the names (`null`, a number, an unknown word) is an error, as for
/// the `object.*` commands, where the kind is required.
fn kind_param(p: &Json, cmd: &str) -> Result<ObjKind> {
    let err = || bad(cmd, "kind must be chart, image, shape, slicer or equation");
    match p.get("kind") {
        None => Ok(ObjKind::Shape),
        Some(Json::String(k)) => ObjKind::parse(k).ok_or_else(err),
        Some(_) => Err(err()),
    }
}

/// Whether `kind` names the shape `sh`: an equation is a shape too, and a plain shape is not an
/// equation, as `Sheet::object_anchor` has it for the `object.*` commands.
fn shape_is(kind: ObjKind, sh: &Shape) -> bool {
    kind != ObjKind::Equation || sh.kind == ShapeKind::Equation
}

pub(super) fn shape_fill(s: &mut Session, p: &Json) -> Result<Json> {
    if str_param(p, "kind") == Some("shape") {
        let color = str_param(p, "color").and_then(Color::from_hex).unwrap_or_default();
        return with_shape(s, p, |sh| sh.fill = color);
    }
    format_series(s, p)
}

pub(super) fn shape_outline(s: &mut Session, p: &Json) -> Result<Json> {
    let color = str_param(p, "color").and_then(Color::from_hex).unwrap_or_default();
    with_shape(s, p, |sh| {
        sh.line = color;
        // Choosing an outline makes it visible, also on a shape imported as having none.
        sh.format.no_line = false;
    })
}

fn with_shape(s: &mut Session, p: &Json, f: impl FnOnce(&mut Shape)) -> Result<Json> {
    let si = s.doc()?.wb.active_sheet();
    let id = u32_param(p, "id");
    edit(s, |cx| {
        let shapes = &mut cx.sheet_mut(si)?.shapes;
        let sh = match id {
            Some(id) => shapes.iter_mut().find(|x| x.id == id),
            None => shapes.last_mut(),
        }
        .ok_or_else(|| bad("shape", "no such shape"))?;
        f(sh);
        Ok(Json::Null)
    })
}

pub(super) fn arrange(s: &mut Session, p: &Json, forward: bool) -> Result<Json> {
    let id = u32_param(p, "id").ok_or_else(|| bad("arrange", "missing `id`"))?;
    let kind = kind_param(p, "arrange")?;
    let extreme = bool_param(p, "toFront").or(bool_param(p, "toBack")).unwrap_or(false);
    let si = s.doc()?.wb.active_sheet();
    crate::cmd::controls::check_objects_unlocked(s, si, kind, &[id])?;
    fn reorder<T>(v: &mut Vec<T>, i: usize, forward: bool, extreme: bool) {
        if i >= v.len() {
            return;
        }
        let item = v.remove(i);
        let j = match (forward, extreme) {
            (true, true) => v.len(),
            (false, true) => 0,
            (true, false) => (i + 1).min(v.len()),
            (false, false) => i.saturating_sub(1),
        };
        v.insert(j, item);
    }
    edit(s, |cx| {
        let sh = cx.sheet_mut(si)?;
        // An id that is not an object of this kind is an error, so a stale id, or a shape's id
        // given as an equation, never reorders something else or succeeds silently.
        let found = match kind {
            ObjKind::Chart => sh.charts.iter().position(|c| c.id == id).map(|i| reorder(&mut sh.charts, i, forward, extreme)),
            ObjKind::Image => sh.images.iter().position(|c| c.id == id).map(|i| reorder(&mut sh.images, i, forward, extreme)),
            ObjKind::Slicer => sh.slicers.iter().position(|c| c.id == id).map(|i| reorder(&mut sh.slicers, i, forward, extreme)),
            ObjKind::Shape | ObjKind::Equation => {
                sh.shapes.iter().position(|c| c.id == id && shape_is(kind, c)).map(|i| reorder(&mut sh.shapes, i, forward, extreme))
            }
            ObjKind::Control => sh.controls.iter().position(|c| c.id == id).map(|i| reorder(&mut sh.controls, i, forward, extreme)),
            ObjKind::Group => sh.groups.iter().position(|c| c.id == id).map(|i| reorder(&mut sh.groups, i, forward, extreme)),
        };
        found.ok_or_else(|| bad("arrange", "no such object"))?;
        Ok(Json::Null)
    })
}

pub(super) fn selection_pane(s: &mut Session, _: &Json) -> Result<Json> {
    let d = s.doc()?;
    let sh = d.wb.active().ok_or(EngineError::NoDocument)?;
    let mut v = Vec::new();
    for c in &sh.shapes {
        let kind = if c.kind == ShapeKind::Equation { "equation" } else { "shape" };
        let name = if c.format.name.trim().is_empty() { format!("{:?} {}", c.kind, c.id) } else { c.format.name.clone() };
        v.push(json!({"kind": kind, "id": c.id, "name": name, "at": c.anchor.cell.a1(), "anchorMode": anchor_mode_name(c.anchor.mode)}));
    }
    for c in &sh.images {
        let name = if c.name.trim().is_empty() { format!("Picture {}", c.id) } else { c.name.clone() };
        v.push(json!({"kind": "image", "id": c.id, "name": name, "at": c.anchor.cell.a1(), "anchorMode": anchor_mode_name(c.anchor.mode)}));
    }
    for c in &sh.charts {
        v.push(json!({"kind": "chart", "id": c.id, "name": format!("Chart {}", c.id), "title": c.title, "at": c.anchor.cell.a1(), "anchorMode": anchor_mode_name(c.anchor.mode)}));
    }
    // Slicers paint above the other objects.
    for c in &sh.slicers {
        let name = if c.caption.is_empty() { &c.column } else { &c.caption };
        v.push(json!({"kind": "slicer", "id": c.id, "name": name, "at": c.anchor.cell.a1(), "anchorMode": anchor_mode_name(c.anchor.mode)}));
    }
    // Form controls paint above everything else.
    for c in &sh.controls {
        v.push(
            json!({"kind": "control", "id": c.id, "name": c.display_name(), "at": c.anchor.cell.a1(), "anchorMode": anchor_mode_name(c.anchor.mode)}),
        );
    }
    for c in &sh.groups {
        let name = if c.name.trim().is_empty() { format!("Group {}", c.id) } else { c.name.clone() };
        v.push(json!({"kind": "group", "id": c.id, "name": name, "at": c.anchor.cell.a1(), "anchorMode": anchor_mode_name(c.anchor.mode)}));
    }
    Ok(Json::Array(v))
}

/// The objects an align/distribute command names: `{objects: [{kind, id}, …]}`
/// (any kinds, groups included), or the legacy `{kind, ids: [..]}` of one kind.
/// The bool is whether the legacy form was used (it keeps its old no-op for
/// fewer than two objects). References are canonicalised (an equation named
/// as a shape is the equation), deduplicated, and a member of a named group
/// is dropped: the group moves it.
fn arrange_refs(s: &Session, p: &Json, cmd: &str) -> Result<(usize, Vec<ObjRef>, bool)> {
    let si = s.doc()?.wb.active_sheet();
    let (mut refs, legacy) = match p.get("objects") {
        Some(Json::Array(list)) if !list.is_empty() => {
            let mut out: Vec<ObjRef> = Vec::new();
            for v in list {
                let kind = v
                    .get("kind")
                    .and_then(Json::as_str)
                    .and_then(ObjKind::parse)
                    .ok_or_else(|| bad(cmd, "kind must be chart, image, shape, slicer, equation, control or group"))?;
                let id = v.get("id").and_then(Json::as_u64).and_then(|id| u32::try_from(id).ok()).ok_or_else(|| bad(cmd, "missing `id`"))?;
                let o = ObjRef::new(kind, id);
                if !out.contains(&o) {
                    out.push(o);
                }
            }
            (out, false)
        }
        Some(_) => return Err(bad(cmd, "`objects` must be a non-empty array of {kind, id}")),
        None => {
            let kind = kind_param(p, cmd)?;
            let bad_ids = || bad(cmd, "ids must be an array of object ids");
            let ids: Vec<u32> = match p.get("ids") {
                None => Vec::new(),
                Some(Json::Array(a)) => {
                    a.iter().map(|v| v.as_u64().and_then(|x| u32::try_from(x).ok()).ok_or_else(bad_ids)).collect::<Result<_>>()?
                }
                Some(_) => return Err(bad_ids()),
            };
            (ids.into_iter().map(|id| ObjRef::new(kind, id)).collect(), true)
        }
    };
    {
        let d = s.doc()?;
        let sh = d.wb.sheet(si).ok_or(EngineError::NoDocument)?;
        let mut canonical: Vec<ObjRef> = Vec::new();
        for o in refs.drain(..) {
            if !sh.has_object(o) {
                return Err(bad(cmd, format!("no such object: {}", o.id)));
            }
            let o = if o.kind == ObjKind::Shape && sh.shapes.iter().any(|x| x.id == o.id && x.kind == ShapeKind::Equation) {
                ObjRef::new(ObjKind::Equation, o.id)
            } else {
                o
            };
            if !canonical.contains(&o) {
                canonical.push(o);
            }
        }
        // A named group carries its members: naming both moves the member once.
        let carried: Vec<ObjRef> = canonical.iter().flat_map(|o| sh.group_descendants(*o)).collect();
        canonical.retain(|o| !carried.contains(o));
        refs = canonical;
        // A locked form control on a protected sheet stays, also inside a group.
        let mut control_ids: Vec<u32> = Vec::new();
        for o in &refs {
            for d in std::iter::once(*o).chain(sh.group_descendants(*o)) {
                if d.kind == ObjKind::Control {
                    control_ids.push(d.id);
                }
            }
        }
        if !control_ids.is_empty() {
            crate::cmd::controls::check_objects_unlocked(s, si, ObjKind::Control, &control_ids)?;
        }
    }
    Ok((si, refs, legacy))
}

/// Moves each named object by its delta (points) as one edit: a group
/// translates with its members, a moved connector's stored points travel as
/// in `object.move`, and glued connectors follow their shapes.
fn translate_objects(s: &mut Session, si: usize, deltas: Vec<(ObjRef, f32, f32)>) -> Result<Json> {
    edit(s, |cx| {
        let sh = cx.sheet_mut(si)?;
        let before: Vec<(u32, (f32, f32, f32, f32))> = deltas
            .iter()
            .flat_map(|(o, ..)| std::iter::once(*o).chain(sh.group_descendants(*o)))
            .filter_map(|o| sh.shapes.iter().find(|x| x.id == o.id && x.is_connector()).map(|x| (x.id, sh.anchor_box(&x.anchor))))
            .collect();
        let moved: Vec<u32> =
            deltas.iter().flat_map(|(o, ..)| std::iter::once(o.id).chain(sh.group_descendants(*o).into_iter().map(|d| d.id))).collect();
        for (o, dx, dy) in &deltas {
            if *dx == 0.0 && *dy == 0.0 {
                continue;
            }
            let Some(a0) = sh.object_anchor(*o) else { return Err(bad("arrange", "no such object")) };
            let old = sh.anchor_box(&a0);
            let new = (old.0 + dx, old.1 + dy, old.2, old.3);
            if o.kind == ObjKind::Group {
                sh.transform_group(o.id, old, new);
            } else {
                let mut na = a0;
                sh.set_anchor_box(&mut na, new);
                if let Some(a) = sh.object_anchor_mut(*o) {
                    *a = na;
                }
            }
        }
        crate::cmd::insert::transform_moved_connectors(sh, &moved, &before);
        sh.sync_connectors();
        sh.sync_groups();
        Ok(Json::Null)
    })
}

pub(super) fn align(s: &mut Session, p: &Json) -> Result<Json> {
    let how = str_param(p, "align").unwrap_or("left").to_string();
    align_to(s, p, &how)
}

/// Aligns the named objects to their selection bounding box, as Excel's
/// Align Left/Center/Right/Top/Middle/Bottom.
pub(super) fn align_to(s: &mut Session, p: &Json, how: &str) -> Result<Json> {
    if !matches!(how, "left" | "center" | "right" | "top" | "middle" | "bottom") {
        return Err(bad("arrange.align", "align must be left, center, right, top, middle or bottom"));
    }
    let (si, refs, legacy) = arrange_refs(s, p, "arrange.align")?;
    if refs.len() < 2 {
        if legacy {
            return Ok(Json::Null);
        }
        return Err(bad("arrange.align", "select at least two objects to align"));
    }
    let d = s.doc()?;
    let sh = d.wb.sheet(si).ok_or(EngineError::NoDocument)?;
    let boxes: Vec<(ObjRef, (f32, f32, f32, f32))> = refs
        .iter()
        .map(|o| sh.object_anchor(*o).map(|a| (*o, sh.anchor_box(&a))))
        .collect::<Option<_>>()
        .ok_or_else(|| bad("arrange.align", "no such object"))?;
    let left = boxes.iter().map(|b| b.1.0).fold(f32::INFINITY, f32::min);
    let right = boxes.iter().map(|b| b.1.0 + b.1.2).fold(f32::NEG_INFINITY, f32::max);
    let top = boxes.iter().map(|b| b.1.1).fold(f32::INFINITY, f32::min);
    let bottom = boxes.iter().map(|b| b.1.1 + b.1.3).fold(f32::NEG_INFINITY, f32::max);
    let deltas = boxes
        .iter()
        .map(|(o, b)| {
            let (dx, dy) = match how {
                "left" => (left - b.0, 0.0),
                "right" => (right - b.2 - b.0, 0.0),
                "center" => ((left + right) / 2.0 - b.2 / 2.0 - b.0, 0.0),
                "top" => (0.0, top - b.1),
                "bottom" => (0.0, bottom - b.3 - b.1),
                _ => (0.0, (top + bottom) / 2.0 - b.3 / 2.0 - b.1),
            };
            (*o, dx, dy)
        })
        .collect();
    translate_objects(s, si, deltas)
}

pub(super) fn distribute(s: &mut Session, p: &Json) -> Result<Json> {
    let how = str_param(p, "direction").or_else(|| str_param(p, "align")).unwrap_or("horizontal").to_string();
    distribute_to(s, p, &how)
}

/// Distributes the named objects with equal gaps between them, the outermost
/// staying put, as Excel's Distribute Horizontally/Vertically.
pub(super) fn distribute_to(s: &mut Session, p: &Json, how: &str) -> Result<Json> {
    let horizontal = match how {
        "horizontal" | "horizontally" => true,
        "vertical" | "vertically" => false,
        _ => return Err(bad("arrange.distribute", "direction must be horizontal or vertical")),
    };
    let (si, refs, _legacy) = arrange_refs(s, p, "arrange.distribute")?;
    if refs.len() < 3 {
        return Err(bad("arrange.distribute", "select at least three objects to distribute"));
    }
    let d = s.doc()?;
    let sh = d.wb.sheet(si).ok_or(EngineError::NoDocument)?;
    let mut boxes: Vec<(ObjRef, (f32, f32, f32, f32))> = refs
        .iter()
        .map(|o| sh.object_anchor(*o).map(|a| (*o, sh.anchor_box(&a))))
        .collect::<Option<_>>()
        .ok_or_else(|| bad("arrange.distribute", "no such object"))?;
    let (pos, size) = if horizontal { (0usize, 2usize) } else { (1usize, 3usize) };
    let at = |b: &(f32, f32, f32, f32), i: usize| [b.0, b.1, b.2, b.3][i];
    boxes.sort_by(|a, b| at(&a.1, pos).total_cmp(&at(&b.1, pos)));
    let start = at(&boxes[0].1, pos);
    let end = boxes.iter().map(|b| at(&b.1, pos) + at(&b.1, size)).fold(f32::NEG_INFINITY, f32::max);
    let total: f32 = boxes.iter().map(|b| at(&b.1, size)).sum();
    let gap = (end - start - total) / (boxes.len() - 1) as f32;
    let mut cursor = start;
    let mut deltas = Vec::new();
    for (o, b) in &boxes {
        let d = cursor - at(b, pos);
        deltas.push((*o, if horizontal { d } else { 0.0 }, if horizontal { 0.0 } else { d }));
        cursor += at(b, size) + gap;
    }
    translate_objects(s, si, deltas)
}

pub(super) fn rotate(s: &mut Session, p: &Json) -> Result<Json> {
    if p.get("flip").is_some_and(|f| !f.is_null()) {
        return Err(bad("arrange.rotate", "`flip` is not supported: shapes have no flip state"));
    }
    with_shape(s, p, |sh| std::mem::swap(&mut sh.anchor.width, &mut sh.anchor.height))
}
