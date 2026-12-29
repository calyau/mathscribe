# Slice 01 · Evaluate and typeset a scalar ratio

**Accepted locally · v1.2** · [Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

## Delivery and source

An author can call a documented Rust API twice on one parsed expression and get a faithful equation and a checked value. This is the first usable part of the [design](../../design.md). The source checkout `~/lab/calyau/mathscribe` at `2808c716164de0a5dd51db67e255ce1789c9c561` was clean on inspection. Only README.md, LICENSE and .gitignore exist. Preserve their meaning, copyright and ignore rules. No prior Rust API, tests, feature flags, CI or build targets exist. The experiment archive is background, never a path dependency.

Deliver a reviewable local branch `feature/scalar-expression` from that baseline with a Rust 2024 library `mathscribe`, initial development version `0.1.0`, MIT, plus source, Cargo.lock, public integration tests, example and README. Local Rust/Cargo 1.95.0 was present at planning. No earlier compiler support claim. The implementing CC owns the candidate. CDC reviews independently before Duncan decides integration to main. Keep the intake and proposed row evidence in `closing-report.md` here. Additional durable evidence, if necessary, goes under this slice’s `artifacts/`. No generated output in planning is required.

## Contract for the first public surface

Proposed signatures for this slice, shown as an interface sketch. No API from this repository has been compiled yet.

```rust
pub struct Expression { /* private */ }

impl Expression {
    pub fn parse(source: &str) -> Result<Self, Error>;
    pub fn source(&self) -> &str;
    pub fn evaluate(&self, bindings: &[(&str, f64)]) -> Result<f64, Error>;
    pub fn to_latex(&self) -> String;
}
```

Export `Expression` and `Error` at the crate root. Both implement Debug. Use a non-exhaustive public error enum implementing Display and std::error::Error. Unit variants `LimitExceeded`, `InvalidSyntax`, `DivisionByZero`, `LogDomain` and `NonFinite`. Tuple variants `UnknownFunction(String)`, `WrongArity(String)`, `DuplicateBinding(String)` and `MissingBinding(String)` carry the offending name. Include the name in Display where available. Do not promise span-level diagnostics until the document layer. No parser types in the public API.

- Keep exact source text including whitespace. Accept decimal numerals `[0-9]+(\.[0-9]+)?`, single ASCII letter variables, whitespace (space, tab, CR, LF), groups, binary + and - at lower precedence than * and /, left associative within each pair, and one-argument `log2`. Treat a name followed by a parenthesis as a function. Unknown call names and wrong arity for log2 have distinct errors. A bare multi-letter name is invalid syntax. No implicit products, unary operators, exponent notation, raw TeX, braced literals or Unicode yet. Negative values can enter via bindings or subtraction.
- Reject more than 4096 UTF-8 bytes or more than 64 opening parentheses or more than 64 binary operator characters before recursive parsing. These are conservative initial bounds for a small expression. Report `LimitExceeded` before syntax checks. Invalid lexemes, parse failures and unsupported forms produce `InvalidSyntax`. Reject non-finite literals with `NonFinite`. Keep written literal spelling, including trailing zeros.
- Evaluate immutable data synchronously. Check bindings in caller order for duplicate names and then finiteness on each entry. Extra finite unique bindings are allowed. Read referenced variables exactly by name and visit left before right. Report the first encountered failure. Reject both signs of zero as divisors, nonpositive log arguments, and any non-finite intermediate or result. An error returns no value and never changes an expression. Use ordinary binary64 arithmetic without algebraic cancellation or reassociation.
- Produce a LaTeX fragment without delimiters. Preserve operands, grouped parentheses with `\left(…\right)`, decimal spelling and explicit multiplication with `\cdot`. Emit `\frac{a}{b}` for a ratio, `\log_{2}\left(8\right)` for the base-two logarithm and spaces around infix operators. For the flagship expression the exact target is `1200 \cdot \log_{2}\left(\frac{b}{a}\right)`. No evaluations during printing.

## Recipe and decisions

Use `src/lib.rs` for re-exports and public methods. Put grammar and validation in a private expression module, with a shared closed node enum for written numbers plus their numeric value, variable, group, binary operation and logarithm. A single validated tree can retain authored structure at this scale. Use separate evaluation and notation visitors with exhaustive matching. A simplifier changing `f / f` to one would silently extend the domain to zero.

The recommended parsing adapter uses `eqn-parser = "=0.3.0"` privately. Its source at `eqn-parser-0.3.0/src/{grammar,parser,ast,lexer}.rs` and the archived working example confirm `Grammar::new()`, chained fallible `.infix(symbol, precedence, Assoc::Left)` calls, `.parse(source)` and `Ast::{Ident,Number,Group,Call,Infix}`. Use precedence 20 for addition/subtraction and 40 for multiplication/division. Check length and character constraints first. The library accepts a wider language including braced literals and Unicode identifiers. Constrain it explicitly and reject unsupported nodes. Preserve groups through lowering. Emit the small LaTeX subset directly from the validated nodes to avoid a second grammar. Keep allocation and work linear in source plus bindings using a lookup map and appending into one string. No external data access, tasks, caching, features or unsafe code needed.

## Rust guidance applied

Sections are relative to `rust-guidelines/guides/`. Their actionable requirements for this assignment are included here for portability.

| Guide | Consequence and check |
|---|---|
| `02-api-design.md` API-02 and `04-ownership-borrowing.md` OB-05 (SHOULD) | Borrow caller inputs. Own the expression and LaTeX. Parse from a temporary String and use after it drops. |
| `02-api-design.md` API-06 (MUST) | Debug on both types so tests and downstream diagnostics remain useful. |
| `03-error-handling.md` EH-01 and EH-04 (MUST), EH-13 (SHOULD) | Named recoverable errors, extensible as the language grows. Match variants in external integration tests. |
| `03-error-handling.md` EH-14 (MUST) | Document fallible APIs with Errors sections. Compile the public example as a doctest and inspect the error documentation. |

## Verification and readiness

The [ledger](ledger.md) gives the observable contract. Use public API integration tests in `tests/scalar.rs`, a rustdoc example, `examples/ratio.rs` and the package checks in the assignment. No shared harness or special platform required. Limit claims to the checked source and toolchain. Privately chosen helpers can vary. A change to a public rule, scope, dependency boundary or acceptance needs CDC and Duncan.

The **Delivery** section records the actual baseline. **Contract** and **Recipe** settle the first behaviour and distinguish it from later features. **Rust guidance** connects the decisions to checks. The archived trial demonstrates the risky parser and ratio path. The ledger distinguishes reversed arguments, erased grouping, domain bugs and stale evaluation. This is an implementation assignment once relayed. No investigation or later-arc decision is needed for the first slice. Independent reproduction and disposition of all findings are required for acceptance.

## Assignment history

- Initial `cc-prompt.md` · 2026-12-29 · returned for review. Prepared before Autonomous Mode, then reconciled before first issue with Duncan’s explicit model, transport and branch authorization. The earlier unissued text remains in Git history. CDC created the feature branch and dispatches CC directly. CC receives source/index ownership and this slice’s closing report only, returning both at proposed closure. All baseline, grammar, numeric, notation and validation contracts above remain binding.

## Author readiness

CDC rechecked clean source and planning revisions, the empty Rust baseline, installed Rust 1.95.0 and the prepared public/error/grammar contract. The existing source README, licence and ignore file were read completely. The manifest and explicit file list make implementation and independent review executable. S02’s reversed logarithm, S03’s grouping and S06’s zero-domain witnesses discriminate plausible invalid implementations. The authorized workflow update leaves the approved capability and tests intact. No unresolved consequential decision blocks Slice 01.

- `cc-prompt-iteration01.md` · 2026-12-29 · accepted. Predecessor `cc-prompt.md`. Complete the missing artifact inventory and bubble-up for S08. Source evidence at afdc309 is independently reproduced and retained unchanged.

Current assignment `cc-prompt-iteration01.md` is accepted. No active CC work remains in this slice.

## Closure

Accepted at source `afdc30918bc0663fb7a772db1b2ec649fa4e8cb5` after independent CDC reproduction and report completion. All eight rows are done. See `cdc-verification.md` and `cdc-retrospective.md`. The source remains a local branch candidate awaiting Duncan’s integration decision.
