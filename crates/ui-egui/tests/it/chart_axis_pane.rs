use egui::{Event, Key, accesskit::Role};
use egui_kittest::kittest::Queryable;
use gridcraft_engine::Session;
use gridcraft_engine::model::{ChartAxis, ObjKind, ObjRef};
use serde_json::json;

#[test]
fn format_chart_axes_section_edits_the_value_axis() {
    let mut session = Session::new();
    session.new_workbook();
    session.execute("range.setValues", json!({"range": "A1", "values": [["Q", "Sales"], ["Q1", 10], ["Q2", 30], ["Q3", 20]]})).unwrap();
    let id = session.execute("insert.chart", json!({"range": "A1:B4", "type": "column", "at": "D3"})).unwrap()["chart"].as_u64().unwrap() as u32;
    let mut h = crate::support::harness(session, 4);
    h.state_mut().selected_objects = vec![ObjRef::new(ObjKind::Chart, id)];
    h.state_mut().grid.pane = Some("formatChart".into());
    h.run_steps(2);
    h.get_by_role_and_label(Role::DisclosureTriangle, "Axes").click();
    h.run_steps(2);
    let y_axis = |h: &crate::common::Harness| h.state().session.active().unwrap().wb.active().unwrap().charts[0].y_axis;
    assert_eq!(y_axis(&h), ChartAxis::default());

    // Uncheck the Minimum's Auto (the first Auto in the pane), type a bound and commit it.
    h.get_all_by_label("Auto").next().unwrap().click();
    h.run_steps(2);
    let minimum = h.get_by_label("Minimum").rect();
    let field = h
        .get_all_by_role(Role::TextInput)
        .map(|n| n.rect())
        .filter(|r| r.left() > minimum.left() && (r.center().y - minimum.center().y).abs() < 10.0)
        .min_by(|a, b| a.left().total_cmp(&b.left()))
        .unwrap();
    h.input_mut().events.push(Event::PointerMoved(field.center()));
    h.run_steps(1);
    h.get_all_by_role(Role::TextInput).find(|n| n.rect() == field).unwrap().click();
    h.run_steps(2);
    for c in "5".chars() {
        h.input_mut().events.push(Event::Text(c.to_string()));
        h.run_steps(2);
    }
    h.key_press(Key::Enter);
    h.run_steps(2);
    assert_eq!(y_axis(&h).min, Some(5.0));

    h.get_by_label("Values in reverse order").click();
    h.run_steps(2);
    assert!(y_axis(&h).reverse);
    // Reset returns the whole axis to Auto in one step.
    h.get_by_label("Reset axis to Auto").click();
    h.run_steps(2);
    assert_eq!(y_axis(&h), ChartAxis::default());
}
