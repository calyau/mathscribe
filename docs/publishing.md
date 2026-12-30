# Publishing structured views

Run `cargo run --offline --locked --example publication` for the chapter
example. A successful document evaluation owns the input, derived rows,
selections and run provenance. Borrow its publisher with `run.publication()`.
Resolved cells and view results own their values and remain usable after the
run is dropped.

## Prose and cells

Use `ValueRef::Parameter`, `Coordinate`, `Field` or `Column` to refer to
existing values. `SelectedCoordinate`, `SelectedField` and `SelectedColumn`
refer to the first match of a named selection. A selected field with
`RowOffset::Next` uses the following actual ordered input row, even when
coordinates have gaps. A final row has no successor.

```rust
use mathscribe::ValueRef;
fn selected_text(run: &mathscribe::DocumentEvaluation) -> Result<String, mathscribe::PublicationError> {
    let cell = run.publication().resolve(ValueRef::SelectedColumn {
        selection: "first-below", column: "interval",
    })?;
    Ok(cell.to_html())
}
```

A cell exposes its typed value, plain formatted text, optional unit, display
settings, run identity and origin. Raw origins retain the source identity,
field path, coordinate and original and ordered positions. Derived origins
retain the evaluated row and its operands. Parameter values reflect overrides.
HTML and LaTeX methods escape text for their respective destinations. Unit
labels carry no dimensional proof.

Display precision is set by `with_display_settings` using a validated
`DisplaySettings` from 0 through 15 decimal places. Binary64 values round
to nearest, ties to even, with signed zero preserved. Integer tokens and text
are displayed exactly. Use the typed value for computation.

## Tables and charts

Request a table with ordered `TableColumn` descriptors. Its complete domain
is the intersection of the input coordinates and all requested derived
columns. An optional inclusive `CoordinateRange` filters the visible rows.
A missing or invalid requested field on a visible row fails the request.
Unknown derived names are checked even when the domain is empty.

`series` accepts a numeric field or derived column and returns unrounded
points with exact integer coordinates and cell lineage. It validates numeric
values over the complete domain before clipping. A raw-only chapter view has
33 rows and an interval view has 32. Clipping to 20–24 retains the operand
at 25 for the interval anchored at 24.

`annotation` resolves the global first match, then obtains the requested
numeric point and reports whether it is visible. The 100-cent threshold
selects 17 and the 90-cent replay selects 19 even when both are offscreen.
Selection uses full precision. At 98.953 the first match is 18, although
row 17 displays as 98.95.

## Failures

Unknown names, unavailable coordinates, reversed ranges, empty table
projections, absent referenced matches and contextual data failures have
distinct publication errors. An existing selection's `first()` returns
`None` normally when it has no match. Empty tables and series are valid.

## Mathematical notation

Run `cargo run --offline --locked --example mathml` for the chapter's
definition, worked row, selection, selected cell and threshold replay.
The same publisher supplies the existing LaTeX and complete native MathML.

~~~rust
use mathscribe::{Document, ValueRef};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let spec = r#"schema=1
id="ideal"
[domain]
variable="n"
start=1
end=4
step=1
[symbols]
n="n"
[derive.ratio]
expression="(n + 1) / n"
description="Adjacent ratio"
[select.first]
first="ratio < 2"
symbol="n_s"
"#;
    let run = Document::parse("ideal", spec)?.evaluate_generated(&[])?;
    let p = run.publication();
    let definition = p.equation("ratio")?;
    let worked = p.worked("ratio", 2)?;
    let selection = p.selection("first")?;
    let cell = p.resolve(ValueRef::SelectedColumn { selection: "first", column: "ratio" })?;
    assert_eq!(worked.domain(), &[1, 2, 3, 4]);
    println!("{}\n{}", definition.latex(), definition.mathml());
    println!("{}\n{}", worked.latex(), worked.mathml());
    println!("{}\n{}", selection.latex(), selection.mathml());
    println!("{}", cell.to_mathml()?);
    Ok(())
}
~~~

`equation` publishes a column definition, `worked` shows actual indexed
operands, their full-precision substitutions and the rounded result, and
`selection` states the predicate and global first match. A selection with
no matches renders an explicit no-match statement. Each `PublishedMath`
owns both strings and exposes the run identity, display settings and complete
valid coordinate domain. Unknown names and unavailable worked coordinates
return the corresponding publication errors.

MathML traverses the validated expression tree directly. It preserves
authored groups and decimal literals, arithmetic operators and base-two
logarithms. An index uses a unit step only when the input established one.
Irregular neighbours use an explicit successor in general notation and their
actual coordinates in worked notation. Display rounding follows the run's
0–15 decimal settings. Arithmetic and selection use the captured full values.

Dynamic text is escaped for XML 1.0. A forbidden character in a displayed
cell produces `PublicationError::InvalidXmlText` and leaves the original
cell available. Units remain plain text labels. MathML is a presentation
fragment with the MathML namespace and no external resources.

## Complete publication

Run `cargo run --offline --locked --example publishing -- /path/to/publication.html`
with an output path you own. Open the resulting self-contained HTML locally.
The author program reads the shipped fixtures, evaluates the original and
threshold-only source edit, and replays the original with an override. It
reconciles the full tables, series, references and lineage before composing
native MathML, an accessible SVG and semantic tables. It also exercises the
generated ideal, unrelated population document and typed failure cases.

For a fresh Cargo consumer using the actual packaged crate, follow the
[packaged publication recipe](publishing-consumer.md). The example can be
copied unchanged from the archive into the consumer's `src/main.rs`.
