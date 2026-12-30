# 08 · When was growth below the cutoff?

An observer recorded 10 individuals on day 0, 20 on day 1 and 80 on day 4. The larger increase took longer. During which observation interval did the population first grow at fewer than 0.75 doublings per day?

## MS-22 · SHOULD · Predict the answer in the units of the question

| Days | Change | Doublings | Days elapsed | Doublings per day |
|---|---|---:|---:|---:|
| 0–1 | 10 → 20 | 1 | 1 | 1 |
| 1–4 | 20 → 80 | 2 | 3 | 2/3 |

**Idiom.** Divide each logarithmic change by its own duration. The second interval is the first qualifying one. **Avoid.** Comparing 1 and 2 directly suggests acceleration. Counting rows as days gives the wrong rate.

## MS-23 · MUST · Trace the answer to the observations

[Run the complete study](01-first-calculation.md). The input is deliberately out of order. The sample identifier establishes order. The day records elapsed time. Changing the cutoff to 0.6 should leave both rates intact and produce no match.

```rust
use mathscribe::{DataRequest, DataResolver, Document, InputSource, RowOffset, ValueRef};
use std::io;

struct Observations;

impl DataResolver for Observations {
    type Error = io::Error;

    fn resolve(&mut self, request: &DataRequest) -> io::Result<InputSource> {
        if request.source_reference() != "growth.json" {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "missing observations",
            ));
        }
        let data = br#"[
            {"sample":3,"day":4,"count":80},
            {"sample":1,"day":0,"count":10},
            {"sample":2,"day":1,"count":20}
        ]"#;
        InputSource::new("survey", "1", "counts", data).map_err(io::Error::other)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
schema = 1
id = "growth"
[data]
source = "growth.json"
records = ""
order-by = "sample"
step = 1
[parameters]
cutoff = 0.75
[symbols]
sample = "n"
day = "d"
count = "c"
gain = "g"
elapsed = "t"
rate = "r"
[derive.gain]
expression = "log2(next(count) / count)"
description = "Population doublings"
[derive.elapsed]
expression = "next(day) - day"
description = "Observation interval"
unit = "days"
[derive.rate]
expression = "gain / elapsed"
description = "Average daily growth"
unit = "doublings per day"
[select.slow]
first = "rate < cutoff"
symbol = "n_s"
"#;
    let run = Document::parse("growth.toml", source)?.evaluate(&mut Observations, &[])?;
    let lower = run.replay(&[("cutoff", 0.6)])?;
    for result in [&run, &lower] {
        let rates = result.column("rate").ok_or("missing rate")?.rows();
        assert_eq!(rates.len(), 2);
        assert_eq!(rates[0].value(), 1.0);
        assert!((rates[1].value() - 2.0 / 3.0).abs() < 1e-12);
        let page = result.publication();
        let limit = page.resolve(ValueRef::Parameter("cutoff"))?;
        let selection = result.selection("slow").ok_or("unknown selection")?;
        let Some(hit) = selection.first() else {
            println!("No interval below {} doublings per day.", limit.text());
            continue;
        };
        let day = |offset| {
            page.resolve(ValueRef::SelectedField {
                selection: "slow",
                path: "day",
                offset,
            })
        };
        let rate = page.resolve(ValueRef::SelectedColumn {
            selection: "slow",
            column: "rate",
        })?;
        println!(
            "First below {} doublings per day on days {}–{}, averaging {}.",
            limit.text(),
            day(RowOffset::Current)?.text(),
            day(RowOffset::Next)?.text(),
            rate.to_html()
        );
        println!("{}", page.worked("rate", hit.coordinate())?.latex());
    }
    assert_eq!(
        run.selection("slow")
            .and_then(|s| s.first())
            .map(|h| h.coordinate()),
        Some(2)
    );
    assert!(
        lower
            .selection("slow")
            .ok_or("missing slow")?
            .first()
            .is_none()
    );
    Ok(())
}
```

The result is about 0.67 doublings per day from day 1 to day 4. The coordinate is **sample 2**. The study supports a statement about the interval’s average. It cannot identify an exact instant when the rate changed.

**Idiom.** Fetch both days relative to the selected record. Show the worked rate at the selected coordinate. If the reader needs the intermediate calculations, request `worked("gain", hit.coordinate())` and `worked("elapsed", hit.coordinate())` as well.

**Avoid.** Printing “day 2” because the selection returned 2. The data contain no observation on day 2.

## MS-24 · CONSIDER · Change one assumption at a time

1. Reverse the array in the resolver. The two rates stay fixed. Original positions and input identity change.
2. Keep all counts and change the last day from 4 to 3. The second rate becomes 1 and neither cutoff matches. Update the example assertions to test that new prediction.
3. Restore the original days, then give two successive observations the same day. Expect a division error. For real data, have the host check that days increase and counts are positive before reporting growth.

## Summary

| Pattern | Evidence |
|---|---|
| MS-22 | Independent calculation in doublings per day |
| MS-23 | Actual start and end days, selected rate and worked row |
| MS-24 | A parameter edit, an input edit and a failure with distinct predictions |

**Related guides** · [Document style](02-authoring-style.md) · [Provenance](06-replay-provenance.md) · [Skill wayfinder](../../skills/mathscribe/SKILL.md)
