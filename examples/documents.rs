use std::{fs, io, path::PathBuf};

use mathscribe::{DataRequest, DataResolver, Document, InputSource};

struct RootedResolver {
    root: PathBuf,
}

impl DataResolver for RootedResolver {
    type Error = io::Error;

    fn resolve(&mut self, request: &DataRequest) -> Result<InputSource, Self::Error> {
        let path = fs::canonicalize(request.resolved_path())?;
        if !path.starts_with(&self.root) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "outside chapter root",
            ));
        }
        InputSource::new("chapter65", "1", "c2", &fs::read(path)?).map_err(io::Error::other)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = fs::canonicalize(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/chapter65"),
    )?;
    let location = root.join("calculations/harmonics.toml");
    let source = fs::read_to_string(&location)?;
    let doc = Document::parse(&location, &source)?;
    let mut resolver = RootedResolver { root };
    for threshold in [100.0, 90.0] {
        let run = doc.evaluate(&mut resolver, &[("threshold", threshold)])?;
        let interval = run.column("interval").ok_or("missing interval")?;
        println!("{}", interval.definition_latex());
        for selection in run.selections() {
            println!("{}", selection.first_latex());
            if let Some(first) = selection.first() {
                println!(
                    "coordinate {}: {} versus {}",
                    first.coordinate(),
                    first.left().value(),
                    first.right().value()
                );
            }
        }
        if let Some(first) = run.selection("first-below").and_then(|s| s.first())
            && let Some(row) = interval.row(first.coordinate())
        {
            println!("{}", row.to_latex(2)?);
        }
    }
    Ok(())
}
