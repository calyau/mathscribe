use mathscribe::{CalculationEvaluation, Error, Expression, ScalarCalculation};

fn calc(
    id: &str,
    symbol: &str,
    description: &str,
    unit: Option<&str>,
) -> Result<ScalarCalculation, Error> {
    ScalarCalculation::new(
        id,
        symbol,
        description,
        unit,
        Expression::parse("b / a").unwrap(),
    )
}

#[test]
fn owned_named_snapshots() {
    let record: CalculationEvaluation = {
        let mut id = String::from("ratio_1");
        let mut symbol = String::from("c_17");
        let mut description = String::from("Frequency ratio");
        let mut unit = String::from("cents");
        let calculation = calc(&id, &symbol, &description, Some(&unit)).unwrap();
        assert!(!format!("{calculation:?}").is_empty());
        assert_eq!(calculation.id(), "ratio_1");
        assert_eq!(calculation.symbol(), "c_17");
        assert_eq!(calculation.description(), "Frequency ratio");
        assert_eq!(calculation.unit(), Some("cents"));
        assert_eq!(calculation.expression().source(), "b / a");
        let record = calculation.evaluate(&[("a", 2.0), ("b", 8.0)]).unwrap();
        assert_eq!(
            calculation
                .evaluate(&[("a", 8.0), ("b", 2.0)])
                .unwrap()
                .value(),
            0.25
        );
        assert!(calculation.evaluate(&[]).is_err());
        id.clear();
        symbol.clear();
        description.clear();
        unit.clear();
        record
    };
    assert!(!format!("{record:?}").is_empty());
    assert_eq!(record.id(), "ratio_1");
    assert_eq!(record.symbol(), "c_17");
    assert_eq!(record.description(), "Frequency ratio");
    assert_eq!(record.unit(), Some("cents"));
    assert_eq!(record.value(), 4.0);
    assert_eq!(record.evaluation().source(), "b / a");
    assert_eq!(
        record.evaluation().bindings(),
        &[("a".into(), 2.0), ("b".into(), 8.0)]
    );
    assert_eq!(record.definition_latex(), r"c_{17} = \frac{b}{a}");
    assert_eq!(record.description_latex(), r"\text{Frequency ratio}");
    assert_eq!(
        record.to_latex(2).unwrap(),
        r"c_{17} = \frac{b}{a} = \frac{8}{2} \approx 4.00 \,\text{cents}"
    );
}

#[test]
fn metadata_boundaries_and_order() {
    let id = format!("A{}", "z".repeat(63));
    let symbol = format!("c_{}", "7".repeat(16));
    let description = "é".repeat(512);
    let unit = "é".repeat(32);
    assert!(calc(&id, &symbol, &description, Some(&unit)).is_ok());
    for id in [
        "".to_owned(),
        "1a".into(),
        "_a".into(),
        "a.b".into(),
        "é".into(),
        format!("{id}x"),
    ] {
        assert!(matches!(calc(&id, "x", "d", None), Err(Error::InvalidIdentifier(s)) if s == id));
    }
    for symbol in [
        "",
        "ab",
        "x_",
        "x_a_b",
        "x_{1}",
        r"\alpha",
        "é",
        "x_é",
        "1",
        "x_12345678901234567",
    ] {
        assert!(
            matches!(calc("id", symbol, "d", None), Err(Error::InvalidSymbol(s)) if s == symbol)
        );
    }
    for description in [
        "".to_owned(),
        format!("{description}x"),
        "é".repeat(513),
        "a\nb".into(),
        "a\rb".into(),
        "a\tb".into(),
        "a\0b".into(),
        "a\u{85}b".into(),
    ] {
        assert!(
            matches!(calc("id", "x", &description, None), Err(Error::InvalidMetadata(s)) if s == "description")
        );
    }
    for unit in [
        "".to_owned(),
        format!("{unit}x"),
        "é".repeat(33),
        "a\nb".into(),
        "a\0b".into(),
    ] {
        assert!(
            matches!(calc("id", "x", "d", Some(&unit)), Err(Error::InvalidMetadata(s)) if s == "unit")
        );
    }
    assert!(matches!(calc("", "", "", Some("")), Err(Error::InvalidIdentifier(s)) if s.is_empty()));
    assert!(matches!(calc("id", "", "", Some("")), Err(Error::InvalidSymbol(s)) if s.is_empty()));
    assert!(
        matches!(calc("id", "x", "", Some("")), Err(Error::InvalidMetadata(s)) if s == "description")
    );
    assert!(
        matches!(calc("id", "x", "d", Some("")), Err(Error::InvalidMetadata(s)) if s == "unit")
    );
    assert!(
        Error::InvalidIdentifier("bad!".into())
            .to_string()
            .contains("bad!")
    );
}

#[test]
fn identity_and_binding_are_independent() {
    let first = calc("first_id", "x", "first", None).unwrap();
    let second = calc("second-id", "x", "second", None).unwrap();
    assert_ne!(first.id(), second.id());
    assert_eq!(first.symbol(), second.symbol());
    assert!(matches!(first.evaluate(&[("x", 2.0)]), Err(Error::MissingBinding(s)) if s == "b"));
    assert!(matches!(
        Expression::parse(first.id()),
        Err(Error::InvalidSyntax)
    ));
    assert_eq!(
        first.evaluate(&[("a", 2.0), ("b", 8.0)]).unwrap().value(),
        4.0
    );
    assert_eq!(
        second.evaluate(&[("a", 8.0), ("b", 2.0)]).unwrap().value(),
        0.25
    );
    assert!(matches!(
        first.evaluate(&[("a", 0.0), ("b", 1.0)]),
        Err(Error::DivisionByZero)
    ));
    let no_unit = first.evaluate(&[("a", 1.0), ("b", 2.0)]).unwrap();
    assert_eq!(
        no_unit.to_latex(0).unwrap(),
        r"x = \frac{b}{a} = \frac{2}{1} \approx 2"
    );
}

#[test]
fn escaping_is_applied_to_final_output() {
    let hostile = r"\{}$&#%_^~";
    let escaped = r"\text{\textbackslash{}\{\}\$\&\#\%\_\textasciicircum{}\textasciitilde{}}";
    let calculation = calc("id", "c_17", hostile, Some(hostile)).unwrap();
    assert_eq!(calculation.description(), hostile);
    assert_eq!(calculation.unit(), Some(hostile));
    assert_eq!(calculation.description_latex(), escaped);
    let record = calculation.evaluate(&[("a", 2.0), ("b", 8.0)]).unwrap();
    assert_eq!(record.description_latex(), escaped);
    assert_eq!(
        record.to_latex(2).unwrap(),
        format!(r"c_{{17}} = \frac{{b}}{{a}} = \frac{{8}}{{2}} \approx 4.00 \,{escaped}")
    );
    assert_eq!(record.to_latex(16), Err(Error::InvalidPrecision));
}

#[test]
fn flagship_and_growth() {
    let interval = ScalarCalculation::new(
        "frequency_interval",
        "c",
        "Frequency interval",
        Some("cents"),
        Expression::parse("1200 * log2(b / a)").unwrap(),
    )
    .unwrap();
    let a = 1111.908652527544;
    let b = 1177.3150438526939;
    let first = interval.evaluate(&[("a", a), ("b", b)]).unwrap();
    let reverse = interval.evaluate(&[("a", b), ("b", a)]).unwrap();
    assert!((first.value() - 98.95459223036794).abs() < 1e-9);
    assert!(
        first
            .to_latex(2)
            .unwrap()
            .ends_with(r"\approx 98.95 \,\text{cents}")
    );
    assert!(
        reverse
            .to_latex(2)
            .unwrap()
            .ends_with(r"\approx -98.95 \,\text{cents}")
    );
    assert_eq!(first.definition_latex(), interval.definition_latex());
    assert_eq!(first.evaluation().bindings()[0].1, a);
    let growth = ScalarCalculation::new(
        "growth_doublings",
        "g",
        "Growth",
        Some("doublings"),
        Expression::parse("log2(b / a)").unwrap(),
    )
    .unwrap();
    assert_eq!(
        growth.evaluate(&[("a", 1.0), ("b", 8.0)]).unwrap().value(),
        3.0
    );
    assert!(matches!(Expression::parse("sin(x)"), Err(Error::UnknownFunction(s)) if s == "sin"));
}
