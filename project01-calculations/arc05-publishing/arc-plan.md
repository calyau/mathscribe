# Arc 05 · Publishing from Rust

**Status · v1.4 · closed locally**. Source baseline `ed25dfda409ef9ce26cc2f3ac39453cffd4ed739`; planning baseline `b80a814efaee8bc96685c4277b05cd0b6f7e39f2`. Feature branch `feature/publishing`. Governing [project authorization](../project-plan.md#arc-05-execution-authorization), [design](../design.md), [proposal](../../artifacts/mathscribe-proposal.md) and [ledger](ledger.md). Prior Arc 04 is integrated. CDC /root/cdc05 and separate CC use the approved models and direct handoffs. This arc ends at local closure; project acceptance remains separate.

An ordinary Rust publisher can ask one immutable evaluated document for structured prose references and formatted values, table projections of raw and derived fields, numeric series/chart coordinates, selected annotations with lineage, equations, actual substitutions, results and selections in both LaTeX and sound MathML. Formatting and clipping change a view, never mathematical meaning, global first match or available successor. The packaged crate supports the entire unchanged chapter specimen, an actual 100→90 edit, generated and unrelated reuse, failures, precision and replay.

## Serial usable increments

| Slice | Delivery | Depends on |
|---|---|---|
| 01 · Structured views | Typed reference/cell/table/series/annotation API over the captured run, explicit diagnostics and escaped destination forms; usable Rust example and docs. | Accepted Arc 04. |
| 02 · Mathematical publishing | Direct typed-tree MathML for definitions, actual worked stages/results and selections; structural semantic tests including grouping, log base, successor domains and escaped metadata; usable example/docs. | Slice 01 and existing LaTeX owner. |
| 03 · Packaged publication | Complete single-source Rust consumer, self-contained offline HTML with native MathML/SVG if practical, all-view chapter reconciliation, unchanged prior consumers and actual packaged downstream verification. | Both prior increments. |

Each slice is opened in detail only after its predecessor closes. Five refinement passes per slice remain the limit. No separate investigation or additional project is authorized. Source/user documentation/examples live in source; optional durable supporting evidence lives in the owning slice artifacts directory only when it serves an unmet check. Native gates are format, check/all-target tests/Clippy, doctests and warning-denied rustdoc. Actual packaged consumer and point-of-use MathML checks supplement them, with exact source/archive identities.

## Architecture and scope

Retain validated OrderedData inside DocumentEvaluation so raw numeric and text projections use the established JSON path/numeric owner rather than reparsing raw_json. Add only the minimal typed raw text accessor to that owner. Keep view lookups explicit and deterministic. Unknown names, unavailable coordinates, missing fields and requested absent selected results are typed diagnostics; querying the existing selection still exposes normal empty results. Tables declare their coordinate-domain intersection; numeric points retain unrounded values and full-domain metadata; selected annotations are chosen globally before any viewport and carry visible/offscreen status and original match. Cell results preserve run identity, display settings, quantities/units and raw/derived/parameter origins. Renderer destination escaping is explicit.

MathML uses the supported typed expression nodes directly. The visitor distinguishes fraction numerator/denominator, base-two logarithms, explicit groups, binary operations, signed actual operands, presentation symbols and truthful indices. Document metadata supplies labels, actual operand coordinates and unit text, while evaluation supplies full precision values. No TeX parsing or numerical recomputation is permitted in the MathML adapter. Keep the library independent of concrete publishers and musical types. Validate MathML with an independent XML parser and at its actual HTML use site. Tests distinguish plausible wrong formulas, not just well-formedness.

The final consumer derives prose, complete raw/derived table cells, all series coordinates, annotations and explanations from one evaluation per run. It changes only the unique authored threshold text for the second run, also shows captured replay, and reconciles all dependent/invariant views. It preserves 33 inputs, 32 intervals, 17/18 at 98.95 → 19/20 at 88.80, repeated 22/23 with supplied MIDI 90 and F♯6, viewport 20–24 with successor 25, 128 ideal values and the unrelated population. No sound generation or reconstructing music is involved; these are mathematical measurements and supplied metadata.

## Verification and closure

CDC independently checks each actual diff, intake and per-row evidence, records cdc-verification.md and cdc-retrospective.md, commits planning and closes each slice before the next is issued. A fresh no-history gpt-6.1-sol high context reproduces full composition after assembly; its gate is recorded in the arc cdc-verification.md. CDC completes the arc retrospective and P05 bubble-up after that gate. P06–P10 remain open with links to relevant arc evidence; no whole-project closure is claimed. Every child and all arc criteria remain accounted for, and no changed acceptance contract is hidden in review.

## Version History

- v1.0 · 2026-12-30 · Initial three-slice decomposition of approved Roadmap 05, grounded in the integrated Arc 04 public API and prior retrospective. No capability change.

- v1.1 · 2026-12-30 · Slice01 independently accepted at `1044983c47867531105a8e68ebe9488a5a849fbc`. Eight rows and retrospective complete. Intake timing deviation preserved; no capability or sequence change. Slice02 opens against this accepted API.

- v1.2 · 2026-12-30 · Slice 02 independently accepted at 3a0aec3116a53a85079882cc5a8358385417e0b1, seven rows and retrospective complete. No architecture, capability or sequence change. The final example will emit polished self-contained offline HTML, as explicitly confirmed by Duncan’s relay, with retained local WebKit previews.

- v1.3 · 2026-12-30 · Slice 03 accepted at b5e3a69291c853e399bf307c0e43ce043c6019a0 after native reader/layout/unit-spacing corrections, complete consumer/native review and retrospective. All 23 child rows are accepted. No capability/sequence change; fresh arc gate and final CDC/P05 follow-through remain.

- v1.4 · 2026-12-30 · Fresh composition accepted b5e3a69291c853e399bf307c0e43ce043c6019a0. All eight arc rows, all 23 child rows and retrospectives complete. Final P05/status administration and historical N01 clarification close the authorized local endpoint. No scope/sequence change; project review and Duncan’s sign-off remain separate.
