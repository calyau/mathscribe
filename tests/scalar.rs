use mathscribe::{Error, Expression};

fn value(source: &str) -> f64 {
    Expression::parse(source).unwrap().evaluate(&[]).unwrap()
}

#[test]
fn owned_source_and_notation() {
    let expression = {
        let source = String::from("  log2(8)\t\r\n");
        Expression::parse(&source).unwrap()
    };
    assert!(!format!("{expression:?}").is_empty());
    assert_eq!(expression.source(), "  log2(8)\t\r\n");
    let latex = expression.to_latex();
    drop(expression);
    assert_eq!(latex, r"\log_{2}\left(8\right)");
    assert_eq!(value("log2(8)"), 3.0);
    assert!(!format!("{:?}", Error::InvalidSyntax).is_empty());
}

#[test]
fn ratio_and_reversed_ratio() {
    let expr = Expression::parse("1200 * log2(b / a)").unwrap();
    let a = 1111.908652527544;
    let b = 1177.3150438526939;
    assert_eq!(
        expr.to_latex(),
        r"1200 \cdot \log_{2}\left(\frac{b}{a}\right)"
    );
    assert!((expr.evaluate(&[("a", a), ("b", b)]).unwrap() - 98.95459223036794).abs() < 1e-9);
    assert!((expr.evaluate(&[("a", b), ("b", a)]).unwrap() + 98.95459223036794).abs() < 1e-9);
    assert_eq!(
        expr.to_latex(),
        r"1200 \cdot \log_{2}\left(\frac{b}{a}\right)"
    );
    assert_eq!(Expression::parse("log2(8)").unwrap().evaluate(&[]), Ok(3.0));
}

#[test]
fn grouping_and_arithmetic() {
    let grouped = Expression::parse("8 / (4 / 2)").unwrap();
    assert_eq!(grouped.evaluate(&[]), Ok(4.0));
    assert_eq!(grouped.to_latex(), r"\frac{8}{\left(\frac{4}{2}\right)}");
    let left = Expression::parse("8 / 4 / 2").unwrap();
    assert_eq!(left.evaluate(&[]), Ok(1.0));
    assert_eq!(left.to_latex(), r"\frac{\frac{8}{4}}{2}");
    assert_eq!(value("2 + 3 * 4"), 14.0);
    assert_eq!(value("9 - 4 - 2"), 3.0);
    assert_eq!(Expression::parse("2.00").unwrap().to_latex(), "2.00");
}

#[test]
fn syntax_and_limits() {
    for input in [
        "",
        "(2",
        "2x",
        "{2}",
        "n²",
        "abc",
        r"\log(2)",
        "-2",
        "2e3",
        "2(3)",
        ".2",
        "2.",
        "x y",
        "1\u{000b}",
    ] {
        assert!(
            matches!(Expression::parse(input), Err(Error::InvalidSyntax)),
            "{input:?}"
        );
    }
    assert!(matches!(Expression::parse("log(2,8)"), Err(Error::UnknownFunction(n)) if n == "log"));
    assert!(matches!(Expression::parse("log2(2,8)"), Err(Error::WrongArity(n)) if n == "log2"));
    assert!(matches!(Expression::parse("log2()"), Err(Error::WrongArity(n)) if n == "log2"));
    let padded = format!("1{}", " ".repeat(4095));
    assert!(Expression::parse(&padded).is_ok());
    assert!(matches!(
        Expression::parse(&(padded + " ")),
        Err(Error::LimitExceeded)
    ));
    let nested = format!("{}1{}", "(".repeat(64), ")".repeat(64));
    assert!(Expression::parse(&nested).is_ok());
    assert!(matches!(
        Expression::parse(&format!("({nested})")),
        Err(Error::LimitExceeded)
    ));
    let chain = vec!["1"; 65].join("+");
    assert_eq!(Expression::parse(&chain).unwrap().evaluate(&[]), Ok(65.0));
    assert!(matches!(
        Expression::parse(&(chain + "+1")),
        Err(Error::LimitExceeded)
    ));
    assert!(matches!(
        Expression::parse(&format!("{}@", " ".repeat(4096))),
        Err(Error::LimitExceeded)
    ));
}

#[test]
fn bindings_and_recovery() {
    let expr = Expression::parse("b / a").unwrap();
    assert_eq!(expr.evaluate(&[]), Err(Error::MissingBinding("b".into())));
    assert_eq!(
        expr.evaluate(&[("b", 1.0), ("b", f64::NAN)]),
        Err(Error::DuplicateBinding("b".into()))
    );
    assert_eq!(
        expr.evaluate(&[("extra", f64::NAN), ("extra", 1.0)]),
        Err(Error::NonFinite)
    );
    assert_eq!(
        expr.evaluate(&[("a", f64::INFINITY)]),
        Err(Error::NonFinite)
    );
    assert_eq!(
        expr.evaluate(&[("a", 4.0), ("b", 10.0), ("extra", 9.0)]),
        Ok(2.5)
    );
    assert!(matches!(
        Expression::parse(&"9".repeat(400)),
        Err(Error::NonFinite)
    ));
    assert_eq!(expr.evaluate(&[("a", 2.0), ("b", 6.0)]), Ok(3.0));
    assert!(Error::MissingBinding("b".into()).to_string().contains('b'));
}

#[test]
fn undefined_operations() {
    let ratio = Expression::parse("f / f").unwrap();
    for zero in [0.0, -0.0] {
        assert_eq!(ratio.evaluate(&[("f", zero)]), Err(Error::DivisionByZero));
    }
    assert_eq!(ratio.evaluate(&[("f", 3.0)]), Ok(1.0));
    assert_eq!(
        Expression::parse("log2(0)").unwrap().evaluate(&[]),
        Err(Error::LogDomain)
    );
    assert_eq!(
        Expression::parse("log2(x)")
            .unwrap()
            .evaluate(&[("x", -1.0)]),
        Err(Error::LogDomain)
    );
    assert_eq!(
        Expression::parse("x * 2")
            .unwrap()
            .evaluate(&[("x", f64::MAX)]),
        Err(Error::NonFinite)
    );
    assert_eq!(
        Expression::parse("1 / 0 + x").unwrap().evaluate(&[]),
        Err(Error::DivisionByZero)
    );
}
