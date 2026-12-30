# Slice 01 · CC proposed closure

## Assignment and state

Current assignment [cc-prompt.md](cc-prompt.md), initial pass. Source baseline
`ed25dfda409ef9ce26cc2f3ac39453cffd4ed739` on `feature/publishing`, clean at
intake. Planning baseline `530830598eedcb73e8671e8c8be6e138da04ce93`.
Source commit `1044983c47867531105a8e68ebe9488a5a849fbc` on the same branch,
clean after commit. Git parsed adjacent trailers as
`Co-authored-by: Codex <noreply@openai.com>` and
`Co-authored-by: Billo AI <ai-engineering@billo.systems>`.
The report is intentionally uncommitted for CDC. Proposed-done pending independent
verification. No remote action, merge or main edit.

## Intake and contract readback

The following are reading attestations, with source extents. The original
pre-edit report contained the baseline and a heading but lacked the substantive
contract readback and extent record required before edits. This record was
completed after implementation. The contract informed the implementation, but
the timing requirement was missed. CDC should assess this process deviation
separately from the behavioral evidence.

- Full assignment and planning texts at the planning baseline
  `cc-prompt.md`, `slice-plan.md`, slice `ledger.md`, planning `AGENTS.md`,
  arc `arc-plan.md`, arc `ledger.md`, and project `design.md`.
- Project plan sections Definition of done, Roadmap, Boundaries and authority,
  Arc 05 execution authorization. Proposal sections One document, several
  readings, What Mathscribe should own, The limits that make this feasible.
  The chapter TOML was read in full (606 bytes).
- Installed collaboration-framework SKILL.md lines 1–635, engineering methodology
  Roles and Shared Invariants, Two-Contributor Workflow, Autonomous Mode
  including subsections, prompt-authoring Required reading and CC intake,
  closing-slices lines 1–122. Installed rust-guidelines SKILL.md lines 1–611,
  anti-patterns Summary, Critical Reminders, AP-06/09/20, API-23/27/28/39 and
  EH-04/06. These are installed host inputs, not source Git files.
- Required baseline source modules `src/document.rs`, `src/data.rs`,
  `src/data_error.rs`, `src/document/provenance.rs`, `src/lib.rs` and tests
  `tests/documents.rs`, `tests/document_composition.rs`,
  `tests/bounded_replay.rs` were inspected in full, recovering truncated
  output with bounded reads. Source modules were revisited during self-review.
  Existing README and example usage were consulted for the added documentation.
- Data query is separate from prose reading. SHA-256 of the unchanged fixture
  `tests/fixtures/chapter65/data/c2.json` is
  `b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5`.
  Queried and inspected all 33 original positions, `partial`, `frequency_hz`,
  `midi.number`, `midi.name` and `note.name` in sorted order. The supplied
  full pitch spelling is `midi.name`; `note.name` omits the octave.
  All 32 interval anchors 1–32 were inspected, with coordinate 33 excluded
  for lack of a successor, zero query errors. The existing derived rows
  provide the interval values, checked separately in the publication tests.
- Arc 04 retrospective was reference-only, its pertinent constraints already
  incorporated in the assignment. No required input was unavailable.

The slice provides a borrowed publisher over a successful evaluation. Retain
OrderedData so raw text and numeric cells use the existing path and conversion
owner. Preserve full values and their origins in owned results, with run
identity and validated display settings. Parameter and selected references
resolve against the captured run. A next offset follows the actual ordered row.
Tables intersect requested derived domains and numeric series retain their full
valid domains. A viewport only filters visible output. Crucially, selecting
after clipping would move the first-below match and would lose the successor at
25 for the visible row 24. The tests exercise both. The 98.953 threshold checks
that display rounding cannot change selection. Typed errors distinguish bad
names, coordinates, paths and data, absent matches and invalid ranges or
projections. An empty existing selection remains an ordinary None. No new
evaluator, renderer framework, dependencies, MathML or packaged chapter
consumer belongs to this slice. S01–S08 require behavioral checks and independent
CDC acceptance.

## Proposed ledger walk

| Row | Proposed status | Evidence |
|---|---|---|
| S01 | done | `chapter_views_preserve_values_and_lineage` resolves parameter, selected coordinate, raw nested names and derived interval; checks all 33 raw and 32 derived cells against existing owners. |
| S02 | done | `irregular_offsets_formatting_and_errors` checks 2.5→2, 3.5→4, negative zero, hostile HTML and TeX text. `scalar_fidelity_and_empty_domains` checks signed zero and integer fidelity. |
| S03 | done | Chapter test checks 33 raw-only rows and 32 derived-intersection rows with nested MIDI/name and units. Failure tests reject invalid fields, empty projections and unknown names. |
| S04 | done | All 32 interval points and 33 frequency points compared bit-for-bit against run rows and OrderedData. Clipped 20–24 view checks retained operand 25. |
| S05 | done | `clipping_and_replay_do_not_move_global_selection_or_operands` checks global 17→19 offscreen, repeated 22/MIDI90 with original match operands, threshold 98.953 selects 18. |
| S06 | done | Boundary tests cover missing/null/wrong type/path, unknown names on empty domains, absent selections, final-row next, reversed range, empty views and retained cell after dropping run. |
| S07 | done | Complete affected modules reviewed. Example and docs expose the same resolution owner, no JSON reparsing or arithmetic duplication. Native gates and publication example pass. |
| S08 | done | This report records all eight rows, assignment, Git identities, intake deviation, gate results, inventory and bubble-up. CDC review remains pending. |

## Validation

After final source changes, `cargo fmt --check`,
`cargo check --all-targets --locked --offline`,
`cargo test --locked --offline` (all integrations and 6 doctests),
`cargo clippy --all-targets --locked --offline -- -D warnings`,
`RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --locked --offline`,
and `cargo run --locked --offline --example publication` all succeeded.
Publication example printed the threshold and selected values, F♯6/MIDI 90,
five clipped points and replay 88.80 at 19. `git diff --check` and staged
`git diff --cached --check` passed. An initial new-test run failed because
the test used unsupported unary minus syntax. The test predicate was corrected
to use subtraction, and the full gates subsequently passed. The original
tests and fixtures were unchanged. No package or MathML gate claimed.

## Supporting artifacts

None. Source documentation, example and tests are first-class source changes.
The temporary test log is not a durable supporting artifact.

## Bubble-up to the arc

1. Arc 05 Slice 01 delivers the assigned typed cells, table projections,
   numeric series and global annotations in source commit
   `1044983c47867531105a8e68ebe9488a5a849fbc` on `feature/publishing`.
   The publication example and native gates pass. Integration and acceptance
   remain with CDC.
2. No change to the arc breakdown or sequence is proposed. Retaining the
   validated OrderedData and using actual ordered offsets fit the planned
   architecture. MathML and the complete packaged consumer remain in Slices
   02 and 03 respectively.
3. The specified structured-view API, source lineage, formatting, tests,
   example and documentation are present. No functional scope was dropped.
   The intake record timing deviation is disclosed above. Later MathML and
   packaged HTML composition are deliberately deferred as planned.

[CDC retrospective](cdc-retrospective.md) · pending CDC.

Source/index and this planning-report ownership are explicitly released to CDC.
