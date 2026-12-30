# Slice 03 · Named scalar calculations

**Accepted locally · v1.1** · [Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

## Delivery and baseline

A Rust author defines two reusable named scalar quantities, evaluates both through the accepted expression and snapshot APIs, and consumes the locally packaged crate from a temporary downstream project outside the repository. Start at accepted `bf4c242eac24262b9479f03ff71e916b725ebde1` on `feature/scalar-expression`. Preserve every prior public contract and all scalar and substitution witnesses. Deliver a local reviewed candidate. Duncan retains main integration and publication decisions. No Arc 02 input records, dependency graph, TOML, JSON, selectors, MathML, charting or dimensional analysis enters this slice.

## Binding public contract

Export Debug types `ScalarCalculation` and `CalculationEvaluation` with private fields. The signatures are an interface sketch, not previously compiled code.

```rust
impl ScalarCalculation {
    pub fn new(id: &str, symbol: &str, description: &str,
               unit: Option<&str>, expression: Expression) -> Result<Self, Error>;
    pub fn id(&self) -> &str;
    pub fn symbol(&self) -> &str;
    pub fn description(&self) -> &str;
    pub fn unit(&self) -> Option<&str>;
    pub fn expression(&self) -> &Expression;
    pub fn definition_latex(&self) -> String;
    pub fn description_latex(&self) -> String;
    pub fn evaluate(&self, bindings: &[(&str, f64)]) -> Result<CalculationEvaluation, Error>;
}
impl CalculationEvaluation {
    pub fn id(&self) -> &str;
    pub fn symbol(&self) -> &str;
    pub fn description(&self) -> &str;
    pub fn unit(&self) -> Option<&str>;
    pub fn value(&self) -> f64;
    pub fn evaluation(&self) -> &Evaluation;
    pub fn definition_latex(&self) -> String;
    pub fn description_latex(&self) -> String;
    pub fn to_latex(&self, decimal_places: u8) -> Result<String, Error>;
}
```

Identifiers are case-sensitive ASCII `[A-Za-z][A-Za-z0-9_-]*` with 1–64 bytes inclusive. They are stable caller-supplied identity, separate from expression variable names and presentation. This slice supplies no registry, uniqueness checks across separate calculations or dependency resolution. Two calculations may share the same display symbol without sharing identity or evaluation state.

A display symbol is one ASCII letter, optionally followed by `_` and 1–16 ASCII alphanumeric subscript characters. Thus `c`, `g` and `c_17` are valid. Empty, raw TeX, braced syntax, Unicode, multiple leading letters and empty/oversized subscripts fail. Render the optional subscript with generated braces, such as `c_{17}`. Never parse a display symbol as an input binding or expression. A calculation with symbol `x` and expression `b / a` still requires b and a. The identifier cannot be referenced as a variable by this grammar.

A description contains 1–1024 UTF-8 bytes, and a present unit contains 1–64 UTF-8 bytes. Reject any Unicode control character, including newline, CR, tab and NUL. Other Unicode text is retained as plain metadata without promising every TeX renderer supports its glyphs. Unit labels do not convert or validate numerical dimensions. None means no unit. Some empty string fails.

Constructor validation order is identifier, symbol, description and unit. Add `Error::InvalidIdentifier(String)` and `Error::InvalidSymbol(String)` carrying the offending input and `Error::InvalidMetadata(String)` carrying `description` or `unit`. Preserve the existing non-exhaustive Error and all previous failures. Display includes the offending input or metadata field. Construction owns metadata and the expression. Evaluation delegates to `Expression::evaluate_record`, returns no partial result on failure and snapshots metadata independently of the calculation and caller. Reuse at new inputs cannot alter an earlier record. Getters return the original plain strings, never markup.

## Generated LaTeX and escaping

`definition_latex()` returns `safe_symbol = symbolic` with the accepted symbolic tree unchanged. `description_latex()` returns `\text{escaped_description}`. The evaluation’s `to_latex(p)` returns `safe_symbol = symbolic = substituted \approx rounded`, followed by ` \,\text{escaped_unit}` only when a unit exists. Reuse `Evaluation::to_latex` for the actual worked body, including precision validation, signs, grouping and raw value. All fragments omit math delimiters.

Escape plain description and unit text one character at a time before insertion into `\text{…}`. The exact map is backslash to `\textbackslash{}`, braces to `\{` and `\}`, dollar to `\$`, ampersand to `\&`, hash to `\#`, percent to `\%`, underscore to `\_`, caret to `\textasciicircum{}` and tilde to `\textasciitilde{}`. Retain other characters unchanged. Appended generated escapes must not be escaped again. Never splice caller text as raw commands, identifiers or delimiters. Symbol validation and text escaping have separate owners because they accept different languages. This is a generated LaTeX subset, with no HTML or MathML output promise.

## Source-grounded recipe and consumers

The inspected baseline exports Expression and Evaluation from src/lib.rs, owns snapshot data in src/evaluation.rs and keeps grammar, errors and both visitor modes in src/expression.rs. Add a private calculation module holding validated owned metadata and the two new public types. Re-export them at the crate root. Keep constructor validation in one private metadata constructor that can supply an owned snapshot to the evaluation. Prefer one private safe-symbol renderer and one text escape helper shared by definition, description and unit output. Keep symbols distinct from the numeric binding map. No new dependency or feature is needed. Private representation and helper names are local discretion.

For evaluation, call the accepted expression record path first, then construct a CalculationEvaluation owning its copied metadata and Evaluation. For `to_latex`, ask the record to render before adding the symbol and escaped unit. That preserves InvalidPrecision without creating a second rounding implementation. The existing CalculationEvaluation getter must expose the accepted Evaluation so downstream callers can inspect exact source, input bindings, raw number and both stages without parsing TeX. Work is synchronous, with no global registry or I/O in the library. Field byte bounds plus the existing expression and precision bounds constrain output. No source text mutation occurs.

Extend examples/ratio.rs to define `frequency_interval` with symbol `c` and unit `cents` over `1200 * log2(b / a)`, and `growth_doublings` with symbol `g` and unit `doublings` over `log2(b / a)`. Show the 98.95 result and swapped inputs giving −98.95, unchanged symbolic definition and original snapshot, plus the unrelated growth ratio of 8 giving 3. Include assertions in the example so a successful run demonstrates the contracts as well as printing them. Add tests/calculations.rs and executable crate documentation. Extend README without removing the accepted scalar and worked examples.

Add docs/packaged-consumer.md with complete executable shell instructions from the source root. Package the clean candidate, unpack the .crate into a newly created temporary directory outside source ancestry, create a separate Cargo consumer whose path dependency names that extracted package, copy the shipped ratio example into its src/main.rs and run it using the real extracted crate and cached registry dependencies. Generate and use the consumer lockfile. Show how to inspect the dependency path with cargo metadata and interpret the expected output. Execute those instructions and record actual consumer and extracted paths, selected package identity and results. This small consumer is a planned deliverable. No additional reusable validation framework or publication is required.

## Guidance applied and readiness

Installed Rust chapters are under `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/rust-guidelines/guides/`.

| Source | Applied decision and rationale | Proof |
|---|---|---|
| 02-api-design.md API-02 SHOULD, 04-ownership-borrowing.md OB-05/OB-07 SHOULD | Borrow constructor strings, own validated metadata and snapshot, expose borrowed views. | Drop caller names and calculation, then inspect both evaluations. |
| 02-api-design.md API-06 MUST and API-23 MUST | Debug on exported types and named typed constructor errors. | External Debug and error matches. |
| 03-error-handling.md EH-13 SHOULD and EH-14 MUST | Preserve non-exhaustive Error and document every fallible API. | Doctests, documentation and previous error witnesses. |
| software-design Names as promises and Units and valid models | Identity, display symbol, plain metadata and raw quantity retain distinct meanings. Unit labels do not alter values. | Shared symbols with different IDs, wrong binding names and hostile text through final rendered outputs. |

CDC read the actual accepted source and tests, independently reproduced all prior gates and checked private extension points. This plan settles constructor domains, error order, lifecycle, escaping and final rendering. Boundary tests, same-symbol/different-ID tests and final-consumer hostile strings distinguish plausible unsafe or identity-confusing implementations. The package consumer exercises the actual intended external boundary. No unresolved consequential decision blocks handoff. Supporting artifacts are not expected. If a concrete unmet evidence need arises, record it and use this slice’s artifacts/ home.

## Assignment history

- Initial cc-prompt.md · 2026-12-29 · returned for review, based on bf4c242. CC owns source/index and this slice’s closing report during dispatch, and CDC suspends planning writes until explicit return. Initial assignment is cc-prompt.md.

- cc-prompt-iteration01.md · 2026-12-29 · accepted. Predecessor cc-prompt.md. Restore derived standalone output and add exact immediately-past UTF-8 byte boundaries. Current assignment cc-prompt-iteration01.md is accepted. No pending CC work remains. No contract or scope change.

## Closure

All eight rows are accepted at `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235` after independent CDC reproduction, the derived-output correction and exact boundary witnesses. See cdc-verification.md and cdc-retrospective.md. Fresh independent arc composition remains pending. No capability, sequence or scope change was required.
