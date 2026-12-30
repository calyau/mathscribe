# Mathscribe

Write a calculation once and use it in prose, equations, tables and plots.
Mathscribe evaluates the expression, remembers the operands and produces
LaTeX and MathML for the worked result.

For example, which neighbouring harmonics are the first to lie less
than a semitone apart? The answer is partials **17 and 18** (98.95 cents).
Change the threshold from 100 to 90 cents and the first pair becomes
**19 and 20** (88.80 cents). The same calculation supplies the new
substitution, the values quoted in prose and the point to mark on a graph.

## Getting started

Mathscribe requires Rust 1.95 or later. To use a local checkout, run
`cargo add --path /path/to/mathscribe` from your consuming project, using
the path to the repository. For installation from crates.io after publication, use

```sh
cargo add mathscribe@0.1
```

Start with an `Expression` for a single value. For a dataset or a finite
range, use a [TOML document](docs/documents.md). A document evaluation
can be [replayed with new parameters](docs/bounded-replay.md) and queried
for [publication views](docs/publishing.md).

To see the complete example from a source checkout, run

```sh
cargo run --locked --example publishing -- publication.html
```

Open `publication.html` in a browser to compare the two thresholds. The
example writes a self-contained page with native MathML, a two-panel SVG
figure and the data behind it. The command replaces the output file if it
already exists. All `cargo run --example` commands below assume a checkout.

## Skill and guides

The [Mathscribe skill](skills/mathscribe/SKILL.md) is a task-based wayfinder
for coding agents. Keep `skills/` and `docs/` together in the checkout so
the relative links work. You can also read the guides directly. Each has
a standalone Rust program, an expected result and counterexamples.

| I want to… | Guide |
|---|---|
| Evaluate a formula and show the substitution | [01 · First calculation](docs/guides/01-first-calculation.md) |
| Write readable TOML, choose symbols and label units | [02 · Authoring style](docs/guides/02-authoring-style.md) |
| Read nested JSON and handle irregular samples | [03 · Ordered data](docs/guides/03-ordered-data.md) |
| Filter observations and calculate a mean | [04 · Selection and aggregation](docs/guides/04-selection-aggregation.md) |
| Keep prose, equations, tables and plots in agreement | [05 · Publishing](docs/guides/05-publishing.md) |
| Compare a source edit with a parameter override | [06 · Replay and provenance](docs/guides/06-replay-provenance.md) |
| Distinguish a missing result from an error | [07 · Diagnosis and review](docs/guides/07-diagnosis-review.md) |
| Work through a population growth study from start to finish | [08 · A worked investigation](docs/guides/08-worked-investigation.md) |

## Scalar expressions

With Rust 1.95, run `cargo run --locked --example ratio` to calculate the interval in cents between two frequencies. The example also computes three doublings for a growth ratio of eight.

```rust
use mathscribe::Expression;

fn main() -> Result<(), mathscribe::Error> {
    let interval = Expression::parse("1200 * log2(b / a)")?;
    let cents = interval.evaluate(&[("a", 1111.908652527544), ("b", 1177.3150438526939)])?;
    assert!((cents - 98.95459223036794).abs() < 1e-9);
    assert_eq!(interval.to_latex(), r"1200 \cdot \log_{2}\left(\frac{b}{a}\right)");
    Ok(())
}
```

The same expression can be evaluated again with different bindings. `source()` returns the exact original text and `to_latex()` returns an owned fragment without math delimiters. Evaluation returns the full binary64 value. Format it separately when displaying rounded results.

The grammar accepts decimal numbers, single ASCII letter variables, parentheses, `+`, `-`, `*`, `/` and the one-argument function `log2`. Multiplication and division bind more tightly than addition and subtraction. Operators at each level associate to the left. Negative values can be supplied as bindings or produced by subtraction. Unary operators, implicit multiplication and exponent notation are unsupported.

Parsing is limited to 4096 bytes, 64 opening parentheses and 64 operator characters. Parsing and evaluation return typed errors. Evaluation checks all supplied bindings in order, then visits the expression from left to right. Extra finite, unique bindings are allowed. Division by either sign of zero, nonpositive logarithm arguments and non-finite numbers are errors.

Run `cargo test --locked` for the public API tests and documentation examples. The crate is available under the MIT license.

## Worked evaluations

A successful record owns the source, all supplied bindings in caller order, the raw result and both symbolic and substituted renderings. It remains usable after the expression and caller inputs are dropped or changed.

```rust
use mathscribe::Expression;

fn main() -> Result<(), mathscribe::Error> {
    let expression = Expression::parse("1200 * log2(b / a)")?;
    let record = expression.evaluate_record(&[("a", 1111.908652527544), ("b", 1177.3150438526939)])?;
    assert!(record.to_latex(2)?.ends_with(r"\approx 98.95"));
    assert!((record.value() - 98.95459223036794).abs() < 1e-9);
    Ok(())
}
```

The worked fragment uses actual operands in their shortest round-trip decimal spelling and groups negative bindings, including negative zero. Written literals and explicit groups are retained. The final approximation uses 0–15 decimal places, rounding the represented binary64 value to nearest with ties to even. A rounded negative zero retains its sign. Larger precision returns `Error::InvalidPrecision`. Evaluation errors match `evaluate()`, and a failed evaluation produces no record. The stored value remains unrounded.

## Named calculations

A stable identifier, display symbol and expression bindings have independent roles. The same symbol can appear on different calculations. Description and unit labels are plain text and are escaped when rendered. Units do not convert or validate numeric dimensions.

```rust
use mathscribe::{Expression, ScalarCalculation};

fn main() -> Result<(), mathscribe::Error> {
    let calculation = ScalarCalculation::new(
        "growth_doublings", "g", "Growth", Some("doublings"),
        Expression::parse("log2(b / a)")?,
    )?;
    let result = calculation.evaluate(&[("a", 1.0), ("b", 8.0)])?;
    assert_eq!(result.value(), 3.0);
    assert!(result.to_latex(0)?.ends_with(r"\approx 3 \,\text{doublings}"));
    Ok(())
}
```

Identifiers begin with an ASCII letter and contain up to 64 ASCII letters, digits, underscores or hyphens. Display symbols are one ASCII letter with an optional underscore and 1–16 ASCII alphanumeric subscript characters. Descriptions contain 1–1024 UTF-8 bytes and unit labels 1–64 bytes. Control characters are rejected. The evaluation owns its metadata and underlying scalar trace.

See [the packaged consumer procedure](docs/packaged-consumer.md) to exercise the locally built crate from a separate project.

## Ordered JSON data

Run `cargo run --locked --example ordered` for a nested measurement example. Supply bytes and explicit source, version and schema labels to `InputSource`. The source identity includes a SHA-256 digest of the exact bytes. The schema label is host-declared metadata.

`OrderedData::from_json` resolves object paths, checks exact integer coordinates and sorts rows while retaining their original zero-based positions. A positive declared step is checked on actual adjacent pairs. `has_unit_step()` requires a declared step of one and at least two rows. Numeric fields are read through `OrderedRow::number` with checked binary64 conversion. Plain integers must lie within ±9007199254740991. Decimal and exponent tokens retain their spelling until conversion. Overflow and nonzero underflow are errors.

Paths use dotted ASCII object names, with up to 16 segments and 255 bytes. Literal dotted keys that collide with descent are ambiguous. Duplicate JSON members are rejected throughout the document. Input bytes are limited to 1 MiB, container depth to 64 and records to 4096. Errors expose available source, field, original index and coordinate context. The library performs no file I/O.


## Ordered calculations

Bind each scalar alias to a numeric field in the current or next ordered row.
The complete input is validated before arithmetic. A next binding produces
one fewer output row, with each result anchored to the current coordinate.

~~~rust
use mathscribe::{Expression, FieldBinding, InputSource, OrderedData, ScalarCalculation, SeriesCalculation};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = InputSource::new("sensor", "v1", "sample", br#"[{"n":2,"v":6},{"n":1,"v":3}]"#)?;
    let data = OrderedData::from_json(source, "", "n", Some(1))?;
    let scalar = ScalarCalculation::new("ratio", "r", "Ratio", None, Expression::parse("b / a")?)?;
    let calculation = SeriesCalculation::new(scalar, vec![
        FieldBinding::current("a", "v")?,
        FieldBinding::next("b", "v")?,
    ])?;
    let result = calculation.evaluate(&data)?;
    assert_eq!(result.rows()[0].value(), 2.0);
    assert_eq!(result.rows()[0].lineage()[1].coordinate(), 2);
    Ok(())
}
~~~

Each result owns its scalar evaluation and operand origins, including source
identity, original and ordered positions, coordinates and binary64 values.
Binding-aware LaTeX uses n+1 only for a declared, validated unit step with
at least two rows. Other inputs use successor notation. The original scalar
trace retains its alias-based notation. Field failures precede arithmetic
failures, and any failure aborts the complete series.

## Complete chapter reproduction

Run `cargo run --locked --example harmonics` to load the shipped chapter
fixture, print all 33 current frequencies and 32 adjacent intervals, and
inspect the worked result at coordinate 17. The example checks every interval
against the ideal harmonic ratio. The ordered measurement example uses the
same typed calculation API for a different domain.

The [ordered consumer procedure](docs/ordered-consumer.md) builds the local
package and runs both examples from a separate consumer using the extracted
package. The [scalar consumer procedure](docs/packaged-consumer.md) remains
available for the ratio example.

## Selecting results

Compare the full binary64 results or bound operands using a typed predicate.
The selection owns its matching rows, including their original operand origins.
The first match is determined by ascending coordinate over the complete valid
series. An empty selection has no first row.

~~~rust
use mathscribe::{Comparison, Expression, FieldBinding, InputSource, OrderedData,
    Predicate, PredicateValue, ScalarCalculation, SeriesCalculation};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = InputSource::new("sensor", "v1", "sample", br#"[{"n":2,"v":6},{"n":1,"v":3}]"#)?;
    let data = OrderedData::from_json(source, "", "n", Some(1))?;
    let scalar = ScalarCalculation::new("reading", "r", "Reading", None, Expression::parse("a")?)?;
    let series = SeriesCalculation::new(scalar, vec![FieldBinding::current("a", "v")?])?.evaluate(&data)?;
    let predicate = Predicate::new(PredicateValue::Result, Comparison::Greater, PredicateValue::Constant(4.0))?;
    let selected = series.filter(&predicate)?;
    let row = selected.first().expect("one reading exceeds four");
    assert_eq!(row.coordinate(), 2);
    assert_eq!(row.lineage()[0].value(), 6.0);
    println!("{}", selected.filter_latex());
    Ok(())
}
~~~

Use `PredicateValue::Operand("a".into())` to refer to a scalar binding.
Aliases are single ASCII letters and must exist in the original series,
even when its domain is empty. Constants must be finite. Numeric equality
treats signed zeros as equal, and matching rows retain their original bits
and multiplicity. The predicate, filter and first-match LaTeX use the same
typed comparison and original domain. Formatting never changes selection.

## Reducing a selection

Count, extrema and mean operate on the selected result values, retaining
multiplicity. Extrema return the first matching row on a numeric tie, so the
coordinate and full operand lineage remain available. Empty selections have
count zero and no extrema or mean. The mean rounds the exact sum divided by
the count once to binary64, with ties to even. An exact zero sum gives positive
zero, while a negative nonzero mean can round to negative zero.

~~~rust
use mathscribe::{Comparison, Expression, FieldBinding, InputSource, OrderedData,
    Predicate, PredicateValue, ScalarCalculation, SeriesCalculation};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = InputSource::new("sensor", "v1", "sample", br#"[{"n":1,"v":3},{"n":2,"v":6}]"#)?;
    let data = OrderedData::from_json(source, "", "n", Some(1))?;
    let scalar = ScalarCalculation::new("reading", "r", "Reading", None, Expression::parse("a")?)?;
    let series = SeriesCalculation::new(scalar, vec![FieldBinding::current("a", "v")?])?.evaluate(&data)?;
    let predicate = Predicate::new(PredicateValue::Result, Comparison::Greater, PredicateValue::Constant(4.0))?;
    let selected = series.filter(&predicate)?;
    assert_eq!(selected.count(), 1);
    assert_eq!(selected.minimum().map(|row| (row.coordinate(), row.value())), Some((2, 6.0)));
    assert_eq!(selected.mean(), Some(6.0));
    println!("{}", selected.mean_latex());
    Ok(())
}
~~~

The four LaTeX methods state the original domain and selection. Count is
dimensionless. Extrema show the value and first witness coordinate separately.
The mean is displayed as an approximation to the mathematical mean. Each
undefined empty reduction is described explicitly.

## Both piano questions

Run `cargo run --locked --example selection` to compare strict 100- and
90-cent thresholds over all 32 adjacent physical-frequency intervals. The
first matching row supplies the worked substitution and its original operands.
A separate predicate compares the supplied adjacent MIDI numbers and reads
the corresponding supplied note names from the source rows. The example
also projects coordinates 20–24 after selection and demonstrates the same
reductions on sensor readings.

The [selection consumer procedure](docs/selection-consumer.md) builds the
local package and runs the actual example from an independent extracted
dependency. The host example uses serde_json to read supplied note names.

## Authored documents

Run `cargo run --offline --locked --example documents` to evaluate the unchanged
chapter TOML through a host-controlled filesystem resolver. The example
canonicalizes the requested path and checks it against the chapter root.
The library itself performs no I/O.

`Document::parse(location, source)` retains the original text and validates
schema, expressions and dependencies. `evaluate` takes a resolver and optional
parameter overrides, returning an owned snapshot. Columns retain full precision,
typed operand origins and symbolic and worked LaTeX. Selections retain their
complete valid domains and matches, with an optional first match. See
[authored documents](docs/documents.md) for the contract and limits.

See [bounded domains and replay](docs/bounded-replay.md) for immutable replay, provenance and display settings.

## Reproduce a complete document from a package

Run `cargo run --offline --locked --example document_reproduction` to
compare the original chapter document with an actual threshold edit and a
pinned replay. The host reads supplied names from the source data. The program
also checks the generated ideal intervals and an unrelated population example.
The [document consumer procedure](docs/document-consumer.md) builds the clean
local package and runs the shipped program in an independent Cargo project.

## Structured publishing

See [structured publishing](docs/publishing.md) and run `cargo run --offline --locked --example publication` for typed cells, tables, numeric series and global annotations.

See [mathematical publishing](docs/publishing.md#mathematical-notation) and run `cargo run --offline --locked --example mathml` for direct MathML alongside LaTeX.

### Complete offline publication

Run `cargo run --offline --locked --example publishing -- /path/to/publication.html`
with an output path you own, then open the HTML locally. The chapter compares
a source edit and a replay using typed views, native MathML, SVG and tables.
See [publishing structured views](docs/publishing.md) and the
[actual-package consumer recipe](docs/publishing-consumer.md) for the
complete downstream workflow.
