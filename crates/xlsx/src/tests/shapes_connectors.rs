//! Preset shapes and glued connectors survive an XLSX round trip as
//! `a:prstGeom` / `xdr:cxnSp` with `a:stCxn`/`a:endCxn`.

use gridcraft_core::CellRef;
use gridcraft_model::{Anchor, ArrowHead, Color, Connector, ConnectorKind, Glue, Shape, ShapeFormat, ShapeKind, Workbook};

use crate::{read_xlsx, write_xlsx};

fn shape(id: u32, preset: &str, cell: &str, text: &str) -> Shape {
    Shape {
        id,
        kind: ShapeKind::Rectangle,
        anchor: Anchor { cell: CellRef::parse(cell).unwrap(), dx: 0.0, dy: 0.0, width: 120.0, height: 60.0, ..Default::default() },
        fill: Color::Rgb(0x4472C4),
        line: Color::Rgb(0x000000),
        text: text.into(),
        format: ShapeFormat { preset: preset.into(), ..Default::default() },
        rotation: 0.0,
        math: Default::default(),
    }
}

#[test]
fn preset_shapes_and_glued_elbow_connector_round_trip() {
    let mut wb = Workbook::new();
    let sh = std::sync::Arc::make_mut(&mut wb.sheets[0]);
    sh.shapes.push(shape(5, "flowChartProcess", "B2", "Start"));
    sh.shapes.push(shape(6, "flowChartDecision", "B8", "OK?"));
    sh.shapes.push(shape(7, "star5", "E2", ""));
    let mut conn = shape(8, "", "B4", "");
    conn.kind = ShapeKind::Connector;
    conn.format.connector = Some(Connector {
        kind: ConnectorKind::Elbow,
        start: Some(Glue { id: 5, idx: 2 }),
        end: Some(Glue { id: 6, idx: 0 }),
        flip_h: false,
        flip_v: false,
        head_start: ArrowHead::None,
        head_end: ArrowHead::Triangle,
        bend: None,
        ..Default::default()
    });
    conn.format.dash = "dash".into();
    sh.shapes.push(conn);
    sh.sync_connectors();

    let bytes = write_xlsx(&wb).unwrap();
    // The drawing part really carries cxnSp + glue for Excel.
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
    let mut drawing = String::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        if f.name().is_ok_and(|n| n.contains("drawings/drawing")) {
            use std::io::Read as _;
            f.read_to_string(&mut drawing).unwrap();
        }
    }
    assert!(drawing.contains("cxnSp"), "{drawing}");
    assert!(drawing.contains("stCxn"), "{drawing}");
    assert!(drawing.contains("bentConnector3"), "{drawing}");
    assert!(drawing.contains("flowChartDecision"), "{drawing}");

    let (wb2, _) = read_xlsx(&bytes).unwrap();
    let sh = &wb2.sheets[0];
    let presets: Vec<&str> = sh.shapes.iter().map(|s| s.format.preset.as_str()).collect();
    assert!(presets.contains(&"flowChartProcess"), "{presets:?}");
    assert!(presets.contains(&"flowChartDecision"), "{presets:?}");
    assert!(presets.contains(&"star5"), "{presets:?}");
    let conn = sh.shapes.iter().find(|s| s.is_connector()).expect("connector read back");
    let c = conn.format.connector.as_ref().unwrap();
    assert_eq!(c.kind, ConnectorKind::Elbow);
    assert_eq!(c.head_end, ArrowHead::Triangle);
    assert_eq!(conn.format.dash, "dash");
    // Glue points at the shapes read back (ids preserved by the writer).
    assert_eq!(c.start, Some(Glue { id: 5, idx: 2 }));
    assert_eq!(c.end, Some(Glue { id: 6, idx: 0 }));
    let (p1, p2) = sh.connector_endpoints(conn).unwrap();
    assert_eq!(p1, sh.site_pos(5, 2).unwrap());
    assert_eq!(p2, sh.site_pos(6, 0).unwrap());
}

#[test]
fn loop_around_and_manual_bends_round_trip_as_bent_connector5() {
    let mut wb = Workbook::new();
    let sh = std::sync::Arc::make_mut(&mut wb.sheets[0]);
    sh.shapes.push(shape(5, "rect", "C2", "Upper"));
    sh.shapes.push(shape(6, "rect", "E10", "Lower"));
    let mut loop_conn = shape(8, "", "C4", "");
    loop_conn.kind = ShapeKind::Connector;
    loop_conn.format.connector = Some(Connector {
        kind: ConnectorKind::Elbow,
        start: Some(Glue { id: 6, idx: 2 }),
        end: Some(Glue { id: 5, idx: 0 }),
        head_end: ArrowHead::Arrow,
        ..Default::default()
    });
    sh.shapes.push(loop_conn);
    let mut manual = shape(9, "", "C4", "");
    manual.kind = ShapeKind::Connector;
    manual.format.connector = Some(Connector {
        kind: ConnectorKind::Elbow,
        start: Some(Glue { id: 5, idx: 2 }),
        end: Some(Glue { id: 6, idx: 0 }),
        head_end: ArrowHead::Arrow,
        waypoints: vec![(188.0, 150.0), (316.0, 150.0)],
        ..Default::default()
    });
    sh.shapes.push(manual);
    sh.sync_connectors();
    let route = sh.connector_route(&sh.shapes[2]).unwrap();
    assert!(route.len() >= 5, "auto route goes around: {route:?}");

    let bytes = write_xlsx(&wb).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
    let mut drawing = String::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        if f.name().is_ok_and(|n| n.contains("drawings/drawing")) {
            use std::io::Read as _;
            f.read_to_string(&mut drawing).unwrap();
        }
    }
    assert!(drawing.contains("bentConnector5"), "{drawing}");
    assert!(drawing.contains("adj3"), "{drawing}");

    let (wb2, _) = read_xlsx(&bytes).unwrap();
    let sh = &wb2.sheets[0];
    let conns: Vec<&Shape> = sh.shapes.iter().filter(|s| s.is_connector()).collect();
    assert_eq!(conns.len(), 2);
    for conn in &conns {
        let c = conn.format.connector.as_ref().unwrap();
        assert!(c.start.is_some() && c.end.is_some(), "glue preserved: {c:?}");
        let route = sh.connector_route(conn).unwrap();
        for w in route.windows(2) {
            assert!((w[0].0 - w[1].0).abs() < 0.01 || (w[0].1 - w[1].1).abs() < 0.01, "orthogonal: {route:?}");
        }
    }
    let looped = conns.iter().find(|s| s.format.connector.as_ref().unwrap().start == Some(Glue { id: 6, idx: 2 })).unwrap();
    let route = sh.connector_route(looped).unwrap();
    assert!(route.len() >= 5, "loop survives round trip: {route:?}");
    let manual = conns.iter().find(|s| s.format.connector.as_ref().unwrap().start == Some(Glue { id: 5, idx: 2 })).unwrap();
    assert!(
        !manual.format.connector.as_ref().unwrap().waypoints.is_empty(),
        "manual bends preserved: {:?} route {:?}",
        manual.format,
        sh.connector_route(manual)
    );
}
