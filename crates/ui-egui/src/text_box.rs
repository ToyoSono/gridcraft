//! In-place editing of a shape's text (a text box, WordArt or any autoshape, line or arrow).
//! The draft becomes one undoable engine command (`shape.setText`) when it commits.

use egui::{Color32, FontId, Key, Modifiers, Rect, TextEdit};
use gridcraft_engine::Mode;
use gridcraft_engine::model::{ObjKind, ObjRef, ShapeKind, ShapeTextAlign, ShapeTextAnchor};
use serde_json::json;

use crate::{SheetApp, grid::Geo, theme};

#[derive(Clone, Debug)]
pub struct EditState {
    pub id: u32,
    pub text: String,
    uid: u64,
    sheet: usize,
    original: String,
    request_focus: bool,
    /// Typing with the shape selected seeded the draft: the caret starts after the seed.
    caret_end: bool,
    rect: Option<Rect>,
}

/// Returns the stable id for the shape-text editor.
pub(crate) fn editor_id() -> egui::Id {
    egui::Id::unique("gridcraft.text_box_editor")
}

impl SheetApp {
    /// Starts editing shape `id`'s text in place. `seed` is text typed while the shape was
    /// selected: as in Excel it replaces the shape's text in the draft (Esc still restores
    /// the original, and the commit is one undo step). False when the shape holds no
    /// editable text or the sheet is protected.
    pub fn begin_shape_text_edit(&mut self, id: u32, seed: Option<String>) -> bool {
        if !self.commit_edit(0, 0, false, false) {
            return false;
        }
        if let Err(e) = self.commit_text_box_edit() {
            self.message = Some(("Edit Text".into(), crate::clean_error(&e)));
            return false;
        }
        let Some(d) = self.session.active() else { return false };
        let Some(sh) = d.wb.active() else { return false };
        let Some(shape) = sh.shapes.iter().find(|s| s.id == id && s.kind.holds_text()) else {
            return false;
        };
        let title = if shape.kind == ShapeKind::TextBox { "Text Box" } else { "Edit Text" };
        // shape.setText refuses edits on a protected sheet; don't open an editor that can't commit.
        if sh.is_protected() {
            self.message = Some((title.into(), "The cell or chart you're trying to change is on a protected sheet.".into()));
            return false;
        }
        let original = shape.text.clone();
        let caret_end = seed.is_some();
        self.text_box_editor = Some(EditState {
            id,
            text: seed.unwrap_or_else(|| original.clone()),
            uid: d.uid,
            sheet: d.wb.active_sheet(),
            original,
            request_focus: true,
            caret_end,
            rect: None,
        });
        self.selected_objects = vec![ObjRef::new(ObjKind::Shape, id)];
        self.grid.drag = crate::grid::Drag::None;
        self.grid.drag_select = false;
        self.session.mode = Mode::Edit;
        true
    }

    pub fn begin_text_box_edit(&mut self, id: u32) -> bool {
        self.begin_shape_text_edit(id, None)
    }

    pub fn commit_text_box_edit(&mut self) -> Result<(), String> {
        let Some(ed) = self.text_box_editor.take() else { return Ok(()) };
        let result = if self.view_key() != Some((ed.uid, ed.sheet)) {
            Err("The shape's worksheet is no longer active.".into())
        } else if ed.text == ed.original {
            Ok(())
        } else {
            // Call the engine directly: app.run flushes this draft before saving/switching.
            self.session.run("shape.setText", json!({"id": ed.id, "text": ed.text})).map(|_| ())
        };
        match result {
            Ok(()) => {
                self.session.mode = Mode::Ready;
                self.after_engine();
                Ok(())
            }
            Err(e) => {
                self.text_box_editor = Some(ed);
                Err(e)
            }
        }
    }

    pub fn cancel_text_box_edit(&mut self) {
        self.text_box_editor = None;
        self.session.mode = Mode::Ready;
    }

    pub(crate) fn editing_text_box(&self, id: u32) -> bool {
        self.text_box_editor.as_ref().is_some_and(|ed| ed.id == id && self.view_key() == Some((ed.uid, ed.sheet)))
    }
}

/// Resolve Esc, Ctrl/Cmd+Enter and outside clicks before the ribbon/tabs can save or switch
/// the workbook. Plain Enter is a newline in the draft, as in Excel.
pub(crate) fn before_ui(app: &mut SheetApp, ctx: &egui::Context) {
    let Some(ed) = &app.text_box_editor else { return };
    if crate::framework::consume_escape(ctx) {
        app.cancel_text_box_edit();
        ctx.memory_mut(|m| m.surrender_focus(editor_id()));
        return;
    }
    let commit_key = ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter) || i.consume_key(Modifiers::CTRL, Key::Enter));
    let outside = ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| ed.rect.is_none_or(|r| !r.contains(p))));
    if commit_key || outside {
        match app.commit_text_box_edit() {
            Ok(()) => ctx.memory_mut(|m| m.surrender_focus(editor_id())),
            Err(e) => app.message = Some(("Edit Text".into(), crate::clean_error(&e))),
        }
    }
}

pub(crate) fn contains_pointer(app: &SheetApp, ctx: &egui::Context) -> bool {
    app.text_box_editor.as_ref().and_then(|ed| ed.rect).is_some_and(|r| ctx.input(|i| i.pointer.hover_pos().is_some_and(|p| r.contains(p))))
}

/// Draws the shape-text editor with focus/caret state, save shortcuts, scrolling/clipping, and
/// clears editing mode when the shape is gone. The editor sits in the same text rectangle the
/// painter uses, with the shape's font, colour and alignment, offset for its vertical anchor.
pub(crate) fn show(app: &mut SheetApp, ui: &mut egui::Ui, geo: &Geo, sh: &gridcraft_engine::model::Sheet) {
    let Some(mut ed) = app.text_box_editor.take() else { return };
    if app.view_key() != Some((ed.uid, ed.sheet)) {
        app.text_box_editor = Some(ed);
        return;
    }
    let Some(shape) = sh.shapes.iter().find(|s| s.id == ed.id && s.kind.holds_text()) else {
        app.session.mode = Mode::Ready;
        return;
    };
    let save = ui.input_mut(|i| {
        if i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::S) {
            Some("file.saveAs")
        } else if i.consume_key(Modifiers::COMMAND, Key::S) {
            Some("file.save")
        } else {
            None
        }
    });
    let frame = geo.mirror_rect(crate::chartview::anchor_rect(geo, sh, &shape.anchor));
    let full = crate::chartview::shape_text_rect_preset(&shape.format.preset, shape.kind, frame, geo.z).intersect(geo.cells);
    if !full.is_positive() {
        ed.rect = None;
        app.text_box_editor = Some(ed);
        if let Some(command) = save {
            app.run_or_alert(command, json!({}));
        }
        return;
    }
    // A click anywhere in the shape stays in the editor; only a click outside it commits
    // (before_ui). A line's frame may be flat, so its text rectangle counts too.
    ed.rect = Some(frame.union(full));
    let f = &shape.format;
    let text_box = shape.kind == ShapeKind::TextBox;
    let align = f.align.unwrap_or(if text_box { ShapeTextAlign::Left } else { ShapeTextAlign::Center });
    let anchor = f.anchor.unwrap_or(if text_box { ShapeTextAnchor::Top } else { ShapeTextAnchor::Middle });
    // The painter's size: a set size is in points, the default 14 px; WordArt is edited at
    // its own size, clamped so the box stays usable.
    let size = if shape.kind == ShapeKind::WordArt {
        f.font_size.map_or(14.0, |pt| (pt * 96.0 / 72.0).clamp(8.0, 200.0))
    } else {
        f.font_size.map_or(14.0, |pt| pt * 96.0 / 72.0).clamp(1.0, 2000.0)
    } * geo.z;
    let font = FontId::new(size, theme::cell_family(f.font.as_deref().unwrap_or(""), f.bold, f.italic));
    let theme_colors = app.session.active().map(|d| d.wb.theme.clone());
    let default_color = if text_box || shape.kind == ShapeKind::WordArt { Color32::BLACK } else { Color32::WHITE };
    let color = f.text_color.and_then(|c| theme_colors.as_ref().and_then(|t| c.resolve(t))).map(theme::color32).unwrap_or(default_color);
    // The editor covers the whole shape, so a press anywhere in it places the caret or
    // selects text; the text rectangle's insets become its margin, which also puts the
    // draft where the painter puts it. TextEdit is top-anchored, so the vertical anchor
    // is a top margin of the slack above the draft. Text taller than the shape scrolls.
    let mut job = egui::text::LayoutJob::simple(ed.text.clone(), font.clone(), color, full.width());
    job.halign = match align {
        ShapeTextAlign::Left => egui::Align::LEFT,
        ShapeTextAlign::Center => egui::Align::Center,
        ShapeTextAlign::Right => egui::Align::RIGHT,
    };
    let text_h = ui.painter().layout_job(job).size().y;
    let rect = frame.union(full).intersect(geo.cells);
    let slack = (full.height() - text_h).max(0.0);
    let anchor_top = match anchor {
        ShapeTextAnchor::Top => 0.0,
        ShapeTextAnchor::Middle => slack / 2.0,
        ShapeTextAnchor::Bottom => slack,
    };
    let margin = |v: f32| v.round().clamp(0.0, 127.0) as i8;
    let margin = egui::Margin {
        left: margin(full.left() - rect.left()),
        right: margin(rect.right() - full.right()),
        top: margin(full.top() - rect.top() + anchor_top),
        bottom: margin(rect.bottom() - full.bottom()),
    };
    let id = editor_id();
    if ed.request_focus {
        // A new editing session must not reuse the previous shape's caret/undo history.
        let mut state = egui::text_edit::TextEditState::default();
        if ed.caret_end {
            let caret = ed.text.chars().count();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(caret))));
        }
        state.store(ui.ctx(), id);
    }
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(rect));
    child.set_clip_rect(rect);
    egui::ScrollArea::vertical().id_salt(id).max_height(rect.height()).auto_shrink([false, false]).show(&mut child, |ui| {
        let response = ui
            .add(
                TextEdit::multiline(&mut ed.text)
                    .id(id)
                    .font(font)
                    .text_color(color)
                    .align(match align {
                        ShapeTextAlign::Left => egui::Align2::LEFT_TOP,
                        ShapeTextAlign::Center => egui::Align2::CENTER_TOP,
                        ShapeTextAlign::Right => egui::Align2::RIGHT_TOP,
                    })
                    .frame(egui::Frame::NONE)
                    .margin(margin)
                    .desired_width(rect.width())
                    .desired_rows(1)
                    // shape.setText's limit (a cell's).
                    .char_limit(32_767)
                    .min_size(rect.size())
                    .lock_focus(true),
            )
            .accessible_name(app.ui.language.tr(if text_box { "Text Box" } else { "Edit Text" }));
        if ed.request_focus {
            response.request_focus();
            ed.request_focus = false;
        }
    });
    app.text_box_editor = Some(ed);
    if let Some(command) = save {
        app.run_or_alert(command, json!({}));
    }
}
