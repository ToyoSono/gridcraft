//! Curve Fit dialog and the Format Chart pane's Trendlines & Fit section.

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_engine::model::{ObjKind, ObjRef};
use serde_json::json;

#[test]
fn curve_fit_dialog_fits_the_selected_columns() {
    let mut session = Session::new();
    session.new_workbook();
    let rows: Vec<_> = (0..11).map(|i| json!([i as f64, 10.0 * (-0.5 * i as f64).exp() + 2.0])).collect();
    session.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
    session.execute("selection.set", json!({"range": "A1:B11"})).unwrap();
    let mut h = crate::support::harness(session, 4);
    h.state_mut().open_dialog("curveFit", json!({}));
    h.run_steps(4);
    // The two-column selection prefilled the ranges; OK runs the fit.
    h.get_by_label("   OK   ").click();
    h.run_steps(4);
    assert!(h.state().dialog.is_none(), "dialog stayed open: {:?}", h.state().message);
    let sh = h.state().session.active().unwrap().wb.active().unwrap();
    // Results land two columns right of the y range (D), a in E2.
    match sh.value(CellRef::parse("E2").unwrap()) {
        Value::Number(v) => assert!((v - 10.0).abs() < 0.1, "a = {v}"),
        other => panic!("E2 holds {other:?}"),
    }
}

#[test]
fn trendlines_section_writes_coefficients_to_cells() {
    let mut session = Session::new();
    session.new_workbook();
    let mut rows = vec![json!(["x", "y"])];
    for i in 0..11 {
        rows.push(json!([i as f64, 2.0 * i as f64 + 1.0]));
    }
    session.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
    let id = session.execute("insert.chart", json!({"range": "A1:B12", "type": "scatter", "at": "D3"})).unwrap()["chart"].as_u64().unwrap() as u32;
    session.execute("selection.set", json!({"cell": "H1"})).unwrap();
    let mut h = crate::support::harness(session, 4);
    h.state_mut().selected_objects = vec![ObjRef::new(ObjKind::Chart, id)];
    h.state_mut().grid.pane = Some("formatChart".into());
    h.run_steps(2);
    h.get_by_role_and_label(Role::DisclosureTriangle, "Trendlines & Fit").click();
    h.run_steps(2);
    h.get_by_label("Linear").click();
    h.run_steps(2);
    h.get_by_label("Write coefficients to cells").click();
    h.run_steps(2);
    let sh = h.state().session.active().unwrap().wb.active().unwrap();
    // Anchor defaulted to the active cell H1: slope in I2, intercept in I3.
    match (sh.value(CellRef::parse("I2").unwrap()), sh.value(CellRef::parse("I3").unwrap())) {
        (Value::Number(slope), Value::Number(intercept)) => {
            assert!((slope - 2.0).abs() < 1e-9, "slope {slope}");
            assert!((intercept - 1.0).abs() < 1e-9, "intercept {intercept}");
        }
        other => panic!("coefficients not written: {other:?}"),
    }
}
