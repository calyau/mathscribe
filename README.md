# mathscribe

A Rust library for writing mathematics that can be evaluated and typeset from a single source.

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
