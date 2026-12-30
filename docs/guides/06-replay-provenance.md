# 06 · Reproduce a calculation and explain what changed

Two readers obtain 88.80 cents. One changed the TOML source. The other replayed a saved run with a new parameter. Can they tell which document each used?

## MS-16 · MUST · Choose the operation that matches the edit

| Intended change | Operation | What survives |
|---|---|---|
| Try a different declared parameter | `run.replay(&[("threshold", 90.0)])` | Captured input, authored source and other effective parameters |
| Change decimal places | `run.with_display_settings(settings)` | Raw values and selection |
| Change a formula or default in TOML | Parse the revised source and evaluate | Only the inputs the host actually supplies again |
| Read new JSON bytes | Evaluate the document again through its resolver | Authored definitions, subject to successful input validation |
| Repeat the exact run in memory | `run.replay(&[])` | Captured effective values, including previous overrides |

[Run the following experiment](01-first-calculation.md). It distinguishes three kinds of change with one calculation.

```rust
use mathscribe::{DisplaySettings, Document, ValueRef};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
schema = 1
id = "series"
[domain]
variable = "n"
start = 1
end = 32
step = 1
[parameters]
threshold = 100
[derive.interval]
expression = "1200 * log2((n + 1) / n)"
description = "Adjacent interval"
unit = "cents"
[select.below]
first = "interval < threshold"
symbol = "s"
"#;
    let baseline = Document::parse("series.toml", source)?.evaluate_generated(&[])?;
    let trial = baseline.replay(&[("threshold", 90.0)])?;
    let revised = source.replacen("threshold = 100", "threshold = 90", 1);
    let edited = Document::parse("series.toml", &revised)?.evaluate_generated(&[])?;
    let compact = trial.with_display_settings(DisplaySettings::new(0)?);
    let answer = ValueRef::SelectedColumn {
        selection: "below",
        column: "interval",
    };

    assert_eq!(trial.parameters(), edited.parameters());
    assert_eq!(
        baseline.provenance().source_sha256(),
        trial.provenance().source_sha256()
    );
    assert_ne!(
        edited.provenance().source_sha256(),
        trial.provenance().source_sha256()
    );
    assert_ne!(
        edited.provenance().identity(),
        trial.provenance().identity()
    );
    assert_eq!(
        trial.replay(&[])?.provenance().identity(),
        trial.provenance().identity()
    );
    for run in [&baseline, &trial, &edited, &compact] {
        println!("{}", run.publication().resolve(answer)?.to_html());
    }
    Ok(())
}
```

Expect 98.95, 88.80, 88.80 and 89 cents. The compact view still selects 19. The previous value at 17 was never overwritten.

**Idiom.** Compare each experiment with an explicitly retained baseline. **Avoid.** Assuming `trial.replay(&[])` resets the original defaults. It retains the trial’s effective threshold.

## MS-17 · SHOULD · Keep evidence for both source and result

Capture the authored specification and its location, exact dataset bytes or a reproducible reference to them, source labels, parameters, display settings and software version. Use `run.provenance()` to inspect the application’s account of the run. A digest can identify saved bytes. It cannot recover a discarded file.

**Idiom.** Verify a content change and a presentation change separately. A trailing space in the JSON can change source identity while leaving every interval equal. A new precision changes the view identity while preserving the comparison. **Avoid.** Using a path or a formatted value as the only cache key.

## MS-18 · CONSIDER · Separate the calculation cache from the renderer

Compare run identities before combining cells and annotations from separate evaluations. Include output format, template version and viewport in a rendered-asset key. If distinct processes should agree, give them the same location convention, input versions, effective settings and compatible software. A digest match alone cannot establish equivalence between different numerical platforms.

## Summary

| Pattern | Test |
|---|---|
| MS-16 | Edit source, replay an override and compare provenance. |
| MS-17 | Change one input byte and check the identity as well as the numbers. |
| MS-18 | Change only the viewport. The output asset should change while the global answer stays put. |

**Related guides** · [Bounded domains](../bounded-replay.md) · [Diagnosis](07-diagnosis-review.md) · [Publisher](05-publishing.md)
