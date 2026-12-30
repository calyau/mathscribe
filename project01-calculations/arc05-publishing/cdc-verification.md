# Arc 05 · Fresh independent composition gate

**Substantive composition accepted at `b5e3a69291c853e399bf307c0e43ce043c6019a0`.** A04–A07 are independently reproduced; A01–A03 are reconciled with the accepted children and current source. A08 remains open for CDC’s arc retrospective, final ledger/status reconciliation and P05 bubble-up. This record does not certify those future edits or project acceptance.

Review performed 2026-12-30 by `/root/cdc05/composition`, a fresh no-history composition-review context separate from CC `/root/cdc05/cc` and assembling/reviewing CDC `/root/cdc05`. Operator-selected assignment: OpenAI `gpt-6.1-sol`, high reasoning. That is the explicit selected role/configuration supplied by the assignment and current governing plan; this tool surface does not independently expose a backend model identity, so no stronger identity claim is made. CC’s selected assignment remains OpenAI `gpt-6-luna`, high. No contributor implemented a source repair during this review.

## Scope, authority and inputs

Source: `/Users/oubiwann/lab/calyau/mathscribe`, clean `feature/publishing`, HEAD `b5e3a69291c853e399bf307c0e43ce043c6019a0`. Complete Arc05 delta is against integrated main `ed25dfda409ef9ce26cc2f3ac39453cffd4ed739`: 18 files, 3,425 insertions and five deletions. Main remained at that integrated revision. Canonical orphan planning: `.worktrees/planning`, branch `planning`, HEAD `8ac760ec122b1549ca3fe2d36e6e7eb42d1e95d7`, clean before this new record. CDC suspended source/build checks and planning writes throughout the handoff. Reviewer owned only this verification record and task-specific temporary/build outputs, and made no index edit or commit.

Actual current text read before the gate:

- Planning `AGENTS.md`; project-plan Definition of done, Roadmap, Boundaries and authority, Arc05 execution authorization and current status/history; project ledger; complete 55-line design. Historical execution authorizations were reference-only, not current authority.
- Founding proposal “One document, several readings” through its edit/viewport example, “What Mathscribe should own”, and “The limits that make this feasible”; the complete unchanged 606-byte original `artifacts/chapter65/calculations/harmonics.toml`.
- Complete Arc05 arc-plan, ledger and composition assembly; all three children’s slice-plan, ledger, closing-report, independent verification and CDC retrospective. All three issued initial `cc-prompt.md` files and both preserved Slice03 iteration prompts were read in full, with truncated output recovered in contiguous chunks. Initial attempts and current acceptance were distinguished rather than collapsed into the final verdict.
- Installed collaboration-framework entrypoint, project-management README, canonical-layout/closing-slices/closing-arcs guides; work-verification ledger/row-closure/independent-verification guides; engineering-methodology role/shared-invariant, Two-Contributor and entire Autonomous Mode sections; code-review review-method. The posture guides were also read. Installed Rust entrypoint, anti-pattern summary/critical reminders and AP-06/09/20, API-23/27/28/39, EH-04/06 and DC-01/04/05/08/09; visual-design-system entrypoint and complete data-and-comparison guide. Host skill contents are external instruction inputs, not source commits.
- Complete actual current contents of every changed Rust source, test, example and user-document file, manifest and lock, plus the full delta. Neighboring meaning owners traced include the scalar Node/Op/evaluator/LaTeX visitor, Compiled aliases and slots, OrderedData JSON/path/numeric conversion, Document binding/evaluate_owned/operands/row/selection/replay, provenance/display/domain, scalar evaluation and text escaping. The all_producer_bits witness implementation was inspected. No unreviewed changed file is hidden behind a passing test or child verdict.

Contract readback: the evaluated document owns meaning and captured operands. Raw scalar projections must use its retained OrderedData and established checked conversion; derived projections use accepted DocumentRows. Publication rounding and viewport operations cannot own arithmetic or selection. MathML must traverse typed nodes, labels and actual operands, while existing LaTeX remains its prior owner. Full-domain first selection precedes clipping, and row24 must retain source25. A true authored 100→90 change and a captured replay must agree in effective results while retaining distinct provenance. The archive, real external dependency and consumed native HTML are separate required boundaries. All child rows, independent arc acceptance and CDC closing duties remain separate. This review exercised those promises without editing their criteria.

## Fresh real execution

All commands used the real local Rust/Cargo 1.95.0 host (`rustc 1.95.0 (59807616e 2026-04-14)`, Cargo `1.95.0 (f2d3ce0bd 2026-03-21)`) and cached dependencies. Writes/builds requiring repository or GUI access used normal sandbox escalation under existing Arc05 authority. No remote action was run.

Fresh logs and outputs are `/private/tmp/mathscribe-arc05-composition.ofr3u1_o/`. They serve this independent gate and native preview, rather than a new durable planning evidence/export tree.

| Real command/check | Fresh result |
|---|---|
| `cargo fmt --check` | pass |
| `cargo check --all-targets --locked --offline` | pass |
| `cargo test --locked --offline` | pass: 78 integration tests and six doctests, 84 total |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | pass |
| `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --locked --offline` | pass |
| `cargo run --locked --offline --example NAME` for all ten shipped examples | pass: document_reproduction, documents, harmonics, mathml, ordered, publication, publishing, ratio, replay and selection. Publishing used a unique owned temporary output. |
| Complete Bash/shell blocks from all five consumer documents, extracted and executed unchanged | pass: publishing-consumer, packaged-consumer, ordered-consumer, selection-consumer and document-consumer. Each had its own extracted package and external project; no source-checkout dependency was substituted. |
| `git diff --check ed25dfd`; final source status/ref checks | pass; source clean, source/main/planning refs unchanged |
| Every one of the five source commits since main, individually parsed through `git interpret-trailers --parse` | pass: exact adjacent Codex and Billo AI co-author trailers |

The target-derived test counts are `[0,3,7,5,3,3,15,5,7,2,5,2,6,5,5,5,6]`; the last six are doctests and preceding counts sum to78. This independently corroborates the transparent correction of the initial Slice03 summary, without rewriting its historical73/79 claim.

Fresh external consumer locations:

| Procedure | Actual consumer |
|---|---|
| publishing | `/private/tmp/mathscribe-publishing.qCvrab/consumer` |
| scalar | `/private/tmp/mathscribe-consumer.nwRkGV/consumer` |
| ordered | `/private/tmp/mathscribe-ordered-consumer.GFLmGH/consumer` |
| selection | `/private/tmp/mathscribe-selection-consumer.prOVE5/consumer` |
| document | `/private/tmp/mathscribe-document-consumer.n0DGD7/consumer` |

Their exact extracted manifests and logs are in the procedure outputs under the fresh review directory. The new publishing main.rs remains byte-identical to the packaged example. After the unchanged recipe completed, a separate reviewer-only `consumer/src/bin/fresh_gate.rs` was added in that temporary consumer for the direct numeric projection probe below; it did not replace or alter the shipped host or its recipe.

## Composed numeric ownership and populations

The original TOML matches founding bytes exactly: 606 bytes, SHA256 `aeee4051d5e900c27a7d621877cb4b073186b9a533ed81f298c01731ab3da8b5`. Shipped nested chapter JSON, earlier chapter65-c2.json, and founding JSON match exactly: 14,344 bytes, SHA256 `b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5`. No fixture changed against main. Numeric witness bytes hash to `5017c8bc928a0dc649a5dffc0cb1a0dde184f31eea9c4af86681e030e7c5067e`.

The native all_producer_bits test freshly reproduces297 witnesses, nine per original row. To check the new projection owner rather than rely only on OrderedRow::number, the separate downstream fresh_gate program resolves every witness through real Publication APIs in each original, authored edit and replay run:297 direct raw cells,297 table cells and297 raw field-series points per run, all bit-equal to the independent supplied witness. Paths are partial, frequency_hz, deviation_cents, midi.number, midi.deviation_cents, note.frequency_hz, note.octave, reduced_ratio.numerator and reduced_ratio.denominator. All33 coordinates/original and ordered positions, source identity and raw origin paths reconcile; no query error or omission occurred. All33 rows’ actual frequency/MIDI/supplied-name/interval outcomes were printed and inspected. Supplied full pitch spelling is midi.name; no musical spelling was inferred.

The probe also checks all32 intervals, all64 actual field origins, bitwise invariant interval values, complete domain metadata, global annotations, raw/derived table and field-series agreement, actual successor offsets, both supplied repeated names and unchanged general MathML. Production projection source at src/document/publication.rs resolves through one raw/derived owner; retained OrderedData is established by src/document.rs:932/1411, and scalar at src/data.rs:542 shares numeric/path validation. The renderer source adds no JSON parser, numeric evaluator, comparator or reduction policy.

| Interaction | Independently reproduced |
|---|---|
| Original100 | First17/18 at raw98.95459223036794 cents, displayed98.95; exact operands1177.3150438526939 over1111.908652527544. |
| Unique authored100→90 edit | First19/20 at raw88.8006977325325 cents, displayed88.80; exact operands1308.1278265029932 over1242.7214351778434. Authored source hash changes to `b7a777c7001ea4828d4f2b91d1a941175b2f62f8a1b543be3ff777775921f303`. |
| Captured replay90 | Same effective parameters/results as authored edit; original authored source/input identity retained, distinct run identity. Original snapshot remains100 and usable. |
| Repeated key |22/23 remains supplied MIDI90 and both supplied F♯6 names across all three runs; raw and interval bits/general rule remain invariant. |
| Viewport20–24 | Five visible points/table rows, full32-row domain; global17 or19 remains offscreen, repeated22 visible; row24 retains source25 and actual worked forms. |
| Finite ideal | All128 values checked against analytic1200·log2((n+1)/n); first32 against physical intervals within1e-9. Maximum actual error3.694822225952521e-13 cents. |
| Unrelated population | Native tests and unchanged packaged host execute complete growth/elapsed→rate dependency, original-position permutation1/2/0, scale2 replay, two rates1 and2/3→2 and4/3, match2→explicit empty. Actual HTML independently reconciles both two-row population tables. |
| Precision/failure | Real library tests and packaged host demonstrate typed missing field, duplicate coordinate, invalid arithmetic, NoMatch and invalid XML text, valid empty views/selections, unknown/unavailable references, irregular next, ties-even/signed zero and immutable captures. Fresh downstream98.953 probe selects18 at precision0/2/15 while row17’s binary64 value stays fixed and its precision2 label is98.95. |

## MathML and actual HTML

Typed-tree inspection and freshly run structural tests establish fraction numerator/denominator order, log base2, four arithmetic operations, authored groups/literals, all six comparisons, actual versus general coordinates, nested derived operands, negative operands/coordinates, truthful unit-step versus successor notation, escaped text and explicit no-match. The existing LaTeX values are reused directly, not reconstructed from MathML. MathML never parses displayed TeX or evaluates the expression.

Independent Python ElementTree checks on the actual fresh packaged HTML reproduce17 MathML roots,20 two-child fractions,eight explicit positive-width unit separators,202 typed values/origins across six semantic tables and one labelled SVG, with no script, remote asset, external href/src or duplicate ID. All33 full-table rows, all32 physical interval values, all64 frequency origins, three clipped tables and both population tables reconcile to actual fixtures and arithmetic. Final row33 says “No successor” and has no fabricated numeric interval. Fractions at17/18,19/20 and24/25 contain the exact captured numerator/denominator values in order. Source/input provenance and global/offscreen text reconcile. Fresh detailed result is html-reconciliation.json in the review directory.

Actual fresh deliverable: `/private/tmp/mathscribe-publishing.qCvrab/publication.html`, SHA256 `77da622b4ee4b85455649c610d407504b9de5511dad67d8cb5265485a9538056`.

That HTML has its own actual external consumer location and run identities. The earlier CDC HTML hash `f712cac7863be75d51dcbc570c3a193854d0f58099a148a3a07bdb5b66e40eba` remains historical independent evidence. A direct full-text comparison shows the fresh and CDC HTML are identical after replacing only the two canonical consumer-location strings and their five corresponding run identities. Fresh bytes are not relabelled as the CDC output.

The existing temporary native WKWebView helper source was fully inspected before reuse: `/private/tmp/mathscribe-webkit-preview.swift`, SHA256 `de3c4afffc348adba8795ccbcbac528f39168873ada968bfc1b9e53c9dd7bf7d`; compiled sibling SHA256 `b910399667fa326701a82ea1af829b677da089e97da5df811ec68e767d3bac43`. It loads only the local file in a nonpersistent view. Fresh1440/390 native previews and DOM observations are under the review directory’s desktop/ and mobile/ directories. Images were actually viewed, rather than inferred from file existence. Both page widths equal their viewport widths; native fractions, indices, dynamic names, stacked complete desktop forms and expandable provenance are visible. Both currently visible worked-unit gaps measure3.21875px with an actual mspace of the same width at both sizes.

A reviewer-only copy, scroll-preview.swift/executable in the review directory, was compiled to strengthen the narrow use-site check. It measures real focusable labelled expression regions and sets their native scrollLeft to the right edge. The two visible worked regions have323px client width,588px scroll width and actual scrollLeft0→265; the mobile-scroll/preview-detail.png visibly shows the98.95/88.80 result stages and separated units. This establishes programmatic native focus/scroll behavior, not a physical-keyboard or screen-reader certification. Hidden details were not claimed visibly inspected merely because their DOM existed.

Fresh preview SHA256 identities:

| Preview | SHA256 |
|---|---|
| desktop/preview-top.png | `775628f2cab5d416af9a65eeb63358c6832d087bed5143ea2360c03f2b1737ca` |
| desktop/preview-detail.png | `cda3485b1c9dfba2933d6d54e35ad8e58cb21342d2da4165706e2c83aec7a32f` |
| mobile/preview-top.png | `2b397b577551b56f8308af6c71749fa11f1c773382eccd28f7f9e4cb75dd44d3` |
| mobile/preview-detail.png | `8eb31ebdb94456d8d4b934e6db38116183a0ff1824188f4353d9ee3bbcfda055` |
| mobile-scroll/preview-detail.png | `233b6ba9f8c22bb5395b31925e9bd5e8de5b6372e35e368a22e3d5b806dc5182` |

## Clean package boundary

Actual fresh archive: `/private/tmp/mathscribe-publishing.qCvrab/mathscribe-0.1.0.crate`, SHA256 `405057ca3be3e201f8e1efd1cbb6cf778f6891a25c6eba1c39a801aacf48633d`. Extracted package: `/private/tmp/mathscribe-publishing.qCvrab/mathscribe-0.1.0`.

Independent complete reconciliation establishes61 tracked files↔63 unique regular archive members, with no missing or unexpected member. Each tracked file matches Git bytes at b5e3a69, mapping authored Cargo.toml to Cargo.toml.orig; normalized Cargo.toml and .cargo_vcs_info.json account for the extra generated members. Cargo.lock is exact, and clean VCS identity is exactly b5e3a69291c853e399bf307c0e43ce043c6019a0 with empty path_in_vcs and no dirty flag.

Real source/extracted `cargo metadata --no-deps --offline --locked --format-version 1` agrees on package identity, version, description, edition, rust-version, license, readme, feature/metadata fields and complete normal/dev dependency descriptors. The downstream full metadata resolves the actual extracted Cargo.toml outside source ancestry and its dependency edge. Normal direct dependencies are eqn-parser, serde, serde_json, sha2 and toml; roxmltree0.21.3 is dev-only and absent from the extracted dependency’s resolved runtime edges. No mdBook, Plotters or music dependency is present. Existing optional documentation/homepage/repository metadata warnings are preserved. package-reconciliation.json records the fresh complete result.

One initial reviewer metadata assertion incorrectly expected cargo metadata’s package dependency declarations to omit dev dependencies. Actual metadata includes the dev declaration while the downstream resolved runtime node excludes it. The assertion was corrected to distinguish those populations; the complete metadata/file checks then passed. This was a reviewer-probe error, not a product failure or weakened requirement.

## Findings, retained evidence and arc rows

No blocking substantive defect was found. Existing findings are dispositioned against current source and fresh observations:

- **F01, reader explanation, repaired.** examples/publishing.rs:832 asks the two harmonic-series-of-C2 questions; lines593 onward derive the repeated-key sentence from selected actual names/MIDI/coordinates. Fresh desktop/narrow images and actual HTML show the corrected wording and F♯6/MIDI90.
- **F02, desktop worked-form clipping, repaired.** The full-width single-column comparison at examples/publishing.rs:818 fits complete actual forms on desktop. Narrow local scroll was independently exercised as above; the final result remains reachable. No source notation or numeric owner was changed by that layout repair.
- **F03, native unit whitespace, repaired.** src/mathml.rs:47 owns the explicit0.1667em mspace and exact escaped mtext; both src/document/publication/math.rs:190 and253 call it. Both public paths have structural tests, and fresh native measurements reproduce a positive3.21875px gap. Historical zero-gap evidence remains in the earlier child record; this review did not rerun the old candidate and does not call that old observation fresh.
- **Historical Slice01 intake timing defect, retained.** Its substantive record was written after edits. Later complete readbacks cannot repair that history. Child verification/retrospective preserve it; this review establishes current source/composition separately and does not certify historical attention or timing.
- **Historical Slice03 test-count error, transparently corrected.** The initial73/79 summary omitted five MathML tests although they ran. Fresh target output establishes78+6. Original claim and correction remain visible.
- **N01, nonblocking planning clarity/polish.** slice03-packaged-publication/slice-plan.md:19 still says S06–S08 “remain open” in its initial-return paragraph, while the current closed header, assignment history, final ledger and v1.1 history correctly establish acceptance. Label that sentence as historical during CDC’s final administration to remove present-tense ambiguity; no source repair or re-review is required by this note. Owner CDC. This record does not claim that edit already occurred.

Retained evidence is limited to child acceptance/history and original observations at their stated source revisions. A01–A03 may reconcile accepted children; they are not substituted for A04–A07. All current substantive source, native test, external consumer/package, HTML population and native-browser claims above are freshly executed or directly inspected by this reviewer. Earlier preview/output paths remain untouched. No failure, prompt, report or useful evidence was deleted or rewritten.

| Arc row | Current independent disposition |
|---|---|
| A01 | done, reconciled: complete eight-row Slice01 plan/report/verification/retrospective, accepted1044983; current structured-view behavior independently reproduced. Historical timing caveat retained. |
| A02 | done, reconciled: complete seven-row Slice02 close at3a0aec3 and current notation source/tests/public consumer; final unit-spacing repair independently checked. |
| A03 | done, reconciled: complete eight-row Slice03 and both preserved refinements; current final b5e3a69 package/HTML/native behavior independently reproduced. All23 child rows accounted for, none silently dropped. |
| A04 | done, reproduced/reconciled: complete original297 numeric witnesses through direct cells/tables/field points for original/edit/replay,33/32 domains,64 origins and202 actual HTML cells. Source ownership trace rules out a duplicate evaluator/display parser. |
| A05 | done, reproduced/reconciled: typed-tree and actual-coordinate structure, existing LaTeX equality, independent XML parsing and actual native desktop/narrow output with explicit unit separator and reachable result. |
| A06 | done, reproduced: unique authored100→90 change and captured replay, full bitwise invariants,17→19/global offscreen selection, repeated22/23 and row24→25, precision98.953 discriminator. |
| A07 | done, reproduced/reconciled: exact fresh61/63 package/VCS/manifests/lock/metadata, all five unchanged external procedures and full generated/unrelated/failure/replay use. |
| A08 | **open, partially discharged now**: fresh independent substantive composition gate is accepted by this record and all three child retrospectives were inspected. CDC still owns arc retrospective, final A01–A08/status/finding reconciliation and P05 bubble-up. Their future completion is not certified here. |

The complete Publishing from Rust capability promised by Roadmap05 is supplied. No functional promise is missing, no child criterion is deferred, and no new arc, project resequencing or scope amendment is justified by this review. The project’s P06–P10 remain open for their own composition/reproducibility/acceptance review and Duncan’s explicit decision; even matching arc evidence does not close those rows automatically. Local source/package acceptance does not establish merge, remote CI, another toolchain/platform, registry publication or accessibility conformance.

## Return and ownership

This new verification record is left uncommitted for CDC. The only planning mutation performed was this file. Source, source/planning index, main, other repositories and prior evidence were not edited. Reviewer-only probe code/logs/previews remain in the named temporary outputs. No push, PR, merge, tag, upload, registry publication or remote message occurred.

Reviewer `/root/cdc05/composition` explicitly releases planning-record and source/build/temporary-output ownership to CDC `/root/cdc05` at return. CDC may complete its authorized retrospective and final A08/P05 administrative closure; this substantive gate applies to the pinned source candidate and the inspected assembly, not unreviewed later implementation changes.
