use mathscribe::{
    Expression, FieldBinding, InputSource, OrderedData, ScalarCalculation, SeriesCalculation,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = include_bytes!("../tests/fixtures/chapter65-c2.json");
    let source = InputSource::new("chapter65", "1", "c2", bytes)?;
    let data = OrderedData::from_json(source, "series", "partial", Some(1))?;
    let frequencies = SeriesCalculation::new(
        ScalarCalculation::new(
            "frequency",
            "f",
            "Partial frequency",
            Some("Hz"),
            Expression::parse("a")?,
        )?,
        vec![FieldBinding::current("a", "frequency_hz")?],
    )?
    .evaluate(&data)?;
    let intervals = SeriesCalculation::new(
        ScalarCalculation::new(
            "interval",
            "c",
            "Adjacent partial interval",
            Some("cents"),
            Expression::parse("1200 * log2(b / a)")?,
        )?,
        vec![
            FieldBinding::current("a", "frequency_hz")?,
            FieldBinding::next("b", "frequency_hz")?,
        ],
    )?
    .evaluate(&data)?;
    assert_eq!(
        (data.len(), frequencies.len(), intervals.len()),
        (33, 33, 32)
    );
    assert_eq!(frequencies.rows()[32].coordinate(), 33);
    assert!(data.has_unit_step());
    assert!(intervals.symbolic_latex().contains("_{n+1}"));
    let identity = intervals.source();
    println!(
        "Source {} version {} schema {} SHA-256 {} software {}",
        identity.id(),
        identity.version(),
        identity.schema(),
        identity.sha256(),
        intervals.software_version()
    );
    for (raw, current) in data.rows().iter().zip(frequencies.rows()) {
        println!(
            "Raw/current {} original {} frequency {} {} MIDI {}",
            current.coordinate(),
            current.original_index(),
            current.value(),
            frequencies.unit().unwrap_or(""),
            raw.number("midi.number")?
        );
    }
    for (i, row) in intervals.rows().iter().enumerate() {
        let n = i + 1;
        let ideal = 1200.0 * (((n + 1) as f64) / (n as f64)).log2();
        assert_eq!(row.coordinate(), n as i64);
        assert!((row.value() - ideal).abs() < 1e-9);
        let origins = row.lineage();
        println!(
            "Interval {} original {} value {} {} from {}:{} and {}:{}",
            row.coordinate(),
            row.original_index(),
            row.value(),
            intervals.unit().unwrap_or(""),
            origins[0].coordinate(),
            origins[0].original_index(),
            origins[1].coordinate(),
            origins[1].original_index()
        );
        if row.coordinate() == 17 {
            assert!((row.value() - 98.95459223036794).abs() < 1e-9);
            assert_eq!((origins[0].coordinate(), origins[1].coordinate()), (17, 18));
            let worked = row.to_latex(2)?;
            assert!(worked.ends_with(r"\approx 98.95 \,\text{cents}"));
            println!("Worked {}: {}", row.coordinate(), worked);
        }
    }
    Ok(())
}
