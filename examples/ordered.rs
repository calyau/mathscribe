use mathscribe::{
    Expression, FieldBinding, InputSource, OrderedData, ScalarCalculation, SeriesCalculation,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = br#"{"samples":[
        {"n":3,"measurement":{"value":6.5}},
        {"n":1,"measurement":{"value":2.5}},
        {"n":2,"measurement":{"value":4.5}}
    ]}"#;
    let source = InputSource::new("sensor", "v1", "measurements", bytes)?;
    let data = OrderedData::from_json(source, "samples", "n", Some(1))?;
    println!("Source {} ({})", data.source().id(), data.source().sha256());
    for row in data.rows() {
        println!(
            "Coordinate {}, original index {}, value {}",
            row.coordinate(),
            row.original_index(),
            row.number("measurement.value")?
        );
    }
    let calculation = ScalarCalculation::new(
        "measurement_ratio",
        "r",
        "Successive measurement ratio",
        None,
        Expression::parse("b / a")?,
    )?;
    let series = SeriesCalculation::new(
        calculation,
        vec![
            FieldBinding::current("a", "measurement.value")?,
            FieldBinding::next("b", "measurement.value")?,
        ],
    )?
    .evaluate(&data)?;
    for row in series.rows() {
        println!(
            "Ratio at coordinate {}: {}",
            row.coordinate(),
            row.to_latex(2)?
        );
        for origin in row.lineage() {
            println!(
                "  {} = {} at coordinate {}, original index {}, ordered index {}",
                origin.alias(),
                origin.value(),
                origin.coordinate(),
                origin.original_index(),
                origin.ordered_index(),
            );
        }
    }
    Ok(())
}
