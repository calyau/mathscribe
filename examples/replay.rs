use mathscribe::{DataRequest, DataResolver, DisplaySettings, Document, InputSource};
use std::{error::Error, fs, io, path::PathBuf};

struct FixtureHost {
    root: PathBuf,
}
impl DataResolver for FixtureHost {
    type Error = io::Error;
    fn resolve(&mut self, request: &DataRequest) -> Result<InputSource, Self::Error> {
        let path = fs::canonicalize(request.resolved_path())?;
        if !path.starts_with(&self.root) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "outside fixture root",
            ));
        }
        InputSource::new("fixture", "1", "json", &fs::read(path)?).map_err(io::Error::other)
    }
}
fn main() -> Result<(), Box<dyn Error>> {
    let root = fs::canonicalize(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"))?;
    let chapter = root.join("chapter65/calculations/harmonics.toml");
    let doc = Document::parse(&chapter, &fs::read_to_string(&chapter)?)?;
    let original = {
        let mut host = FixtureHost { root: root.clone() };
        doc.evaluate(&mut host, &[("threshold", 90.0)])?
    };
    let replay = original.replay(&[("threshold", 100.0)])?;
    let display = original.with_display_settings(DisplaySettings::new(0)?);
    for run in [&original, &replay, &display] {
        let first = run
            .selection("first-below")
            .and_then(|s| s.first())
            .ok_or("no match")?;
        println!(
            "{} {:?} first={} {}",
            run.provenance().identity(),
            run.parameters(),
            first.coordinate(),
            run.worked_latex("interval", first.coordinate())?
                .ok_or("missing row")?
        );
    }
    let ideal_path = root.join("ideal.toml");
    let ideal = Document::parse(&ideal_path, &fs::read_to_string(ideal_path.clone())?)?
        .evaluate_generated(&[])?;
    let intervals = ideal.column("interval").ok_or("missing ideal")?;
    let chapter_intervals = original.column("interval").ok_or("missing chapter")?;
    let max_error = chapter_intervals
        .rows()
        .iter()
        .map(|r| {
            (r.value()
                - intervals
                    .row(r.coordinate())
                    .expect("shared coordinate")
                    .value())
            .abs()
        })
        .fold(0.0_f64, f64::max);
    println!(
        "generated rows={} max chapter error={} identity={}",
        intervals.rows().len(),
        max_error,
        ideal.provenance().identity()
    );
    let pop_path = root.join("population.toml");
    let pop = Document::parse(&pop_path, &fs::read_to_string(&pop_path)?)?;
    let population = pop.evaluate(&mut FixtureHost { root }, &[])?;
    let scaled = population.replay(&[("scale", 2.0)])?;
    for run in [&population, &scaled] {
        for row in run.column("rate").ok_or("missing rate")?.rows() {
            println!(
                "sample={} original={} rate={}",
                row.coordinate(),
                row.original_index(),
                row.value()
            );
        }
        println!(
            "{} {}",
            run.provenance().identity(),
            run.selection("slow")
                .ok_or("missing selection")?
                .first_latex()
        );
    }
    Ok(())
}
