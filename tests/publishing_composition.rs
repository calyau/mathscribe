#[allow(dead_code)]
#[path = "../examples/publishing.rs"]
mod publishing;

use mathscribe::{
    DataRequest, DataResolver, DataScalar, Document, InputSource, NumericColumn, TableColumn,
    ValueRef,
};
use roxmltree::{Document as Xml, Node};
use std::{fs, io, path::PathBuf};

const MATH: &str = "http://www.w3.org/1998/Math/MathML";
const SVG: &str = "http://www.w3.org/2000/svg";

struct Chapter(PathBuf);
impl DataResolver for Chapter {
    type Error = io::Error;
    fn resolve(&mut self, _: &DataRequest) -> io::Result<InputSource> {
        InputSource::new("chapter65", "1", "c2", &fs::read(&self.0)?).map_err(io::Error::other)
    }
}
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}
fn text(n: Node<'_, '_>) -> String {
    n.descendants()
        .filter(Node::is_text)
        .filter_map(|n| n.text())
        .collect()
}
fn table<'a, 'b>(doc: &'a Xml<'b>, caption: &str) -> Node<'a, 'b> {
    doc.descendants()
        .find(|n| {
            n.has_tag_name("table")
                && n.children()
                    .any(|c| c.has_tag_name("caption") && text(c) == caption)
        })
        .unwrap()
}

#[test]
fn rendered_chapter_retains_typed_values_and_lineage() {
    let root = root();
    let html = publishing::render(&root).unwrap();
    let xml = Xml::parse(html.strip_prefix("<!DOCTYPE html>").unwrap()).unwrap();
    let path = root.join("chapter65/calculations/harmonics.toml");
    let source = fs::read_to_string(&path).unwrap();
    let run = Document::parse(&path, &source)
        .unwrap()
        .evaluate(&mut Chapter(root.join("chapter65/data/c2.json")), &[])
        .unwrap();
    let p = run.publication();
    let raw = p
        .table(
            &[
                TableColumn::Coordinate,
                TableColumn::Field("frequency_hz"),
                TableColumn::Field("midi.number"),
                TableColumn::Field("midi.name"),
            ],
            None,
        )
        .unwrap();
    let intervals = p.series(NumericColumn::Column("interval"), None).unwrap();
    let t = table(&xml, "All supplied partials and computed intervals");
    let rows: Vec<_> = t
        .descendants()
        .filter(|n| n.has_tag_name("tr"))
        .skip(1)
        .collect();
    assert_eq!(rows.len(), 33);
    for (i, row) in rows.iter().enumerate() {
        let cells: Vec<_> = row.children().filter(|n| n.has_tag_name("td")).collect();
        assert_eq!(cells.len(), 5);
        for (cell, expected) in cells.iter().zip(raw.rows()[i].cells()) {
            let exact = cell.attribute("data-value").unwrap();
            match expected.value() {
                DataScalar::Number(n) => {
                    assert_eq!(exact.parse::<f64>().unwrap().to_bits(), n.to_bits())
                }
                DataScalar::Integer(n) => assert_eq!(exact.parse::<i64>().unwrap(), *n),
                DataScalar::Text(s) => assert_eq!(exact, s),
            }
            assert_eq!(text(*cell), expected.text());
            assert_eq!(
                cell.attribute("data-run"),
                Some(run.provenance().identity())
            );
            assert!(cell.attribute("data-origin").unwrap().contains("original="));
        }
        if let Some(point) = intervals.points().get(i) {
            assert_eq!(
                cells[4]
                    .attribute("data-value")
                    .unwrap()
                    .parse::<f64>()
                    .unwrap()
                    .to_bits(),
                point.y().to_bits()
            );
            let lineage = cells[4].attribute("data-origin").unwrap();
            assert!(lineage.contains("frequency_hz=") && lineage.contains("sha256="));
            assert_eq!(text(cells[4]), point.cell().text());
        } else {
            assert_eq!(text(cells[4]), "No successor");
            assert!(cells[4].attribute("data-value").is_none());
        }
    }
    let svg: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name((SVG, "svg")))
        .collect();
    assert_eq!(svg.len(), 1);
    assert_eq!(svg[0].attribute("role"), Some("img"));
    assert!(
        svg[0]
            .descendants()
            .any(|n| n.has_tag_name((SVG, "desc")) && !text(n).is_empty())
    );
    assert!(
        xml.descendants().all(|n| !n.has_tag_name("script")
            && !n.has_attribute("src")
            && !n.has_attribute("href"))
    );
    let maths: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name((MATH, "math")))
        .collect();
    assert!(maths.len() >= 15);
    assert!(maths.iter().all(|m| {
        m.descendants()
            .filter(Node::is_element)
            .all(|n| n.tag_name().namespace() == Some(MATH))
    }));
}

#[test]
fn rendered_worked_examples_and_global_selection_follow_edit() {
    let root = root();
    let html = publishing::render(&root).unwrap();
    let xml = Xml::parse(html.strip_prefix("<!DOCTYPE html>").unwrap()).unwrap();
    let path = root.join("chapter65/calculations/harmonics.toml");
    let source = fs::read_to_string(&path).unwrap();
    let edited = source.replacen("threshold = 100", "threshold = 90", 1);
    let mut host = Chapter(root.join("chapter65/data/c2.json"));
    let original = Document::parse(&path, &source)
        .unwrap()
        .evaluate(&mut host, &[])
        .unwrap();
    let changed = Document::parse(&path, &edited)
        .unwrap()
        .evaluate(&mut host, &[])
        .unwrap();
    let replay = original.replay(&[("threshold", 90.0)]).unwrap();
    for run in [&original, &changed, &replay] {
        let p = run.publication();
        let a = p
            .annotation("first-below", NumericColumn::Column("interval"), None)
            .unwrap();
        let m = p.worked("interval", a.point().coordinate()).unwrap();
        let fragment = Xml::parse(m.mathml()).unwrap();
        let fractions: Vec<_> = fragment
            .descendants()
            .filter(|n| n.has_tag_name((MATH, "mfrac")))
            .collect();
        assert_eq!(fractions.len(), 2);
        let numerator_denominator: Vec<_> = fractions[1]
            .children()
            .filter(Node::is_element)
            .map(text)
            .collect();
        let row = run
            .column("interval")
            .unwrap()
            .row(a.point().coordinate())
            .unwrap();
        assert_eq!(
            numerator_denominator,
            row.operands()
                .iter()
                .map(|o| o.value().to_string())
                .collect::<Vec<_>>()
        );
        assert!(xml.descendants().any(|n| n.has_tag_name((MATH, "math")) && text(n) == text(fragment.root_element())));
        let next = p
            .resolve(ValueRef::SelectedField {
                selection: "first-below",
                path: "partial",
                offset: mathscribe::RowOffset::Next,
            })
            .unwrap();
        assert_eq!(next.text(), (a.point().coordinate() + 1).to_string());
        let clipped = p
            .annotation(
                "first-below",
                NumericColumn::Column("interval"),
                Some(mathscribe::CoordinateRange::new(20, 24).unwrap()),
            )
            .unwrap();
        assert!(!clipped.visible());
    }
    let pop_tables: Vec<_> = xml
        .descendants()
        .filter(|n| {
            n.has_tag_name("table")
                && n.children()
                    .any(|c| c.has_tag_name("caption") && text(c) == "Growth rates")
        })
        .collect();
    assert_eq!(pop_tables.len(), 2);
    assert!(
        pop_tables
            .iter()
            .all(|t| t.descendants().filter(|n| n.has_tag_name("tr")).count() == 3)
    );
    assert!(
        xml.descendants()
            .any(|n| n.has_tag_name((MATH, "mtext")) && text(n) == "no match in D")
    );
}
