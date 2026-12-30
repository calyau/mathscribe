use mathscribe::{
    DataRequest, DataResolver, DisplaySettings, Document, DocumentEvaluation, InputSource,
    PublicationError, ValueRef,
};
use roxmltree::{Document as Xml, Node};
use std::io;

const NS: &str = "http://www.w3.org/1998/Math/MathML";
const SPEC: &str = include_str!("fixtures/chapter65/calculations/harmonics.toml");
const DATA: &[u8] = include_bytes!("fixtures/chapter65/data/c2.json");
struct Host<'a>(&'a [u8]);
impl DataResolver for Host<'_> {
    type Error = io::Error;
    fn resolve(&mut self, _: &DataRequest) -> Result<InputSource, Self::Error> {
        InputSource::new("sample", "1", "json", self.0).map_err(io::Error::other)
    }
}
fn chapter() -> DocumentEvaluation {
    Document::parse("chapter", SPEC)
        .unwrap()
        .evaluate(&mut Host(DATA), &[])
        .unwrap()
}
fn xml(s: &str) -> Xml<'_> {
    let doc = Xml::parse(s).unwrap();
    assert!(doc.root_element().has_tag_name((NS, "math")));
    for n in doc.descendants().filter(Node::is_element) {
        assert_eq!(n.tag_name().namespace(), Some(NS));
        if matches!(n.tag_name().name(), "mfrac" | "msub") {
            assert_eq!(n.children().filter(Node::is_element).count(), 2);
        }
    }
    doc
}
fn content(n: Node<'_, '_>) -> String {
    n.descendants()
        .filter(Node::is_text)
        .filter_map(|n| n.text())
        .collect()
}
fn children<'a, 'b>(n: Node<'a, 'b>) -> Vec<Node<'a, 'b>> {
    n.children().filter(Node::is_element).collect()
}

fn assert_unit(doc: &Xml<'_>, label: &str) {
    let units: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name((NS, "mtext")) && n.text() == Some(label))
        .collect();
    assert_eq!(units.len(), 1);
    let space = units[0].prev_sibling().unwrap();
    assert!(space.has_tag_name((NS, "mspace")));
    assert_eq!(space.attribute("width"), Some("0.1667em"));
}

#[test]
fn chapter_worked_stages_have_actual_operands() {
    let run = chapter();
    for (snapshot, coordinate, next, current, rounded) in [
        (&run, 17, "1177.3150438526939", "1111.908652527544", "98.95"),
        (
            &run.replay(&[("threshold", 90.0)]).unwrap(),
            19,
            "1308.1278265029932",
            "1242.7214351778434",
            "88.80",
        ),
    ] {
        let p = snapshot.publication();
        let worked = p.worked("interval", coordinate).unwrap();
        assert_eq!(
            worked.latex(),
            snapshot
                .column("interval")
                .unwrap()
                .row(coordinate)
                .unwrap()
                .to_latex(2)
                .unwrap()
        );
        assert_eq!(worked.run_identity(), snapshot.provenance().identity());
        assert_eq!(worked.domain().len(), 32);
        assert_eq!(worked.display(), snapshot.provenance().display());
        let doc = xml(worked.mathml());
        let fractions: Vec<_> = doc
            .descendants()
            .filter(|n| n.has_tag_name((NS, "mfrac")))
            .collect();
        assert_eq!(fractions.len(), 2);
        let symbolic = children(fractions[0]);
        assert_eq!(
            (content(symbolic[0]), content(symbolic[1])),
            (format!("f{}", coordinate + 1), format!("f{coordinate}"))
        );
        let numeric = children(fractions[1]);
        assert_eq!(
            (content(numeric[0]), content(numeric[1])),
            (next.into(), current.into())
        );
        let logs: Vec<_> = doc
            .descendants()
            .filter(|n| n.has_tag_name((NS, "msub")))
            .filter(|n| content(*n) == "log2")
            .collect();
        assert_eq!(logs.len(), 2);
        assert!(content(doc.root_element()).ends_with(&format!("≈{rounded}cents")));
        assert_unit(&doc, "cents");
        let cell = p
            .resolve(ValueRef::SelectedColumn {
                selection: "first-below",
                column: "interval",
            })
            .unwrap();
        let cell_markup = cell.to_mathml().unwrap();
        let cell_doc = xml(&cell_markup);
        assert_unit(&cell_doc, "cents");
        assert_eq!(content(cell_doc.root_element()), format!("{rounded}cents"));
        assert!(
            doc.descendants()
                .any(|n| n.has_tag_name((NS, "mo")) && n.text() == Some("("))
        );
        let definition = p.equation("interval").unwrap();
        assert_eq!(
            definition.latex(),
            snapshot.column("interval").unwrap().definition_latex()
        );
        xml(definition.mathml());
        let selected = p.selection("first-below").unwrap();
        assert_eq!(
            selected.latex(),
            snapshot.selection("first-below").unwrap().first_latex()
        );
        assert_eq!(selected.domain().len(), 32);
        xml(selected.mathml());
        xml(p
            .resolve(ValueRef::SelectedColumn {
                selection: "first-below",
                column: "interval",
            })
            .unwrap()
            .to_mathml()
            .unwrap()
            .as_str());
    }
}

fn sample() -> DocumentEvaluation {
    let spec = r#"schema=1
id="sample"
[data]
source="sample"
records=""
order-by="n"
[parameters]
gain=2
[symbols]
n="q"
v="v_1"
delta="I_2"
"#
    .to_owned()
        + r#"
[derive.delta]
expression="next(v) - v"
description="Difference"
unit="a<&> \"'_%"
[derive.combined]
expression="next(delta) * (0.125 + v) / gain"
description="Combined"
[select.lt]
first="v < gain"
symbol="s"
[select.le]
first="v <= gain"
symbol="s"
[select.eq]
first="v == gain + 2"
symbol="s"
[select.ne]
first="v != gain"
symbol="s"
[select.ge]
first="v >= gain"
symbol="s"
[select.gt]
first="v > gain"
symbol="s"
[select.none]
first="v > gain + 100"
symbol="s"
"#;
    Document::parse("sample", &spec).unwrap()
        .evaluate(&mut Host(br#"[{"n":8,"v":4,"label":"<>&\"'\\{}$#%_^~"},{"n":-3,"v":-0,"label":"bad\u0001"},{"n":2,"v":-2.5,"label":"bad\u0000"}]"#), &[]).unwrap()
}

#[test]
fn operations_groups_symbols_and_irregular_coordinates() {
    let run = sample();
    let p = run.publication();
    let equation = p.equation("combined").unwrap();
    let doc = xml(equation.mathml());
    assert_eq!(
        equation.latex(),
        run.column("combined").unwrap().definition_latex()
    );
    assert_eq!(equation.domain(), &[-3]);
    let frac = doc
        .descendants()
        .find(|n| n.has_tag_name((NS, "mfrac")))
        .unwrap();
    let parts = children(frac);
    assert_eq!(content(parts[1]), "gain");
    let body = content(parts[0]);
    assert!(body.contains("·") && body.contains("(0.125+"));
    assert!(body.contains("succ⁡(q)"));
    assert!(body.contains("2,")); // authored subscript plus successor index
    let worked = p.worked("combined", -3).unwrap();
    let doc = xml(worked.mathml());
    let fractions: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name((NS, "mfrac")))
        .collect();
    assert_eq!(fractions.len(), 2);
    let symbolic = children(fractions[0]);
    assert!(content(symbolic[0]).contains("I2,2"));
    let values = children(fractions[1]);
    assert!(content(values[0]).contains("0.125"));
    assert!(content(values[0]).contains("(−0)"));
    assert_eq!(content(values[1]), "2");
    assert!(content(doc.root_element()).starts_with("combined"));
    assert!(content(doc.root_element()).contains("−3"));
    let delta = p.worked("delta", -3).unwrap();
    let doc = xml(delta.mathml());
    assert!(content(doc.root_element()).contains("−2.5"));
    assert!(content(doc.root_element()).contains("a<&> \"'_%"));
    assert!(matches!(
        p.worked("delta", 8),
        Err(PublicationError::UnavailableCoordinate(8))
    ));
    assert!(matches!(
        p.equation("missing"),
        Err(PublicationError::UnknownName(_))
    ));
    assert!(matches!(
        p.selection("missing"),
        Err(PublicationError::UnknownName(_))
    ));
}

#[test]
fn comparisons_and_empty_outcomes_are_structural() {
    let run = sample();
    for (name, sign, first) in [
        ("lt", "<", -3),
        ("le", "≤", -3),
        ("eq", "=", 8),
        ("ne", "≠", -3),
        ("ge", "≥", 8),
        ("gt", ">", 8),
    ] {
        let result = run.publication().selection(name).unwrap();
        let doc = xml(result.mathml());
        let text = content(doc.root_element());
        assert!(text.contains(&format!("min{{q∈D|v1,q{sign}")));
        assert_eq!(result.domain(), &[-3, 2, 8]);
        assert_eq!(result.latex(), run.selection(name).unwrap().first_latex());
        assert!(
            text.ends_with(&first.to_string().replace('-', "−")),
            "{text}"
        );
    }
    let none = run.publication().selection("none").unwrap();
    let doc = xml(none.mathml());
    assert_eq!(content(doc.root_element()), "no match in D");
    assert!(!content(doc.root_element()).contains("min"));
    assert_eq!(none.domain(), &[-3, 2, 8]);
}

#[test]
fn xml_text_validation_precision_and_owned_cells() {
    let run = sample();
    let p = run.publication();
    let hostile = p
        .resolve(ValueRef::Field {
            path: "label",
            coordinate: 8,
        })
        .unwrap();
    let rendered = hostile.to_mathml().unwrap();
    let doc = xml(&rendered);
    assert_eq!(content(doc.root_element()), "<>&\"'\\{}$#%_^~");
    let worked = p.worked("delta", -3).unwrap();
    let doc = xml(worked.mathml());
    assert!(content(doc.root_element()).ends_with("a<&> \"'_%"));
    assert_unit(&doc, "a<&> \"'_%");
    let cell = p
        .resolve(ValueRef::Column {
            name: "delta",
            coordinate: -3,
        })
        .unwrap();
    let cell_markup = cell.to_mathml().unwrap();
    let cell_doc = xml(&cell_markup);
    assert_unit(&cell_doc, "a<&> \"'_%");
    assert_eq!(content(cell_doc.root_element()), "−2.50a<&> \"'_%");
    for c in [-3, 2] {
        let cell = p
            .resolve(ValueRef::Field {
                path: "label",
                coordinate: c,
            })
            .unwrap();
        assert!(matches!(
            cell.to_mathml(),
            Err(PublicationError::InvalidXmlText(_))
        ));
        assert!(cell.text().chars().any(|c| c == '\0' || c == '\u{1}'));
    }
    for precision in [0, 15] {
        let view = run.with_display_settings(DisplaySettings::new(precision).unwrap());
        let worked = view.publication().worked("delta", -3).unwrap();
        let doc = xml(worked.mathml());
        assert!(content(doc.root_element()).contains("≈"));
        assert_eq!(worked.display().decimal_places(), precision);
    }
    assert!(DisplaySettings::new(16).is_err());
    let invalid_unit = r#"schema=1
id="invalid-unit"
[domain]
variable="n"
start=1
end=2
step=1
[derive.copy]
expression="n"
description="Copy"
unit="bad\u0001"
"#;
    assert!(matches!(
        Document::parse("invalid-unit", invalid_unit),
        Err(mathscribe::DocumentError::Schema(_))
    ));
    drop(run);
    xml(&hostile.to_mathml().unwrap());
}

#[test]
fn empty_domain_has_no_invented_minimum() {
    let spec = r#"schema=1
id="empty"
[data]
source="empty"
records=""
order-by="n"
[derive.copy]
expression="n"
description="Copy"
[select.first]
first="copy > 0"
symbol="s"
"#;
    let run = Document::parse("empty", spec)
        .unwrap()
        .evaluate(&mut Host(b"[]"), &[])
        .unwrap();
    let result = run.publication().selection("first").unwrap();
    assert!(result.domain().is_empty());
    assert_eq!(
        content(xml(result.mathml()).root_element()),
        "no match in D"
    );
    let equation = run.publication().equation("copy").unwrap();
    assert!(equation.domain().is_empty());
    xml(equation.mathml());
}
