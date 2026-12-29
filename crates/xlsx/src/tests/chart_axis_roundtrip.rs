//! Chart axis range settings (`c:scaling`, `c:majorUnit`, `c:minorUnit`) round-trip through XLSX.

use std::io::Read;
use std::sync::Arc;

use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Anchor, Chart, ChartAxis, ChartKind, LegendPos, Series, Sheet, Workbook};

use crate::{read_xlsx, write_xlsx};

fn series(values: &str, secondary: bool, kind: Option<ChartKind>) -> Series {
    Series { categories: Some("Data!$A$2:$A$4".into()), values: values.into(), secondary, kind, ..Series::default() }
}

fn chart(id: u32, kind: ChartKind, series: Vec<Series>) -> Chart {
    Chart {
        id,
        kind,
        anchor: Anchor { cell: CellRef::new(id * 16, 3), width: 480.0, height: 300.0, ..Anchor::default() },
        title: None,
        series,
        legend: LegendPos::Bottom,
        data_labels: false,
        data_table: None,
        gridlines: true,
        style: 2,
        hole_size: 75,
        first_slice_angle: 0,
        x_title: None,
        y_title: None,
        x_axis: Default::default(),
        y_axis: Default::default(),
        y2_axis: Default::default(),
        source: None,
        by_rows: false,
        pivot: None,
    }
}

fn workbook() -> Workbook {
    let mut s = Sheet::new("Data");
    for r in 1..=3u32 {
        s.set_value(CellRef::new(r, 0), Value::Number(f64::from(r)));
        s.set_value(CellRef::new(r, 1), Value::Number(f64::from(r * 10)));
        s.set_value(CellRef::new(r, 2), Value::Number(f64::from(r)));
    }
    // A combo chart: primary and secondary value axes plus reversed categories.
    let mut combo = chart(
        1,
        ChartKind::Combo,
        vec![series("Data!$B$2:$B$4", false, Some(ChartKind::ColumnClustered)), series("Data!$C$2:$C$4", true, Some(ChartKind::Line))],
    );
    combo.y_axis = ChartAxis { min: Some(0.0), max: Some(50.0), major_unit: Some(10.0), minor_unit: Some(5.0), log: false, reverse: false };
    combo.y2_axis = ChartAxis { min: Some(1.0), max: Some(1000.0), major_unit: Some(10.0), minor_unit: None, log: true, reverse: true };
    combo.x_axis = ChartAxis { reverse: true, ..Default::default() };
    s.charts.push(combo);
    // A scatter chart: value axes both ways.
    let mut scatter = chart(2, ChartKind::Scatter, vec![series("Data!$B$2:$B$4", false, None)]);
    scatter.x_axis = ChartAxis { min: Some(0.0), max: Some(4.0), major_unit: Some(0.5), minor_unit: Some(0.25), log: false, reverse: true };
    scatter.y_axis = ChartAxis { min: Some(1.0), max: Some(100.0), major_unit: Some(10.0), minor_unit: None, log: true, reverse: false };
    s.charts.push(scatter);
    Workbook { sheets: vec![Arc::new(s)], ..Workbook::default() }
}

fn chart_xml(bytes: &[u8]) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut names: Vec<String> =
        (0..z.len()).map(|i| z.name_for_index(i).unwrap().unwrap().to_string()).filter(|n| n.starts_with("xl/charts/chart")).collect();
    names.sort();
    names
        .iter()
        .map(|n| {
            let mut s = String::new();
            z.by_name(n).unwrap().read_to_string(&mut s).unwrap();
            s
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn axis_settings_round_trip() {
    let wb = workbook();
    let bytes = write_xlsx(&wb).unwrap();
    let xml = chart_xml(&bytes);
    for needle in [
        "<c:logBase val=\"10\"/>",
        "<c:orientation val=\"maxMin\"/>",
        "<c:max val=\"50\"/>",
        "<c:min val=\"0\"/>",
        "<c:majorUnit val=\"10\"/>",
        "<c:minorUnit val=\"5\"/>",
        "<c:majorUnit val=\"0.5\"/>",
        "<c:minorGridlines/>",
    ] {
        assert!(xml.contains(needle), "missing {needle}");
    }
    // CT_Scaling order (logBase, orientation, max, min) and units after crossBetween.
    let scaling = &xml[xml.find("<c:logBase").unwrap()..];
    let pos: Vec<usize> = ["<c:logBase", "<c:orientation", "<c:max", "<c:min"].iter().map(|t| scaling.find(t).unwrap()).collect();
    assert!(pos.windows(2).all(|w| w[0] < w[1]), "{scaling:.200}");
    assert!(xml.find("<c:crossBetween").unwrap() < xml.find("<c:majorUnit").unwrap());

    let (back, _rep) = read_xlsx(&bytes).unwrap();
    let (want, got) = (&wb.sheets[0].charts, &back.sheets[0].charts);
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert_eq!((g.x_axis, g.y_axis, g.y2_axis), (w.x_axis, w.y_axis, w.y2_axis), "{:?}", w.kind);
    }
}

#[test]
fn excel_style_axis_scaling_is_read() {
    // As Excel writes a fixed, reversed, logarithmic value axis and reversed categories.
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><c:chart><c:plotArea><c:lineChart><c:grouping val="standard"/><c:ser><c:idx val="0"/><c:order val="0"/><c:val><c:numRef><c:f>Data!$B$2:$B$4</c:f></c:numRef></c:val></c:ser><c:axId val="1"/><c:axId val="2"/></c:lineChart><c:catAx><c:axId val="1"/><c:scaling><c:orientation val="maxMin"/></c:scaling><c:axPos val="b"/><c:crossAx val="2"/></c:catAx><c:valAx><c:axId val="2"/><c:scaling><c:logBase val="10"/><c:orientation val="maxMin"/><c:max val="10000"/><c:min val="1"/></c:scaling><c:axPos val="l"/><c:crossAx val="1"/><c:crosses val="autoZero"/><c:crossBetween val="between"/><c:majorUnit val="10"/><c:minorUnit val="2"/></c:valAx></c:plotArea></c:chart></c:chartSpace>"#;
    let (c, _caches) = crate::chart::read_chart(&crate::xml::parse(xml.as_bytes()).unwrap()).unwrap();
    assert_eq!(c.x_axis, ChartAxis { reverse: true, ..Default::default() });
    assert_eq!(c.y_axis, ChartAxis { min: Some(1.0), max: Some(10000.0), major_unit: Some(10.0), minor_unit: Some(2.0), log: true, reverse: true });
    assert_eq!(c.y2_axis, ChartAxis::default());
}
