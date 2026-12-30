use mathscribe::{DataRequest, DataResolver, Document, DocumentOrigin, InputSource};
use serde_json::Value;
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
        let (id, schema) = match path.file_name().and_then(|n| n.to_str()) {
            Some("c2.json") => ("chapter65", "c2"),
            Some("population.json") => ("population", "sample"),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "unknown fixture",
                ));
            }
        };
        InputSource::new(id, "1", schema, &fs::read(path)?).map_err(io::Error::other)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = fs::canonicalize(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"))?;
    let location = root.join("chapter65/calculations/harmonics.toml");
    let source = fs::read_to_string(&location)?;
    let needle = "threshold = 100";
    assert_eq!(source.matches(needle).count(), 1);
    let edited = source.replacen(needle, "threshold = 90", 1);
    let mut host = FixtureHost { root: root.clone() };
    let original = Document::parse(&location, &source)?.evaluate(&mut host, &[])?;
    let changed = Document::parse(&location, &edited)?.evaluate(&mut host, &[])?;
    let replay = original.replay(&[("threshold", 90.0)])?;
    assert_ne!(
        original.provenance().source_sha256(),
        changed.provenance().source_sha256()
    );
    assert_eq!(
        original.provenance().source_sha256(),
        replay.provenance().source_sha256()
    );
    assert_eq!(changed.parameters(), replay.parameters());
    assert_eq!(
        original.replay(&[])?.provenance().identity(),
        original.provenance().identity()
    );
    let raw: Value = serde_json::from_slice(original.input().bytes())?;
    let records = raw["series"].as_array().ok_or("missing series")?;
    assert_eq!(records.len(), 33);
    for record in records {
        println!(
            "Raw partial={} Hz={} MIDI={} name={}",
            record["partial"],
            record["frequency_hz"],
            record["midi"]["number"],
            record["midi"]["name"]
        );
    }
    for (label, run, anchor, value, display) in [
        ("original", &original, 17, 98.95459223036794, "98.95"),
        ("edited", &changed, 19, 88.8006977325325, "88.80"),
        ("replay", &replay, 19, 88.8006977325325, "88.80"),
    ] {
        let column = run.column("interval").ok_or("missing interval")?;
        assert_eq!(column.rows().len(), 32);
        assert_eq!(
            column.definition_latex(),
            original.column("interval").unwrap().definition_latex()
        );
        println!(
            "{label}: source={} input={} run={} parameters={:?} definition={}",
            run.provenance().source_sha256(),
            run.input().identity().sha256(),
            run.provenance().identity(),
            run.parameters(),
            column.definition_latex()
        );
        for (i, row) in column.rows().iter().enumerate() {
            assert_eq!(
                row.value().to_bits(),
                original.column("interval").unwrap().rows()[i]
                    .value()
                    .to_bits()
            );
            print!("Interval {} = {}", row.coordinate(), row.value());
            for operand in row.operands() {
                if let DocumentOrigin::Field(field) = operand.origin() {
                    print!(
                        " [{} {}={} coordinate={} original={} ordered={} sha256={}]",
                        operand.name(),
                        field.path(),
                        field.value(),
                        field.coordinate(),
                        field.original_index(),
                        field.ordered_index(),
                        field.source().sha256()
                    );
                }
            }
            println!();
        }
        let below = run.selection("first-below").ok_or("missing selection")?;
        let first = below.first().ok_or("no match")?;
        assert_eq!(first.coordinate(), anchor);
        let row = column.row(anchor).ok_or("missing worked row")?;
        assert!((row.value() - value).abs() < 1e-9);
        assert!(row.to_latex(2)?.contains(display));
        println!(
            "{} matches={:?} worked={}",
            below.first_latex(),
            below
                .rows()
                .iter()
                .map(|r| r.coordinate())
                .collect::<Vec<_>>(),
            row.to_latex(2)?
        );
        let repeated = run
            .selection("first-repeated-key")
            .ok_or("missing repeated selection")?;
        println!(
            "{} matches={:?}",
            repeated.first_latex(),
            repeated
                .rows()
                .iter()
                .map(|r| r.coordinate())
                .collect::<Vec<_>>()
        );
        for hit in repeated.rows() {
            for op in hit.left_operands().iter().chain(hit.right_operands()) {
                if let DocumentOrigin::Field(field) = op.origin() {
                    println!(
                        "MIDI {}={} supplied name={}",
                        field.coordinate(),
                        field.value(),
                        records[field.original_index()]["midi"]["name"]
                    );
                }
            }
        }
        let visible: Vec<_> = column
            .rows()
            .iter()
            .filter(|r| (20..=24).contains(&r.coordinate()))
            .collect();
        let last = visible.last().ok_or("empty viewport")?;
        let DocumentOrigin::Field(next) = last.operands()[0].origin() else {
            return Err("missing successor".into());
        };
        assert_eq!((last.coordinate(), next.coordinate()), (24, 25));
        println!(
            "Viewport 20–24 ends {}→{}; global first {}",
            last.coordinate(),
            next.coordinate(),
            first.coordinate()
        );
    }
    let ideal_path = root.join("ideal.toml");
    let ideal =
        Document::parse(&ideal_path, &fs::read_to_string(&ideal_path)?)?.evaluate_generated(&[])?;
    let ideal_rows = ideal.column("interval").ok_or("missing ideal")?.rows();
    let physical = original
        .column("interval")
        .ok_or("missing physical")?
        .rows();
    assert_eq!((ideal_rows.len(), physical.len()), (128, 32));
    let mut max_error = 0.0_f64;
    for (i, row) in ideal_rows.iter().enumerate() {
        let n = i + 1;
        let expected = 1200.0 * ((n + 1) as f64 / n as f64).log2();
        assert_eq!(row.coordinate(), n as i64);
        assert!((row.value() - expected).abs() < 1e-9);
        if let Some(actual) = physical.get(i) {
            let error = (row.value() - actual.value()).abs();
            max_error = max_error.max(error);
            assert!(error < 1e-9);
        }
        println!("Ideal {n}: {} expected={expected}", row.value());
    }
    println!(
        "{} physical comparisons; maximum error {max_error}",
        physical.len()
    );
    let pop_path = root.join("population.toml");
    let population =
        Document::parse(&pop_path, &fs::read_to_string(&pop_path)?)?.evaluate(&mut host, &[])?;
    let scaled = population.replay(&[("scale", 2.0)])?;
    for (run, scale) in [(&population, 1.0), (&scaled, 2.0)] {
        let rate = run.column("rate").ok_or("missing rate")?;
        assert_eq!(rate.dependencies(), &["growth", "elapsed"]);
        for (row, expected) in rate.rows().iter().zip([scale, scale * 2.0 / 3.0]) {
            assert!((row.value() - expected).abs() < 1e-14);
            println!(
                "Population {} original={} rate={} operands={:?}",
                row.coordinate(),
                row.original_index(),
                row.value(),
                row.operands()
            );
        }
        println!(
            "Population run={} {}",
            run.provenance().identity(),
            run.selection("slow").ok_or("missing slow")?.first_latex()
        );
    }
    Ok(())
}
