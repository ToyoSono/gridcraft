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

fn drawing_xml(bytes: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut drawing = String::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        if f.name().is_ok_and(|n| n.contains("drawings/drawing")) {
            use std::io::Read as _;
            f.read_to_string(&mut drawing).unwrap();
        }
    }
    drawing
}

/// Toyohide's figure (2026-12-30): two stacked boxes, one elbow looping
/// from the upper box's left side around to the lower box's right side,
/// one from the lower box's left side up into the upper box's bottom.
/// Excel drew both ending in empty space because the connector frame was
/// the route's bounding box (preset corners away from the glued sites)
/// with a 180-degree rotation; the frame must be endpoint-to-endpoint,
/// with adj ratios outside 0..100000 for the parts of the route outside
/// that box.
#[test]
fn loop_around_connectors_frame_endpoint_to_endpoint_for_excel() {
    let mut wb = Workbook::new();
    let sh = std::sync::Arc::make_mut(&mut wb.sheets[0]);
    sh.shapes.push(shape(5, "rect", "C2", "Upper"));
    sh.shapes.push(shape(6, "rect", "C10", "Lower"));
    let mut left = shape(8, "", "C4", "");
    left.kind = ShapeKind::Connector;
    left.format.connector = Some(Connector {
        kind: ConnectorKind::Elbow,
        start: Some(Glue { id: 5, idx: 1 }),
        end: Some(Glue { id: 6, idx: 3 }),
        head_end: ArrowHead::Triangle,
        ..Default::default()
    });
    sh.shapes.push(left);
    let mut right = shape(9, "", "C4", "");
    right.kind = ShapeKind::Connector;
    right.format.connector = Some(Connector {
        kind: ConnectorKind::Elbow,
        start: Some(Glue { id: 6, idx: 1 }),
        end: Some(Glue { id: 5, idx: 2 }),
        head_end: ArrowHead::Triangle,
        ..Default::default()
    });
    sh.shapes.push(right);
    sh.sync_connectors();
    // Upper box (128,20,120,60), lower (128,180,120,60): the routes loop
    // out to x=110 and x=266, outside the endpoint boxes.
    assert_eq!(
        sh.connector_route(&sh.shapes[2]).unwrap(),
        vec![(128.0, 50.0), (110.0, 50.0), (110.0, 130.0), (266.0, 130.0), (266.0, 210.0), (248.0, 210.0)]
    );
    assert_eq!(sh.connector_route(&sh.shapes[3]).unwrap(), vec![(128.0, 210.0), (110.0, 210.0), (110.0, 98.0), (188.0, 98.0), (188.0, 80.0)]);

    let bytes = write_xlsx(&wb).unwrap();
    let drawing = drawing_xml(&bytes);
    // Glue names the shapes' written cNvPr ids (model id + 1) at the
    // DrawingML sites (0 top, 1 left, 2 bottom, 3 right).
    assert!(drawing.contains("<a:stCxn id=\"6\" idx=\"1\"/>"), "{drawing}");
    assert!(drawing.contains("<a:endCxn id=\"7\" idx=\"3\"/>"), "{drawing}");
    assert!(drawing.contains("<a:stCxn id=\"7\" idx=\"1\"/>"), "{drawing}");
    assert!(drawing.contains("<a:endCxn id=\"6\" idx=\"2\"/>"), "{drawing}");
    // No 180-degree rotation: direction is flips plus adj outside the box.
    assert!(!drawing.contains("rot=\"10800000\""), "{drawing}");
    // Left loop: frame (128,50)-(248,210), bends at x=110, y=130, x=266.
    assert!(drawing.contains("bentConnector5"), "{drawing}");
    assert!(drawing.contains("<a:off x=\"1219200\" y=\"476250\"/>"), "{drawing}");
    assert!(drawing.contains("<a:ext cx=\"1143000\" cy=\"1524000\"/>"), "{drawing}");
    assert!(drawing.contains("name=\"adj1\" fmla=\"val -15000\""), "{drawing}");
    assert!(drawing.contains("name=\"adj2\" fmla=\"val 50000\""), "{drawing}");
    assert!(drawing.contains("name=\"adj3\" fmla=\"val 115000\""), "{drawing}");
    // Right connector: frame (128,80)-(188,210) flipped vertically, bend
    // column at x=110 and bend row at y=98.
    assert!(drawing.contains("bentConnector4"), "{drawing}");
    assert!(drawing.contains("flipV=\"1\""), "{drawing}");
    assert!(drawing.contains("<a:off x=\"1219200\" y=\"762000\"/>"), "{drawing}");
    assert!(drawing.contains("<a:ext cx=\"571500\" cy=\"1238250\"/>"), "{drawing}");
    assert!(drawing.contains("name=\"adj1\" fmla=\"val -30000\""), "{drawing}");
    assert!(drawing.contains("name=\"adj2\" fmla=\"val 86154\""), "{drawing}");
    assert!(drawing.contains("<a:tailEnd type=\"triangle\"/>"), "{drawing}");

    // Reopening in GridCraft keeps the loop routes and the glue.
    let (wb2, _) = read_xlsx(&bytes).unwrap();
    let sh = &wb2.sheets[0];
    let left = sh.shapes.iter().find(|s| s.format.connector.as_ref().is_some_and(|c| c.end == Some(Glue { id: 6, idx: 3 }))).unwrap();
    let route = sh.connector_route(left).unwrap();
    assert_eq!(route.first(), Some(&(128.0, 50.0)), "{route:?}");
    assert_eq!(route.last(), Some(&(248.0, 210.0)), "{route:?}");
    assert!(route.iter().any(|q| (q.0 - 110.0).abs() < 1.0 && (q.1 - 130.0).abs() < 1.0), "loop bend kept: {route:?}");
    assert!(route.iter().any(|q| (q.0 - 266.0).abs() < 1.0 && (q.1 - 130.0).abs() < 1.0), "loop bend kept: {route:?}");
    let right = sh.shapes.iter().find(|s| s.format.connector.as_ref().is_some_and(|c| c.end == Some(Glue { id: 5, idx: 2 }))).unwrap();
    let route = sh.connector_route(right).unwrap();
    assert_eq!(route.first(), Some(&(128.0, 210.0)), "{route:?}");
    assert_eq!(route.last(), Some(&(188.0, 80.0)), "{route:?}");
    assert!(route.iter().any(|q| (q.0 - 110.0).abs() < 1.0), "loop bend kept: {route:?}");
}

/// A vertical-first elbow (bottom site to top site, ends level in x)
/// writes a quarter turn with swapped extents, as Excel stores it, not a
/// horizontal preset stretched over the route box.
#[test]
fn vertical_elbow_writes_quarter_turn() {
    let mut wb = Workbook::new();
    let sh = std::sync::Arc::make_mut(&mut wb.sheets[0]);
    sh.shapes.push(shape(5, "rect", "C2", "Upper"));
    sh.shapes.push(shape(6, "rect", "C10", "Lower"));
    let mut conn = shape(8, "", "C4", "");
    conn.kind = ShapeKind::Connector;
    conn.format.connector = Some(Connector {
        kind: ConnectorKind::Elbow,
        start: Some(Glue { id: 5, idx: 2 }),
        end: Some(Glue { id: 6, idx: 0 }),
        head_end: ArrowHead::Triangle,
        ..Default::default()
    });
    sh.shapes.push(conn);
    sh.sync_connectors();

    let bytes = write_xlsx(&wb).unwrap();
    let drawing = drawing_xml(&bytes);
    assert!(drawing.contains("bentConnector3"), "{drawing}");
    assert!(drawing.contains("rot=\"5400000\""), "90-degree turn: {drawing}");
    assert!(drawing.contains("<a:stCxn id=\"6\" idx=\"2\"/>"), "{drawing}");
    assert!(drawing.contains("<a:endCxn id=\"7\" idx=\"0\"/>"), "{drawing}");

    let (wb2, _) = read_xlsx(&bytes).unwrap();
    let sh = &wb2.sheets[0];
    let conn = sh.shapes.iter().find(|s| s.is_connector()).unwrap();
    let (p1, p2) = sh.connector_endpoints(conn).unwrap();
    assert_eq!(p1, sh.site_pos(5, 2).unwrap());
    assert_eq!(p2, sh.site_pos(6, 0).unwrap());
}

/// Glue-faithful export (policy A): a hexagon vertex site and a curved
/// connector keep their site indices, a funnel (no sites) gets no glue
/// written, and a one-bend elbow is bentConnector3 with adj1 (Excel repairs Connector2).
#[test]
fn hexagon_vertex_curved_and_funnel_glue_export() {
    let mut wb = Workbook::new();
    let sh = std::sync::Arc::make_mut(&mut wb.sheets[0]);
    sh.shapes.push(shape(5, "hexagon", "B2", ""));
    sh.shapes.push(shape(6, "rect", "B8", ""));
    sh.shapes.push(shape(7, "funnel", "E2", ""));
    let mut conn = shape(8, "", "B4", "");
    conn.kind = ShapeKind::Connector;
    conn.format.connector = Some(Connector {
        kind: ConnectorKind::Elbow,
        // Hexagon site 4 is the top-left vertex, not a bounding-box corner.
        start: Some(Glue { id: 5, idx: 4 }),
        end: Some(Glue { id: 6, idx: 0 }),
        head_end: ArrowHead::Triangle,
        ..Default::default()
    });
    sh.shapes.push(conn);
    let mut curved = shape(9, "", "B4", "");
    curved.kind = ShapeKind::Connector;
    curved.format.connector = Some(Connector {
        kind: ConnectorKind::Curved,
        start: Some(Glue { id: 6, idx: 3 }),
        end: Some(Glue { id: 5, idx: 3 }),
        head_end: ArrowHead::Triangle,
        waypoints: vec![(420.0, 170.0), (420.0, 50.0)],
        ..Default::default()
    });
    sh.shapes.push(curved);
    let mut funnel_conn = shape(10, "", "B4", "");
    funnel_conn.kind = ShapeKind::Connector;
    funnel_conn.format.connector = Some(Connector {
        kind: ConnectorKind::Straight,
        start: Some(Glue { id: 7, idx: 0 }),
        end: Some(Glue { id: 6, idx: 0 }),
        head_end: ArrowHead::Triangle,
        start_pt: Some((400.0, 50.0)),
        ..Default::default()
    });
    sh.shapes.push(funnel_conn);
    sh.sync_connectors();
    // The hexagon endpoint sits on the vertex (adj 0.25 of the width in).
    let hex = sh.shapes.iter().find(|s| s.id == 8).unwrap();
    let (p1, _) = sh.connector_endpoints(hex).unwrap();
    assert_eq!(p1, sh.site_pos(5, 4).unwrap());
    let (hx, _, hw, _) = sh.anchor_box(&sh.shapes[0].anchor);
    assert!((p1.0 - (hx + hw * 0.25)).abs() < 0.01, "{p1:?}");

    let bytes = write_xlsx(&wb).unwrap();
    let drawing = drawing_xml(&bytes);
    assert!(drawing.contains("<a:stCxn id=\"6\" idx=\"4\"/>"), "hexagon vertex glue: {drawing}");
    assert!(drawing.contains("curvedConnector"), "{drawing}");
    assert!(drawing.contains("<a:endCxn id=\"6\" idx=\"3\"/>"), "curved end glue: {drawing}");
    assert!(!drawing.contains("<a:stCxn id=\"8\""), "no glue to the funnel: {drawing}");

    let (wb2, _) = read_xlsx(&bytes).unwrap();
    let sh = &wb2.sheets[0];
    let hex = sh
        .shapes
        .iter()
        .find(|s| s.format.connector.as_ref().is_some_and(|c| c.start == Some(Glue { id: 5, idx: 4 })))
        .expect("hexagon glue read back");
    let (p1, _) = sh.connector_endpoints(hex).unwrap();
    assert_eq!(p1, sh.site_pos(5, 4).unwrap());
    let curved = sh.shapes.iter().find(|s| s.format.connector.as_ref().is_some_and(|c| c.kind == ConnectorKind::Curved)).expect("curved read back");
    assert_eq!(curved.format.connector.as_ref().unwrap().end, Some(Glue { id: 5, idx: 3 }));
    assert!(
        sh.connector_skeleton(curved).unwrap().len() - 1 <= 5,
        "skeleton {:?} waypoints {:?}",
        sh.connector_skeleton(curved),
        curved.format.connector.as_ref().unwrap().waypoints
    );
}

/// ECMA-376 site order: hexagon idx 1 is the right-bottom vertex and is
/// written as-is; an out-of-range idx (e.g. 7, from a file saved before
/// the spec order was adopted) is omitted instead of written, so Excel
/// does not repair the drawing and the end stays at its free position.
#[test]
fn hexagon_spec_idx_written_and_out_of_range_idx_omitted() {
    let mut wb = Workbook::new();
    let sh = std::sync::Arc::make_mut(&mut wb.sheets[0]);
    sh.shapes.push(shape(5, "hexagon", "B2", ""));
    sh.shapes.push(shape(6, "rect", "B8", ""));
    for (id, idx) in [(8, 1u8), (9, 7u8)] {
        let mut conn = shape(id, "", "B4", "");
        conn.kind = ShapeKind::Connector;
        conn.format.connector = Some(Connector {
            kind: ConnectorKind::Straight,
            start: Some(Glue { id: 5, idx }),
            end: Some(Glue { id: 6, idx: 0 }),
            head_end: ArrowHead::Triangle,
            start_pt: Some((400.0, 50.0)),
            ..Default::default()
        });
        sh.shapes.push(conn);
    }
    sh.sync_connectors();
    let drawing = drawing_xml(&write_xlsx(&wb).unwrap());
    assert!(drawing.contains("<a:stCxn id=\"6\" idx=\"1\"/>"), "{drawing}");
    assert!(!drawing.contains("idx=\"7\""), "out-of-range idx omitted: {drawing}");
}

#[test]
fn one_bend_elbow_writes_bent_connector3_with_adj() {
    let mut wb = Workbook::new();
    let sh = std::sync::Arc::make_mut(&mut wb.sheets[0]);
    sh.shapes.push(shape(5, "rect", "C2", "Upper"));
    let mut lower = shape(6, "rect", "C10", "Lower");
    lower.anchor.dx = 120.0;
    sh.shapes.push(lower);
    let mut conn = shape(8, "", "C4", "");
    conn.kind = ShapeKind::Connector;
    conn.format.connector = Some(Connector {
        kind: ConnectorKind::Elbow,
        start: Some(Glue { id: 5, idx: 3 }),
        end: Some(Glue { id: 6, idx: 0 }),
        head_end: ArrowHead::Triangle,
        ..Default::default()
    });
    sh.shapes.push(conn);
    sh.sync_connectors();
    assert_eq!(sh.connector_route(&sh.shapes[2]).unwrap().len(), 3, "one bend");

    let bytes = write_xlsx(&wb).unwrap();
    let drawing = drawing_xml(&bytes);
    assert!(drawing.contains("bentConnector3"), "{drawing}");
    assert!(!drawing.contains("bentConnector2"), "{drawing}");
    assert!(drawing.contains("name=\"adj1\" fmla=\"val 100000\""), "{drawing}");

    let (wb2, _) = read_xlsx(&bytes).unwrap();
    let sh = &wb2.sheets[0];
    let conn = sh.shapes.iter().find(|s| s.is_connector()).unwrap();
    let (p1, p2) = sh.connector_endpoints(conn).unwrap();
    assert_eq!(p1, sh.site_pos(5, 3).unwrap());
    assert_eq!(p2, sh.site_pos(6, 0).unwrap());
}

/// Toyohide's figure (2027-01-01): a connector reattached to a shape
/// created after it precedes its glue target in model order. Excel
/// repairs such a drawing (dropping the connector and everything
/// after it), so the writer must emit the target before the connector.
#[test]
fn connector_glue_target_written_before_connector() {
    let mut wb = Workbook::new();
    let sh = std::sync::Arc::make_mut(&mut wb.sheets[0]);
    sh.shapes.push(shape(1, "hexagon", "B7", ""));
    let mut conn = shape(3, "", "B4", "");
    conn.kind = ShapeKind::Connector;
    conn.format.connector = Some(Connector {
        kind: ConnectorKind::Elbow,
        start: Some(Glue { id: 1, idx: 3 }),
        end: Some(Glue { id: 6, idx: 4 }),
        head_end: ArrowHead::Arrow,
        ..Default::default()
    });
    sh.shapes.push(conn);
    sh.shapes.push(shape(6, "parallelogram", "E12", ""));
    sh.sync_connectors();

    let bytes = write_xlsx(&wb).unwrap();
    let drawing = drawing_xml(&bytes);
    let target = drawing.find("parallelogram").expect("target written");
    let glue = drawing.find("<a:endCxn id=\"7\" idx=\"4\"/>").expect("glue written");
    assert!(target < glue, "glue target precedes connector: {drawing}");

    let (wb2, _) = read_xlsx(&bytes).unwrap();
    let conn = wb2.sheets[0].shapes.iter().find(|s| s.is_connector()).expect("connector read back");
    assert_eq!(conn.format.connector.as_ref().unwrap().end, Some(Glue { id: 6, idx: 4 }));
}
