# Project 01 · Publish a calculation from a single source

**Assembly for independent review · 30 December 2026.** Sofie (`/root`) assembled this report from the [project plan](project-plan.md), [design](design.md), [ledger](ledger.md) and the integrated Rust package. The original [proposal](../artifacts/mathscribe-proposal.md) supplies the motivating Chapter 65 example. Independent reproduction and Duncan’s acceptance are pending.

## Integrated candidate

The task is to let a downstream Rust author change one calculation and trust every published reference to it. The endpoint is a local package and a working demonstration. The GitHub branches after the requested atomic push were main `b5e3a69291c853e399bf307c0e43ce043c6019a0` and planning `21b68a09b7aad82c0e53c05e16a6781bac0c48ba`. The package identifies that exact clean source. The project review follows on local planning.

## Roadmap and evidence

All five revisions are ancestors of main, including its tip. Each arc has three slices. I checked the child ledgers, reports, independent records and retrospectives against the repository. An initial lookup that guessed the first feature branch from the folder name failed. The checks below use the accepted revisions directly.

| Row | Delivered capability | Integrated revision | Arc criteria | Slice criteria |
|---|---|---|---:|---:|
| P01 | [Authored expression, evaluation and substitution](arc01-expressions/closing-report.md) | `4a9875d` | 6 | 23 |
| P02 | [Ordered input, successors and operand lineage](arc02-ordered-data/closing-report.md) | `cab904a` | 7 | 24 |
| P03 | [Selections, empty results and reductions](arc03-selection-aggregation/closing-report.md) | `b872337` | 7 | 22 |
| P04 | [Documents, bounded domains and replay](arc04-reusable-documents/closing-report.md) | `ed25dfd` | 8 | 24 |
| P05 | [Prose, tables, plots, LaTeX and MathML](arc05-publishing/closing-report.md) | `b5e3a69` | 8 | 23 |

## Project demonstration

I ran formatting, locked offline all-target tests and doctests (78 + 6), Clippy and rustdoc with warnings denied on the merged source. I executed the Bash block in [the package recipe](https://github.com/calyau/mathscribe/blob/b5e3a69291c853e399bf307c0e43ce043c6019a0/docs/publishing-consumer.md). A new consumer outside the repository compiled against the extracted crate, checked its resolved path and wrote an offline chapter. Cargo 1.95.0 packaged 63 files. The archive SHA-256 was `405057ca3be3e201f8e1efd1cbb6cf778f6891a25c6eba1c39a801aacf48633d`.

| Row | Assembly result to reproduce independently |
|---|---|
| P06 | One document supplies 33 input rows and 32 intervals. The first interval below 100 cents spans 17–18 and measures 98.95 cents. The first repeated rounded key is 22–23, F♯6 (MIDI 90). Verify prose, table, plotted coordinates and actual operands. |
| P07 | Editing just 100 to 90 selects 19–20 at 88.80 cents. Replaying the override agrees. Verify stable raw series, rule and rounded key, and that a 20–24 view preserves the global selection and successor 25. |
| P08 | Compare the first 32 intervals to a generated ideal series within 1e-9 cents. Check non-musical growth rates and the resolved downstream dependency graph. |
| P09 | Check replay against changed content and provenance. Exercise missing fields, duplicate coordinates, invalid arithmetic, empty selections, missing references and destination escaping. |
| P10 | Reconcile findings and limits against the definition of done. Duncan decides whether to accept this specific result after independent review. |

The example is a distribution check for a Rust library. The two mdBook plugins, registry publication and broader authoring language are outside Project 01. Cargo reports the absence of optional documentation, homepage and repository metadata. The review must distinguish package usability from release readiness.
