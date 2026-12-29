use mathscribe::Expression;

fn main() -> Result<(), mathscribe::Error> {
    let expression = Expression::parse("1200 * log2(b / a)")?;
    let interval =
        expression.evaluate_record(&[("a", 1111.908652527544), ("b", 1177.3150438526939)])?;
    println!("{}", interval.to_latex(2)?);
    println!("{:.2} cents", interval.value());
    let reverse =
        expression.evaluate_record(&[("a", 1177.3150438526939), ("b", 1111.908652527544)])?;
    println!("Reverse: {}", reverse.to_latex(2)?);
    let growth = Expression::parse("log2(b / a)")?;
    let record = growth.evaluate_record(&[("a", 1.0), ("b", 8.0)])?;
    println!("Growth: {} doublings", record.value());
    println!("{}", record.to_latex(0)?);
    Ok(())
}
