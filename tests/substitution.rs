use mathscribe::{Error, Evaluation, Expression};

#[test]
fn snapshot_owns_every_input() {
    let record: Evaluation = {
        let expression = Expression::parse(" x + y ").unwrap();
        let mut name = String::from("x");
        let mut bindings = vec![(name.as_str(), 2.0), ("y", 3.0), ("extra", 9.0)];
        let record = expression.evaluate_record(&bindings).unwrap();
        bindings[0].1 = 20.0;
        assert_eq!(expression.evaluate_record(&bindings).unwrap().value(), 23.0);
        assert!(expression.evaluate_record(&[]).is_err());
        drop(bindings);
        name.clear();
        record
    };
    assert!(!format!("{record:?}").is_empty());
    assert_eq!(record.source(), " x + y ");
    assert_eq!(record.value(), 5.0);
    assert_eq!(
        record.bindings(),
        &[("x".into(), 2.0), ("y".into(), 3.0), ("extra".into(), 9.0)]
    );
    assert_eq!(record.symbolic_latex(), "x + y");
    assert_eq!(record.substituted_latex(), "2 + 3");
    assert_eq!(record.to_latex(2).unwrap(), r"x + y = 2 + 3 \approx 5.00");
}

#[test]
fn flagship_and_reversed_records() {
    let expression = Expression::parse("1200 * log2(b / a)").unwrap();
    let a = 1111.908652527544;
    let b = 1177.3150438526939;
    let first = expression.evaluate_record(&[("a", a), ("b", b)]).unwrap();
    let second = expression.evaluate_record(&[("a", b), ("b", a)]).unwrap();
    assert_eq!(
        first.symbolic_latex(),
        r"1200 \cdot \log_{2}\left(\frac{b}{a}\right)"
    );
    assert_eq!(
        first.substituted_latex(),
        r"1200 \cdot \log_{2}\left(\frac{1177.3150438526939}{1111.908652527544}\right)"
    );
    assert!((first.value() - 98.95459223036794).abs() < 1e-9);
    assert!((second.value() + 98.95459223036794).abs() < 1e-9);
    assert_eq!(
        first.to_latex(2).unwrap(),
        format!(
            r"{} = {} \approx 98.95",
            first.symbolic_latex(),
            first.substituted_latex()
        )
    );
    assert_eq!(second.symbolic_latex(), first.symbolic_latex());
    assert_ne!(second.substituted_latex(), first.substituted_latex());
    assert!(second.to_latex(2).unwrap().ends_with(r"\approx -98.95"));
}

#[test]
fn groups_and_signed_operands() {
    let grouped = Expression::parse("8 / (4 / x)")
        .unwrap()
        .evaluate_record(&[("x", 2.0)])
        .unwrap();
    assert_eq!(
        grouped.substituted_latex(),
        r"\frac{8}{\left(\frac{4}{2}\right)}"
    );
    let product = Expression::parse("2.00 * x")
        .unwrap()
        .evaluate_record(&[("x", -3.0)])
        .unwrap();
    assert_eq!(product.substituted_latex(), r"2.00 \cdot \left(-3\right)");
    let subtraction = Expression::parse("5 - x")
        .unwrap()
        .evaluate_record(&[("x", -3.0)])
        .unwrap();
    assert_eq!(subtraction.substituted_latex(), r"5 - \left(-3\right)");
    assert_eq!(subtraction.value(), 8.0);
    let negative_zero = Expression::parse("x")
        .unwrap()
        .evaluate_record(&[("x", -0.0)])
        .unwrap();
    assert_eq!(negative_zero.substituted_latex(), r"\left(-0\right)");
    assert!(negative_zero.value().is_sign_negative());
    assert!(
        negative_zero
            .to_latex(2)
            .unwrap()
            .ends_with(r"\approx -0.00")
    );
}

#[test]
fn precision_and_binary64_rounding() {
    let expression = Expression::parse("x").unwrap();
    for (value, expected) in [(2.5, "2"), (3.5, "4"), (-2.5, "-2")] {
        let record = expression.evaluate_record(&[("x", value)]).unwrap();
        assert!(
            record
                .to_latex(0)
                .unwrap()
                .ends_with(&format!(r"\approx {expected}"))
        );
        assert!(record.to_latex(15).is_ok());
        for places in [16, 255] {
            assert_eq!(record.to_latex(places), Err(Error::InvalidPrecision));
        }
        assert_eq!(record.value(), value);
    }
    let small = expression.evaluate_record(&[("x", -0.001)]).unwrap();
    assert!(small.to_latex(2).unwrap().ends_with(r"\approx -0.00"));
    for value in [f64::MAX, f64::from_bits(1)] {
        let record = expression.evaluate_record(&[("x", value)]).unwrap();
        let rendered = record.to_latex(15).unwrap();
        assert!(!rendered.contains("inf"));
        assert!(!rendered.contains("NaN"));
        assert_eq!(record.value().to_bits(), value.to_bits());
        assert_eq!(record.substituted_latex(), value.to_string());
    }
}

#[test]
fn evaluation_parity_and_recovery() {
    for (source, bindings) in [
        ("x", vec![("x", 1.0), ("x", f64::NAN)]),
        ("x", vec![]),
        ("x", vec![("x", f64::NAN)]),
        ("x / x", vec![("x", -0.0)]),
        ("log2(x)", vec![("x", -1.0)]),
        ("x * 2", vec![("x", f64::MAX)]),
        ("x / 2", vec![("x", 8.0)]),
    ] {
        let expression = Expression::parse(source).unwrap();
        assert_eq!(
            expression.evaluate(&bindings),
            expression.evaluate_record(&bindings).map(|r| r.value())
        );
        let record = expression.evaluate_record(&[("x", 1.0)]);
        if let Ok(record) = record {
            let before = record.to_latex(2).unwrap();
            assert_eq!(record.to_latex(16), Err(Error::InvalidPrecision));
            assert_eq!(record.to_latex(2).unwrap(), before);
        }
    }
}
