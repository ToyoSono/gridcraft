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
