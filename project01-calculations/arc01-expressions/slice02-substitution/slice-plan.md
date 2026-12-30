# Slice 02 · Substitute actual operands

**Accepted locally · v1.1** · [Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

## Delivery and baseline

From accepted Slice 01 source `afdc30918bc0663fb7a772db1b2ec649fa4e8cb5` on `feature/scalar-expression`, a Rust author can keep an immutable record of a successful evaluation and show symbolic, substituted and rounded stages. Keep all existing scalar APIs, grammar, numeric order, diagnostics, examples and tests. No named calculations, JSON, TOML, MathML or symbolic simplification enter this slice. The local candidate remains subject to independent CDC acceptance and Duncan’s later integration decision.

## Binding public contract

The signatures below are an interface sketch. Export `Evaluation` from the crate root with Debug and private fields.

```rust
impl Expression {
    pub fn evaluate_record(&self, bindings: &[(&str, f64)]) -> Result<Evaluation, Error>;
}
impl Evaluation {
    pub fn source(&self) -> &str;
    pub fn value(&self) -> f64;
    pub fn bindings(&self) -> &[(String, f64)];
    pub fn symbolic_latex(&self) -> &str;
    pub fn substituted_latex(&self) -> &str;
    pub fn to_latex(&self, decimal_places: u8) -> Result<String, Error>;
}
```

A record owns exact source, the successful raw binary64 value, every supplied binding name and value in original caller order, and both unrounded renderings. Extra finite unique bindings remain permitted and are recorded. Borrowing the record’s bindings cannot mutate them. Dropping the expression, dropping or changing caller strings and values, a later successful evaluation or an error must leave the record unchanged. There is no partial record on failure. `evaluate_record` has exactly the same validation order, values and errors as `evaluate`.

The symbolic rendering equals the existing `Expression::to_latex()`. The substituted rendering replaces variable nodes with their actual binary64 operands using Rust’s shortest round-trip decimal Display spelling, independent of the requested result precision. Written numeric literals retain their original spelling, including trailing zeros. Every negative bound value, including negative zero, is wrapped in `\left(…\right)` so multiplication and subtraction keep the intended operand. Existing explicit groups remain. No reevaluation, cancellation, expression parsing or operator reassociation occurs during rendering.

`to_latex(p)` returns `symbolic = substituted \approx rounded` as one fragment without delimiters. Always use the approximation sign for the fixed-decimal view, even if the displayed number happens to be exact. The allowed precision is 0 through 15 inclusive. Add unit variant `Error::InvalidPrecision` for larger values. Validate precision before constructing the rendered string. Fixed-decimal rounding follows Rust f64 formatting of the represented binary64 value, nearest with ties to even. Preserve the result’s sign including a rounded negative zero. Formatting must never rescale and round by multiplying into overflow. The stored raw value stays untouched. This is a presentation policy, not arbitrary-precision mathematics or a statement about exact real decimal arithmetic.

For the flagship inputs, symbolic remains `1200 \cdot \log_{2}\left(\frac{b}{a}\right)`. Substituted must be `1200 \cdot \log_{2}\left(\frac{1177.3150438526939}{1111.908652527544}\right)`. The two-decimal full fragment ends in `\approx 98.95`. Swapping the inputs changes the substitution and value to about −98.95 while leaving the first record and symbolic definition unchanged.

## Source-grounded recipe

The inspected baseline has `Expression` in `src/lib.rs` and private `Node`, `evaluate`, `visit`, `latex` and `write_latex` in `src/expression.rs`. Six public tests in `tests/scalar.rs` cover the accepted contract. Reuse the closed validated node tree and existing binding validation. Factor per-call binding preparation so both evaluation entry points use the same order and rules. For the new path, evaluate once and only then create an owned record from source, bound values and renderings. Add a substitution mode to the private notation visitor or a parallel exhaustive visitor over these same nodes. Keep negative-operand grouping in one formatting helper. Do not build a second grammar or use caller text as TeX.

A separate private evaluation module is recommended for the record and precision formatting. Exact private layout and helper names are local discretion. Owned strings and numeric copies are deliberate snapshot boundaries. They avoid retaining a borrow into a caller or a mutable shared registry. Work remains synchronous and linear in the small tree plus supplied bindings and rendered output. Existing source limits bound the expression. Result precision is separately bounded. No tasks, I/O, unsafe code, feature flags or dependency additions are needed.

Extend `examples/ratio.rs` across the same flagship and growth examples to show the worked fragment and reuse. Add `tests/substitution.rs`, retain the scalar tests unchanged in meaning, and update README and crate docs with a runnable record example and precise display policy. Document every new fallible API’s errors and all record getters. Preserve LICENSE and .gitignore.

## Guidance applied and readiness

The installed Rust guide paths resolve under `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/rust-guidelines/guides/`.

| Source | Applied decision and rationale | Observable check |
|---|---|---|
| 02-api-design.md API-02 SHOULD and 04-ownership-borrowing.md OB-05/OB-07 SHOULD | Borrow evaluation inputs and return an owned immutable record. Its getters borrow from the record. | Drop and mutate callers, then read the prior record. |
| 02-api-design.md API-06 MUST | Evaluation implements useful Debug. | Compile an external Debug use. |
| 03-error-handling.md EH-01/EH-04 MUST and EH-13 SHOULD | Extend the existing named non-exhaustive Error with InvalidPrecision. Preserve existing typed failures. | Match precision and evaluation failures externally. |
| 03-error-handling.md EH-14 MUST | Document evaluate_record and to_latex Errors sections. | Read rustdoc and run doctests. |
| software-design Units and valid models | Keep raw binary64 and bounded display precision distinct. | Vary precision without changing value or substitution and format f64::MAX safely. |

CDC inspected every baseline file and independently replayed its gates. The required behavior, signs, precision boundary, lifecycle and failure interactions are resolved above. The binding identity/order snapshot and negative-zero tests discriminate stale or misleading explanations. The assignment names actual extension points and an executable verification map. No unresolved consequential decision blocks handoff. No extra supporting artifacts are expected. If needed, the canonical home is this slice’s `artifacts/` with its concrete evidence need recorded.

## Assignment history

- Initial `cc-prompt.md` · 2026-12-29 · accepted. Baseline afdc309. CC exclusively owns source/index and this slice’s closing report during dispatch. CDC suspends planning mutations until explicit return. Current assignment `cc-prompt.md` is accepted with no pending CC work.

## Closure

All seven rows accepted after independent reproduction at `bf4c242eac24262b9479f03ff71e916b725ebde1`. See `cdc-verification.md` and `cdc-retrospective.md`. No scope or arc-sequence change was required. Main integration remains Duncan’s decision.
