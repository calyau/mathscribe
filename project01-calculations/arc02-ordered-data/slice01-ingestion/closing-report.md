# Arc 02 Slice 01 closing report

## Intake before implementation

Source feature/ordered-data at 4a9875d291c8bbaabd49bd5ba6cb7e7061c33235 was clean. Planning at cef1e5351275727a34f25c9663e108ddbe4f3123 was clean. Checked git status --short --branch and rev-parse HEAD in both worktrees.

Read planning AGENTS.md, cc-prompt.md, slice-plan.md (1–80) and ledger.md (1–12) completely. Read baseline Cargo.toml (1–11), Cargo.lock (1–82), src/lib.rs (1–92), src/expression.rs (1–265), src/evaluation.rs (1–76), src/calculation.rs (1–227), all three prior integration test files (scalar 1–158, substitution 1–146, calculations 1–228), README.md (1–68) and examples/ratio.rs (1–45) completely. Read project-plan.md “Arc 02 execution authorization” and “Roadmap”, arc-plan.md “Architecture and preserved contracts” and “Integration and independent checks”, and design.md “What belongs together”, “Data and selection contract” and “Arc 02 representation and future authoring”. Loaded collaboration-framework and rust-guidelines entrypoints and applied intake, API, ownership, errors and test guidance referenced by the plan.

Read all 14,344 bytes of planning artifacts/chapter65/data/c2.json. wc and shasum exited 0 and confirmed SHA-256 b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5. Python standard json/struct query exited 0. Walked all 33 series rows in original order, recursively visiting numeric leaves and converting each to binary64 bits. Exactly 297/297 cells, nine per row, with no errors. Excluded nonnumeric leaves and metadata outside series. Paths were partial, frequency_hz, reduced_ratio.numerator, reduced_ratio.denominator, note.octave, note.frequency_hz, midi.number, midi.deviation_cents and deviation_cents. Inspected all 297 index/path/bits triples in the query output. Saved the independently generated projection at /private/tmp/mathscribe-numeric-bits.json for the required static source fixture.

Conditional dependency intake was triggered. Inspected cached serde_json 1.0.157 number.rs as_str/as_f64/as_i64 and raw.rs RawValue::get and boxed deserialization, serde 1.0.228 reexports of serde_core Visitor and MapAccess, and sha2 0.10.9 Digest usage. The first registry path lookup expanded multiple directories and failed. Repeated against the exact registry directory successfully. No new local directives were encountered.

## Contract readback

The plan’s Immutable identity, limits and order and Numeric conversion sections require exact supplied bytes, explicit labels and SHA-256 identity, bounded duplicate-safe parsing, then deterministic object descent. Preserve numeric token spelling until checked conversion. Decimal tokens use Rust’s standard binary64 parser with finite and underflow checks. Plain integers are checked against the safe range before conversion. The independent Python projection checks every producer cell’s bits.

Validate coordinates in original array order and retain each zero-based original index with its payload through sorting. Check declared steps only on actual adjacent sorted pairs with checked_add. The terminal row has no successor and cannot trigger a fictitious overflow. The path helper rejects literal dotted prefixes before descent, including collisions without a nested counterpart. Context must identify the source and available field, original index and trustworthy coordinate. S01–S06 test identity, lineage, fidelity, ordering, errors and bounds. S07 and S08 require clean package gates and complete handoff.

## Proposed candidate and scope

Source base 4a9875d291c8bbaabd49bd5ba6cb7e7061c33235, candidate a438b8fe9b57ef03381adeaaae05c99aa558eb on feature/ordered-data. Issuing planning revision cef1e5351275727a34f25c9663e108ddbe4f3123. The source commit includes both required co-author trailers.

Changed source files were Cargo.toml, Cargo.lock, src/lib.rs, src/data.rs, src/data_error.rs, tests/ordered_data.rs, tests/fixtures/chapter65-c2.json, tests/fixtures/chapter65-numeric-bits.json, examples/ordered.rs and README.md. Only additive exports and documentation changed in the crate root. Previous scalar modules, tests, ratio example, licence, ignore rules and consumer guide are unchanged. The only planning file written was project01-calculations/arc02-ordered-data/slice01-ingestion/closing-report.md. No planning files were staged or committed.

The private JSON converter reads raw values and visits object entries before constructing maps. It retains the original numeric token directly, including the sign of written integer zero. This avoids normalization of that token by a JSON number representation. Number syntax is checked with the pinned arbitrary-precision parser, while conversion uses the retained token. The ordered representation keeps the original index, validated coordinate and full reserialized payload. It checks duplicate coordinates before checking actual adjacent steps.

## Clean candidate gates

Rust 1.95.0 (59807616e 2026-04-14), Cargo 1.95.0 (f2d3ce0bd 2026-03-21), rustfmt 1.9.0-stable and Clippy 0.1.95. Generated the updated lockfile with cargo generate-lockfile --offline before locked checks. All gates below ran on the clean committed candidate.

| Command | Result |
|---|---|
| cargo fmt --all -- --check | 0 |
| cargo check --locked --all-targets | 0 |
| cargo clippy --locked --all-targets -- -D warnings | 0 |
| cargo test --locked --all-targets | 0, 5 calculation + 7 ordered-data + 6 scalar + 5 substitution tests |
| cargo test --locked --doc | 0, 3 doctests |
| cargo run --locked --example ratio | 0, 98.95 cents, reverse −98.95, growth 3 |
| cargo run --locked --example ordered | 0, coordinates 1, 2, 3 with original indices 1, 2, 0 and values 2.5, 4.5, 6.5 |
| cargo package --locked --list | 0, 22 files |
| cargo package --locked | 0, local package verified and compiled |
| git diff --check 4a9875d HEAD | 0 |
| git status --short --branch | 0, clean feature/ordered-data |

Development checks caught an unused import, a nested path-prefix mistake and a Clippy collapsible-if warning. Corrected them before the commit. Added a duplicate-before-step witness when reviewing error precedence. The initial registry lookup used an overbroad glob and failed, then succeeded with the exact registry path. A package comparison initially compared Cargo.toml to Cargo’s normalized manifest. Repeated against Cargo.toml.orig successfully. No final gate failed.

The 22 packaged files were .cargo_vcs_info.json, .gitignore, Cargo.lock, Cargo.toml, Cargo.toml.orig, LICENSE, README.md, docs/packaged-consumer.md, both examples, src/calculation.rs, src/data.rs, src/data_error.rs, src/evaluation.rs, src/expression.rs, src/lib.rs, tests/calculations.rs, both fixtures, tests/ordered_data.rs, tests/scalar.rs and tests/substitution.rs. Compared packaged source, tests, fixtures, examples, documentation, lockfile and licence byte-for-byte with the checkout, and compared the original manifest. The packaged fixture SHA-256 matches the supplied digest. Cargo warned of absent optional documentation, homepage and repository metadata.

## Proposed row walk

All rows are proposed done pending independent CDC acceptance.

| Row | Evidence |
|---|---|
| S01 | source_identity_and_ownership checks exact SHA-256, labels, cloned identity, caller mutation and changed bytes/version. |
| S02 | nested_rows_and_original_positions checks sorted coordinates, original indices, source, full payload, nested values and empty/singleton root arrays. |
| S03 | all_producer_bits checks 297/297 independent Python bits across 33 rows and nine paths. numeric_edges covers signed zero, adjacent binary64, safe endpoints, overflow, underflow and wrong types. |
| S04 | coordinate_and_step_safety checks endpoints, invalid tokens, duplicates, step order, mismatch, overflow, irregular sequences and terminal nonaddition. |
| S05 | duplicate_and_ambiguous_members checks nested duplicate locations, literal prefixes with and without nested counterparts, type errors and reuse. numeric_edges checks full row context and Display. |
| S06 | exact_resource_limits checks 256/257 label bytes, 1048576/1048577 source bytes, depth 64/65 with quoted brackets, 4096/4097 rows, 255/256 path bytes and 16/17 segments. |
| S07 | All clean gates passed. Packaged sources, static fixtures, examples and docs were inspected. All prior tests and examples remain intact. |
| S08 | Intake, full fixture query, source identities, command results, failure history, inventory, limits and arc handoff are recorded here. CDC owns independent acceptance. |

## Supporting-artifact inventory

No separate planning supporting artifacts were produced. The two static fixtures are source deliverables. The temporary Python projection was copied into the numeric-bits fixture as required.

## Bubble-up to the arc

- Delivered capability and integration state. Immutable source identity, bounded JSON ingestion, deterministic nested paths, exact sorted coordinates, original row lineage and checked numeric reads are available at local candidate a438b8fe9b57ef03381adeaaaeab05c99aa558eb on feature/ordered-data. Independent acceptance remains pending.
- Discoveries requiring an arc-plan decision. No change identified. Preserve exact numeric tokens through conversion and use only actual adjacent pairs for declared-step checks.
- Scope comparison. All specified ingestion APIs, limits, fixture witnesses, example and documentation were delivered. No Slice 01 deliverables were omitted. Series evaluation, selection and later authoring remain outside this slice.

## Limits and finding owners

Evidence covers local Rust 1.95 on this platform. Package construction verifies the local package only. No registry publication or broader platform claim is made. No unresolved implementation finding was observed. CDC owns independent reproduction, disposition and retrospective. Source/index and closing-report ownership are explicitly released to CDC on direct handoff.

## Iteration 02 provenance correction

Issuing planning revision ec5dc20f1eed50afd76813253b0bde44d9ea46a3 on planning. Source feature/ordered-data remains clean at a438b8fe9b57ef03381adeaaaeab05c99aa558eb. Read cc-prompt-iteration02.md (1–9), slice-plan.md (1–93), ledger.md (1–12) and the prior closing-report.md (1–76) completely. Checked source and planning identities with git rev-parse HEAD and status. No new data or dependency intake was required.

The authoritative source candidate is a438b8fe9b57ef03381adeaaaeab05c99aa558eb, obtained directly from git rev-parse HEAD. The original Proposed candidate and scope paragraph contains a truncated 38-character candidate hash. The original Bubble-up to the arc paragraph already contains the correct 40-character hash and remains correct. CDC's iteration 01 diagnosis reversed the affected locations and is superseded by this correction. That assignment was unexecuted and the original report and assignment history are preserved.

All eight original row dispositions remain proposed done pending CDC acceptance. No source change occurred. CDC retains its independent source, fixture and gate evidence. Source/index and closing-report ownership are explicitly released to CDC on this handoff.
