use std::fmt::Write as _;

use mathscribe::{
    Comparison as C, Expression, FieldBinding, InputSource, OrderedData, Predicate,
    PredicateValue as V, ScalarCalculation, SelectionEvaluation, SeriesCalculation,
};

fn select(values: &[f64], op: C, threshold: f64) -> SelectionEvaluation {
    // Reverse input order and use irregular coordinates. Exponent notation
    // preserves binary64 values without the JSON safe-integer restriction.
    let mut json = String::from("[");
    for (i, value) in values.iter().enumerate().rev() {
        if i + 1 != values.len() {
            json.push(',');
        }
        write!(json, r#"{{"n":{},"v":{:e}}}"#, 2 + 3 * i, value).unwrap();
    }
    json.push(']');
    let source = InputSource::new("measurements", "v1", "sample", json.as_bytes()).unwrap();
    let data = OrderedData::from_json(source, "", "n", None).unwrap();
    let scalar = ScalarCalculation::new(
        "test_value",
        "v",
        "Value",
        Some("units"),
        Expression::parse("a").unwrap(),
    )
    .unwrap();
    let series = SeriesCalculation::new(scalar, vec![FieldBinding::current("a", "v").unwrap()])
        .unwrap()
        .evaluate(&data)
        .unwrap();
    let predicate = Predicate::new(V::Result, op, V::Constant(threshold)).unwrap();
    series.filter(&predicate).unwrap()
}

fn all(values: &[f64]) -> SelectionEvaluation {
    select(values, C::LessOrEqual, f64::MAX)
}

#[test]
fn selected_population_and_witnesses() {
    let s = select(&[-3.0, -1.0, -1.0, 2.0, 9.0], C::Less, 3.0);
    assert_eq!(s.count(), 4);
    assert_eq!(s.minimum().unwrap().value(), -3.0);
    assert_eq!(s.minimum().unwrap().coordinate(), 2);
    assert_eq!(s.minimum().unwrap().original_index(), 4);
    assert_eq!(s.maximum().unwrap().value(), 2.0);
    assert_eq!(s.maximum().unwrap().coordinate(), 11);
    assert_eq!(s.mean(), Some(-0.75));
    assert_eq!(s.unit(), Some("units"));
    assert_eq!(s.minimum().unwrap().lineage()[0].value(), -3.0);
    let tied = all(&[2.0, -3.0, -3.0, 2.0]);
    assert_eq!(tied.minimum().unwrap().coordinate(), 5);
    assert_eq!(tied.maximum().unwrap().coordinate(), 2);
    assert_eq!(tied.count(), 4);
    for values in [[-0.0, 0.0], [0.0, -0.0]] {
        let s = all(&values);
        assert_eq!(s.minimum().unwrap().value().to_bits(), values[0].to_bits());
        assert_eq!(s.maximum().unwrap().value().to_bits(), values[0].to_bits());
        assert_eq!(s.mean().unwrap().to_bits(), 0);
    }
    let singleton = all(&[-7.0]);
    assert_eq!(singleton.mean(), Some(-7.0));
    assert_eq!(singleton.minimum().unwrap().coordinate(), 2);
    let precise = select(&[98.95459223036794], C::Less, 98.95);
    assert_eq!(precise.count(), 0);
    assert_eq!(precise.mean(), None);
    assert!(precise.minimum().is_none() && precise.maximum().is_none());
}

#[test]
fn exact_mean_rounding_oracles() {
    let u = f64::from_bits(1);
    let next = f64::from_bits(1.0f64.to_bits() + 1);
    let next2 = f64::from_bits(1.0f64.to_bits() + 2);
    let below_two = f64::from_bits(2.0f64.to_bits() - 1);
    let below_normal = f64::from_bits(f64::MIN_POSITIVE.to_bits() - 1);
    let below_max = f64::from_bits(f64::MAX.to_bits() - 1);
    // Expected bits independently computed by Python Fraction.from_float,
    // exact sum/count, then float conversion (nearest, ties to even).
    let cases: Vec<(Vec<f64>, u64)> = vec![
        (vec![f64::MAX, f64::MAX], 0x7fefffffffffffff),
        (vec![1e16, 1.0, -1e16], 0x3fd5555555555555),
        (vec![u, u, u], 1),
        (vec![0.0, u], 0),
        (vec![u, 2.0 * u], 2),
        (vec![0.0, -u], 0x8000000000000000),
        (vec![0.0, 0.0, -u], 0x8000000000000000),
        (vec![1.0, next], 0x3ff0000000000000),
        (vec![next, next2], 0x3ff0000000000002),
        (vec![1.0, next, next], 0x3ff0000000000001),
        (vec![1.0, 1.0, next], 0x3ff0000000000000),
        (vec![below_two, 2.0], 0x4000000000000000),
        (vec![below_normal, f64::MIN_POSITIVE], 0x0010000000000000),
        (vec![f64::MAX, below_max], 0x7feffffffffffffe),
        (vec![f64::MAX, below_max, f64::MAX], 0x7fefffffffffffff),
        // An arbitrarily small residual makes the midpoint round upward.
        (vec![1.0, next, 0.0, u], 0x3fe0000000000001),
        (vec![1.0, next, 0.0, 0.0], 0x3fe0000000000000),
        (vec![-1.0, -next, 0.0, -u], 0xbfe0000000000001),
    ];
    for (values, expected) in cases {
        assert_eq!(
            all(&values).mean().unwrap().to_bits(),
            expected,
            "{values:?}"
        );
    }
    let values = [f64::MAX, 1e-100, -f64::MAX];
    for permutation in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let input = permutation.map(|i| values[i]);
        assert_eq!(
            all(&input).mean().unwrap().to_bits(),
            0x2b12aa1f430958cb,
            "{input:?}"
        );
    }
    assert_eq!(all(&vec![f64::MAX; 4096]).mean(), Some(f64::MAX));
    assert_eq!(all(&vec![-f64::MAX; 4096]).mean(), Some(-f64::MAX));
}

#[test]
fn descriptions_use_selection_and_explicit_empty() {
    let s = select(&[-3.0, -1.0, -1.0, 2.0, 9.0], C::Less, 3.0);
    let prefix = r"D = \{2, 5, 8, 11, 14\},\quad S = \{n \in D \mid \text{test\_value}_{n} < 3\} = \{2, 5, 8, 11\}";
    for text in [
        s.count_latex(),
        s.minimum_latex(),
        s.maximum_latex(),
        s.mean_latex(),
    ] {
        assert!(text.starts_with(prefix), "{text}");
    }
    assert!(s.count_latex().ends_with("|S| = 4"));
    assert!(
        s.minimum_latex()
            .contains(r"\min_{n \in S} \text{test\_value}_{n} = \left(-3\right)")
    );
    assert!(s.minimum_latex().ends_with("= 2"));
    assert!(
        s.maximum_latex()
            .contains(r"\max_{n \in S} \text{test\_value}_{n} = 2")
    );
    assert!(s.maximum_latex().ends_with("= 11"));
    assert!(s.mean_latex().ends_with(
        r"\frac{1}{|S|} \sum_{n \in S} \text{test\_value}_{n} \approx \left(-0.75\right)"
    ));
    let empty = select(&[1.0], C::Less, 0.0);
    assert!(empty.count_latex().ends_with("|S| = 0"));
    for text in [
        empty.minimum_latex(),
        empty.maximum_latex(),
        empty.mean_latex(),
    ] {
        assert!(text.contains("undefined on empty"));
        assert!(!text.contains(r"\min") && !text.contains(r"\max") && !text.contains(r"\frac"));
    }
}
