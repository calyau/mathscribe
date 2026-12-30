# 01 · From a formula to a worked result

How many doublings take a population from 5 to 40? A reader may want the answer, the formula, or the exact substitution that produced it. One evaluation can supply all three.

## Start a small consumer

Create a fresh binary project with Rust 1.95 or later. For the published 0.1 series, run the following in a directory where `doublings` is available.

```sh
cargo new --edition 2024 doublings
cd doublings
cargo add mathscribe@0.1
```

Before publication, skip the last line and use `cargo add --path /absolute/path/to/mathscribe` with your local checkout. Choose one dependency source. In this and the other guides replace `src/main.rs` with **one** Rust block and run `cargo run`. The examples require only Mathscribe. Assertions are checks on the specimen.

## MS-01 · SHOULD · Keep the evaluation record

```rust
use mathscribe::{Expression, ScalarCalculation};

fn main() -> Result<(), mathscribe::Error> {
    let rule = Expression::parse("log2(b / a)")?;
    let growth = ScalarCalculation::new(
        "doublings",
        "g",
        "Population growth",
        Some("doublings"),
        rule,
    )?;
    let first = growth.evaluate(&[("a", 5.0), ("b", 40.0)])?;
    let second = growth.evaluate(&[("a", 5.0), ("b", 20.0)])?;
    assert_eq!((first.value(), second.value()), (3.0, 2.0));
    println!("{}", first.to_latex(2)?);
    println!("{}", second.to_latex(2)?);
    Ok(())
}
```

The first line should show the base-two logarithm of 40 divided by 5 and end in 3.00 doublings. The second uses 20 and ends in 2.00. Both records remain usable.

Why does the result say `\approx 3.00` when three doublings are exact? The approximation sign marks the fixed-decimal display stage of every worked calculation. It appears even when rounding happens to leave the value unchanged. Use `first.value()` for arithmetic.

**Idiom.** Print `first.to_latex(2)?` and pass `first.value()` to further calculations.

**Avoid.** A hardcoded `println!("3.00 doublings")` survives the first test. Change 40 to 20 and it lies. Put fixture constants in assertions and derive the output from the record.

## MS-02 · CONSIDER · Choose by the required output

| Need | Smallest useful entry point | What comes back |
|---|---|---|
| Number only | `Expression::evaluate` | A checked `f64` |
| Unsubstituted formula | `Expression::to_latex` | A LaTeX fragment |
| Formula, supplied operands and result | `Expression::evaluate_record` | An owned `Evaluation` |
| Stable identifier, symbol, description and optional unit | `ScalarCalculation::evaluate` | A named calculation record |
| Ordered measurements and reductions in Rust | `SeriesCalculation::evaluate` | Rows with operand lineage |
| Reusable TOML, replay or MathML | `Document::parse` followed by evaluation | A `DocumentEvaluation` with publication views |

## MS-03 · MUST · Respect the scalar grammar

Scalar variables are single ASCII letters. Use decimal numbers, explicit `+`, `-`, `*`, `/`, parentheses and `log2`. A negative binding is valid. Unary minus, scientific-notation literals and implicit multiplication are outside this grammar.

**Idiom.** `Expression::parse("2 * a")` with `("a", -3.0)` gives −6. **Avoid.** `2a` and `2 * -3` both fail to parse. If the author needs `start_count` and `end_count` as meaningful names, choose a document. Replacing letters in rendered TeX risks changing unrelated symbols.

A logarithm requires a positive argument. The scientific model may require more. For population counts, validate each count as positive before using the ratio, since two negative counts also give a positive ratio.

## Summary

| Pattern | Check |
|---|---|
| MS-01 | Change one operand and inspect both worked equations. |
| MS-02 | Choose the return type that preserves the information you need. |
| MS-03 | Separate expression grammar from scientific input assumptions. |

**Related guides** · [Authoring style](02-authoring-style.md) · [Selection and aggregation](04-selection-aggregation.md) · [Wayfinder](../../skills/mathscribe/SKILL.md)
