use mathscribe::{
    Comparison as C, Expression, FieldBinding as B, InputSource, OrderedData, Predicate,
    PredicateValue as V, RowOffset, ScalarCalculation, SelectionError as E, SeriesCalculation,
    SeriesEvaluation,
};

fn series(json: &str, step: Option<i64>, pair: bool) -> SeriesEvaluation {
    let source = InputSource::new("sensor", "v2", "sample", json.as_bytes()).unwrap();
    let data = OrderedData::from_json(source, "", "n", step).unwrap();
    let scalar = ScalarCalculation::new(
        "test_calc",
        "q",
        "Test",
        Some("units"),
        Expression::parse(if pair { "b / a" } else { "a" }).unwrap(),
    )
    .unwrap();
    let mut bindings = vec![B::current("a", "v_x").unwrap()];
    if pair {
        bindings.push(B::next("b", "v_x").unwrap());
    }
    SeriesCalculation::new(scalar, bindings)
        .unwrap()
        .evaluate(&data)
        .unwrap()
}

fn pred(left: V, op: C, right: V) -> Predicate {
    Predicate::new(left, op, right).unwrap()
}

#[test]
fn comparisons_preserve_order_multiplicity_and_signed_zero() {
    let s = series(
        r#"[{"n":5,"v_x":2},{"n":3,"v_x":-1},{"n":1,"v_x":-3},{"n":4,"v_x":-0.0},{"n":2,"v_x":-1}]"#,
        Some(1),
        false,
    );
    let cases = [
        (C::Less, vec![1]),
        (C::LessOrEqual, vec![1, 2, 3]),
        (C::Equal, vec![2, 3]),
        (C::NotEqual, vec![1, 4, 5]),
        (C::GreaterOrEqual, vec![2, 3, 4, 5]),
        (C::Greater, vec![4, 5]),
    ];
    for (op, expected) in cases {
        let selected = s.filter(&pred(V::Result, op, V::Constant(-1.0))).unwrap();
        assert_eq!(selected.domain(), &[1, 2, 3, 4, 5]);
        assert_eq!(
            selected
                .rows()
                .iter()
                .map(|r| r.coordinate())
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(selected.first().unwrap().coordinate(), expected[0]);
        assert_eq!(selected.len(), expected.len());
        assert!(!selected.is_empty());
    }
    let zero = s
        .filter(&pred(V::Constant(0.0), C::Equal, V::Operand("a".into())))
        .unwrap();
    assert_eq!(zero.first().unwrap().coordinate(), 4);
    assert_eq!(zero.first().unwrap().value().to_bits(), (-0.0f64).to_bits());
    assert_eq!(
        zero.first().unwrap().lineage()[0].value().to_bits(),
        (-0.0f64).to_bits()
    );
    let duplicate = s
        .filter(&pred(V::Operand("a".into()), C::Equal, V::Constant(-1.0)))
        .unwrap();
    assert_eq!(
        duplicate
            .rows()
            .iter()
            .map(|r| (r.coordinate(), r.original_index()))
            .collect::<Vec<_>>(),
        [(2, 4), (3, 1)]
    );
}

#[test]
fn validation_precedes_traversal() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (l, r) in [
            (V::Constant(value), V::Result),
            (V::Result, V::Constant(value)),
        ] {
            assert_eq!(
                Predicate::new(l, C::Equal, r).unwrap_err(),
                E::NonFiniteConstant
            );
        }
    }
    for alias in ["", "ab", "1", "_", "é", " "] {
        assert_eq!(
            Predicate::new(V::Result, C::Equal, V::Operand(alias.into())).unwrap_err(),
            E::InvalidAlias(alias.into())
        );
    }
    for s in [
        series("[]", Some(1), false),
        series(r#"[{"n":1,"v_x":2}]"#, None, false),
    ] {
        let p = pred(V::Operand("A".into()), C::Equal, V::Result);
        assert_eq!(s.filter(&p).unwrap_err(), E::UnknownAlias("A".into()));
        assert!(
            s.filter(&pred(V::Operand("a".into()), C::Equal, V::Result))
                .is_ok()
        );
    }
}

#[test]
fn raw_precision_and_empty_domains() {
    let s = series(r#"[{"n":9,"v_x":98.95459223036794}]"#, None, false);
    let p = pred(V::Result, C::Less, V::Constant(98.95));
    let empty = s.filter(&p).unwrap();
    assert_eq!(empty.domain(), &[9]);
    assert!(empty.is_empty());
    assert!(empty.first().is_none());
    assert_eq!(empty.first_latex(), r"\text{no match in } D = \{9\}");
    assert!(!empty.first_latex().contains(r"\min"));
    let s = series("[]", Some(1), true);
    let empty = s
        .filter(&pred(
            V::Operand("b".into()),
            C::Greater,
            V::Operand("a".into()),
        ))
        .unwrap();
    assert!(empty.domain().is_empty());
    assert_eq!(
        empty.predicate_latex(),
        r"\text{v\_x}_{\operatorname{succ}(n)} > \text{v\_x}_{n}"
    );
    assert_eq!(
        empty.filter_latex(),
        r"D = \varnothing,\quad \{n \in D \mid \text{v\_x}_{\operatorname{succ}(n)} > \text{v\_x}_{n}\} = \varnothing"
    );
    assert_eq!(empty.first_latex(), r"\text{no match in } D = \varnothing");
    let singleton = series(r#"[{"n":1,"v_x":2}]"#, Some(1), true);
    assert!(
        singleton
            .filter(&pred(V::Result, C::Equal, V::Constant(1.0)))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn complete_lineage_and_independent_snapshots() {
    let (selected, later, identity) = {
        let s = series(
            r#"[{"n":9,"v_x":8},{"n":2,"v_x":2},{"n":5,"v_x":4}]"#,
            None,
            true,
        );
        let selected = s
            .filter(&pred(
                V::Operand("b".into()),
                C::Greater,
                V::Operand("a".into()),
            ))
            .unwrap();
        let later = s
            .filter(&pred(V::Operand("a".into()), C::Greater, V::Constant(2.0)))
            .unwrap();
        assert_eq!(s.len(), 2);
        (selected, later, s.source().clone())
    };
    assert_eq!(selected.domain(), &[2, 5]);
    assert_eq!(selected.id(), "test_calc");
    assert_eq!(selected.unit(), Some("units"));
    assert_eq!(selected.expression_source(), "b / a");
    assert_eq!(selected.records_path(), "");
    assert_eq!(selected.coordinate_path(), "n");
    assert_eq!(selected.declared_step(), None);
    assert_eq!(selected.input_len(), 3);
    assert_eq!(selected.software_version(), env!("CARGO_PKG_VERSION"));
    assert_eq!(selected.source(), &identity);
    assert_eq!(selected.bindings()[1].offset(), RowOffset::Next);
    assert_eq!(selected.len(), 2);
    assert_eq!(later.first().unwrap().coordinate(), 5);
    let coords = [2, 5, 9];
    let original = [1, 2, 0];
    let values = [2.0f64, 4.0, 8.0];
    for (i, row) in selected.rows().iter().enumerate() {
        assert_eq!(
            (row.coordinate(), row.original_index(), row.ordered_index()),
            (coords[i], original[i], i)
        );
        assert_eq!(row.value(), 2.0);
        assert_eq!(row.evaluation().evaluation().source(), "b / a");
        assert_eq!(row.lineage().len(), 2);
        for (j, origin) in row.lineage().iter().enumerate() {
            assert_eq!(origin.alias(), ["a", "b"][j]);
            assert_eq!(origin.field(), "v_x");
            assert_eq!(origin.offset(), [RowOffset::Current, RowOffset::Next][j]);
            assert_eq!(origin.source(), &identity);
            assert_eq!(
                (
                    origin.coordinate(),
                    origin.original_index(),
                    origin.ordered_index()
                ),
                (coords[i + j], original[i + j], i + j)
            );
            assert_eq!(origin.value().to_bits(), values[i + j].to_bits());
        }
    }
    assert_eq!(selected.first().unwrap().coordinate(), 2);
    assert_eq!(
        selected.predicate_latex(),
        r"\text{v\_x}_{\operatorname{succ}(n)} > \text{v\_x}_{n}"
    );
    assert_eq!(
        selected.first_latex(),
        r"\min\{n \in D \mid \text{v\_x}_{\operatorname{succ}(n)} > \text{v\_x}_{n}\} = 2"
    );
    assert!(selected.filter_latex().starts_with(r"D = \{2, 5\},"));
    assert!(selected.filter_latex().ends_with(r"= \{2, 5\}"));
}

#[test]
fn notation_uses_original_domain_and_escaped_metadata() {
    let s = series(
        r#"[{"n":1,"v_x":2},{"n":2,"v_x":4},{"n":3,"v_x":3}]"#,
        Some(1),
        true,
    );
    let selected = s
        .filter(&pred(V::Result, C::Greater, V::Constant(1.5)))
        .unwrap();
    assert_eq!(selected.domain(), &[1, 2]);
    assert_eq!(selected.len(), 1);
    assert_eq!(selected.predicate_latex(), r"\text{test\_calc}_{n} > 1.5");
    let next = s
        .filter(&pred(
            V::Operand("b".into()),
            C::NotEqual,
            V::Constant(-1e-100),
        ))
        .unwrap();
    assert_eq!(
        next.predicate_latex(),
        r"\text{v\_x}_{n+1} \ne \left(-1 \times 10^{-100}\right)"
    );
    let negative_zero = s
        .filter(&pred(V::Result, C::Equal, V::Constant(-0.0)))
        .unwrap();
    assert!(
        negative_zero
            .predicate_latex()
            .ends_with(r"\left(-0\right)")
    );
    let big = s
        .filter(&pred(V::Result, C::LessOrEqual, V::Constant(1e100)))
        .unwrap();
    assert!(big.predicate_latex().ends_with(r"\le 1 \times 10^{100}"));
    let singleton = series(r#"[{"n":1,"v_x":2}]"#, Some(1), false);
    let s = singleton
        .filter(&pred(
            V::Operand("a".into()),
            C::GreaterOrEqual,
            V::Constant(2.0),
        ))
        .unwrap();
    assert_eq!(s.predicate_latex(), r"\text{v\_x}_{n} \ge 2");
}
