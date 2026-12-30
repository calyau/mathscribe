use mathscribe::{Expression, ScalarCalculation};

fn main() -> Result<(), mathscribe::Error> {
    let interval = ScalarCalculation::new(
        "frequency_interval",
        "c",
        "Frequency interval",
        Some("cents"),
        Expression::parse("1200 * log2(b / a)")?,
    )?;
    let a = 1111.908652527544;
    let b = 1177.3150438526939;
    let first = interval.evaluate(&[("a", a), ("b", b)])?;
    let original = first.to_latex(2)?;
    let reverse = interval.evaluate(&[("a", b), ("b", a)])?;
    assert!((first.value() - 98.95459223036794).abs() < 1e-9);
    assert!(original.ends_with(r"\approx 98.95 \,\text{cents}"));
    assert!(
        reverse
            .to_latex(2)?
            .ends_with(r"\approx -98.95 \,\text{cents}")
    );
    assert_eq!(first.to_latex(2)?, original);
    assert_eq!(first.definition_latex(), reverse.definition_latex());
    println!("{}", interval.definition_latex());
    println!("{original}");
    println!(
        "{:.2} {}",
        first.value(),
        first.unit().expect("interval has a unit")
    );
    println!("Reverse: {}", reverse.to_latex(2)?);
    let growth = ScalarCalculation::new(
        "growth_doublings",
        "g",
        "Growth",
        Some("doublings"),
        Expression::parse("log2(b / a)")?,
    )?;
    let record = growth.evaluate(&[("a", 1.0), ("b", 8.0)])?;
    assert_eq!(record.value(), 3.0);
    println!("Growth: {} doublings", record.value());
    println!("{}", record.to_latex(0)?);
    Ok(())
}
