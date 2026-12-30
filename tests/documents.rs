use mathscribe::{DataRequest, DataResolver, Document, DocumentOrigin, InputSource};
use std::{io, path::Path};

const SPEC: &str = include_str!("fixtures/chapter65/calculations/harmonics.toml");
const DATA: &[u8] = include_bytes!("fixtures/chapter65/data/c2.json");
struct Memory {
    bytes: Vec<u8>,
    calls: usize,
}
impl DataResolver for Memory {
    type Error = io::Error;
    fn resolve(&mut self, request: &DataRequest) -> Result<InputSource, Self::Error> {
        self.calls += 1;
        assert_eq!(
            request.document_location(),
            Path::new("chapter/calculations/harmonics.toml")
        );
        assert_eq!(request.source_reference(), "../data/c2.json");
        assert_eq!(
            request.resolved_path(),
            Path::new("chapter/calculations/../data/c2.json")
        );
        InputSource::new("chapter65", "1", "c2", &self.bytes).map_err(io::Error::other)
    }
}
fn memory() -> Memory {
    Memory {
        bytes: DATA.to_vec(),
        calls: 0,
    }
}

#[test]
fn original_document() {
    let doc = Document::parse("chapter/calculations/harmonics.toml", SPEC).unwrap();
    assert_eq!(doc.source(), SPEC);
    let mut resolver = memory();
    let run = doc.evaluate(&mut resolver, &[]).unwrap();
    let column = run.column("interval").unwrap();
    assert_eq!(column.rows().len(), 32);
    assert_eq!(
        column.expression_source(),
        "1200 * log2(next(frequency_hz) / frequency_hz)"
    );
    assert_eq!(
        column.definition_latex(),
        r"I_{n} = 1200 \cdot \log_{2}\left(\frac{f_{n+1}}{f_{n}}\right)"
    );
    for (i, row) in column.rows().iter().enumerate() {
        let n = i + 1;
        assert_eq!(row.coordinate(), n as i64);
        let ideal = 1200.0 * (((n + 1) as f64) / (n as f64)).log2();
        assert!((row.value() - ideal).abs() < 1e-9);
        assert_eq!(row.operands().len(), 2);
        for op in row.operands() {
            let DocumentOrigin::Field(field) = op.origin() else {
                panic!("field")
            };
            assert_eq!(field.coordinate(), (n + usize::from(op.is_next())) as i64);
            assert_eq!(
                field.source().sha256(),
                "b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5"
            );
            assert_eq!(field.path(), "frequency_hz");
        }
    }
    let below = run.selection("first-below").unwrap();
    assert_eq!(below.first().unwrap().coordinate(), 17);
    assert_eq!(below.predicate_latex(), r"I_{n} < \tau");
    assert_eq!(
        run.selection("first-repeated-key")
            .unwrap()
            .first()
            .unwrap()
            .coordinate(),
        22
    );
    let later = doc.evaluate(&mut resolver, &[("threshold", 90.0)]).unwrap();
    assert_eq!(
        later
            .selection("first-below")
            .unwrap()
            .first()
            .unwrap()
            .coordinate(),
        19
    );
    assert_eq!(
        later
            .selection("first-repeated-key")
            .unwrap()
            .first()
            .unwrap()
            .coordinate(),
        22
    );
    assert_eq!(below.first().unwrap().coordinate(), 17);
}

struct Sensor(&'static str);
impl DataResolver for Sensor {
    type Error = io::Error;
    fn resolve(&mut self, _: &DataRequest) -> Result<InputSource, Self::Error> {
        InputSource::new("sensor", "v1", "sample", self.0.as_bytes()).map_err(io::Error::other)
    }
}
fn sensor_doc(extra: &str) -> String {
    format!(
        "schema = 1\nid = \"sensor\"\n[data]\nsource = \"values.json\"\nrecords = \"\"\norder-by = \"n\"\n{extra}"
    )
}
const SENSOR: &str = r#"
[parameters]
gain = 2
[symbols]
n = "n"
v = "v"
[derive.twice]
expression = "next(delta) * gain"
description = "Next delta doubled"
[derive.total]
expression = "left + right"
description = "Diamond"
[derive.left]
expression = "v * gain"
description = "Left"
[derive.right]
expression = "v + gain"
description = "Right"
[derive.delta]
expression = "next(v) - v"
description = "Difference"
[select.high]
first = "twice > 5"
symbol = "h"
"#;
#[test]
fn forward_diamond_and_successive_narrowing() {
    let doc = Document::parse("sensor.toml", &sensor_doc(SENSOR)).unwrap();
    let mut sensor = Sensor(r#"[{"n":9,"v":10},{"n":2,"v":1},{"n":5,"v":4},{"n":12,"v":18}]"#);
    let run = doc.evaluate(&mut sensor, &[]).unwrap();
    assert_eq!(
        run.columns().iter().map(|c| c.name()).collect::<Vec<_>>(),
        ["twice", "total", "left", "right", "delta"]
    );
    assert_eq!(
        run.evaluation_order(),
        &["left", "right", "total", "delta", "twice"]
    );
    let twice = run.column("twice").unwrap();
    assert_eq!(
        twice
            .rows()
            .iter()
            .map(|r| (
                r.coordinate(),
                r.original_index(),
                r.ordered_index(),
                r.value()
            ))
            .collect::<Vec<_>>(),
        [(2, 1, 0, 12.0), (5, 2, 1, 16.0)]
    );
    let delta = match twice.rows()[0].operands()[0].origin() {
        DocumentOrigin::Derived(row) => row,
        _ => panic!("derived origin"),
    };
    assert_eq!(
        (delta.name(), delta.coordinate(), delta.value()),
        ("delta", 5, 6.0)
    );
    assert_eq!(delta.operands()[0].value(), 10.0);
    assert_eq!(delta.operands()[1].value(), 4.0);
    let total = run.column("total").unwrap();
    assert_eq!(total.dependencies(), &["left", "right"]);
    assert_eq!(
        total.rows().iter().map(|r| r.value()).collect::<Vec<_>>(),
        [5.0, 14.0, 32.0, 56.0]
    );
    assert_eq!(run.selection("high").unwrap().domain(), &[2, 5]);
    assert_eq!(run.selection("high").unwrap().rows().len(), 2);
    assert_eq!(
        twice.definition_latex(),
        r"\text{twice}_{n} = \text{delta}_{\operatorname{succ}(n)} \cdot \text{gain}"
    );
    let old = twice.rows()[0].value();
    assert!(doc.evaluate(&mut sensor, &[("gain", 0.0)]).is_ok());
    assert_eq!(twice.rows()[0].value(), old);
    assert!(
        doc.evaluate(&mut Sensor(r#"[{"n":1,"v":null}]"#), &[])
            .is_err()
    );
    assert_eq!(twice.rows()[0].value(), old);
}

#[test]
fn threshold_discriminator_and_direct_operands() {
    let doc = Document::parse("chapter/calculations/harmonics.toml", SPEC).unwrap();
    let mut resolver = memory();
    let run = doc
        .evaluate(&mut resolver, &[("threshold", 98.953)])
        .unwrap();
    assert_eq!(
        run.selection("first-below")
            .unwrap()
            .first()
            .unwrap()
            .coordinate(),
        18
    );
    let col = run.column("interval").unwrap();
    assert_eq!(
        col.rows()
            .iter()
            .find(|r| format!("{:.2}", r.value()).parse::<f64>().unwrap() < 98.953)
            .unwrap()
            .coordinate(),
        17
    );
    let repeated = run.selection("first-repeated-key").unwrap();
    assert_eq!(repeated.predicate_latex(), r"m_{n} = m_{n+1}");
    let row = repeated.first().unwrap();
    assert_eq!((row.left().value(), row.right().value()), (90.0, 90.0));
    for op in row.left_operands().iter().chain(row.right_operands()) {
        let DocumentOrigin::Field(field) = op.origin() else {
            panic!("field")
        };
        assert_eq!(field.path(), "midi.number");
        assert_eq!(field.coordinate(), 22 + i64::from(op.is_next()));
        assert_eq!(field.value(), 90.0);
    }
    let none = doc.evaluate(&mut resolver, &[("threshold", -1.0)]).unwrap();
    assert!(none.selection("first-below").unwrap().first().is_none());
    let first = run.selection("first-below").unwrap().first().unwrap();
    let DocumentOrigin::Derived(interval) = first.left_operands()[0].origin() else {
        panic!("derived")
    };
    assert_eq!(interval.coordinate(), 18);
    assert_eq!(interval.operands().len(), 2);
}

#[test]
fn invalid_documents_and_overrides() {
    use mathscribe::DocumentError as E;
    let cycle = sensor_doc(
        r#"
[derive.a]
expression = "b"
description = "a"
[derive.b]
expression = "a"
description = "b"
"#,
    );
    assert!(matches!(Document::parse("x",&cycle),Err(E::Cycle(path)) if path == ["a","b","a"]));
    for expr in [
        "next(gain)",
        "high",
        "next(v + 1)",
        "next(v,v)",
        "v(v)",
        "v v",
        "2v",
        "v..x",
        "sin(v)",
        "next()",
        "log2(v,v)",
        "v < 2",
    ] {
        let spec = sensor_doc(&format!(
            r#"
[parameters]
gain = 2
[derive.calc]
expression = "{expr}"
description = "d"
[select.high]
first = "v > 1"
symbol = "h"
"#
        ));
        assert!(Document::parse("x", &spec).is_err(), "{expr}");
    }
    for spec in [
        sensor_doc("unexpected = 2"),
        sensor_doc("[parameters]\ngain = '2'"),
        sensor_doc("[parameters]\ngain = inf"),
        sensor_doc("[derive.a]\nexpression = '1'\ndescription = 'd'\nextra = 3"),
        sensor_doc("[select.x]\nfirst = 'v < 2 < 3'\nsymbol = 'x'"),
        sensor_doc("[parameters]\nnext = 1"),
        sensor_doc("[parameters]\na = 1\n[derive.a]\nexpression = '1'\ndescription = 'd'"),
    ] {
        assert!(Document::parse("x", &spec).is_err());
    }
    let doc = Document::parse("chapter/calculations/harmonics.toml", SPEC).unwrap();
    let mut resolver = memory();
    for overrides in [
        vec![("threshold", 1.0), ("threshold", 2.0)],
        vec![("bad", 1.0)],
        vec![("threshold", f64::NAN)],
        vec![("threshold", f64::INFINITY)],
    ] {
        assert!(matches!(
            doc.evaluate(&mut resolver, &overrides),
            Err(E::Override(_))
        ));
    }
    assert_eq!(resolver.calls, 0);
    let doc = Document::parse(
        "x",
        &sensor_doc("[derive.a]\nexpression = '1 / v'\ndescription = 'd'"),
    )
    .unwrap();
    assert!(matches!(
        doc.evaluate(&mut Sensor(r#"[{"n":1,"v":0},{"n":2}]"#), &[]),
        Err(E::Data(_))
    ));
    assert!(matches!(
        doc.evaluate(&mut Sensor(r#"[{"n":1,"v":0}]"#), &[]),
        Err(E::Evaluation { coordinate: 1, .. })
    ));
    let doc = Document::parse(
        "x",
        &sensor_doc("[parameters]\ngain = 2\n[derive.a]\nexpression = 'v'\ndescription = 'd'"),
    )
    .unwrap();
    assert!(matches!(
        doc.evaluate(&mut Sensor(r#"[{"n":1,"v":3,"gain":9}]"#), &[]),
        Err(E::Binding(_))
    ));
}

#[test]
fn source_spans_literals_and_escaping() {
    let spec = sensor_doc(
        r#"
[symbols]
n = "n"
[derive.a]
expression = "2.00 * (v + v)"
description = "A & B"
unit = "a_b%"
"#,
    );
    let doc = Document::parse("x", &spec).unwrap();
    let run = doc
        .evaluate(&mut Sensor(r#"[{"n":1,"v":3}]"#), &[])
        .unwrap();
    let col = run.column("a").unwrap();
    assert_eq!(&spec[col.source_span()], "\"2.00 * (v + v)\"");
    assert_eq!(
        col.references()
            .iter()
            .map(|r| &col.expression_source()[r.expression_span()])
            .collect::<Vec<_>>(),
        ["v", "v"]
    );
    assert!(col.definition_latex().contains(r"2.00 \cdot \left("));
    assert!(
        col.rows()[0]
            .to_latex(2)
            .unwrap()
            .ends_with(r"\text{a\_b\%}")
    );
    let bad = sensor_doc("[derive.a]\nexpression = 'v + 💡'\ndescription = 'd'");
    let err = Document::parse("x", &bad).unwrap_err();
    let mathscribe::DocumentError::Expression { span, .. } = err else {
        panic!("expression")
    };
    assert!(bad.get(span).unwrap().contains('💡'));
}

#[test]
fn exact_limits() {
    let make = |n: usize| {
        let mut text = String::from("[parameters]\n");
        for i in 0..n {
            text.push_str(&format!("p{i} = 1\n"));
        }
        sensor_doc(&text)
    };
    assert!(Document::parse("x", &make(64)).is_ok());
    assert!(Document::parse("x", &make(65)).is_err());
    let mut spec = sensor_doc("");
    spec.push_str(&"#".repeat(65_536 - spec.len()));
    assert!(Document::parse("x", &spec).is_ok());
    spec.push('x');
    assert!(Document::parse("x", &spec).is_err());
    let slots = |n: usize| {
        sensor_doc(&format!(
            "[derive.a]\nexpression = '{}'\ndescription = 'd'",
            (0..n)
                .map(|i| format!("v{i}"))
                .collect::<Vec<_>>()
                .join("+")
        ))
    };
    assert!(Document::parse("x", &slots(52)).is_ok());
    assert!(Document::parse("x", &slots(53)).is_err());
    let depth = |n: usize| {
        let mut s = String::new();
        for i in 0..n {
            s.push_str(&format!(
                "[derive.d{i}]\nexpression = '{}'\ndescription = 'd'\n",
                if i == 0 {
                    "v".into()
                } else {
                    format!("d{}", i - 1)
                }
            ));
        }
        sensor_doc(&s)
    };
    assert!(Document::parse("x", &depth(32)).is_ok());
    assert!(Document::parse("x", &depth(33)).is_err());
    for (expr, valid) in [
        (format!("{}v{}", "(".repeat(64), ")".repeat(64)), true),
        (format!("{}v{}", "(".repeat(65), ")".repeat(65)), false),
        (
            std::iter::repeat_n("1", 65).collect::<Vec<_>>().join("+"),
            true,
        ),
        (
            std::iter::repeat_n("1", 66).collect::<Vec<_>>().join("+"),
            false,
        ),
    ] {
        let spec = sensor_doc(&format!(
            "[derive.a]\nexpression = '{expr}'\ndescription = 'd'"
        ));
        assert_eq!(Document::parse("x", &spec).is_ok(), valid);
    }
}

#[test]
fn reserved_names_are_rejected_in_every_namespace() {
    for name in ["next", "log2"] {
        for extra in [
            format!("[parameters]\n{name} = 1"),
            format!("[derive.{name}]\nexpression = '1'\ndescription = 'd'"),
            format!("[select.{name}]\nfirst = 'v > 0'\nsymbol = 's'"),
        ] {
            assert!(
                Document::parse("x", &sensor_doc(&extra)).is_err(),
                "{name}: {extra}"
            );
        }
    }
}

#[test]
fn typed_path_matches_every_document_row() {
    use mathscribe::{Expression, FieldBinding, OrderedData, ScalarCalculation, SeriesCalculation};
    let input = InputSource::new("chapter65", "1", "c2", DATA).unwrap();
    let data = OrderedData::from_json(input, "series", "partial", Some(1)).unwrap();
    let calc = SeriesCalculation::new(
        ScalarCalculation::new(
            "interval",
            "I",
            "Interval",
            Some("cents"),
            Expression::parse("1200 * log2(b / a)").unwrap(),
        )
        .unwrap(),
        vec![
            FieldBinding::current("a", "frequency_hz").unwrap(),
            FieldBinding::next("b", "frequency_hz").unwrap(),
        ],
    )
    .unwrap()
    .evaluate(&data)
    .unwrap();
    let doc = Document::parse("chapter/calculations/harmonics.toml", SPEC).unwrap();
    let run = doc.evaluate(&mut memory(), &[]).unwrap();
    let raw: serde_json::Value = serde_json::from_slice(DATA).unwrap();
    let raw = raw["series"].as_array().unwrap();
    assert_eq!(data.len(), 33);
    assert_eq!(calc.len(), 32);
    for (i, row) in run.column("interval").unwrap().rows().iter().enumerate() {
        let typed = &calc.rows()[i];
        assert_eq!(row.value().to_bits(), typed.value().to_bits());
        assert_eq!(row.original_index(), typed.original_index());
        assert_eq!(row.ordered_index(), typed.ordered_index());
        for op in row.operands() {
            let origin = &typed.lineage()[usize::from(op.is_next())];
            let DocumentOrigin::Field(field) = op.origin() else {
                panic!("field")
            };
            assert_eq!(field.value().to_bits(), origin.value().to_bits());
            assert_eq!(field.original_index(), origin.original_index());
            assert_eq!(field.ordered_index(), origin.ordered_index());
            assert_eq!(field.source(), origin.source());
            assert_eq!(
                field.value().to_bits(),
                raw[field.original_index()]["frequency_hz"]
                    .as_f64()
                    .unwrap()
                    .to_bits()
            );
        }
    }
    for (threshold, n) in [(100.0, 17), (90.0, 19)] {
        let run = doc
            .evaluate(&mut memory(), &[("threshold", threshold)])
            .unwrap();
        let row = run.column("interval").unwrap().row(n).unwrap();
        assert!(
            row.to_latex(2)
                .unwrap()
                .starts_with(&format!("I_{{{n}}} = "))
        );
        assert_eq!(
            run.selection("first-below")
                .unwrap()
                .first()
                .unwrap()
                .coordinate(),
            n
        );
    }
}

#[test]
fn coordinate_symbol_and_derived_identifiers() {
    let spec = sensor_doc(
        r#"
[symbols]
n = "q"
v = "v"
[derive.change]
expression = "next(v) - v"
description = "Change"
[select.positive]
first = "change > 0"
symbol = "q_s"
"#,
    );
    let spec = spec.replace("order-by = \"n\"", "order-by = \"n\"\nstep = 1");
    let run = Document::parse("x", &spec)
        .unwrap()
        .evaluate(&mut Sensor(r#"[{"n":1,"v":1},{"n":2,"v":3}]"#), &[])
        .unwrap();
    assert!(
        run.column("change")
            .unwrap()
            .definition_latex()
            .contains(r"v_{q+1}")
    );
    assert_eq!(
        run.selection("positive").unwrap().first_latex(),
        r"q_{s} = \min\{q \in D \mid \text{change}_{q} > 0\} = 1"
    );
    assert!(
        Document::parse(
            "x",
            &sensor_doc("[derive.bad-name]\nexpression = '1'\ndescription = 'd'")
        )
        .is_err()
    );
}

#[test]
fn rooted_host_denies_escape() {
    struct Rooted(std::path::PathBuf);
    impl DataResolver for Rooted {
        type Error = io::Error;
        fn resolve(&mut self, req: &DataRequest) -> Result<InputSource, Self::Error> {
            let path = std::fs::canonicalize(req.resolved_path())?;
            if !path.starts_with(&self.0) {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, "escape"));
            }
            InputSource::new("file", "1", "json", &std::fs::read(path)?).map_err(io::Error::other)
        }
    }
    let root = std::fs::canonicalize(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/chapter65"),
    )
    .unwrap();
    let location = root.join("calculations/harmonics.toml");
    let mut resolver = Rooted(root);
    let doc = Document::parse(&location, SPEC).unwrap();
    assert!(doc.evaluate(&mut resolver, &[]).is_ok());
    let escaped = SPEC.replace("../data/c2.json", "../../../../Cargo.toml");
    let doc = Document::parse(&location, &escaped).unwrap();
    let err = doc.evaluate(&mut resolver, &[]).unwrap_err();
    let mathscribe::DocumentError::Resolve { error, .. } = err else {
        panic!("host denial")
    };
    assert_eq!(
        error.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::PermissionDenied
    );
}

#[test]
fn remaining_exact_caps() {
    for n in [128, 129] {
        let mut extra = String::from("[symbols]\n");
        for i in 0..n {
            extra.push_str(&format!("v{i} = 'x'\n"));
        }
        assert_eq!(Document::parse("x", &sensor_doc(&extra)).is_ok(), n == 128);
    }
    for n in [64, 65] {
        let mut extra = String::new();
        for i in 0..n {
            extra.push_str(&format!(
                "[derive.d{i}]\nexpression = '1'\ndescription = 'd'\n"
            ));
        }
        assert_eq!(Document::parse("x", &sensor_doc(&extra)).is_ok(), n == 64);
    }
    for n in [4096, 4097] {
        let expr = format!("{}1", " ".repeat(n - 1));
        let spec = sensor_doc(&format!(
            "[derive.a]\nexpression = '{expr}'\ndescription = 'd'"
        ));
        assert_eq!(Document::parse("x", &spec).is_ok(), n == 4096);
    }
    let spec = sensor_doc("[select.matching]\nfirst = 'v < next(v)'\nsymbol = 's'");
    let run = Document::parse("x", &spec)
        .unwrap()
        .evaluate(&mut Sensor(r#"[{"n":1,"v":2},{"n":2,"v":4}]"#), &[])
        .unwrap();
    let sel = run.selection("matching").unwrap();
    assert_eq!(
        sel.references()
            .iter()
            .map(|r| &sel.predicate_source()[r.expression_span()])
            .collect::<Vec<_>>(),
        ["v", "v"]
    );
}

#[test]
fn indexed_subscript_symbols_are_structured() {
    let spec = sensor_doc(
        r#"
[symbols]
n = "n"
v = "v_1"
change = "I_2"
[derive.change]
expression = "next(v) - v"
description = "Change"
"#,
    );
    let run = Document::parse("x", &spec)
        .unwrap()
        .evaluate(&mut Sensor(r#"[{"n":1,"v":2},{"n":2,"v":4}]"#), &[])
        .unwrap();
    let col = run.column("change").unwrap();
    assert_eq!(
        col.definition_latex(),
        r"I_{2,n} = v_{1,\operatorname{succ}(n)} - v_{1,n}"
    );
    assert!(col.rows()[0].to_latex(0).unwrap().starts_with("I_{2,1} = "));
}

#[test]
fn worked_symbols_follow_actual_operand_coordinates() {
    let doc = Document::parse("chapter/calculations/harmonics.toml", SPEC).unwrap();
    let mut resolver = memory();
    let original = doc.evaluate(&mut resolver, &[]).unwrap();
    let later = doc.evaluate(&mut resolver, &[("threshold", 90.0)]).unwrap();
    let col = original.column("interval").unwrap();
    assert_eq!(
        col.definition_latex(),
        later.column("interval").unwrap().definition_latex()
    );
    for (run, n, next, current, result) in [
        (
            &original,
            17,
            "1177.3150438526939",
            "1111.908652527544",
            "98.95",
        ),
        (
            &later,
            19,
            "1308.1278265029932",
            "1242.7214351778434",
            "88.80",
        ),
    ] {
        let row = run.column("interval").unwrap().row(n).unwrap();
        let expected = format!(
            r"I_{{{n}}} = 1200 \cdot \log_{{2}}\left(\frac{{f_{{{}}}}}{{f_{{{n}}}}}\right) = 1200 \cdot \log_{{2}}\left(\frac{{{next}}}{{{current}}}\right) \approx {result} \,\text{{cents}}",
            n + 1
        );
        assert_eq!(row.to_latex(2).unwrap(), expected);
    }
    let spec = sensor_doc(
        r#"
[symbols]
n = "n"
v = "v_1"
delta = "d"
[derive.ratio]
expression = "next(v) / v"
description = "Ratio"
[derive.delta]
expression = "next(v) - v"
description = "Difference"
[derive.later]
expression = "next(delta) + n"
description = "Later difference plus coordinate"
"#,
    );
    let run = Document::parse("x", &spec)
        .unwrap()
        .evaluate(
            &mut Sensor(r#"[{"n":9,"v":8},{"n":2,"v":2},{"n":5,"v":4}]"#),
            &[],
        )
        .unwrap();
    let ratio = run.column("ratio").unwrap();
    assert_eq!(
        ratio.definition_latex(),
        r"\text{ratio}_{n} = \frac{v_{1,\operatorname{succ}(n)}}{v_{1,n}}"
    );
    assert!(
        ratio
            .row(2)
            .unwrap()
            .to_latex(0)
            .unwrap()
            .contains(r"\frac{v_{1,5}}{v_{1,2}}")
    );
    let later = run.column("later").unwrap().row(2).unwrap();
    assert_eq!(later.worked_symbolic_latex(), "d_{5} + 2");
    assert!(later.to_latex(0).unwrap().contains("d_{5} + 2"));
}

#[test]
fn owned_row_retains_upstream_values_and_notation() {
    let row = {
        let doc = Document::parse("sensor.toml", &sensor_doc(SENSOR)).unwrap();
        let mut sensor = Sensor(r#"[{"n":9,"v":10},{"n":2,"v":1},{"n":5,"v":4},{"n":12,"v":18}]"#);
        let run = doc.evaluate(&mut sensor, &[]).unwrap();
        run.column("twice").unwrap().row(2).unwrap().clone()
    };
    assert_eq!(
        (row.name(), row.coordinate(), row.value()),
        ("twice", 2, 12.0)
    );
    assert_eq!(
        row.worked_symbolic_latex(),
        r"\text{delta}_{5} \cdot \text{gain}"
    );
    let DocumentOrigin::Derived(delta) = row.operands()[0].origin() else {
        panic!("derived origin");
    };
    assert_eq!(
        (delta.name(), delta.coordinate(), delta.value()),
        ("delta", 5, 6.0)
    );
    assert_eq!(
        delta
            .operands()
            .iter()
            .map(|o| o.value())
            .collect::<Vec<_>>(),
        [10.0, 4.0]
    );
    assert!(delta.to_latex(2).unwrap().contains(r"v_{9} - v_{5}"));
}

#[test]
fn deepest_admitted_diamond_debug_is_shallow() {
    let mut extra = String::from("[derive.base]\nexpression = 'v'\ndescription = 'Base'\n");
    for level in 1..=31 {
        let previous = if level == 1 {
            ("base".to_owned(), "base".to_owned())
        } else {
            (format!("a{}", level - 1), format!("b{}", level - 1))
        };
        for (prefix, offset) in [("a", 1), ("b", 2)] {
            extra.push_str(&format!(
                "[derive.{prefix}{level}]\nexpression = '{} + {} + {offset}'\ndescription = 'Branch'\n",
                previous.0, previous.1
            ));
        }
    }
    let doc = Document::parse("sensor.toml", &sensor_doc(&extra)).unwrap();
    let run = doc
        .evaluate(&mut Sensor(r#"[{"n":1,"v":1}]"#), &[])
        .unwrap();
    let row = run.column("b31").unwrap().row(1).unwrap().clone();
    drop(run);
    assert_eq!(row.value(), 5_368_709_119.0);
    let debug = format!("{row:?}");
    assert!(debug.contains("b31"));
    assert!(debug.contains("operand_count: 2"));
    assert!(debug.len() < 160);
    let DocumentOrigin::Derived(parent) = row.operands()[0].origin() else {
        panic!("derived origin");
    };
    assert_eq!(parent.name(), "a30");
    assert_eq!(parent.operands().len(), 2);
}
