use mathscribe::{DataRequest, DataResolver, Document, InputSource, ValueRef};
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
    let run = Document::parse("chapter", SPEC)?.evaluate(&mut Chapter, &[])?;
    let p = run.publication();
    for math in [
        p.equation("interval")?,
        p.worked("interval", 17)?,
        p.selection("first-below")?,
    ] {
        println!("LaTeX: {}\nMathML: {}", math.latex(), math.mathml());
    }
    let cell = p.resolve(ValueRef::SelectedColumn {
        selection: "first-below",
        column: "interval",
    })?;
    println!("Cell MathML: {}", cell.to_mathml()?);
    let replay = run.replay(&[("threshold", 90.0)])?;
    let later = replay.publication().worked("interval", 19)?;
    println!("Replay: {}\n{}", later.latex(), later.mathml());
    Ok(())
}
