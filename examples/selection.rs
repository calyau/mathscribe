use mathscribe::{
    Comparison, Expression, FieldBinding, InputSource, OrderedData, Predicate, PredicateValue,
    ScalarCalculation, SelectionEvaluation, SeriesCalculation,
};
use serde_json::Value;

fn below(threshold: f64) -> Result<Predicate, mathscribe::SelectionError> {
    Predicate::new(
        PredicateValue::Result,
        Comparison::Less,
        PredicateValue::Constant(threshold),
    )
}

fn show_selection(
    label: &str,
    selection: &SelectionEvaluation,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("{label}: {}", selection.filter_latex());
    println!("First: {}", selection.first_latex());
    println!("Count: {}", selection.count_latex());
    println!("Minimum: {}", selection.minimum_latex());
    println!("Maximum: {}", selection.maximum_latex());
    println!("Mean: {}", selection.mean_latex());
    if let Some(row) = selection.first() {
        println!(
            "Worked coordinate {} value {}: {}",
            row.coordinate(),
            row.value(),
            row.to_latex(2)?
        );
        for origin in row.lineage() {
            println!(
                "  {} {} = {} at {} (original {}, ordered {})",
                origin.alias(),
                origin.field(),
                origin.value(),
                origin.coordinate(),
                origin.original_index(),
                origin.ordered_index()
            );
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = InputSource::new(
        "chapter65",
        "1",
        "c2",
        include_bytes!("../tests/fixtures/chapter65-c2.json"),
    )?;
    let data = OrderedData::from_json(source, "series", "partial", Some(1))?;
    let identity = data.source();
    println!(
        "Source {} version {} schema {} SHA-256 {}",
        identity.id(),
        identity.version(),
        identity.schema(),
        identity.sha256()
    );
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
    println!(
        "Software {} definition {}",
        intervals.software_version(),
        intervals.definition_latex()
    );
    let below_100 = intervals.filter(&below(100.0)?)?;
    let below_90 = intervals.filter(&below(90.0)?)?;
    show_selection("Below 100 cents", &below_100)?;
    show_selection("Below 90 cents", &below_90)?;
    let midi = SeriesCalculation::new(
        ScalarCalculation::new(
            "midi_difference",
            "d",
            "Adjacent MIDI difference",
            None,
            Expression::parse("a - b")?,
        )?,
        vec![
            FieldBinding::current("a", "midi.number")?,
            FieldBinding::next("b", "midi.number")?,
        ],
    )?
    .evaluate(&data)?;
    let repeated = midi.filter(&Predicate::new(
        PredicateValue::Operand("a".into()),
        Comparison::Equal,
        PredicateValue::Operand("b".into()),
    )?)?;
    show_selection("Repeated adjacent keys", &repeated)?;
    if let Some(row) = repeated.first() {
        for origin in row.lineage() {
            let raw = data
                .rows()
                .iter()
                .find(|r| r.coordinate() == origin.coordinate())
                .ok_or("missing source row")?;
            let parsed: Value = serde_json::from_str(raw.raw_json())?;
            let name = parsed["midi"]["name"]
                .as_str()
                .ok_or("missing supplied MIDI name")?;
            println!(
                "Repeated key: partial {} MIDI {} supplied name {} (original {})",
                origin.coordinate(),
                origin.value(),
                name,
                origin.original_index()
            );
        }
    }
    // Project the viewport only after the global queries.
    for row in intervals
        .rows()
        .iter()
        .filter(|r| (20..=24).contains(&r.coordinate()))
    {
        println!(
            "Viewport {} → {}: {} cents",
            row.coordinate(),
            row.lineage()[1].coordinate(),
            row.value()
        );
    }
    let measurements = OrderedData::from_json(
        InputSource::new(
            "sensor",
            "v1",
            "sample",
            br#"[{"n":3,"v":6},{"n":1,"v":2},{"n":2,"v":4}]"#,
        )?,
        "",
        "n",
        Some(1),
    )?;
    let readings = SeriesCalculation::new(
        ScalarCalculation::new("reading", "r", "Reading", None, Expression::parse("a")?)?,
        vec![FieldBinding::current("a", "v")?],
    )?
    .evaluate(&measurements)?;
    let selected = readings.filter(&Predicate::new(
        PredicateValue::Result,
        Comparison::Greater,
        PredicateValue::Constant(2.0),
    )?)?;
    show_selection("Sensor readings above 2", &selected)?;
    Ok(())
}
