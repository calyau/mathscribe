# Slice 02 · CC proposed closure

## Pre-edit intake and contract readback

Recorded before source edits. Assignment [cc-prompt.md](cc-prompt.md), planning
`baa4c4160e886ac67ef1e4299ac4c5019efd8c64`. Source clean on
`feature/publishing` at `1044983c47867531105a8e68ebe9488a5a849fbc`.
CC owns source/index and this report only. CDC suspends planning writes.

Read complete current prompt, slice-plan and ledger, planning AGENTS.md, arc
plan and ledger and project design at the planning baseline. Read project-plan
Definition of done (7–10), Boundaries and authority (23–28), Arc 05 execution
authorization (120–135). Proposal sections The definition (104–113), Two
operations worth typesetting (114–125), What the reader can check (126–145),
The edit that should sell the library (146–151), What Mathscribe should own
(186–195). Read Slice01 cdc-verification.md and cdc-retrospective.md in full.
The previous intake timing defect is historical and remains recorded.

Read installed collaboration-framework/SKILL.md (1–635), rust-guidelines/SKILL.md
(1–611), framework engineering-methodology Roles and Shared Invariants,
Two-Contributor Workflow and Autonomous Mode (85–105, 106–157, 330–554),
prompt-authoring Required reading and CC intake, closing-slices (1–122).
Read Rust anti-patterns Summary, Critical Reminders, AP-06/09/20, API-23/27/28/39,
EH-04/06 and DC-01/04/05/08/09. These require private invariants, typed errors,
documented public fallible APIs and examples using ?. Installed skill contents
are host inputs. No new guidance is needed beyond this bounded set at intake.

Read baseline src/expression.rs (1–305), src/document/frontend.rs (1–279),
src/document/publication.rs (1–648), tests/publication.rs (1–496),
docs/publishing.md (1–64), src/lib.rs (1–190), Cargo.toml (1–16).
Read src/document.rs declarations for Definition/Selection/Spec/InputSpec
(185–235), symbol_latex/indexed_symbol (260–280), row/column/match/selection
(670–925), label/coordinate_label/worked_latex/operands/evaluate (1006–1143),
evaluate_owned (1181–1437). Source is the clean Git baseline above. Complete
affected files will be reviewed again after implementation.

No new full-fixture query required. Public worked-row oracle in the accepted
chapter composition checks uses 17/18, numerator 1177.3150438526939,
denominator 1111.908652527544, result 98.95 cents. Replay 90 uses 19/20,
1308.1278265029932 / 1242.7214351778434, 88.80 cents. These are existing
captured outputs. Structural validation must check the actual public MathML.

Readback: S01 adds owned dual notation over the accepted publication facade,
with run/display identity and full accepted domains. S02 walks expression::Node
and Op through Compiled slot labels, retaining groups, literal spelling, fraction
order and log base 2. Rendering must never parse TeX/source or evaluate arithmetic.
S03 labels actual operands with FieldOrigin/Derived coordinates, parameters as
scalars, and uses captured values and recorded precision for worked stages.
S04 uses the typed Comparison and left/right trees; only validated unit steps
justify n+1, irregular next uses successor, and empty selections show no match.
S05 routes every dynamic text through XML 1.0 validation/escaping, preserving
raw cells on InvalidXmlText. S06 exercises usable example and docs. Independent
roxmltree is dev-only, checking namespace, ordered structural children and actual
operands, all operators, errors and edge cases. S07 preserves intake, ownership,
all evidence and the three bubble-up answers. No MathML browser/package
composition claim belongs here. No unresolved contract conflict or missing
required input was found.

## Proposed closure · initial assignment

Source commit `3a0aec3116a53a85079882cc5a8358385417e0b1` on
`feature/publishing`, clean after commit. Git parsed both adjacent trailers
`Co-authored-by: Codex <noreply@openai.com>` and
`Co-authored-by: Billo AI <ai-engineering@billo.systems>`.
Assignment [cc-prompt.md](cc-prompt.md), initial pass. The substantive intake
above was written while source was clean, before dependent edits, and its
existence was reported to CDC before implementation.

Committed paths: Cargo.toml, Cargo.lock, src/mathml.rs, src/document/frontend.rs,
src/document/publication.rs, src/document/publication/math.rs, src/document.rs,
src/lib.rs, tests/mathml.rs, examples/mathml.rs, docs/publishing.md, README.md.
The existing expression module required no change. Report remains uncommitted
for CDC. No remote action or main edit.

## Proposed ledger walk

| Row | Proposed status | Evidence |
|---|---|---|
| S01 | done | Public equation, worked, selection and cell methods; chapter test checks exact existing LaTeX, run identity, display and 32-coordinate domains. |
| S02 | done | `chapter_worked_stages_have_actual_operands` parses real MathML with roxmltree and checks fraction order, base 2 and grouping. `operations_groups_symbols_and_irregular_coordinates` checks four operations, literal 0.125 and explicit groups. Direct Node traversal performs no evaluation. |
| S03 | done | Both chapter runs check 17/18 and 19/20 symbolic indices, exact numeric numerator/denominator and 98.95/88.80 cents. Irregular nested-derived example checks actual coordinate 2, negative coordinate and signed zero. |
| S04 | done | `comparisons_and_empty_outcomes_are_structural` checks six comparisons, first coordinates and complete domain; no-match and empty-domain tests show no invented minimum. General irregular successors and validated unit-step chapter labels are checked. |
| S05 | done | `xml_text_validation_precision_and_owned_cells` parses escaped hostile text and units, checks NUL/U+0001 typed failures and retained raw cells, precision 0/15 and rejection of 16. Unknown names and unavailable coordinates are checked. |
| S06 | done | Both examples run. The MathML example emits real definition, worked, selection, cell and replay output. Existing publication example remains intact. Docs contain full Rust calls. |
| S07 | done | Pre-edit record and notification above. Full changed files inspected, source commit and parsed trailers recorded. Seven rows, no supporting artifacts, bubble-up and release below. CDC verification remains pending. |

## Gates and findings

After the final correction, `cargo fmt --check`,
`cargo check --all-targets --locked --offline`,
`cargo test --locked --offline` (all integration tests and six doctests),
`cargo clippy --all-targets --locked --offline -- -D warnings`,
`RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --locked --offline`,
`cargo run --locked --offline --example mathml` and
`cargo run --locked --offline --example publication` all passed.
Five example MathML roots were additionally parsed with Python ElementTree.
The dev-only roxmltree 0.21.3 dependency is pinned and locked. No runtime
markup dependency or new evaluator was added.

Preserved attempts include an initial format-string compilation error, a
temporary-borrow error in a test, a negative-sign oracle mismatch and one
Clippy collapsible-if warning. Each was corrected and the complete gates
rerun successfully. No existing tests or fixtures changed. Native browser
rendering, final HTML composition and packaged downstream verification remain
Slice03 work.

## Supporting artifacts

None. Temporary test and example logs are not durable supporting artifacts.

## Bubble-up to the arc

1. Slice02 delivers the planned direct typed-tree MathML for definitions,
   worked substitutions, selections and cells at
   `3a0aec3116a53a85079882cc5a8358385417e0b1` on the local feature branch.
   Independent XML structural tests and the runnable example establish the
   usable increment. Integration and acceptance remain with CDC.
2. No change to the arc sequence, scope or architecture is proposed. The
   existing expression root and compiled slots provide the required rendering
   access. Slice03 should validate the actual HTML use site as planned.
3. The specified public notation, domain metadata, escaping, typed errors,
   tests, example and docs are delivered. No functional scope was dropped.
   Full packaged chapter composition and browser checks remain deferred to
   Slice03 by the arc plan. The previous Slice01 intake timing defect remains
   in its own record.

[CDC retrospective](cdc-retrospective.md) · pending CDC.

Source/index and this planning-report ownership are explicitly released to CDC.
