# Slice 01 · Structured publication views

**Status · v1.1 · closed**. Current assignment: cc-prompt.md, initial pass, issued 2026-12-30. Baseline source ed25dfda409ef9ce26cc2f3ac39453cffd4ed739 on feature/publishing. Goal: a Rust publisher projects one captured evaluation into typed cells, tables, numeric points and global selected annotations, with units, full precision and provenance. This is a usable additive API, example and documentation increment in the source crate. MathML and complete package composition belong to later slices; existing LaTeX and all earlier behavior remain.

[Arc plan](../arc-plan.md), [ledger](ledger.md) and [prompt](cc-prompt.md) govern. Exact API policy and implementation recipe are in the prompt. Source reconnaissance inspected DocumentEvaluation/evaluate_owned, OrderedData/OrderedRow, captured DocumentRow/DocumentMatch, DisplaySettings and current data/error APIs at the baseline. Relevant guidance applied: Rust AP-06/AP-09/AP-20, API-23/API-27/API-28/API-39 and EH-04/EH-06. Strong concrete reference/value/origin types preserve invariants and recoverable diagnostics. The intake/readback belongs in closing-report.md, before edits, and is retained at return. No supporting artifacts expected; temporary command output can remain in tools. If durable evidence becomes necessary it goes in artifacts/ with its purpose in the report.

Author readiness: source shape and integration are inspected; consequential reference/domain/error/precision decisions are resolved in the prompt; the complete chapter and rounding/offscreen counterexamples give discriminating checks. No unresolved design decision blocks issue. Native real gates and the positive preservation checks are explicit. A prompt receipt never substitutes for behavioral verification.

## Assignment history

| Prompt | Date | Predecessor / reason | Disposition |
|---|---|---|---|
| cc-prompt.md | 2026-12-30 | Initial structured-view increment. | accepted at 1044983c47867531105a8e68ebe9488a5a849fbc |

## Ownership and exit

CC exclusively owns source/index and this slice's closing-report.md until explicit release. CDC suspends all planning mutations meanwhile. CC commits only explicit authorized source files with both adjacent parsed co-author trailers. CDC independently reviews and closes all eight rows, adds retrospective and bubbles findings into arc-plan before the next slice. No remote actions or main changes.

## Version history

- v1.1 · 2026-12-30 · CDC independently accepted all eight rows; completed retrospective and disclosed intake timing defect. No arc change.
