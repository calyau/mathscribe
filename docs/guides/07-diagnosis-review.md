# 07 · Diagnose a surprising answer

First identify the stage that produced the symptom. A malformed expression, a valid query with no answer and an offscreen match require different responses.

## MS-19 · MUST · Preserve the distinction between absence and failure

[Run this diagnostic](01-first-calculation.md) with a rule that cannot match a positive integer. One missing comparison result is legitimate. An unknown selection name is a programming error.

```rust
use mathscribe::{CoordinateRange, Document, PublicationError, ValueRef};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let spec = r#"
schema = 1
id = "diagnostic"
[domain]
variable = "n"
start = 1
end = 3
step = 1
[derive.inverse]
expression = "1 / n"
description = "Reciprocal"
[select.negative]
first = "inverse < 0"
symbol = "s"
"#;
    let run = Document::parse("check.toml", spec)?.evaluate_generated(&[])?;
    let page = run.publication();
    let selected = run.selection("negative").ok_or("unknown selection")?;
    assert!(selected.first().is_none());
    assert!(matches!(
        page.resolve(ValueRef::SelectedCoordinate("negative")),
        Err(PublicationError::NoMatch(_))
    ));
    assert!(matches!(
        page.resolve(ValueRef::SelectedCoordinate("typo")),
        Err(PublicationError::UnknownName(_))
    ));
    assert!(matches!(
        CoordinateRange::new(3, 2),
        Err(PublicationError::InvalidRange { .. })
    ));
    println!("{}", page.selection("negative")?.latex());
    Ok(())
}
```

**Idiom.** Resolve the named selection, then inspect `first()`. Render an explicit empty outcome when the predicate is valid. **Avoid.** `.ok().unwrap_or_default()` on a fallible lookup can make a misspelt path look like a genuine zero.

## MS-20 · SHOULD · Reduce a failure to a discriminating case

| Symptom | Check first | Smallest useful intervention |
|---|---|---|
| Name rejected during parsing | Scalar letters versus document paths, case, duplicate definitions, dependency cycles | Restore one known binding. Quote dotted TOML symbol keys. |
| Error location shifts after a Unicode character | Source spans use UTF-8 byte offsets. Reference spans belong to the decoded expression. | Slice the matching string with checked byte ranges. Do not index characters with byte offsets. |
| Unexpected missing row | Last successor, derived-domain intersection, viewport | Compare raw coordinates, complete derived domain and visible points in that order. |
| Missing field or duplicate coordinate | Source ID, original index, declared field path, coordinate | Remove one required field or repeat one key in a scratch fixture and inspect the typed error. |
| Division or logarithm fails | Actual operands, including those on the next row | A zero next frequency can fail the interval on the **previous** row. Propagate the failure. |
| Result changes on zoom | Whether filtering happened before selection | Compare `annotation(..., None)` with a viewport that excludes its first coordinate. |
| Result appears to violate a threshold | Raw number versus printed decimal, strict versus inclusive comparison | At 98.953 cents, 98.954592… is too large even though 98.95 looks smaller. |
| MathML fails or looks wrong | XML validity, escaped labels, actual browser layout | Distinguish forbidden XML characters from narrow layout or double escaping. |

## MS-21 · AVOID · Using the implementation as its own oracle

**Idiom.** Check measured frequencies with an independent ideal ratio when the data are known to model ideal harmonics. Check a real observation with an independently calculated pair and its neighbours. Record tolerances appropriate to the source and model.

**Avoid.** Computing the expected result with the same library method, or treating an ideal-series tolerance as a rule for measured sound. Agreement across views establishes consistency. The scientific premise still needs a separate argument.

## Summary

| Pattern | Review question |
|---|---|
| MS-19 | Can the reader tell no match from bad input? |
| MS-20 | Would the test fail for the plausible incorrect implementation? |
| MS-21 | Does the expected answer have an independent basis? |

**Related guides** · [Selection](04-selection-aggregation.md) · [Replay](06-replay-provenance.md) · [Worked investigation](08-worked-investigation.md)
