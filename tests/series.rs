use std::error::Error as _;

use mathscribe::{
    DataError, DataErrorKind as K, Error, Expression, FieldBinding as B, InputSource, OrderedData,
    RowOffset as O, ScalarCalculation, SeriesCalculation,
};

fn calc(expression: &str) -> ScalarCalculation {
    ScalarCalculation::new(
        "test_calc",
        "q_2",
        "Test",
        Some("a_b%"),
        Expression::parse(expression).unwrap(),
    )
    .unwrap()
}

fn data(json: &str, step: Option<i64>) -> OrderedData {
    OrderedData::from_json(
        InputSource::new("sensor", "v2", "schema", json.as_bytes()).unwrap(),
        "",
        "n",
        step,
    )
    .unwrap()
}

fn pair() -> SeriesCalculation {
    SeriesCalculation::new(
        calc("b / a"),
        vec![
            B::current("a", "v.x").unwrap(),
            B::next("b", "v.x").unwrap(),
        ],
    )
    .unwrap()
}

fn wrapped(error: &DataError, expected: Error) {
    assert!(
        matches!(error.kind(), K::Evaluation { calculation_id, error } if calculation_id == "test_calc" && *error == expected)
    );
    assert_eq!(
        error.source().unwrap().downcast_ref::<Error>(),
        Some(&expected)
    );
}

#[test]
fn exact_binding_scope_and_capacity() {
    for alias in ["", "ab", "1", "_", "é", " "] {
        let err = B::current(alias, "").unwrap_err();
        assert_eq!(err.kind(), &K::InvalidBinding(alias.into()));
        assert_eq!(err.source_id(), None);
        assert!(err.source().is_none());
    }
    for (path, kind) in [
        ("", K::InvalidPath),
        ("a..b", K::InvalidPath),
        ("a-b", K::InvalidPath),
    ] {
        let err = B::next("a", path).unwrap_err();
        assert_eq!(err.kind(), &kind);
        assert_eq!(err.field(), Some(path));
        assert_eq!(err.original_index(), None);
    }
    assert_eq!(
        B::current("a", &"x".repeat(256)).unwrap_err().kind(),
        &K::LimitExceeded
    );
    assert!(B::current("a", &"x".repeat(255)).is_ok());
    assert!(B::current("a", &vec!["x"; 16].join(".")).is_ok());
    assert_eq!(
        B::current("a", &vec!["x"; 17].join("."))
            .unwrap_err()
            .kind(),
        &K::LimitExceeded
    );
    let b = B::next("A", "v.x").unwrap();
    assert_eq!((b.alias(), b.field(), b.offset()), ("A", "v.x", O::Next));
    assert_eq!(b, b.clone());
    let e = SeriesCalculation::new(
        calc("b / a"),
        vec![B::current("z", "x").unwrap(), B::next("z", "y").unwrap()],
    )
    .unwrap_err();
    wrapped(&e, Error::DuplicateBinding("z".into()));
    let e = SeriesCalculation::new(calc("b / a"), vec![B::current("z", "x").unwrap()]).unwrap_err();
    wrapped(&e, Error::MissingBinding("b".into()));
    assert_eq!(e.source_id(), None);
    assert_eq!(e.coordinate(), None);
    let e = SeriesCalculation::new(
        calc("a"),
        vec![
            B::current("a", "x").unwrap(),
            B::next("z", "x").unwrap(),
            B::next("y", "x").unwrap(),
        ],
    )
    .unwrap_err();
    assert_eq!(e.kind(), &K::UnexpectedBinding("z".into()));
    assert!(e.source().is_none());
    let aliases: Vec<char> = ('a'..='z').chain('A'..='Z').collect();
    let expression = aliases
        .iter()
        .map(char::to_string)
        .collect::<Vec<_>>()
        .join("+");
    let bindings: Vec<_> = aliases
        .iter()
        .map(|c| B::current(&c.to_string(), "x").unwrap())
        .collect();
    let mut too_many = bindings.clone();
    too_many.push(bindings[0].clone());
    assert_eq!(
        SeriesCalculation::new(calc(&expression), too_many)
            .unwrap_err()
            .kind(),
        &K::LimitExceeded
    );
    assert!(SeriesCalculation::new(calc(&expression), bindings).is_ok());
    let constant = SeriesCalculation::new(calc("2.00"), vec![]).unwrap();
    assert_eq!(
        constant
            .evaluate(&data(r#"[{"n":1}]"#, None))
            .unwrap()
            .rows()[0]
            .value(),
        2.0
    );
    assert!(constant.evaluate(&data("[]", None)).unwrap().is_empty());
    let err = SeriesCalculation::new(calc("a"), vec![]).unwrap_err();
    wrapped(&err, Error::MissingBinding("a".into()));
    assert!(data("[]", None).is_empty());
}

#[test]
fn domains_lineage_and_owned_snapshots() {
    let result = {
        let raw = data(
            r#"[{"n":9,"v":{"x":8}},{"n":2,"v":{"x":2}},{"n":5,"v":{"x":4}}]"#,
            None,
        );
        let calculation = pair();
        assert_eq!(calculation.calculation().id(), "test_calc");
        assert_eq!(calculation.bindings().len(), 2);
        let result = calculation.evaluate(&raw).unwrap();
        let current =
            SeriesCalculation::new(calc("a"), vec![B::current("a", "v.x").unwrap()]).unwrap();
        assert_eq!(current.evaluate(&raw).unwrap().len(), 3);
        assert_eq!(raw.rows()[2].number("v.x").unwrap(), 8.0);
        assert_eq!(calculation.evaluate(&raw).unwrap().len(), 2);
        assert!(calculation.evaluate(&data(r#"[{"n":1}]"#, None)).is_err());
        result
    };
    assert_eq!(result.id(), "test_calc");
    assert_eq!(result.unit(), Some("a_b%"));
    assert_eq!(result.expression_source(), "b / a");
    assert_eq!(result.records_path(), "");
    assert_eq!(result.coordinate_path(), "n");
    assert_eq!(result.declared_step(), None);
    assert_eq!(result.software_version(), env!("CARGO_PKG_VERSION"));
    assert_eq!(result.input_len(), 3);
    assert_eq!(result.len(), 2);
    assert!(!result.is_empty());
    assert_eq!(result.bindings()[1].offset(), O::Next);
    assert_eq!(result.source().id(), "sensor");
    assert_eq!(result.source().version(), "v2");
    assert_eq!(result.source().schema(), "schema");
    assert_eq!(result.source().sha256().len(), 64);
    for (i, row) in result.rows().iter().enumerate() {
        let coords = [2, 5, 9];
        let original = [1, 2, 0];
        let values = [2.0f64, 4.0, 8.0];
        assert_eq!(
            (row.coordinate(), row.original_index(), row.ordered_index()),
            (coords[i], original[i], i)
        );
        assert_eq!(row.value(), 2.0);
        assert_eq!(row.evaluation().evaluation().source(), "b / a");
        assert_eq!(
            row.evaluation().evaluation().symbolic_latex(),
            r"\frac{b}{a}"
        );
        assert_eq!(
            row.evaluation().evaluation().bindings(),
            &[("a".into(), values[i]), ("b".into(), values[i + 1])]
        );
        for (j, origin) in row.lineage().iter().enumerate() {
            assert_eq!(origin.alias(), ["a", "b"][j]);
            assert_eq!(origin.field(), "v.x");
            assert_eq!(origin.offset(), [O::Current, O::Next][j]);
            assert_eq!(origin.source(), result.source());
            assert_eq!(origin.coordinate(), coords[i + j]);
            assert_eq!(origin.original_index(), original[i + j]);
            assert_eq!(origin.ordered_index(), i + j);
            assert_eq!(origin.value().to_bits(), values[i + j].to_bits());
        }
    }
    for raw in ["[]", r#"[{"n":1,"v":{"x":2}}]"#] {
        let data = data(raw, None);
        assert!(pair().evaluate(&data).unwrap().is_empty());
        let current =
            SeriesCalculation::new(calc("a"), vec![B::current("a", "v.x").unwrap()]).unwrap();
        assert_eq!(current.evaluate(&data).unwrap().len(), data.len());
    }
}

#[test]
fn full_validation_precedes_arithmetic() {
    let c = SeriesCalculation::new(
        calc("b / a"),
        vec![B::current("a", "x").unwrap(), B::next("b", "y").unwrap()],
    )
    .unwrap();
    for (raw, kind, field, index, coord) in [
        (
            r#"[{"n":2,"x":1,"y":null},{"n":1,"x":0,"y":1}]"#,
            K::NullField,
            "y",
            0,
            2,
        ),
        (
            r#"[{"n":1,"x":0,"y":false},{"n":2,"x":null,"y":1}]"#,
            K::WrongType,
            "y",
            0,
            1,
        ),
        (
            r#"[{"n":1,"x":0},{"n":2,"x":1,"y":1}]"#,
            K::MissingField,
            "y",
            0,
            1,
        ),
        (
            r#"[{"n":2,"y":1},{"n":1,"x":0,"y":1}]"#,
            K::MissingField,
            "x",
            0,
            2,
        ),
    ] {
        let e = c.evaluate(&data(raw, None)).unwrap_err();
        assert_eq!(e.kind(), &kind);
        assert_eq!(
            (e.field(), e.original_index(), e.coordinate(), e.source_id()),
            (Some(field), Some(index), Some(coord), Some("sensor"))
        );
    }
    for (expr, raw, error, idx, coord) in [
        (
            "b / a",
            r#"[{"n":2,"x":0},{"n":1,"x":1},{"n":3,"x":2}]"#,
            Error::DivisionByZero,
            0,
            2,
        ),
        (
            "log2(a)",
            r#"[{"n":2,"x":0},{"n":1,"x":1}]"#,
            Error::LogDomain,
            0,
            2,
        ),
        (
            "a * 2",
            r#"[{"n":2,"x":1e308},{"n":1,"x":1}]"#,
            Error::NonFinite,
            0,
            2,
        ),
    ] {
        let bindings = if expr == "b / a" {
            vec![B::current("a", "x").unwrap(), B::next("b", "x").unwrap()]
        } else {
            vec![B::current("a", "x").unwrap()]
        };
        let calc = SeriesCalculation::new(calc(expr), bindings).unwrap();
        let e = calc.evaluate(&data(raw, None)).unwrap_err();
        wrapped(&e, error);
        assert_eq!(
            (e.source_id(), e.original_index(), e.coordinate(), e.field()),
            (Some("sensor"), Some(idx), Some(coord), None)
        );
    }
}

#[test]
fn notation_and_worked_views() {
    let calculation = pair();
    let unit = data(r#"[{"n":2,"v":{"x":4}},{"n":1,"v":{"x":2}}]"#, Some(1));
    let expected = r"\frac{\text{v.x}_{n+1}}{\text{v.x}_{n}}";
    assert_eq!(calculation.symbolic_latex(&unit), expected);
    assert_eq!(
        calculation.definition_latex(&unit),
        format!("q_{{2}} = {expected}")
    );
    let result = calculation.evaluate(&unit).unwrap();
    let row = &result.rows()[0];
    assert_eq!(row.symbolic_latex(), expected);
    assert_eq!(row.definition_latex(), format!("q_{{2}} = {expected}"));
    assert_eq!(
        row.to_latex(2).unwrap(),
        format!(r"q_{{2}} = {expected} = \frac{{4}}{{2}} \approx 2.00 \,\text{{a\_b\%}}")
    );
    assert_eq!(row.to_latex(16), Err(Error::InvalidPrecision));
    assert!(row.to_latex(15).is_ok());
    for input in [
        data(r#"[{"n":2,"v":{"x":4}},{"n":1,"v":{"x":2}}]"#, None),
        data(r#"[{"n":3,"v":{"x":4}},{"n":1,"v":{"x":2}}]"#, Some(2)),
        data(r#"[{"n":1,"v":{"x":2}}]"#, Some(1)),
        data("[]", Some(1)),
    ] {
        assert_eq!(
            calculation.symbolic_latex(&input),
            r"\frac{\text{v.x}_{\operatorname{succ}(n)}}{\text{v.x}_{n}}"
        );
    }
    let labels = SeriesCalculation::new(
        calc("2.00 * log2((b / a))"),
        vec![
            B::next("b", "frequency_hz").unwrap(),
            B::current("a", "x_y").unwrap(),
        ],
    )
    .unwrap();
    assert_eq!(
        labels.symbolic_latex(&unit),
        r"2.00 \cdot \log_{2}\left(\left(\frac{\text{frequency\_hz}_{n+1}}{\text{x\_y}_{n}}\right)\right)"
    );
    let negative = SeriesCalculation::new(calc("a"), vec![B::current("a", "x").unwrap()]).unwrap();
    let r = negative
        .evaluate(&data(r#"[{"n":1,"x":-0.0}]"#, None))
        .unwrap();
    assert_eq!(
        r.rows()[0].lineage()[0].value().to_bits(),
        (-0.0f64).to_bits()
    );
    assert!(
        r.rows()[0]
            .to_latex(2)
            .unwrap()
            .ends_with(r"\approx -0.00 \,\text{a\_b\%}")
    );
}

#[test]
fn complete_chapter_series() {
    let input = InputSource::new(
        "chapter65",
        "1",
        "c2",
        include_bytes!("fixtures/chapter65-c2.json"),
    )
    .unwrap();
    let data = OrderedData::from_json(input, "series", "partial", Some(1)).unwrap();
    let calculation = SeriesCalculation::new(
        ScalarCalculation::new(
            "interval",
            "c",
            "Interval",
            Some("cents"),
            Expression::parse("1200 * log2(b / a)").unwrap(),
        )
        .unwrap(),
        vec![
            B::current("a", "frequency_hz").unwrap(),
            B::next("b", "frequency_hz").unwrap(),
        ],
    )
    .unwrap();
    let result = calculation.evaluate(&data).unwrap();
    assert_eq!((data.len(), result.input_len(), result.len()), (33, 33, 32));
    assert_eq!(
        result.symbolic_latex(),
        r"1200 \cdot \log_{2}\left(\frac{\text{frequency\_hz}_{n+1}}{\text{frequency\_hz}_{n}}\right)"
    );
    for (i, row) in result.rows().iter().enumerate() {
        let n = i + 1;
        let ideal = 1200.0 * (((n + 1) as f64) / (n as f64)).log2();
        assert!((row.value() - ideal).abs() < 1e-9, "n={n}");
        assert_eq!(row.coordinate(), n as i64);
        for (j, origin) in row.lineage().iter().enumerate() {
            assert_eq!(origin.coordinate(), (n + j) as i64);
            assert_eq!(
                origin.value().to_bits(),
                data.rows()[i + j].number("frequency_hz").unwrap().to_bits()
            );
        }
    }
    let row = &result.rows()[16];
    assert!((row.value() - 98.95459223036794).abs() < 1e-9);
    assert!(
        row.to_latex(2)
            .unwrap()
            .ends_with(r"\approx 98.95 \,\text{cents}")
    );
    assert_eq!(
        (row.lineage()[0].coordinate(), row.lineage()[1].coordinate()),
        (17, 18)
    );
    let current = SeriesCalculation::new(calc("a"), vec![B::current("a", "frequency_hz").unwrap()])
        .unwrap()
        .evaluate(&data)
        .unwrap();
    assert_eq!(current.len(), 33);
    assert_eq!(current.rows()[32].coordinate(), 33);
}
