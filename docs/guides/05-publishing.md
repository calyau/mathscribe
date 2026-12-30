# 05 · Publish a sentence, an equation and a chart together

A reader zooms in on harmonics 20–24. Should the annotation now say the first interval below 100 cents starts at 20? The question still concerns the full series. Its answer lies outside the visible window.

## MS-13 · MUST · Resolve the global selection before clipping

This [standalone example](01-first-calculation.md) asks a publisher for all three views. A charting host can draw the points in `series.points()`, then place the marker only when `mark.visible()` is true.

```rust
use mathscribe::{CoordinateRange, Document, NumericColumn, TableColumn, ValueRef};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let spec = r#"
schema = 1
id = "harmonics"
[domain]
variable = "n"
start = 1
end = 32
step = 1
[parameters]
threshold = 100
[symbols]
n = "n"
interval = "I"
threshold = "τ"
[derive.interval]
expression = "1200 * log2((n + 1) / n)"
description = "Adjacent interval"
unit = "cents"
[select.below]
first = "interval < threshold"
symbol = "n_s"
"#;
    let run = Document::parse("harmonics.toml", spec)?.evaluate_generated(&[])?;
    let page = run.publication();
    let view = Some(CoordinateRange::new(20, 24)?);
    let column = NumericColumn::Column("interval");
    let series = page.series(column, view)?;
    let table = page.table(
        &[TableColumn::Coordinate, TableColumn::Column("interval")],
        view,
    )?;
    let mark = page.annotation("below", column, view)?;
    assert_eq!(series.domain().len(), 32);
    assert_eq!((series.points().len(), table.rows().len()), (5, 5));
    assert_eq!(series.points()[0].coordinate(), 20);
    assert!(!mark.visible());

    let n = mark.point().coordinate();
    let interval = mark.point().cell();
    let limit = page.resolve(ValueRef::Parameter("threshold"))?;
    let worked = page.worked("interval", n)?;
    assert_eq!(interval.run_identity(), table.run_identity());
    assert_eq!(worked.run_identity(), series.run_identity());
    assert_eq!((n, interval.text()), (17, "98.95"));
    println!(
        "First below {} cents at harmonic {n}, measuring {}.",
        limit.text(),
        interval.to_html()
    );
    println!("{}", worked.mathml());
    println!("{}", worked.latex());
    Ok(())
}
```

**Idiom.** Use the selection’s coordinate in `worked`. Keep the prose truthful when the marker is offscreen. **Avoid.** Searching the five visible points returns 20 and silently changes the question. A local search is valid only if the author explicitly defines a new population.

## MS-14 · SHOULD · Use a separate view for each purpose

| Target | Use | Avoid |
|---|---|---|
| General rule | `page.equation("interval")?` | Substituting a particular row into the definition |
| Numerical explanation | `page.worked("interval", n)?` | Manually assembling operands from nearby array positions |
| Predicate and first match | `page.selection("below")?` | Printing a minimum for an empty population |
| Exact chart data | `point.coordinate()` and `point.y()` | Parsing a rounded cell or TeX string |
| Prose and tables | `resolve` and `table` with explicit columns | Transcribing a value from a figure caption |

A table’s domain is the intersection of the requested derived columns. For a 33-row recording with 32 neighbour pairs, a combined table has 32 rows. To show the final input too, iterate the raw table and resolve intervals by coordinate. Handle the known terminal absence explicitly. Propagate unexpected errors. The [complete chapter](../../examples/publishing.rs) demonstrates this.

## MS-15 · MUST · Escape for the destination

`cell.text()` is plain display text without its unit. `cell.to_html()` includes the unit and escapes text for HTML. `cell.to_latex()` supplies an escaped text fragment. `cell.to_mathml()?` validates XML text. For an equation, `PublishedMath::latex()` returns a fragment without delimiters, and `mathml()` returns a complete MathML element.

**Idiom.** Put escaped labels in text positions and generated MathML in a markup position. **Avoid.** Inserting raw source text into HTML allows a label such as `<em>` to be treated as markup. Escaping a complete generated MathML element again displays its tags.

Check the result in the intended reader. Look at the longest fraction, spacing before units, scrolling at narrow widths and whether a table or caption conveys the figure’s result without colour.

## Summary

| Pattern | Question |
|---|---|
| MS-13 | Does zooming preserve the answer? |
| MS-14 | Can all views identify the same evaluation? |
| MS-15 | Does the target render both symbols and untrusted labels correctly? |

**Related guides** · [Replay](06-replay-provenance.md) · [Publication contract](../publishing.md) · [Diagnostic cases](07-diagnosis-review.md)
