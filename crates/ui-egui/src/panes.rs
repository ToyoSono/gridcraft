//! Right-hand task panes: Comments, Watch Window, Selection Pane, Format Chart, Format Shape/Picture.

use egui::{Color32, Ui, vec2};
use serde_json::{Value as Json, json};

use gridcraft_engine::model::{ObjKind, ObjRef};

use crate::SheetApp;
use crate::theme::{self, Tokens};

pub fn show(app: &mut SheetApp, ui: &mut Ui) {
    // The Format pane follows the selection once open (shape/picture <-> chart), but does
    // not open by itself: opening it on selection would resize the grid under the pointer
    // mid-drag. It opens from the context menu and the Shape Format ribbon tab, as in Excel.
    let formattable =
        !app.selected_objects.is_empty() && app.selected_objects.iter().all(|o| matches!(o.kind, ObjKind::Shape | ObjKind::Image | ObjKind::Group));
    if formattable && app.grid.pane.as_deref() == Some("formatChart") {
        app.grid.pane = Some("formatObject".into());
    } else if app.grid.pane.as_deref() == Some("formatObject") && app.selected_chart().is_some() {
        app.grid.pane = Some("formatChart".into());
    }
    // The Comments pane is engine state (`review.showComments`, so agents can drive it); the other
    // panes are UI state. One pane shows at a time: opening another one closes Comments.
    if app.grid.pane.as_deref() == Some("comments") {
        app.grid.pane = None;
        app.run_or_alert("review.showComments", json!({"on": true}));
    } else if app.grid.pane.is_some() && app.session.comments_pane {
        app.run_or_alert("review.showComments", json!({"on": false}));
    }
    let Some(pane) = app.grid.pane.clone().or_else(|| app.session.comments_pane.then(|| "comments".to_string())) else { return };
    let t = Tokens::get(ui.ctx());
    // Capped at half the window so a pane can never cover the sheet, whatever its content asks for.
    let max = (ui.available_width() / 2.0).max(300.0);
    let panel = egui::Panel::right("task_pane").default_size(300.0).max_size(max).resizable(true);
    panel.frame(egui::Frame::NONE.fill(t.ribbon).inner_margin(10)).show(ui, |ui| {
        ui.horizontal(|ui| {
            let title = match pane.as_str() {
                "comments" => "Comments",
                "watch" => "Watch Window",
                "selection" => "Selection",
                "formatChart" => "Format Chart Area",
                "formatObject" => {
                    if app.selected_objects.iter().all(|o| o.kind == ObjKind::Image) && !app.selected_objects.is_empty() {
                        "Format Picture"
                    } else {
                        "Format Shape"
                    }
                }
                _ => "",
            };
            ui.label(egui::RichText::new(title).font(theme::ui_bold(15.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::widgets::icon_button(ui, crate::icons::Icon::Close, t.text_dim, "Close", vec2(22.0, 22.0)).clicked() {
                    if pane == "comments" {
                        app.run_or_alert("review.showComments", json!({"on": false}));
                    }
                    app.grid.pane = None;
                }
            });
        });
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| match pane.as_str() {
            "comments" => comments(app, ui),
            "watch" => watch(app, ui),
            "selection" => selection(app, ui),
            "formatChart" => format_chart(app, ui),
            "formatObject" => format_object(app, ui),
            _ => {}
        });
    });
}

/// Lists comments and replies, links each to its cell, and runs delete/resolve/reopen/reply commands.
fn comments(app: &mut SheetApp, ui: &mut Ui) {
    let Some(d) = app.session.active() else { return };
    let Some(sh) = d.wb.active() else { return };
    let sheet_key = (d.uid, sh.uid.get());
    let list: Vec<(String, gridcraft_engine::model::Comment)> = sh.comments.iter().map(|(c, m)| (c.a1(), m.clone())).collect();
    if list.is_empty() {
        ui.label(egui::RichText::new("No comments on this sheet yet. Select a cell and choose New Comment.").italics());
    }
    let t = crate::theme::Tokens::get(ui.ctx());
    for (cell, c) in list {
        egui::Frame::NONE
            .fill(if c.resolved { t.window } else { t.menu_bg })
            .corner_radius(6.0)
            .inner_margin(8.0)
            .stroke(egui::Stroke::new(1.0, t.separator))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let mut show_thread = |ui: &mut Ui, author: &str, text: &str, replies: &[(String, String)], resolved: bool| {
                    ui.horizontal_wrapped(|ui| {
                        if ui.link(egui::RichText::new(&cell).strong()).clicked() {
                            let _ = app.run("selection.set", json!({"cell": cell}));
                            app.grid.ensure_visible = true;
                        }
                        ui.label(egui::RichText::new(author).color(t.text_dim));
                        if resolved {
                            ui.label(egui::RichText::new("Resolved").small().color(t.accent));
                        }
                    });
                    ui.label(text);
                    for (a, txt) in replies {
                        ui.label(egui::RichText::new(format!("↳ {a}: {txt}")).color(t.text));
                    }
                };
                for thread in &c.other_threads {
                    show_thread(ui, &thread.author, &thread.text, &thread.replies, thread.resolved);
                    ui.separator();
                }
                show_thread(ui, &c.author, &c.text, &c.replies, c.resolved);
                let key = egui::Id::unique(("comment_reply", sheet_key, &cell));
                let uid = c.uid.get();
                let mut draft = ui
                    .ctx()
                    .data(|m| m.get_temp::<(u64, String)>(key))
                    .filter(|(thread, _)| *thread == uid)
                    .map(|(_, text)| text)
                    .unwrap_or_default();
                // Buttons first, right to left, so the reply field gets exactly the width they leave:
                // a field sized by a guess wider than the row pushes the resizable pane wider every frame.
                ui.horizontal(|ui| {
                    // Promoting a thread changes the number of widgets above this row. Keep
                    // focus on the same controls when the card stays at the same cell.
                    let id = ui.make_persistent_id(("thread-controls", sheet_key, &cell));
                    let row = egui::UiBuilder::new().scope_id(id).layout(egui::Layout::right_to_left(egui::Align::Center));
                    ui.scope_builder(row, |ui| {
                        let delete = ui.small_button("Delete").clicked();
                        if ui.small_button(if c.resolved { "Reopen" } else { "Resolve" }).clicked() {
                            app.run_or_alert("review.resolveComment", json!({"cell": cell, "resolved": !c.resolved}));
                        }
                        let send = ui.small_button("Send").clicked();
                        let r = ui.add(egui::TextEdit::singleline(&mut draft).hint_text("Reply…").desired_width(ui.available_width()));
                        if delete {
                            match app.run("review.deleteComment", json!({"cell": cell, "primaryOnly": true})) {
                                // An earlier thread may now be primary at the same cell.
                                Ok(_) => draft.clear(),
                                Err(error) => app.alert(error),
                            }
                        } else if (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) || send) && !draft.is_empty() {
                            app.run_or_alert("review.replyComment", json!({"cell": cell, "text": draft}));
                            draft.clear();
                        }
                    });
                });
                ui.ctx().data_mut(|m| {
                    if draft.is_empty() {
                        m.remove::<(u64, String)>(key);
                    } else {
                        m.insert_temp(key, (uid, draft));
                    }
                });
            });
        ui.add_space(6.0);
    }
}

/// Adds the active cell, lists watch values and formulas, and removes watched entries.
fn watch(app: &mut SheetApp, ui: &mut Ui) {
    if ui.button("Add Watch (active cell)").clicked()
        && let Some(d) = app.session.active()
        && let Some(sh) = d.wb.active()
    {
        let r = format!("{}!{}", gridcraft_engine::formula::quote_sheet(&sh.name), d.selection.active.a1());
        let _ = app.session.run("formulas.watchWindow", json!({"add": r}));
    }
    let list = app.session.run("formulas.watchWindow", json!({})).unwrap_or(Json::Null);
    egui::Grid::new("watch_grid").striped(true).num_columns(4).show(ui, |ui| {
        ui.strong("Cell");
        ui.strong("Value");
        ui.strong("Formula");
        ui.label("");
        ui.end_row();
        for w in list.as_array().cloned().unwrap_or_default() {
            let cell = w["cell"].as_str().unwrap_or("").to_string();
            ui.label(&cell);
            ui.label(w["value"].as_str().unwrap_or(""));
            ui.label(w["formula"].as_str().unwrap_or(""));
            if crate::widgets::icon_button(ui, crate::icons::Icon::Close, Tokens::get(ui.ctx()).text_dim, "Delete", vec2(18.0, 18.0)).clicked() {
                let _ = app.session.run("formulas.watchWindow", json!({"remove": cell}));
            }
            ui.end_row();
        }
    });
}

/// Lists the sheet's objects and dispatches select, bring-forward, send-backward and delete.
fn selection(app: &mut SheetApp, ui: &mut Ui) {
    let list = app.session.run("arrange.selectionPane", json!({})).unwrap_or(Json::Null);
    let items = list.as_array().cloned().unwrap_or_default();
    if items.is_empty() {
        ui.label(egui::RichText::new("There are no shapes, pictures or charts on this sheet.").italics());
    }
    for it in items.iter().rev() {
        let kind = it["kind"].as_str().unwrap_or("").to_string();
        let id = it["id"].as_u64().unwrap_or(0) as u32;
        let obj = ObjKind::parse(&kind).map(|k| ObjRef::new(k, id));
        ui.horizontal(|ui| {
            let sel = obj.is_some_and(|o| app.is_object_selected(o));
            if ui.selectable_label(sel, it["name"].as_str().unwrap_or("")).clicked()
                && let Some(o) = obj
            {
                // Shift+click adds to or removes from the selection, as on the sheet.
                if ui.input(|i| i.modifiers.shift) {
                    app.toggle_object_selection(o);
                } else {
                    app.selected_objects = vec![o];
                }
            }
            if ui.small_button("▲").on_hover_text("Bring Forward").clicked() {
                app.run_or_alert("arrange.bringForward", json!({"kind": kind, "id": id}));
            }
            if ui.small_button("▼").on_hover_text("Send Backward").clicked() {
                app.run_or_alert("arrange.sendBackward", json!({"kind": kind, "id": id}));
            }
            if crate::widgets::icon_button(ui, crate::icons::Icon::Close, Tokens::get(ui.ctx()).text_dim, "Delete", vec2(18.0, 18.0)).clicked() {
                app.run_or_alert("object.delete", json!({"kind": kind, "id": id}));
            }
        });
    }
}

/// Draws the chart format pane: title, type, legend, elements/axis titles, series colors, palettes/layouts and size.
fn format_chart(app: &mut SheetApp, ui: &mut Ui) {
    let Some(id) = app.selected_chart() else {
        ui.label(egui::RichText::new("Select a chart to format it.").italics());
        return;
    };
    let Some(chart) = app.session.active().and_then(|d| d.wb.active().and_then(|s| s.charts.iter().find(|c| c.id == id).cloned())) else {
        ui.label("The chart no longer exists.");
        return;
    };
    let theme = app.session.active().map(|d| d.wb.theme.clone()).unwrap_or_default();
    let lang = crate::i18n::current(ui.ctx());
    ui.collapsing("Chart Title", |ui| {
        let field = egui::Id::unique(("gridcraft.chart_title", id));
        if let Some(title) = crate::widgets::committed_text(ui, field, chart.title.as_deref().unwrap_or(""), None) {
            app.run_or_alert("chart.set", json!({"chart": id, "title": title}));
        }
    });
    ui.collapsing("Chart Type", |ui| {
        ui.horizontal_wrapped(|ui| {
            for (l, k, s) in [
                ("Column", "column", ""),
                ("Stacked Column", "column", "stacked"),
                ("100% Stacked Column", "column", "stacked100"),
                ("Bar", "bar", ""),
                ("Stacked Bar", "bar", "stacked"),
                ("100% Stacked Bar", "bar", "stacked100"),
                ("Line", "line", "markers"),
                ("Stacked Line", "line", "stacked"),
                ("100% Stacked Line", "line", "stacked100"),
                ("100% Stacked Line with Markers", "line", "stacked100Markers"),
                ("Area", "area", ""),
                ("Stacked Area", "area", "stacked"),
                ("100% Stacked Area", "area", "stacked100"),
                ("Pie", "pie", ""),
                ("Doughnut", "doughnut", ""),
                ("Scatter", "scatter", ""),
                ("Radar", "radar", ""),
                ("Pareto", "pareto", ""),
            ] {
                let cur = chart.kind == gridcraft_engine::cmd::insert::chart_kind(k, s);
                if ui.selectable_label(cur, l).clicked() {
                    app.run_or_alert("chart.set", json!({"chart": id, "type": k, "subtype": s}));
                }
            }
        });
        if matches!(chart.kind, gridcraft_chart::ChartKind::Pie | gridcraft_chart::ChartKind::Doughnut) {
            let draft = egui::Id::unique(("gridcraft.chart_first_slice_draft", id));
            let current = u32::from(chart.first_slice_angle);
            if let Some(angle) = chart_slider(ui, draft, current, 0..=359, lang.tr("First slice angle")) {
                app.run_or_alert("chart.set", json!({"chart": id, "firstSliceAngle": angle}));
            }
        }
        if chart.kind == gridcraft_chart::ChartKind::Doughnut {
            let draft = egui::Id::unique(("gridcraft.chart_hole_size_draft", id));
            let current = u32::from(chart.hole_size);
            if let Some(hole) = chart_slider(ui, draft, current, 10..=90, lang.tr("Doughnut hole size")) {
                app.run_or_alert("chart.set", json!({"chart": id, "holeSize": hole}));
            }
        }
    });
    ui.collapsing("Legend", |ui| {
        ui.horizontal(|ui| {
            for (l, v) in [("None", "none"), ("Bottom", "bottom"), ("Top", "top"), ("Left", "left"), ("Right", "right")] {
                let cur = format!("{:?}", chart.legend).eq_ignore_ascii_case(v);
                if ui.selectable_label(cur, l).clicked() {
                    app.run_or_alert("chart.set", json!({"chart": id, "legend": v}));
                }
            }
        });
    });
    ui.collapsing("Elements", |ui| {
        let mut dl = chart.data_labels;
        if ui.checkbox(&mut dl, "Data Labels").changed() {
            app.run_or_alert("chart.set", json!({"chart": id, "dataLabels": dl}));
        }
        let mut gl = chart.gridlines;
        if ui.checkbox(&mut gl, "Gridlines").changed() {
            app.run_or_alert("chart.set", json!({"chart": id, "gridlines": gl}));
        }
        ui.horizontal(|ui| {
            ui.label("Horizontal axis title:");
            let field = egui::Id::unique(("gridcraft.chart_x_title", id));
            if let Some(xt) = crate::widgets::committed_text(ui, field, chart.x_title.as_deref().unwrap_or(""), None) {
                app.run_or_alert("chart.set", json!({"chart": id, "xTitle": if xt.is_empty() { Json::Null } else { json!(xt) }}));
            }
        });
        ui.horizontal(|ui| {
            ui.label("Vertical axis title:");
            let field = egui::Id::unique(("gridcraft.chart_y_title", id));
            if let Some(yt) = crate::widgets::committed_text(ui, field, chart.y_title.as_deref().unwrap_or(""), None) {
                app.run_or_alert("chart.set", json!({"chart": id, "yTitle": if yt.is_empty() { Json::Null } else { json!(yt) }}));
            }
        });
    });
    ui.collapsing("Axes", |ui| {
        use gridcraft_chart::ChartKind as K;
        let secondary = chart.series.iter().any(|s| s.secondary);
        // (title, command key, settings, is a value axis)
        let axes: Vec<(&str, &str, gridcraft_chart::ChartAxis, bool)> = match chart.kind {
            K::Pie | K::Doughnut | K::Treemap | K::Sunburst | K::Funnel => Vec::new(),
            K::Scatter | K::ScatterLines | K::Bubble => {
                vec![("Horizontal (value) axis", "xAxis", chart.x_axis, true), ("Vertical (value) axis", "yAxis", chart.y_axis, true)]
            }
            K::BarClustered | K::BarStacked | K::BarStacked100 => {
                vec![("Horizontal (value) axis", "yAxis", chart.y_axis, true), ("Vertical (category) axis", "xAxis", chart.x_axis, false)]
            }
            K::Histogram | K::Pareto | K::Waterfall | K::BoxWhisker | K::Stock | K::Radar => {
                vec![("Vertical (value) axis", "yAxis", chart.y_axis, true)]
            }
            _ => {
                let mut v = vec![("Vertical (value) axis", "yAxis", chart.y_axis, true)];
                if secondary {
                    v.push(("Secondary vertical (value) axis", "y2Axis", chart.y2_axis, true));
                }
                v.push(("Horizontal (category) axis", "xAxis", chart.x_axis, false));
                v
            }
        };
        if axes.is_empty() {
            ui.label("This chart type has no axis to format.");
        }
        if matches!(chart.kind, K::ColumnStacked100 | K::BarStacked100 | K::LineStacked100 | K::LineStacked100Markers | K::AreaStacked100) {
            ui.label("A 100% stacked axis is fixed at 0–100%; only reversing it applies.");
        }
        for (title, key, axis, value) in axes {
            axis_editor(app, ui, id, title, key, axis, value);
        }
    });
    ui.collapsing("Data Table", |ui| {
        let supported = chart.supports_data_table();
        let mut on = chart.data_table.is_some();
        if ui.add_enabled(supported, egui::Checkbox::new(&mut on, "Show Data Table")).changed() {
            app.run_or_alert("chart.set", json!({"chart": id, "dataTable": on}));
        }
        if !supported {
            ui.label("Available for column, bar, line, area and compatible combo charts.");
        }
        if let Some(table) = &chart.data_table {
            for (label, key, mut value) in [
                ("Show Legend Keys", "dataTableKeys", table.show_keys),
                ("Horizontal Borders", "dataTableHorizontalBorder", table.horizontal_border),
                ("Vertical Borders", "dataTableVerticalBorder", table.vertical_border),
                ("Outline", "dataTableOutline", table.outline),
            ] {
                if ui.checkbox(&mut value, label).changed() {
                    app.run_or_alert("chart.set", json!({"chart": id, key: value}));
                }
            }
        }
    });
    ui.collapsing("Series", |ui| {
        let data = app.session.active().map(|d| gridcraft_chart::resolve(&d.wb, d.wb.active_sheet(), &chart));
        for (i, s) in chart.series.iter().enumerate() {
            let name = data.as_ref().and_then(|d| d.series.get(i)).map(|x| x.name.clone()).unwrap_or_else(|| format!("Series {}", i + 1));
            let col =
                data.as_ref().and_then(|d| d.series.get(i)).map(|x| Color32::from_rgb(x.color[0], x.color[1], x.color[2])).unwrap_or(Color32::GRAY);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), egui::Sense::hover());
                ui.painter().rect_filled(r, 2.0, col);
                ui.label(&name);
                ui.label(egui::RichText::new(&s.values).small().color(crate::theme::Tokens::get(ui.ctx()).text_dim));
                ui.menu_button("Fill…", |ui| {
                    if let Some(c) = crate::widgets::color_palette_fixed(ui, &theme.colors, "Automatic") {
                        app.run_or_alert(
                            "chart.formatSelection",
                            json!({"chart": id, "series": i, "color": if c == "none" { Json::Null } else { json!(c) }}),
                        );
                        ui.close();
                    }
                });
            });
        }
    });
    ui.collapsing("Trendlines & Fit", |ui| {
        trendlines_and_fit(app, ui, id, &chart);
    });
    ui.collapsing("Colors & Layout", |ui| {
        ui.horizontal_wrapped(|ui| {
            for p in ["colorful", "monochrome", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6"] {
                if ui.button(p).clicked() {
                    app.run_or_alert("chart.changeColors", json!({"chart": id, "palette": p}));
                }
            }
        });
        ui.horizontal(|ui| {
            for n in 1..=6 {
                if ui.button(format!("Layout {n}")).clicked() {
                    app.run_or_alert("chart.quickLayout", json!({"chart": id, "layout": n}));
                }
            }
        });
    });
    ui.collapsing("Size", |ui| {
        // Keep the value being typed or dragged between frames; reloading it from the chart every frame threw the edit away.
        let draft = egui::Id::unique(("gridcraft.chart_size_draft", id));
        let current = (chart.anchor.width, chart.anchor.height);
        let (mut w, mut h) = ui.data_mut(|d| d.get_temp::<(f32, f32)>(draft)).unwrap_or(current);
        // A file can make a chart larger than the 4,000 points a field otherwise reaches. The
        // range keeps such a size, so the field shows it instead of clamping it to 4,000.
        let range = |v: f32| 40.0..=v.max(4000.0);
        let a = ui.add(egui::DragValue::new(&mut w).prefix("Width ").range(range(current.0)));
        let b = ui.add(egui::DragValue::new(&mut h).prefix("Height ").range(range(current.1)));
        if a.drag_stopped() || a.lost_focus() || b.drag_stopped() || b.lost_focus() {
            ui.data_mut(|d| d.remove::<(f32, f32)>(draft));
            if !crate::framework::escape_pressed(ui.ctx()) {
                // Only an edited dimension is sent: the other keeps what the chart has, however
                // large a file made it.
                let mut params = serde_json::Map::new();
                params.insert("chart".into(), json!(id));
                if w != current.0 {
                    params.insert("width".into(), json!(w));
                }
                if h != current.1 {
                    params.insert("height".into(), json!(h));
                }
                if params.len() > 1 {
                    app.run_or_alert("chart.set", Json::Object(params));
                }
            }
        } else if a.dragged() || a.has_focus() || b.dragged() || b.has_focus() {
            ui.data_mut(|d| d.insert_temp(draft, (w, h)));
        } else {
            ui.data_mut(|d| d.remove::<(f32, f32)>(draft));
        }
    });
}

/// The Format Chart pane's Trendlines & Fit section: add a trendline to a series, write a
/// trendline's coefficients (and equation and R²) to cells, or open Curve Fit with this
/// chart as the overlay target. Every action runs an engine command, so the automation
/// interface can do the same (`chart.addElement`, `chart.trendlineCoefficients`,
/// `data.curveFit`).
fn trendlines_and_fit(app: &mut SheetApp, ui: &mut Ui, id: u32, chart: &gridcraft_chart::Chart) {
    use gridcraft_chart::TrendlineKind as K;
    if chart.series.is_empty() {
        ui.label("This chart has no series to fit.");
        return;
    }
    // Draft choices kept between frames, per chart.
    let draft = egui::Id::unique(("gridcraft.chart_trendline_draft", id));
    #[derive(Clone)]
    struct Draft {
        series: usize,
        order: u32,
        period: u32,
        equation: bool,
        r_squared: bool,
        at: String,
    }
    let active = app.session.active().map(|d| d.selection.active.a1()).unwrap_or_else(|| "B20".into());
    let mut d =
        ui.data_mut(|m| m.get_temp::<Draft>(draft)).unwrap_or(Draft { series: 0, order: 2, period: 2, equation: true, r_squared: true, at: active });
    d.series = d.series.min(chart.series.len() - 1);
    ui.horizontal_wrapped(|ui| {
        ui.label("Series:");
        for i in 0..chart.series.len() {
            if ui.selectable_label(d.series == i, format!("{}", i + 1)).clicked() {
                d.series = i;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.checkbox(&mut d.equation, "Display Equation");
        ui.checkbox(&mut d.r_squared, "Display R²");
    });
    ui.label("Add trendline:");
    ui.horizontal_wrapped(|ui| {
        for (label, kind) in [
            ("Linear", "linear"),
            ("Exponential", "exponential"),
            ("Logarithmic", "logarithmic"),
            ("Power", "power"),
            ("Polynomial", "polynomial"),
            ("Moving Average", "movingAverage"),
        ] {
            if ui.button(label).clicked() {
                app.run_or_alert(
                    "chart.addElement",
                    json!({"chart": id, "element": "trendline", "series": d.series, "type": kind, "order": d.order, "period": d.period,
                           "displayEquation": d.equation, "displayRSquared": d.r_squared}),
                );
            }
        }
    });
    ui.horizontal(|ui| {
        ui.add(egui::DragValue::new(&mut d.order).prefix("Polynomial order ").range(2..=6));
        ui.add(egui::DragValue::new(&mut d.period).prefix("Moving average period ").range(2..=255));
    });
    let trendlines = chart.series.get(d.series).map(|s| s.trendlines.clone()).unwrap_or_default();
    if trendlines.is_empty() {
        ui.label("No trendline on this series yet.");
    } else {
        ui.horizontal(|ui| {
            ui.label("Write coefficients at:");
            ui.add(egui::TextEdit::singleline(&mut d.at).desired_width(70.0));
        });
        for (i, t) in trendlines.iter().enumerate() {
            let label = match t.kind {
                K::Linear => "Linear".to_string(),
                K::Exponential => "Exponential".into(),
                K::Logarithmic => "Logarithmic".into(),
                K::Polynomial(o) => format!("Polynomial (order {o})"),
                K::Power => "Power".into(),
                K::MovingAverage(p) => format!("Moving Average ({p})"),
            };
            ui.horizontal(|ui| {
                ui.label(&label);
                let moving = matches!(t.kind, K::MovingAverage(_));
                if ui.add_enabled(!moving, egui::Button::new("Write coefficients to cells")).clicked() {
                    app.run_or_alert("chart.trendlineCoefficients", json!({"chart": id, "series": d.series, "trendline": i, "at": d.at}));
                }
                if moving {
                    ui.label("(no coefficients)");
                }
            });
        }
        if ui.button("Remove trendlines from this series").clicked() {
            app.run_or_alert("chart.addElement", json!({"chart": id, "element": "trendline", "series": d.series, "on": false}));
        }
    }
    ui.separator();
    if ui.button("Curve Fit… (arbitrary function)").clicked() {
        app.open_dialog("curveFit", json!({"chart": id, "overlay": true}));
    }
    ui.label("Fits y = f(x) by least squares and can overlay the fitted curve on this chart (scatter only).");
    ui.data_mut(|m| m.insert_temp(draft, d));
}

/// One axis of the Format Chart pane's Axes section: bounds and units (each with an Auto
/// checkbox; empty is Auto), logarithmic scale and reverse order. Every edit runs `chart.set`
/// with just that setting, so an invalid combination is refused with its reason and the chart
/// is unchanged. A category axis (`value` false) offers reverse order only.
fn axis_editor(app: &mut SheetApp, ui: &mut Ui, id: u32, title: &str, key: &str, axis: gridcraft_chart::ChartAxis, value: bool) {
    ui.strong(title);
    let send = |app: &mut SheetApp, field: &str, v: Json| {
        let mut axis = serde_json::Map::new();
        axis.insert(field.into(), v);
        let mut params = serde_json::Map::new();
        params.insert("chart".into(), json!(id));
        params.insert(key.into(), Json::Object(axis));
        app.run_or_alert("chart.set", Json::Object(params));
    };
    if value {
        for (label, field, current) in [
            ("Minimum", "min", axis.min),
            ("Maximum", "max", axis.max),
            ("Major unit", "majorUnit", axis.major_unit),
            ("Minor unit", "minorUnit", axis.minor_unit),
        ] {
            ui.horizontal(|ui| {
                ui.label(label);
                // Unchecking Auto enables the empty field for typing; nothing is sent until a
                // number is committed (leaving it empty returns to Auto).
                let manual_id = egui::Id::unique(("gridcraft.axis_manual", id, key, field));
                let manual = ui.data_mut(|d| d.get_temp::<bool>(manual_id)).unwrap_or(false);
                let mut auto = current.is_none() && !manual;
                if ui.checkbox(&mut auto, "Auto").changed() {
                    if auto {
                        ui.data_mut(|d| d.remove::<bool>(manual_id));
                        if current.is_some() {
                            send(app, field, Json::Null);
                        }
                    } else {
                        ui.data_mut(|d| d.insert_temp(manual_id, true));
                    }
                }
                let field_id = egui::Id::unique(("gridcraft.axis_value", id, key, field));
                let text = current.map(|v| format!("{v}")).unwrap_or_default();
                let committed = ui.add_enabled_ui(!auto, |ui| crate::widgets::committed_text(ui, field_id, &text, Some(90.0))).inner;
                if let Some(text) = committed {
                    ui.data_mut(|d| d.remove::<bool>(manual_id));
                    let text = text.trim();
                    if text.is_empty() {
                        if current.is_some() {
                            send(app, field, Json::Null);
                        }
                    } else {
                        match text.parse::<f64>() {
                            Ok(v) if v.is_finite() => send(app, field, json!(v)),
                            _ => app.alert("Enter a number, or leave the field empty for Auto.".into()),
                        }
                    }
                }
            });
        }
        let mut log = axis.log;
        if ui.checkbox(&mut log, "Logarithmic scale (base 10)").changed() {
            send(app, "log", json!(log));
        }
        if axis.log {
            ui.label(egui::RichText::new("Units are the multiplier between ticks, such as 10.").small());
        }
    }
    let mut reverse = axis.reverse;
    let reverse_label = if value { "Values in reverse order" } else { "Categories in reverse order" };
    if ui.checkbox(&mut reverse, reverse_label).changed() {
        send(app, "reverse", json!(reverse));
    }
    if !axis.is_default() && ui.small_button("Reset axis to Auto").clicked() {
        let mut params = serde_json::Map::new();
        params.insert("chart".into(), json!(id));
        params.insert(key.into(), Json::Null);
        app.run_or_alert("chart.set", Json::Object(params));
    }
    ui.add_space(4.0);
}

/// A chart slider that keeps the value being dragged in a per-chart draft and submits it once
/// through `chart.set` when the interaction ends, like the Size controls. Escape cancels, and a
/// value the chart already has is not sent again.
fn chart_slider(ui: &mut Ui, draft: egui::Id, value: u32, range: std::ops::RangeInclusive<u32>, label: &str) -> Option<u32> {
    let mut current = ui.data_mut(|d| d.get_temp::<u32>(draft)).unwrap_or(value);
    let r = ui.add(egui::Slider::new(&mut current, range).text(label));
    if r.drag_stopped() || r.clicked() || r.lost_focus() {
        ui.data_mut(|d| d.remove::<u32>(draft));
        if crate::framework::escape_pressed(ui.ctx()) || current == value { None } else { Some(current) }
    } else if r.dragged() || r.has_focus() {
        ui.data_mut(|d| d.insert_temp(draft, current));
        None
    } else {
        ui.data_mut(|d| d.remove::<u32>(draft));
        None
    }
}

/// Points (the model's unit, 96 per inch) to centimetres, as Excel's Format pane shows size.
fn pt_to_cm(pt: f64) -> f64 {
    pt * 2.54 / 96.0
}
fn cm_to_pt(cm: f64) -> f64 {
    cm * 96.0 / 2.54
}

/// A numeric pane field that keeps the value being typed or dragged in a draft and returns
/// the committed value once, when the interaction ends. Escape cancels; an unchanged value
/// returns `None`. A mixed multi-selection shows `current` as the first object's value and
/// marks the label, so typing replaces every object's value.
fn pane_number(ui: &mut Ui, id: egui::Id, label: &str, current: f64, range: std::ops::RangeInclusive<f64>, suffix: &str) -> Option<f64> {
    let mut value = ui.data_mut(|d| d.get_temp::<f64>(id)).unwrap_or(current);
    let r = ui.add(egui::DragValue::new(&mut value).prefix(format!("{label} ")).suffix(suffix).speed(0.05).range(range).max_decimals(2));
    if r.drag_stopped() || r.lost_focus() {
        ui.data_mut(|d| d.remove::<f64>(id));
        if crate::framework::escape_pressed(ui.ctx()) || (value - current).abs() < 1e-9 { None } else { Some(value) }
    } else if r.dragged() || r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, value));
        None
    } else {
        ui.data_mut(|d| d.remove::<f64>(id));
        None
    }
}

/// A colour row of the Format pane: a swatch menu (the shared palette) plus the current
/// colour's hex, or the no-colour state. Returns the palette's answer: a hex colour or
/// `"none"`.
fn pane_color(ui: &mut Ui, label: &str, current: Option<Color32>, none_label: &str, theme_colors: &[u32; 12]) -> Option<String> {
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.label(label);
        let (r, _) = ui.allocate_exact_size(vec2(18.0, 14.0), egui::Sense::hover());
        match current {
            Some(c) => {
                ui.painter().rect_filled(r, 2.0, c);
            }
            None => {
                ui.painter().rect_stroke(r, 2.0, egui::Stroke::new(1.0, Color32::GRAY), egui::StrokeKind::Inside);
                ui.painter().line_segment([r.left_bottom(), r.right_top()], egui::Stroke::new(1.0, Color32::RED));
            }
        }
        ui.menu_button("Choose…", |ui| {
            if let Some(c) = crate::widgets::color_palette_fixed(ui, theme_colors, none_label) {
                picked = Some(c);
                ui.close();
            }
        });
    });
    picked
}

/// The Format pane for shapes and pictures: name, size and position, fill and line (a
/// picture's border), shape text formatting and picture alt text. Every edit runs
/// `object.format` on the whole selection as one undo step; a property the selection
/// disagrees on shows the first object's value and editing it sets every object.
fn format_object(app: &mut SheetApp, ui: &mut Ui) {
    use gridcraft_engine::model::{Color, ShapeKind, ShapeTextAlign, ShapeTextAnchor};
    let refs: Vec<ObjRef> =
        app.selected_objects.iter().copied().filter(|o| matches!(o.kind, ObjKind::Shape | ObjKind::Image | ObjKind::Group)).collect();
    let single_group: Option<ObjRef> = if refs.len() == 1 && refs[0].kind == ObjKind::Group { Some(refs[0]) } else { None };
    if refs.is_empty() {
        ui.label(egui::RichText::new("Select a shape or picture to format it.").italics());
        return;
    }
    let Some((shapes, images, theme, sheet)) = app.session.active().and_then(|d| {
        let sh = d.wb.active()?;
        // A group's descendants carry its fill/line/font; its own anchor and
        // name are the group's (size/position/name below).
        let desc: Vec<ObjRef> = refs.iter().flat_map(|o| if o.kind == ObjKind::Group { sh.group_descendants(*o) } else { vec![*o] }).collect();
        let shapes: Vec<_> =
            desc.iter().filter(|o| o.kind == ObjKind::Shape).filter_map(|o| sh.shapes.iter().find(|v| v.id == o.id).cloned()).collect();
        let images: Vec<_> =
            desc.iter().filter(|o| o.kind == ObjKind::Image).filter_map(|o| sh.images.iter().find(|v| v.id == o.id).cloned()).collect();
        Some((shapes, images, d.wb.theme.clone(), sh.clone()))
    }) else {
        ui.label("The object no longer exists.");
        return;
    };
    if shapes.is_empty() && images.is_empty() {
        ui.label("The object no longer exists.");
        return;
    }
    let objects = app.selected_objects_json();
    let key: Vec<(u8, u32)> = refs.iter().map(|o| (o.kind as u8, o.id)).collect();
    let run = |app: &mut SheetApp, mut params: serde_json::Map<String, Json>| {
        params.insert("objects".into(), objects.clone());
        app.run_or_alert("object.format", Json::Object(params));
    };
    let one = |k: &str, v: Json| {
        let mut m = serde_json::Map::new();
        m.insert(k.into(), v);
        m
    };
    let anchors: Vec<_> = match single_group.and_then(|g| sheet.object_anchor(g)) {
        Some(a) => vec![a],
        None => shapes.iter().map(|v| v.anchor).chain(images.iter().map(|v| v.anchor)).collect(),
    };
    let mixed = |vals: &[f64]| vals.iter().any(|v| (v - vals[0]).abs() > 0.01);
    if refs.len() > 1 {
        ui.label(format!("{} objects selected. Editing a property sets it on all of them.", refs.len()));
    }
    // Name (one object: several would all take the same name).
    if refs.len() == 1 {
        egui::CollapsingHeader::new("Name").default_open(true).show(ui, |ui| {
            let (current, hint) = if let Some(g) = single_group.and_then(|g| sheet.groups.iter().find(|v| v.id == g.id)) {
                (g.name.clone(), format!("Group {}", g.id))
            } else if let Some(sp) = shapes.first() {
                (sp.format.name.clone(), format!("{:?} {}", sp.kind, sp.id))
            } else {
                (images[0].name.clone(), format!("Picture {}", images[0].id))
            };
            let field = egui::Id::unique(("gridcraft.format_name", &key));
            if let Some(name) = crate::widgets::committed_text(ui, field, &current, None)
                && name.trim() != current
            {
                run(app, one("name", json!(name)));
            }
            ui.label(egui::RichText::new(format!("Empty shows the default name ({hint}).")).small());
        });
    }
    egui::CollapsingHeader::new("Size & Position").default_open(true).show(ui, |ui| {
        let widths: Vec<f64> = anchors.iter().map(|a| f64::from(a.width)).collect();
        let heights: Vec<f64> = anchors.iter().map(|a| f64::from(a.height)).collect();
        let lock_id = egui::Id::unique(("gridcraft.format_lock_aspect", &key));
        let mut lock = ui.data_mut(|d| d.get_temp::<bool>(lock_id)).unwrap_or(!images.is_empty() && shapes.is_empty());
        if ui.checkbox(&mut lock, "Lock aspect ratio").changed() {
            ui.data_mut(|d| d.insert_temp(lock_id, lock));
        }
        let wlabel = if mixed(&widths) { "Width (mixed)" } else { "Width" };
        if let Some(cm) = pane_number(ui, egui::Id::unique(("gridcraft.format_w", &key)), wlabel, pt_to_cm(widths[0]), 0.01..=265.0, " cm") {
            let w = cm_to_pt(cm);
            let mut m = one("width", json!(w));
            if lock && widths[0] > 0.0 {
                m.insert("height".into(), json!(heights[0] * w / widths[0]));
            }
            run(app, m);
        }
        let hlabel = if mixed(&heights) { "Height (mixed)" } else { "Height" };
        if let Some(cm) = pane_number(ui, egui::Id::unique(("gridcraft.format_h", &key)), hlabel, pt_to_cm(heights[0]), 0.0..=265.0, " cm") {
            let h = cm_to_pt(cm);
            let mut m = one("height", json!(h));
            if lock && heights[0] > 0.0 {
                m.insert("width".into(), json!(widths[0] * h / heights[0]));
            }
            run(app, m);
        }
        if refs.len() == 1 {
            let a = anchors[0];
            let x: f64 = (0..a.cell.col).map(|c| f64::from(sheet.col_width(c))).sum::<f64>() + f64::from(a.dx);
            let y: f64 = (0..a.cell.row).map(|r| f64::from(sheet.row_height(r))).sum::<f64>() + f64::from(a.dy);
            if let Some(cm) = pane_number(ui, egui::Id::unique(("gridcraft.format_x", &key)), "Horizontal position", pt_to_cm(x), 0.0..=2650.0, " cm")
            {
                run(app, one("x", json!(cm_to_pt(cm))));
            }
            if let Some(cm) = pane_number(ui, egui::Id::unique(("gridcraft.format_y", &key)), "Vertical position", pt_to_cm(y), 0.0..=2650.0, " cm") {
                run(app, one("y", json!(cm_to_pt(cm))));
            }
        }
        if !shapes.is_empty() && images.is_empty() && shapes.iter().all(|sp| sp.kind != ShapeKind::Ink) {
            let rots: Vec<f64> = shapes.iter().map(|sp| f64::from(sp.rotation)).collect();
            let label = if mixed(&rots) { "Rotation (mixed)" } else { "Rotation" };
            if let Some(deg) = pane_number(ui, egui::Id::unique(("gridcraft.format_rot", &key)), label, rots[0], 0.0..=359.0, "°") {
                run(app, one("rotation", json!(deg)));
            }
        }
        if !images.is_empty() && shapes.is_empty() && ui.button("Reset size").clicked() {
            run(app, one("resetSize", json!(true)));
        }
    });
    if !shapes.is_empty() && images.is_empty() {
        egui::CollapsingHeader::new("Fill & Line").default_open(true).show(ui, |ui| {
            let fill = shapes[0].fill.resolve(&theme).filter(|_| !shapes[0].format.no_fill).map(theme::color32);
            if let Some(c) = pane_color(ui, "Fill", fill, "No Fill", &theme.colors) {
                run(app, one("fill", json!(c)));
            }
            let line =
                if shapes[0].format.no_line { None } else { Some(shapes[0].line.resolve(&theme).map(theme::color32).unwrap_or(Color32::DARK_GRAY)) };
            if let Some(c) = pane_color(ui, "Line", line, "No Line", &theme.colors) {
                run(app, one("line", json!(c)));
            }
            let w = shapes[0].format.line_width_pt.unwrap_or(0.75);
            if let Some(v) = pane_number(ui, egui::Id::unique(("gridcraft.format_line_w", &key)), "Line width", w, 0.0..=100.0, " pt") {
                run(app, one("lineWidthPt", json!(v)));
            }
        });
    }
    if !shapes.is_empty() && images.is_empty() {
        let conn = shapes[0].format.connector.clone();
        egui::CollapsingHeader::new(if conn.is_some() { "Connector" } else { "Line Style" }).default_open(true).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Dash");
                for (label, v) in [("Solid", "solid"), ("Dash", "dash"), ("Dot", "dot"), ("Dash-dot", "dashDot"), ("Long dash", "lgDash")] {
                    let cur = shapes[0].format.dash == v || (v == "solid" && shapes[0].format.dash.is_empty());
                    if ui.selectable_label(cur, label).clicked() {
                        run(app, one("dash", json!(v)));
                    }
                }
            });
            if let Some(c) = &conn {
                ui.horizontal(|ui| {
                    ui.label("Type");
                    for (label, v) in [("Straight", "straight"), ("Elbow", "elbow"), ("Curved", "curved")] {
                        if ui.selectable_label(c.kind.name() == v, label).clicked() {
                            run(app, one("connectorType", json!(v)));
                        }
                    }
                });
                for (label, key, cur) in [("Start arrowhead", "headStart", c.head_start), ("End arrowhead", "headEnd", c.head_end)] {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        for (l, v) in [
                            ("None", "none"),
                            ("Arrow", "arrow"),
                            ("Triangle", "triangle"),
                            ("Diamond", "diamond"),
                            ("Circle", "oval"),
                            ("Stealth", "stealth"),
                        ] {
                            if ui.selectable_label(cur.name() == v, l).clicked() {
                                run(app, one(key, json!(v)));
                            }
                        }
                    });
                }
                let glued = |g: Option<gridcraft_engine::model::Glue>| match g {
                    Some(g) => format!("glued to shape {} site {}", g.id, g.idx),
                    None => "free".to_string(),
                };
                ui.label(format!("Start: {} · End: {}", glued(c.start), glued(c.end)));
                ui.label("Drag an endpoint on the sheet to reattach or detach it.");
                ui.label("Drag a segment to move it and add bends; drag a bend point to move it, double-click it to remove it.");
                if ui.button("Reset route").clicked() {
                    run(app, one("resetRoute", json!(true)));
                }
            }
        });
    }
    if !images.is_empty() && shapes.is_empty() {
        egui::CollapsingHeader::new("Border").default_open(true).show(ui, |ui| {
            let border = images[0].line.map(|c| c.resolve(&theme).map(theme::color32).unwrap_or(Color32::BLACK));
            if let Some(c) = pane_color(ui, "Border", border, "No Border", &theme.colors) {
                run(app, one("line", json!(c)));
            }
            let w = images[0].line_width_pt.unwrap_or(0.75);
            if let Some(v) = pane_number(ui, egui::Id::unique(("gridcraft.format_border_w", &key)), "Border width", w, 0.0..=100.0, " pt") {
                run(app, one("lineWidthPt", json!(v)));
            }
        });
        if refs.len() == 1 {
            egui::CollapsingHeader::new("Alt Text").default_open(true).show(ui, |ui| {
                let field = egui::Id::unique(("gridcraft.format_alt", &key));
                if let Some(alt) = crate::widgets::committed_text(ui, field, &images[0].alt, None)
                    && alt != images[0].alt
                {
                    run(app, one("alt", json!(alt)));
                }
            });
        }
    }
    let text_shapes: Vec<_> = shapes.iter().filter(|sp| sp.kind.holds_text()).collect();
    if !text_shapes.is_empty() && images.is_empty() && text_shapes.len() == shapes.len() {
        egui::CollapsingHeader::new("Text").default_open(true).show(ui, |ui| {
            let f = &text_shapes[0].format;
            ui.horizontal(|ui| {
                ui.label("Font");
                let field = egui::Id::unique(("gridcraft.format_font", &key));
                if let Some(font) = crate::widgets::committed_text(ui, field, f.font.as_deref().unwrap_or(""), Some(140.0))
                    && font.trim() != f.font.as_deref().unwrap_or("")
                {
                    run(app, one("font", json!(font)));
                }
            });
            let size = f64::from(f.font_size.unwrap_or(11.0));
            if let Some(v) = pane_number(ui, egui::Id::unique(("gridcraft.format_font_size", &key)), "Font size", size, 1.0..=400.0, " pt") {
                run(app, one("fontSize", json!(v)));
            }
            ui.horizontal(|ui| {
                let mut bold = f.bold;
                if ui.checkbox(&mut bold, "Bold").changed() {
                    run(app, one("bold", json!(bold)));
                }
                let mut italic = f.italic;
                if ui.checkbox(&mut italic, "Italic").changed() {
                    run(app, one("italic", json!(italic)));
                }
            });
            let tc = f.text_color.and_then(|c: Color| c.resolve(&theme)).map(theme::color32);
            if let Some(c) = pane_color(ui, "Text colour", tc, "Automatic", &theme.colors) {
                // The palette's "none" is Automatic here: no stored text colour.
                run(app, one("textColor", if c == "none" { Json::Null } else { json!(c) }));
            }
            ui.horizontal(|ui| {
                ui.label("Align");
                for (label, v, cur) in [
                    ("Left", "left", f.align == Some(ShapeTextAlign::Left)),
                    ("Center", "center", f.align == Some(ShapeTextAlign::Center)),
                    ("Right", "right", f.align == Some(ShapeTextAlign::Right)),
                ] {
                    if ui.selectable_label(cur, label).clicked() {
                        run(app, one("align", json!(v)));
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Vertical");
                for (label, v, cur) in [
                    ("Top", "top", f.anchor == Some(ShapeTextAnchor::Top)),
                    ("Middle", "middle", f.anchor == Some(ShapeTextAnchor::Middle)),
                    ("Bottom", "bottom", f.anchor == Some(ShapeTextAnchor::Bottom)),
                ] {
                    if ui.selectable_label(cur, label).clicked() {
                        run(app, one("textAnchor", json!(v)));
                    }
                }
            });
        });
    }
}
