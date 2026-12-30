# Arc 01 independent composition verification

Accept the local Expressions and explanations capability at `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235`. A01–A06 satisfy their written criteria with the independent evidence below. No blocking finding remains. This verdict authorizes CDC to record local arc closure under the existing authority. Main integration, publication and project acceptance remain Duncan’s decisions.

## Reviewer and fixed inputs

Fresh reviewer context `/root/cdc/composition` owns this verdict, independently of implementer `/root/cdc/cc` and coordinating CDC `/root/cdc`. I did not author the source, slice plans, slice acceptances or assembled arc closing report. I implemented no repair. My only repository write is this review record. The two extra tests described below exist solely in a generated external consumer.

Duncan selected OpenAI `gpt-6.1-sol` with high reasoning effort for CDC and independent composition CDC, and OpenAI `gpt-6-luna` high for CC. This context was explicitly dispatched under that requested reviewer assignment. Backend identity is not separately exposed by the shell evidence, so this record does not manufacture additional runtime model confirmation.

The preserved assignment is the Independent composition review assignment in arc-plan.md. Issuing planning HEAD was clean `b77eeef47c420ce9dcdbe6a6718fd5441c3cc4d3` on the orphan `planning` branch at `/Users/oubiwann/lab/calyau/mathscribe/.worktrees/planning`. Source was clean `feature/scalar-expression` at `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235` in `/Users/oubiwann/lab/calyau/mathscribe`. Main remained `2808c716164de0a5dd51db67e255ce1789c9c561`. These identities were checked before and after reproduction. Review occurred on local 2026-12-29, with the final UTC observation on 2026-12-30. Platform was Darwin 24.6.0 arm64.

## Required reading and inspection coverage

All required planning texts were read in full at the issuing planning revision. Paths in this table are relative to the planning root or the indicated slice directory. Ranges are inclusive.

| Input | Complete loaded extents |
|---|---|
| Planning AGENTS.md | 1–3 |
| arc01-expressions/arc-plan.md, ledger.md, closing-report.md | 1–43, 1–10, 1–35 respectively |
| slice01-scalar | slice-plan.md 1–70, ledger.md 1–12, cc-prompt.md 1–50, cc-prompt-iteration01.md 1–15, closing-report.md 1–71, cdc-verification.md 1–32, cdc-retrospective.md 1–9 |
| slice02-substitution | slice-plan.md 1–63, ledger.md 1–11, cc-prompt.md 1–40, closing-report.md 1–68, cdc-verification.md 1–27, cdc-retrospective.md 1–9 |
| slice03-calculations | slice-plan.md 1–84, ledger.md 1–12, cc-prompt.md 1–40, cc-prompt-iteration01.md 1–19, closing-report.md 1–129, cdc-verification.md 1–34, cdc-retrospective.md 1–9 |
| project-plan.md and design.md | Both read fully, including every assigned section |
| Project ledger.md | All ten rows read and checked |

Loaded the complete canonical collaboration-framework and rust-guidelines SKILL.md files. Loaded project-management README and 05-closing-arcs, all five work-verification guides, the code-review method, and engineering-methodology lines 26–158 and 330–554 for roles, separation and Autonomous Mode. Applied scoped Rust chapter sections API-02, API-06, API-23, EH-01, EH-04, EH-07, EH-10, EH-13, EH-14 and OB-05 through OB-07. Scanned the anti-pattern summary and critical reminders, with detailed AP-01 through AP-04, AP-25, AP-33, AP-44 and AP-54. This is scoped chapter coverage, not a claim to have loaded every unrelated Rust guide. Initial combined skill and Slice 01 output was truncated. Relevant contiguous skill chunks and Slice 01 closing-report lines 1–16 were retrieved separately to recover the missing text. An initial closing-guide filename lookup failed, then the actual README-linked 05-closing-arcs.md was loaded. No required planning or source text remains unread. Required structured external data is none.

Read every source deliverable and public test in full at the pinned source. Extents were Cargo.toml 1–11, Cargo.lock 1–82, README.md 1–68, docs/packaged-consumer.md 1–44, src/lib.rs 1–92, src/expression.rs 1–265, src/evaluation.rs 1–76, src/calculation.rs 1–227, examples/ratio.rs 1–45, tests/scalar.rs 1–158, tests/substitution.rs 1–146 and tests/calculations.rs 1–228. Read LICENSE and .gitignore and compared them to the original baseline. All 12 changed source paths are covered. Inspected the four source commits and their required Codex and Billo AI co-author trailers. No dependency change occurred after Slice 01. Dependency internals and general cross-platform behavior are outside this composition inspection.

The contract composes through one lowered, validated Node tree. The same binding preparation and numeric visitor serve both scalar entry points. A successful visit precedes substitution, so the substitution map has every referenced finite operand. Evaluation owns exact source, ordered copied bindings, raw value and both renderings. Named evaluation delegates to that record and copies metadata. Its precision rendering delegates to Evaluation. Identifier, validated display symbol and binding name have distinct owners. Description and unit reach the same character-wise text escape helper. Private fields prevent caller mutation. The only library unreachable arm is structurally excluded by the separate division rendering branch.

## Fresh native gates

The commands below ran in the actual clean source checkout, using authorized escalation for generated writes outside the writable roots. No source edits or staging were performed. Every listed gate passed. Rust was `1.95.0 (59807616e 2026-04-14)`, Cargo `1.95.0 (f2d3ce0bd 2026-03-21)`, rustfmt `1.9.0-stable` and Clippy `0.1.95`.

| Command | Observed result |
|---|---|
| cargo fmt --all -- --check | Passed without diagnostics |
| cargo check --locked --all-targets | Finished successfully |
| cargo clippy --locked --all-targets -- -D warnings | Finished successfully without warnings |
| cargo test --locked --all-targets | 5 calculation, 6 scalar and 5 substitution integration tests passed, zero failures, ignored or filtered tests. Library and example test targets each selected zero tests |
| cargo test --locked --doc | Both doctests passed, zero failures or ignored tests |
| cargo run --locked --example ratio | Ran successfully with computed 98.95 cents, reverse −98.95 and 3 growth doublings |
| cargo package --locked --list | Listed exactly 16 package files |
| cargo package --locked | Constructed the package and successfully compiled the extracted verification crate |
| git diff --check 2808c716164de0a5dd51db67e255ce1789c9c561 HEAD | Passed without diagnostics |
| git status --short --branch | Clean feature/scalar-expression before and after the runs |

The gate shell completed with exit zero. All-target tests select 16 public tests rather than treating the two empty unit targets as additional behavioral tests. Cargo’s missing documentation/homepage/repository metadata warning remains informational. The package build passed. No local gate or public test failed during this independent pass.

## Actual package and external consumer

Executed the entire shipped shell block from docs/packaged-consumer.md using Python only to extract it and invoke `bash -c` with subprocess check enabled. The block itself ran unchanged, including `set -eu`, offline clean packaging, a fresh mktemp directory, source-ancestry guard, extraction, consumer creation, copying the shipped example, offline lockfile generation, resolved-manifest assertion and `cargo run --offline --locked`. The wrapper exited zero. This was independent of both CC’s consumers and CDC’s previously recorded consumer.

The new consumer is `/private/tmp/mathscribe-consumer.wPVEyo/consumer`. Its dependency is `/private/tmp/mathscribe-consumer.wPVEyo/mathscribe-0.1.0/Cargo.toml`. Cargo metadata reported exactly one mathscribe package at version 0.1.0, this extracted manifest path and no registry source for that path dependency. Workspace root and target directory are inside the external consumer. Compilation explicitly used the extracted package. The consumer generated its own lockfile and passed every shipped example assertion.

The output retained the authored base and original actual operands, followed by the computed standalone display.

```text
c = 1200 \cdot \log_{2}\left(\frac{b}{a}\right)
c = 1200 \cdot \log_{2}\left(\frac{b}{a}\right) = 1200 \cdot \log_{2}\left(\frac{1177.3150438526939}{1111.908652527544}\right) \approx 98.95 \,\text{cents}
98.95 cents
Reverse: c = 1200 \cdot \log_{2}\left(\frac{b}{a}\right) = 1200 \cdot \log_{2}\left(\frac{1111.908652527544}{1177.3150438526939}\right) \approx -98.95 \,\text{cents}
Growth: 3 doublings
g = \log_{2}\left(\frac{b}{a}\right) = \log_{2}\left(\frac{8}{1}\right) \approx 3 \,\text{doublings}
```

Compared all 14 source-corresponding package files byte for byte, including Cargo.lock and Cargo.toml.orig against original Cargo.toml. The other two of the 16 files are Cargo’s normalized manifest and VCS metadata, both inspected. The normalized dependency remains eqn-parser `=0.3.0`, without planning or sibling path dependencies. VCS metadata identifies source SHA `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235`. Package contents include all four source modules, all three public test files, ratio example, README, consumer guide, licence and ignore rules. No planning material is needed by the consumer.

Added two independent public-API composition tests only at `/private/tmp/mathscribe-consumer.wPVEyo/consumer/tests/composition.rs`. Ran `cargo test --offline --locked --test composition -- --nocapture` in that consumer. Exit zero with both tests passed, no failures, ignored or filtered tests. These tests exercise the real packaged dependency rather than copied library code.

- `named_quantities_compose_across_changed_inputs` checks raw ±98.95459223036794 within 1e-9, computed ±98.95 cents and growth changing from inputs (1, 8) to (2, 32), yielding 3 then 4 doublings. It asserts both stable definitions, the fixed base, exact original source, ordered bindings and substitution, unit labels, old snapshots after reuse and owner drops, zero-denominator typed error and readable Display, InvalidPrecision and recovery.
- `public_failure_identity_and_final_escaping` checks unsupported sin with the offending name in its error, long-ID syntax rejection, two IDs sharing x_17 without supplying a or b, independent numeric values, no-unit output, and the complete special-character escape map through actual final description and unit rendering. Plain metadata getters retain their original text.

The native suite supplies the other discriminating boundary, numeric-order, grouping, signed-zero, tie-rounding, overflow and snapshot witnesses. The external tests provide additional composition evidence at the actual distribution boundary. The external consumer and test file are retained execution outputs, not new source deliverables or a repair.

## All 23 child rows reconciled

Compared criterion, verifier, significance and origin columns against each initial issuing ledger using Git. All stayed byte-equivalent as parsed table fields. Slice 01 issued at `5a03d24b920ba8b7fde9cb9656b68c19da9fa362` has eight rows, Slice 02 at `60ef8699313404d601ef2b2c9936f8dfd00febfc` has seven, and Slice 03 at `36e9ff7c463fd4e562bacee418dc454bedc093fd` has eight. All 23 current statuses are done. No criterion was softened, omitted, deferred or replaced by a no-op.

| Slice and row | Fresh evidence at final source, with preserved child acceptance reconciled |
|---|---|
| 01 S01 | owned_source_and_notation, public docs, private module boundary and baseline licence comparison |
| 01 S02 | ratio_and_reversed_ratio and external named composition preserve sign, base and independent numeric constant |
| 01 S03 | grouping_and_arithmetic preserves nested division, left association, precedence and literal spelling |
| 01 S04 | syntax_and_limits covers unsupported grammar and exact/past parsing bounds |
| 01 S05 | bindings_and_recovery preserves ordered validation, extras, finiteness and expression reuse |
| 01 S06 | undefined_operations rejects both zero signs, invalid log domain and non-finite intermediate results |
| 01 S07 | All fresh native gates, actual package bytes and external consumer |
| 01 S08 | Complete eight-row return and report-only correction retained, with inventory and arc bubble-up |
| 02 S01 | snapshot_owns_every_input and named external composition preserve copied inputs, owner drops and old records |
| 02 S02 | flagship_and_reversed_records checks exact stages and both signs, repeated at package boundary |
| 02 S03 | groups_and_signed_operands checks retained groups, written 2.00 and negative operands including negative zero |
| 02 S04 | precision_and_binary64_rounding checks 0, 2, 15, invalid 16/255, ties, rounded sign, MAX and smallest subnormal |
| 02 S05 | evaluation_parity_and_recovery and retained scalar tests preserve shared errors and successful raw values |
| 02 S06 | Fresh gates, worked example, policy docs and real package |
| 02 S07 | Seven-row return includes failed development attempts, inventory, boundaries and arc bubble-up |
| 03 S01 | owned_named_snapshots and independent consumer prove metadata and underlying trace survive reuse and drops |
| 03 S02 | metadata_boundaries_and_order covers inclusive and immediate-past byte limits, syntax, controls and validation order |
| 03 S03 | identity_and_binding_are_independent and independent package test separate ID, symbol and numeric bindings |
| 03 S04 | escaping_is_applied_to_final_output and independent package test verify the exact final escape map and no-unit output |
| 03 S05 | flagship_and_growth, all retained tests and computed example preserve raw values, trace, base, units and failures |
| 03 S06 | Complete documented external consumer procedure and resolved dependency inspection reproduced freshly |
| 03 S07 | All native gates, two doctests and package byte inspection reproduced freshly |
| 03 S08 | Both eight-row returns, both issued prompts, initial failures, correction evidence, inventory and bubble-up retained |

The accepted source revisions afdc309, bf4c242 and 4a9875d are in the actual final branch history. This pass re-exercised their surviving behavioral contracts at the final source. Historical source-state acceptances remain attributed to the child CDC records, rather than relabelled as fresh historical checkouts.

## Findings and remaining ownership

The Slice 01 reporting omission is resolved by its preserved report-only iteration and complete current inventory/bubble-up. The Slice 02 malformed lifetime signature and delimiter were development failures resolved before its accepted commit, with no failing final path. The Slice 03 module insertion failure was likewise repaired before the initial committed candidate. Current exports and both doctests pass.

The Slice 03 review finding about a literal standalone result is resolved at examples/ratio.rs lines 27–31. The value now formats first.value() and the unit comes from first.unit(). The source, actual package bytes and copied consumer all use that computation. The missing immediate-past byte witnesses are resolved at tests/calculations.rs by appending one ASCII byte to the valid 1024-byte description and 64-byte unit specimens. Current tests include both those exact failures and the earlier multibyte overflow cases. No unresolved implementation or evidence finding remains from any child.

Optional Cargo URL metadata remains absent. It is an informational packaging limitation, not a failed criterion. There is no deferred Arc 01 repair owner or re-entry condition to invent. Broader compiler/platform, renderer, CI and registry claims would require their own evidence at the relevant later gate.

## Arc row verdict and project bubble-up

| Row | Verdict and evidence strength |
|---|---|
| A01 | done, reproduced. Slice 01’s eight rows, accepted revision and surviving expression contract checked against actual source and tests |
| A02 | done, reproduced. Slice 02’s seven rows, accepted revision and immutable worked-evaluation contract checked against actual source and tests |
| A03 | done, reproduced. Slice 03’s eight rows, final revision and corrected named/package surface checked against actual source, tests and consumer |
| A04 | done, reconciled. Fresh extracted-package consumer and independent two-quantity changed-input tests connect naming, raw evaluation, actual substitution, computed display, original snapshot, units and fixed base |
| A05 | done, reproduced. Real public APIs and discriminating native/external tests cover zero, unsupported function/syntax, readable typed errors, no spurious record, presentation separation, escaped final output and non-musical growth |
| A06 | done, reconciled. Fresh independent context reviewed all changed deliverables, all 23 child rows, every child finding, original baseline preservation, actual package provenance and local integration state |

The arc closing report’s capability, three-slice walk, scope comparison, accumulated plan history, project bubble-up and limitations match the delivered source. Arc 01 delivers exactly the project roadmap’s scalar value, LaTeX and actual substitution capability, with named metadata and independent package use added by its planned final slice. No promised Arc 01 capability is silently assigned to a later arc. Arc-plan v1.1–v1.4 records execution authority, accepted baselines and bounded corrections without changing that capability.

Project P01 can now receive this accepted Arc 01 outcome. P02–P10 remain open at project scale. The current source does not establish ordered data, 33 rows, 32 intervals, selections, 100-to-90 propagation, TOML, bounded domains, MathML or charts. Those were always later roadmap work. The non-music and external-package observations are useful inputs to later project criteria, not acceptance of their larger guarantees. No roadmap resequencing or substantive project-plan amendment is indicated by this review.

CDC `/root/cdc` owns final arc ledger/status updates, the mandatory arc retrospective and project P01/status bubble-up after this handoff. Those closure actions were intentionally pending during exclusive review, not omitted deliverables. The reviewer has not edited the ledger or claimed those later administrative writes complete. Main remains unchanged and the source candidate remains local, unmerged and unpublished. No push, PR, tag, merge, publication or Arc 02 work occurred in this review.

## Verdict limits and explicit release

Evidence is independently reproduced and reconciled locally at the pinned candidate. It does not prove registry publication, remote CI, earlier compiler support, other platforms, rendered TeX compatibility or the project definition of done. No source repair was implemented, so there is no reviewer-authored implementation needing another verifier.

The review record is complete and ready for CDC to inspect and commit. I explicitly release ownership of this cdc-verification.md and the generated build/temporary-consumer outputs to CDC `/root/cdc` on return. Source and planning indexes were not staged or committed. The only planning mutation made by this context is this record.
