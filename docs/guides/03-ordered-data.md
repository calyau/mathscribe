# 03 · Ask what “next” means

An instrument reports values at seconds 2, 5 and 9. Its records arrive out of order. How much did the reading change each second? The answer depends on two different things, which observation comes next and how much time elapsed.

## MS-07 · MUST · Order by the measurement coordinate

[Run this consumer](01-first-calculation.md) with an in-memory resolver. It authorises exactly one source reference and hands the library immutable bytes.

```rust
use mathscribe::{DataRequest, DataResolver, Document, InputSource, RowOffset, ValueRef};
use std::io;

struct Instrument;

impl DataResolver for Instrument {
    type Error = io::Error;

    fn resolve(&mut self, request: &DataRequest) -> io::Result<InputSource> {
        if request.source_reference() != "sensor.json" {
            return Err(io::Error::new(io::ErrorKind::NotFound, "unknown series"));
        }
        let bytes = br#"{"samples":[
            {"time":9,"v":21},{"time":2,"v":10},{"time":5,"v":13}
        ]}"#;
        InputSource::new("bench", "1", "readings", bytes).map_err(io::Error::other)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let spec = r#"
schema = 1
id = "sensor"
[data]
source = "sensor.json"
records = "samples"
order-by = "time"
[derive.rate]
expression = "(next(v) - v) / (next(time) - time)"
description = "Change per second"
[select.fast]
first = "rate > 1.5"
symbol = "t_f"
"#;
    let run = Document::parse("lab/sensor.toml", spec)?.evaluate(&mut Instrument, &[])?;
    let rows = run.column("rate").ok_or("missing rate")?.rows();
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].coordinate(), rows[0].original_index()), (2, 1));
    assert_eq!((rows[0].value(), rows[1].value()), (1.0, 2.0));
    let page = run.publication();
    let next = page.resolve(ValueRef::SelectedField {
        selection: "fast",
        path: "time",
        offset: RowOffset::Next,
    })?;
    assert_eq!(next.text(), "9");
    println!("{}", page.worked("rate", 5)?.latex());
    Ok(())
}
```

The original position of time 2 is 1, its ordered position is 0 and its coordinate is 2. The second interval runs from 5 to 9, giving (21 − 13) / (9 − 5) = 2. The last input is still available even though it has no outgoing rate.

**Idiom.** Read the successor using `next(time)` and publish it with `RowOffset::Next`. **Avoid.** `time + 1` at 5 invents a measurement at 6. Dividing by a presumed one-second step gives 8 instead of 2.

## MS-08 · SHOULD · Declare only the spacing you can justify

Specify `step = 1` for a series where missing an integer key is a data error. Omit the step for legitimately irregular measurements. A declared step of 2 also enforces spacing. It does not justify the general subscript `n + 1`. A worked equation can always show the actual recorded coordinates.

**Idiom.** Use `records = ""` for a root array, or an object path such as `samples` for a nested array. Keep unique integer coordinates. **Avoid.** Renumbering rows after sorting to hide duplicates or gaps removes the evidence needed to interpret elapsed time.

## MS-09 · MUST · Give the host control of input

For a file-backed resolver, `resolved_path()` joins the reference to the document location. The host decides which paths it can read. For a trusted local book tree, see the [rooted example](../../examples/documents.rs). Resolve the root and candidate consistently, reject escapes and propagate errors. A virtual source can instead use an explicit mapping as above. Keep source ID, version and schema labels truthful. The schema label records what the host supplied.

**Avoid.** Returning the same sample for any requested reference makes a misspelt filename look like a successful reading. A host should report an absent input. An untrusted or concurrently mutable filesystem may warrant a separate access policy.

## Summary

| Pattern | A useful test |
|---|---|
| MS-07 | Permute arrival order. Rates stay fixed and original positions change. |
| MS-08 | Declare a step of one on the irregular fixture. Validation must fail. |
| MS-09 | Request an unknown file. The resolver must decline it. |

**Related guides** · [Authoring style](02-authoring-style.md) · [Publishing](05-publishing.md) · [Diagnosis](07-diagnosis-review.md)
