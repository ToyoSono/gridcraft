use super::{Dialog, Field, Json, Key, SheetApp, Stroke, json, theme, vec2};

/// Paste Special as it opens, as Excel opens it: a cell copy gets the
/// cell choices (All, Values, Formats, the operations); anything else
/// on the clipboard — a picture, copied objects, text from elsewhere —
/// gets the list of formats the clipboard actually holds, graphic
/// before text and the first chosen. Choosing a format reads it again
/// at paste time (`SheetApp::paste_special_format`).
pub(super) fn open_paste_special(app: &mut SheetApp) -> Dialog {
    if app.session.clipboard.is_none() {
        let formats = app.paste_special_formats();
        let default = formats.first().map_or("", |(value, _)| value);
        return Dialog::form(
            "pasteSpecial",
            "Paste Special",
            "edit.pasteSpecial",
            vec![Field::Choice { key: "what", label: "Paste", options: formats }],
            json!({"what": default}),
        );
    }
    Dialog::form(
        "pasteSpecial",
        "Paste Special",
        "edit.pasteSpecial",
        vec![
            Field::Choice {
                key: "what",
                label: "Paste",
                options: vec![
                    ("all", "All"),
                    ("formulas", "Formulas (F)"),
                    ("values", "Values (V)"),
                    ("formats", "Formats (T)"),
                    ("comments", "Comments and notes (C)"),
                    ("validation", "Validation"),
                    ("allExceptBorders", "All except borders"),
                    ("columnWidths", "Column widths"),
                    ("formulasAndNumberFormats", "Formulas and number formats"),
                    ("valuesAndNumberFormats", "Values and number formats"),
                ],
            },
            Field::Choice {
                key: "operation",
                label: "Operation",
                options: vec![
                    ("none", "None"),
                    ("add", "Paste Special|Add"),
                    ("subtract", "Subtract"),
                    ("multiply", "Multiply"),
                    ("divide", "Divide"),
                ],
            },
            Field::Check { key: "skipBlanks", label: "Skip blanks" },
            Field::Check { key: "transpose", label: "Transpose (E)" },
            Field::Check { key: "link", label: "Paste Link" },
        ],
        json!({"what": "all", "operation": "none"}),
    )
}

/// The format list Paste Special shows for a copy that is not cells, as
/// Excel shows it: the formats present, one chosen, OK pastes that
/// format. No formats is a spent cut or an empty clipboard.
fn paste_special_formats(app: &mut SheetApp, ui: &mut egui::Ui, d: &mut Dialog, confirm: &mut bool, open: &mut bool) {
    let lang = app.ui.language;
    let t = theme::Tokens::get(ui.ctx());
    let options: Vec<(&'static str, &'static str)> = d
        .fields
        .iter()
        .find_map(|f| match f {
            Field::Choice { key: "what", options, .. } => Some(options.clone()),
            _ => None,
        })
        .unwrap_or_default();
    ui.add_space(4.0);
    ui.label(egui::RichText::new(lang.tr("Paste as:")).strong());
    egui::Frame::new().stroke(Stroke::new(1.0, t.separator)).corner_radius(4.0).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        if options.is_empty() {
            ui.label(lang.tr("Nothing to paste."));
        }
        let cur = d.values.get("what").and_then(Json::as_str).unwrap_or("").to_string();
        for (value, text) in &options {
            if ui.radio(cur == *value, lang.tr(text)).clicked() {
                d.set_value("what", json!(value));
            }
        }
    });
    ui.add_space(8.0);
    ui.separator();
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let ok = ui.add(egui::Button::new(egui::RichText::new(format!("   {}   ", lang.tr("OK"))).color(t.on_accent)).fill(t.accent));
            if ok.clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                *confirm = true;
            }
            if ui.button(format!(" {} ", lang.tr("Cancel"))).clicked() {
                *open = false;
            }
        });
    });
}

/// Paste Special as Excel lays it out: Paste and Operation each in two columns of options, Skip
/// blanks and Transpose side by side, and Paste Link as a button that pastes at once. The options
/// come from the dialog's `fields`, so the letter shortcuts and the control channel see the same.
pub(super) fn paste_special(app: &mut SheetApp, ui: &mut egui::Ui, d: &mut Dialog, confirm: &mut bool, open: &mut bool) {
    // No Operation group: this is the format list for a copy that is
    // not cells, not the cell choices.
    if !d.fields.iter().any(|f| matches!(f, Field::Choice { key: "operation", .. })) {
        return paste_special_formats(app, ui, d, confirm, open);
    }
    let lang = app.ui.language;
    // L, the Paste Link button's access key, pastes at once as the button does.
    let link_now = d.values.remove(PASTE_LINK_NOW).is_some_and(|v| v == json!(true));
    let t = theme::Tokens::get(ui.ctx());
    type Choice = (&'static str, &'static str, Vec<(&'static str, &'static str)>);
    let choices: Vec<Choice> = d
        .fields
        .iter()
        .filter_map(|f| match f {
            Field::Choice { key, label, options } => Some((*key, *label, options.clone())),
            _ => None,
        })
        .collect();
    for (key, label, options) in choices {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(lang.tr(label)).strong());
        egui::Frame::new().stroke(Stroke::new(1.0, t.separator)).corner_radius(4.0).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let cur = d.values.get(key).and_then(Json::as_str).unwrap_or("").to_string();
            // Column by column, as Excel fills them.
            let rows = options.len().div_ceil(2);
            egui::Grid::new(("paste_special", key)).num_columns(2).min_col_width(200.0).spacing(vec2(16.0, 4.0)).show(ui, |ui| {
                for r in 0..rows {
                    for c in 0..2 {
                        if let Some((value, text)) = options.get(c * rows + r) {
                            if ui.radio(cur == *value, lang.tr(text)).clicked() {
                                d.set_value(key, json!(value));
                            }
                        } else {
                            ui.label("");
                        }
                    }
                    ui.end_row();
                }
            });
        });
    }
    ui.add_space(8.0);
    // In the same columns as the options above.
    egui::Frame::new().inner_margin(egui::Margin::symmetric(11, 0)).show(ui, |ui| {
        egui::Grid::new("paste_special_checks").num_columns(2).min_col_width(200.0).spacing(vec2(16.0, 4.0)).show(ui, |ui| {
            for (key, label) in [("skipBlanks", "Skip blanks"), ("transpose", "Transpose (E)")] {
                let mut b = d.values.get(key).and_then(Json::as_bool).unwrap_or(false);
                if ui.checkbox(&mut b, lang.tr(label)).changed() {
                    d.values.insert(key.into(), json!(b));
                }
            }
            ui.end_row();
        });
    });
    ui.add_space(8.0);
    ui.separator();
    ui.horizontal(|ui| {
        // Excel's Paste Link pastes references to the copied cells straight away.
        if ui.button(lang.tr("Paste Link")).on_hover_text(lang.tr("Paste formulas that refer to the copied cells")).clicked() || link_now {
            d.values.insert("what".into(), json!("all"));
            d.values.insert("operation".into(), json!("none"));
            d.values.insert("link".into(), json!(true));
            *confirm = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let ok = ui.add(egui::Button::new(egui::RichText::new(format!("   {}   ", lang.tr("OK"))).color(t.on_accent)).fill(t.accent));
            if ok.clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                *confirm = true;
            }
            if ui.button(format!(" {} ", lang.tr("Cancel"))).clicked() {
                *open = false;
            }
        });
    });
}

/// Set by the Paste Link access key for the next frame of the dialog, which then pastes.
const PASTE_LINK_NOW: &str = "pasteLinkNow";

/// What one of Paste Special's access keys does: choose an option of a group, or flip a box.
#[derive(Clone, Copy)]
enum Mnemonic {
    Set(&'static str, &'static str),
    Toggle(&'static str),
    /// The Paste Link button: pastes at once.
    PasteLink,
}

/// Excel's access keys in Paste Special (#1482): the Paste choices, the operations, the two check
/// boxes and the Paste Link button, each the letter Excel underlines.
fn mnemonic_action(key: Key) -> Option<(char, Mnemonic)> {
    use Mnemonic::{Set, Toggle};
    Some(match key {
        Key::A => ('a', Set("what", "all")),
        Key::F => ('f', Set("what", "formulas")),
        Key::V => ('v', Set("what", "values")),
        Key::T => ('t', Set("what", "formats")),
        Key::C => ('c', Set("what", "comments")),
        Key::N => ('n', Set("what", "validation")),
        Key::X => ('x', Set("what", "allExceptBorders")),
        Key::W => ('w', Set("what", "columnWidths")),
        Key::R => ('r', Set("what", "formulasAndNumberFormats")),
        Key::U => ('u', Set("what", "valuesAndNumberFormats")),
        Key::O => ('o', Set("operation", "none")),
        Key::D => ('d', Set("operation", "add")),
        Key::S => ('s', Set("operation", "subtract")),
        Key::M => ('m', Set("operation", "multiply")),
        Key::I => ('i', Set("operation", "divide")),
        Key::B => ('b', Toggle("skipBlanks")),
        Key::E => ('e', Toggle("transpose")),
        Key::L => ('l', Mnemonic::PasteLink),
        _ => return None,
    })
}

/// Paste Special's legacy mnemonics select options; Enter still performs the paste.
pub(super) fn paste_special_shortcuts(d: &mut Dialog, ctx: &egui::Context) {
    // The access keys belong to the cell choices; the format list has none.
    if ctx.text_edit_focused() || !d.fields.iter().any(|f| matches!(f, Field::Choice { key: "operation", .. })) {
        return;
    }
    let right_alt = ctx.input(|i| {
        i.key_down(Key::AltRight)
            || i.events.iter().any(|event| {
                matches!(event, egui::Event::Key { key: Key::AltRight, .. })
                    || matches!(event, egui::Event::Key { physical_key: Some(Key::AltRight), .. })
            })
    });
    let mac = ctx.os() == egui::os::OperatingSystem::Mac;
    let allowed = |m: egui::Modifiers| !m.ctrl && !m.command && !m.mac_cmd && !(m.alt && (mac || right_alt));
    let mnemonic = |key| mnemonic_action(key).map(|(letter, _)| letter);
    let mut text_to_consume = Vec::new();
    for event in ctx.input(|i| i.events.clone()) {
        let egui::Event::Key { key, pressed: true, repeat, modifiers, .. } = event else { continue };
        if !allowed(modifiers) {
            continue;
        }
        let Some(letter) = mnemonic(key) else { continue };
        text_to_consume.push(letter);
        if repeat {
            continue;
        }
        match mnemonic_action(key).map(|(_, action)| action) {
            Some(Mnemonic::Set(field, value)) => {
                d.values.insert(field.into(), json!(value));
            }
            Some(Mnemonic::Toggle(field)) => {
                let on = d.values.get(field).and_then(Json::as_bool).unwrap_or(false);
                d.values.insert(field.into(), json!(!on));
            }
            Some(Mnemonic::PasteLink) => {
                d.values.insert(PASTE_LINK_NOW.into(), json!(true));
            }
            None => {}
        }
    }
    // Browsers can deliver Text before or after Key. Act only on Key, then remove
    // its matching text so one physical press cannot toggle Transpose twice.
    ctx.input_mut(|i| {
        i.events.retain(|event| match event {
            egui::Event::Key { key, modifiers, .. } => !(allowed(*modifiers) && mnemonic(*key).is_some()),
            egui::Event::Text(text) if text.len() == 1 => {
                let letter = text.chars().next().unwrap_or_default().to_ascii_lowercase();
                if let Some(index) = text_to_consume.iter().position(|&c| c == letter) {
                    text_to_consume.remove(index);
                    false
                } else {
                    true
                }
            }
            _ => true,
        });
    });
}
