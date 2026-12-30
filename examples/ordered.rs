use mathscribe::{InputSource, OrderedData};

fn main() -> Result<(), mathscribe::DataError> {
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
    Ok(())
}
