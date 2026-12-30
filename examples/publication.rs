use mathscribe::{
    CoordinateRange, DataRequest, DataResolver, Document, InputSource, NumericColumn, RowOffset,
    TableColumn, ValueRef,
};
use std::io;

const SPEC: &str = include_str!("../tests/fixtures/chapter65/calculations/harmonics.toml");
const DATA: &[u8] = include_bytes!("../tests/fixtures/chapter65/data/c2.json");

struct Chapter;
impl DataResolver for Chapter {
    type Error = io::Error;
    fn resolve(&mut self, _: &DataRequest) -> Result<InputSource, Self::Error> {
        InputSource::new("chapter65", "1", "c2", DATA).map_err(io::Error::other)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let run = Document::parse("chapter/calculations/harmonics.toml", SPEC)?
        .evaluate(&mut Chapter, &[])?;
    let pubview = run.publication();
    let threshold = pubview.resolve(ValueRef::Parameter("threshold"))?;
    let coordinate = pubview.resolve(ValueRef::SelectedCoordinate("first-below"))?;
    let interval = pubview.resolve(ValueRef::SelectedColumn {
        selection: "first-below",
        column: "interval",
    })?;
    let name = pubview.resolve(ValueRef::SelectedField {
        selection: "first-repeated-key",
        path: "midi.name",
        offset: RowOffset::Current,
    })?;
    let midi = pubview.resolve(ValueRef::Field {
        path: "midi.number",
        coordinate: 22,
    })?;
    println!(
        "Below {} at {}: {}. Repeated key {} ({})",
        threshold.text(),
        coordinate.text(),
        interval.to_html(),
        name.text(),
        midi.text()
    );
    let table = pubview.table(
        &[
            TableColumn::Coordinate,
            TableColumn::Field("midi.name"),
            TableColumn::Field("frequency_hz"),
            TableColumn::Column("interval"),
        ],
        None,
    )?;
    assert_eq!(table.rows().len(), 32);
    let viewport = Some(CoordinateRange::new(20, 24)?);
    let series = pubview.series(NumericColumn::Column("interval"), viewport)?;
    for point in series.points() {
        println!("{}: {}", point.coordinate(), point.y());
    }
    let annotation =
        pubview.annotation("first-below", NumericColumn::Column("interval"), viewport)?;
    assert_eq!(annotation.point().coordinate(), 17);
    assert!(!annotation.visible());
    let replay = run.replay(&[("threshold", 90.0)])?;
    let later = replay.publication().annotation(
        "first-below",
        NumericColumn::Column("interval"),
        viewport,
    )?;
    assert_eq!(later.point().coordinate(), 19);
    println!(
        "Replay: {} at {}",
        later.point().cell().text(),
        later.point().coordinate()
    );
    Ok(())
}
