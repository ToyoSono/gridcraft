use gridcraft_engine::Session;
use gridcraft_model::ChartAxis;
use serde_json::json;

fn column() -> (Session, u64) {
    let mut session = Session::new();
    session.new_workbook();
    session.execute("range.setValues", json!({"range": "A1", "values": [["Q", "Sales"], ["Q1", 10], ["Q2", 30], ["Q3", 20]]})).unwrap();
    let chart = session.execute("insert.chart", json!({"range": "A1:B4", "type": "column"})).unwrap()["chart"].as_u64().unwrap();
    (session, chart)
}

fn y_axis(session: &Session) -> ChartAxis {
    session.doc().unwrap().wb.sheet(0).unwrap().charts[0].y_axis
}

#[test]
fn chart_set_axis_bounds_units_log_reverse_and_auto() {
    let (mut session, id) = column();
    session.execute("chart.set", json!({"chart": id, "yAxis": {"min": 0, "max": 50, "majorUnit": 10, "minorUnit": 5, "reverse": true}})).unwrap();
    assert_eq!(
        y_axis(&session),
        ChartAxis { min: Some(0.0), max: Some(50.0), major_unit: Some(10.0), minor_unit: Some(5.0), log: false, reverse: true }
    );
    // A partial edit keeps the rest; null returns one setting to Auto.
    session.execute("chart.set", json!({"chart": id, "yAxis": {"max": null}})).unwrap();
    assert_eq!(y_axis(&session).max, None);
    assert_eq!(y_axis(&session).min, Some(0.0));
    // One undo step per command.
    session.execute("edit.undo", json!({})).unwrap();
    assert_eq!(y_axis(&session).max, Some(50.0));
    // Resetting the whole axis is one command too.
    session.execute("chart.set", json!({"chart": id, "yAxis": null})).unwrap();
    assert_eq!(y_axis(&session), ChartAxis::default());
    // Category reverse is allowed; category bounds are not.
    session.execute("chart.set", json!({"chart": id, "xAxis": {"reverse": true}})).unwrap();
    assert!(session.doc().unwrap().wb.sheet(0).unwrap().charts[0].x_axis.reverse);
    assert!(session.execute("chart.set", json!({"chart": id, "xAxis": {"min": 0}})).is_err());
}

#[test]
fn chart_set_refuses_invalid_axis_combinations_atomically() {
    let (mut session, id) = column();
    for bad in [
        json!({"min": 50, "max": 50}),
        json!({"min": 60, "max": 50}),
        json!({"majorUnit": 0}),
        json!({"minorUnit": -1}),
        json!({"log": true, "min": 0}),
        json!({"log": true, "max": -10}),
        json!({"min": "0"}),
        json!({"bogus": 1}),
    ] {
        let before = session.doc().unwrap().wb.sheet(0).unwrap().charts[0].clone();
        // Even alongside a valid change in the same command, nothing changes.
        assert!(session.execute("chart.set", json!({"chart": id, "title": "Changed", "yAxis": bad})).is_err(), "{bad}");
        assert_eq!(session.doc().unwrap().wb.sheet(0).unwrap().charts[0], before);
    }
    // A minimum fixed earlier makes a later maximum below it invalid as a combination.
    session.execute("chart.set", json!({"chart": id, "yAxis": {"min": 40}})).unwrap();
    assert!(session.execute("chart.set", json!({"chart": id, "yAxis": {"max": 30}})).is_err());
    assert_eq!(y_axis(&session).max, None);
}
