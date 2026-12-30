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
