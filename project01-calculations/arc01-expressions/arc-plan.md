# Arc 01 · Expressions and explanations

**Active · v1.3 · Autonomous Mode through this arc** · [Project](../project-plan.md) · [Design](../design.md) · [Ledger](ledger.md)

Give a Rust author a numerical value, its authored symbolic form and a worked substitution without requiring a book, chart or external data file. Preserve the mathematical choices an author makes, particularly the ratio, grouping and base. Deliver a documented example and tests with each public increment.

## Slices

1. [Evaluate and typeset a scalar ratio](slice01-scalar/slice-plan.md). From source `2808c71` and the confirmed two-frequency example, compile an expression with named scalar inputs. Evaluate and typeset through the same validated expression. Demonstrate `1200 * log2(b / a)` and an unrelated ratio. The public contract includes recoverable diagnostics.
2. **Substitute the actual operands.** Starting at the accepted slice 01 source revision, add an immutable record of a successful evaluation. Render symbolic, substituted and rounded stages with explicit approximation, precision and sign handling. Prove that caller mutation or a second evaluation cannot change a previous explanation. Retain the raw value and grouping.
3. **Named scalar calculations.** Use the accepted expression and substitution interfaces to attach stable identifiers, safe display symbols, descriptions and unit labels to a small reusable calculation. Demonstrate two named quantities in one Rust example and a packaged consumer. Enforce symbol/name separation and escaping. Supply the naming and numeric contracts for Arc 02.

## Integration and checks

No prior arc required. The original comparison supplies evidence and examples only. Copy relevant witnesses into deliverable tests independently of the planning checkout. Use the first pair of interest and an unrelated measurement. Run one example across the three slices. Show that reusing a calculation with different inputs produces changed results, stable definitions and independent explanations. Include an undefined denominator and an unsupported function. No records, TOML, selectors, chart rendering or markup integration in this arc.

CDC records each accepted revision before deriving the next baseline. Resolve findings with owner and re-entry criteria, walk this ledger at arc close and obtain independent composition review. A local candidate requires explicit integration authority.

## Current execution

Use the [project authorization](../project-plan.md#arc-01-execution-authorization). CDC created `feature/scalar-expression` at `2808c716164de0a5dd51db67e255ce1789c9c561`. CC implements each slice on this same branch. CDC independently reviews each returned candidate, commits closure and opens the next slice. Fresh independent arc composition review follows Slice 03. The endpoint is local arc closure and project bubble-up. Slice 01 is accepted locally at `afdc30918bc0663fb7a772db1b2ec649fa4e8cb5`. All eight rows passed independent review, with a report-only correction preserved. The accepted scalar surface is the baseline for Slice 02. Slice 02 is accepted locally at `bf4c242eac24262b9479f03ff71e916b725ebde1`. All seven rows passed independent review. Current assignment is `slice03-calculations/cc-prompt.md` at its issuing planning commit.

## Version History

- v1.0 · 2026-12-29 · First implementation arc. Numeric and typesetting behaviour arrive together.

- v1.1 · 2026-12-29 · Arc 01 execution authorized in Autonomous Mode with separate CC, CDC slice review and fresh-context composition gate.

- v1.2 · 2026-12-29 · Slice 01 accepted at afdc309. Report completion resolved by iteration 01. No capability, sequence or scope change was needed. Open Slice 02 from the accepted scalar surface.

- v1.3 · 2026-12-29 · Slice 02 accepted at bf4c242 with immutable records and faithful substitution. No capability, sequence or scope change was needed. Open Slice 03 from that accepted surface.
