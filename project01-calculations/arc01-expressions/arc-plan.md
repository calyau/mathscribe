# Arc 01 · Expressions and explanations

**Proposed · first slice prepared** · [Project](../project-plan.md) · [Design](../design.md) · [Ledger](ledger.md)

Give a Rust author a numerical value, its authored symbolic form and a worked substitution without requiring a book, chart or external data file. Preserve the mathematical choices an author makes, particularly the ratio, grouping and base. Deliver a documented example and tests with each public increment.

## Slices

1. [Evaluate and typeset a scalar ratio](slice01-scalar/slice-plan.md). From source `2808c71` and the confirmed two-frequency example, compile an expression with named scalar inputs. Evaluate and typeset through the same validated expression. Demonstrate `1200 * log2(b / a)` and an unrelated ratio. The public contract includes recoverable diagnostics.
2. **Substitute the actual operands.** Starting at the accepted slice 01 source revision, add an immutable record of a successful evaluation. Render symbolic, substituted and rounded stages with explicit approximation, precision and sign handling. Prove that caller mutation or a second evaluation cannot change a previous explanation. Retain the raw value and grouping.
3. **Named scalar calculations.** Use the accepted expression and substitution interfaces to attach stable identifiers, safe display symbols, descriptions and unit labels to a small reusable calculation. Demonstrate two named quantities in one Rust example and a packaged consumer. Enforce symbol/name separation and escaping. Supply the naming and numeric contracts for Arc 02.

## Integration and checks

No prior arc required. The original comparison supplies evidence and examples only. Copy relevant witnesses into deliverable tests independently of the planning checkout. Use the first pair of interest and an unrelated measurement. Run one example across the three slices. Show that reusing a calculation with different inputs produces changed results, stable definitions and independent explanations. Include an undefined denominator and an unsupported function. No records, TOML, selectors, chart rendering or markup integration in this arc.

CDC records each accepted revision before deriving the next baseline. Resolve findings with owner and re-entry criteria, walk this ledger at arc close and obtain independent composition review. A local candidate requires explicit integration authority.

## Version History

- v1.0 · 2026-12-29 · First implementation arc. Numeric and typesetting behaviour arrive together.
