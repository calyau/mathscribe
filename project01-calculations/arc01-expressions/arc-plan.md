# Arc 01 · Expressions and explanations

**Closed locally · v1.5 · Autonomous Mode endpoint reached** · [Project](../project-plan.md) · [Design](../design.md) · [Ledger](ledger.md)

Give a Rust author a numerical value, its authored symbolic form and a worked substitution without requiring a book, chart or external data file. Preserve the mathematical choices an author makes, particularly the ratio, grouping and base. Deliver a documented example and tests with each public increment.

## Slices

1. [Evaluate and typeset a scalar ratio](slice01-scalar/slice-plan.md). From source `2808c71` and the confirmed two-frequency example, compile an expression with named scalar inputs. Evaluate and typeset through the same validated expression. Demonstrate `1200 * log2(b / a)` and an unrelated ratio. The public contract includes recoverable diagnostics.
2. **Substitute the actual operands.** Starting at the accepted slice 01 source revision, add an immutable record of a successful evaluation. Render symbolic, substituted and rounded stages with explicit approximation, precision and sign handling. Prove that caller mutation or a second evaluation cannot change a previous explanation. Retain the raw value and grouping.
3. **Named scalar calculations.** Use the accepted expression and substitution interfaces to attach stable identifiers, safe display symbols, descriptions and unit labels to a small reusable calculation. Demonstrate two named quantities in one Rust example and a packaged consumer. Enforce symbol/name separation and escaping. Supply the naming and numeric contracts for Arc 02.

## Integration and checks

No prior arc required. The original comparison supplies evidence and examples only. Copy relevant witnesses into deliverable tests independently of the planning checkout. Use the first pair of interest and an unrelated measurement. Run one example across the three slices. Show that reusing a calculation with different inputs produces changed results, stable definitions and independent explanations. Include an undefined denominator and an unsupported function. No records, TOML, selectors, chart rendering or markup integration in this arc.

CDC records each accepted revision before deriving the next baseline. Resolve findings with owner and re-entry criteria, walk this ledger at arc close and obtain independent composition review. A local candidate requires explicit integration authority.

## Current execution

Use the [project authorization](../project-plan.md#arc-01-execution-authorization). CDC created `feature/scalar-expression` at `2808c716164de0a5dd51db67e255ce1789c9c561`. CC implements each slice on this same branch. CDC independently reviews each returned candidate, commits closure and opens the next slice. Fresh independent arc composition review follows Slice 03. The endpoint is local arc closure and project bubble-up. Slice 01 is accepted locally at `afdc30918bc0663fb7a772db1b2ec649fa4e8cb5`. All eight rows passed independent review, with a report-only correction preserved. The accepted scalar surface is the baseline for Slice 02. Slice 02 is accepted locally at `bf4c242eac24262b9479f03ff71e916b725ebde1`. All seven rows passed independent review. Slice 03 is accepted locally at `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235`. All 23 slice rows are done. Fresh context `/root/cdc/composition` accepted composition at this source revision. All six arc rows are done, all three slice retrospectives and the arc retrospective are complete, and P01 is bubbled up to the project. No active contributor assignment remains. The preserved review assignment below records the completed gate.

## Version History

- v1.0 · 2026-12-29 · First implementation arc. Numeric and typesetting behaviour arrive together.

- v1.1 · 2026-12-29 · Arc 01 execution authorized in Autonomous Mode with separate CC, CDC slice review and fresh-context composition gate.

- v1.2 · 2026-12-29 · Slice 01 accepted at afdc309. Report completion resolved by iteration 01. No capability, sequence or scope change was needed. Open Slice 02 from the accepted scalar surface.

- v1.3 · 2026-12-29 · Slice 02 accepted at bf4c242 with immutable records and faithful substitution. No capability, sequence or scope change was needed. Open Slice 03 from that accepted surface.

- v1.4 · 2026-12-29 · Slice 03 accepted at 4a9875d after derived-output and exact-boundary corrections. All planned slices delivered without scope change. Arc assembly is ready for fresh independent composition review.

- v1.5 · 2026-12-29 · Fresh independent composition accepted all six arc criteria at 4a9875d. Completed arc retrospective and project P01 bubble-up. Authorized endpoint reached with no remaining arc finding and no Arc 02 opening.

## Independent composition review assignment

Assign a fresh context `/root/cdc/composition` with OpenAI gpt-6.1-sol high, as selected for CDC by Duncan. The named need is independent arc composition acceptance after the coordinating CDC authored plans, reviewed slices and assembled closure. This reviewer must inspect actual source and reproduce composition at `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235`, with main still `2808c716164de0a5dd51db67e255ce1789c9c561`. The source branch is feature/scalar-expression and must remain clean. Review is local with no integration, external action, source repair or Arc 02 work.

Required-full inputs at the issuing planning revision are planning AGENTS.md, this arc plan and ledger, the arc closing report, all three slice plans, ledgers, issued initial/corrective prompts, CC closing reports, CDC verifications and retrospectives. Required sections of project-plan.md are Definition of done, Roadmap and Arc 01 execution authorization. Read design.md What belongs together and Ownership by repository. Load collaboration-framework, its independent verification and closing-arc guidance, plus rust-guidelines and relevant API/error/ownership chapters. Read every source deliverable and public test at the pinned source, including Cargo.toml, Cargo.lock, README and packaged-consumer procedure. Recover truncation and state inspection limits. No structured external data is required.

Independently inspect all changes from the original source baseline, preserve scope and prove the slices compose. Run format, locked all-target check, Clippy with warnings denied, all-target tests, doctests, ratio example, package list and clean package build. Run the complete documented packaged-consumer procedure in a new external directory. Verify the extracted dependency path and both named quantities at changed inputs, original trace, units, fixed base and computed 98.95 display. Exercise zero/unsupported syntax, identity/presentation separation and escaped text through the real public APIs or existing discriminating tests. Reconcile every A01–A06 row, all findings, 23 accepted slice rows, retained baseline contracts and integration limits. Check the project bubble-up for silent omissions.

Write only this arc’s cdc-verification.md in planning. Identify actual reviewer context, requested model/settings, source/planning identities, required-reading coverage, actual commands/outputs/populations, evidence strength, findings and verdict. No planning staging or commits, no plan or ledger edits, no source edits. The reviewer owns that record and generated build/temporary-consumer outputs until explicit return. CDC suspends all planning mutations during this handoff. If any finding blocks acceptance, report exact evidence and required repair without implementing it. Return directly to `/root/cdc` with the review path and explicit ownership release. CDC will record the verdict, complete the arc retrospective and bubble the outcome up to the project after independent review.
