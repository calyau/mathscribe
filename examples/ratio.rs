use mathscribe::Expression;

fn main() -> Result<(), mathscribe::Error> {
    let expression = Expression::parse("1200 * log2(b / a)")?;
    let cents = expression.evaluate(&[("a", 1111.908652527544), ("b", 1177.3150438526939)])?;
    println!("{}", expression.to_latex());
    println!("{cents:.2} cents");
    let growth = Expression::parse("log2(b / a)")?;
    println!(
        "Growth: {} doublings",
        growth.evaluate(&[("a", 1.0), ("b", 8.0)])?
    );
    Ok(())
}
