# Slice 02 closing report

## Intake before implementation

Planning revision 60ef8699313404d601ef2b2c9936f8dfd00febfc on planning was clean. Source feature/scalar-expression at afdc30918bc0663fb7a772db1b2ec649fa4e8cb5 was clean. Checked git status --short --branch and rev-parse HEAD in both worktrees.

Read planning AGENTS.md, cc-prompt.md, slice-plan.md (1–66), ledger.md (1–12), and the complete baseline Cargo.toml (1–11), src/lib.rs (1–57), src/expression.rs (1–220), tests/scalar.rs (1–158), examples/ratio.rs (1–14) and README.md (1–27). Read project-plan.md “Arc 01 execution authorization”, arc-plan.md “Slices” and “Integration and checks”, and design.md “What belongs together”. Loaded collaboration-framework and rust-guidelines entrypoints and applied the relevant intake, API, ownership and error guidance. The slice guidance identifies API-02, API-06, OB-05, OB-07, EH-01, EH-04, EH-13 and EH-14. Required data is none. No new source directive or dependency change is needed. The accepted parser adapter remains unchanged.

## Contract readback

The binding public contract requires a root-exported Evaluation with owned source, ordered copied binding names and values, raw result and two unrounded renderings. Its ownership keeps prior records valid after caller mutation, expression drop, reuse and failure. The existing expression.rs validator and visit define evaluation order and errors for both entry points. Substitution traverses the same Node tree as symbolic rendering and uses actual binary64 Display spelling, retaining literal spelling and groups. Negative values including negative zero require parentheses to preserve subtraction and multiplication meaning. The display contract requires fixed decimal formatting at 0–15 places with ties to even, an approximation sign and no overflow-prone scaling. S01–S05 discriminate snapshot, swapped operands, grouping, rounding and failure parity. S06–S07 require runnable documentation, package gates and a complete handoff.

## Proposed candidate and scope

Source base afdc30918bc0663fb7a772db1b2ec649fa4e8cb5, candidate bf4c242eac24262b9479f03ff71e916b725ebde1 on feature/scalar-expression. Issuing planning revision 60ef8699313404d601ef2b2c9936f8dfd00febfc. Source was clean before and after the commit. Both required co-author trailers are present.

Changed source files were src/lib.rs, src/expression.rs, src/evaluation.rs, tests/substitution.rs, examples/ratio.rs and README.md. Cargo.toml, Cargo.lock, LICENSE, .gitignore and tests/scalar.rs remain unchanged. The only planning file written was project01-calculations/arc01-expressions/slice02-substitution/closing-report.md. Planning files were not staged or committed.

Both evaluation entry points share binding preparation and the same numeric visitor. Successful record creation copies inputs and preserves the raw value. One notation traversal renders the symbolic or substituted form. Fixed-decimal formatting is performed on the stored result after precision validation.

## Clean candidate validation

Rust 1.95.0 (59807616e 2026-04-14), Cargo 1.95.0 (f2d3ce0bd 2026-03-21), rustfmt 1.9.0-stable and Clippy 0.1.95. All commands below ran on the clean committed candidate.

| Command | Result |
|---|---|
| cargo fmt --all -- --check | 0 |
| cargo check --locked --all-targets | 0 |
| cargo clippy --locked --all-targets -- -D warnings | 0 |
| cargo test --locked --all-targets | 0, six scalar and five substitution integration tests |
| cargo test --locked --doc | 0, one doctest |
| cargo run --locked --example ratio | 0, 98.95 cents, reverse −98.95 and growth 3 doublings |
| cargo package --locked --list | 0, 13 files |
| cargo package --locked | 0, local package compiled |
| git diff --check afdc309 HEAD | 0 |
| git status --short --branch | 0, clean feature/scalar-expression |

The initial development formatting and check attempts failed on a malformed lifetime signature. The first correction left an unclosed delimiter. Replaced the signature with the intended borrowed slice type, then formatting and checking passed. Subsequent development tests and Clippy passed. All final gates passed on the committed candidate.

Package contents were .cargo_vcs_info.json, .gitignore, Cargo.lock, Cargo.toml, Cargo.toml.orig, LICENSE, README.md, examples/ratio.rs, src/evaluation.rs, src/expression.rs, src/lib.rs, tests/scalar.rs and tests/substitution.rs. Compared packaged source, tests, example, README and LICENSE byte-for-byte with the checkout. Inspected packaged evaluation code and example. Cargo warned that documentation, homepage and repository metadata are absent. No URL was assumed.

## Proposed row walk

All rows are proposed done pending CDC acceptance.

| Row | Evidence |
|---|---|
| S01 | snapshot_owns_every_input drops the expression and caller name, changes a binding, reuses and fails the expression, then checks the prior source, ordered bindings, value and renderings. Debug compiles. |
| S02 | flagship_and_reversed_records checks exact symbolic and substituted fragments, the raw value within 1e-9, both rounded signs and independent records. |
| S03 | groups_and_signed_operands checks nested fractions, 2.00 spelling, negative multiplication and subtraction, and negative zero. |
| S04 | precision_and_binary64_rounding checks 0, 2 and 15 places, rejection of 16 and 255, ties to even, rounded negative zero, maximum finite and smallest positive subnormal values. |
| S05 | evaluation_parity_and_recovery compares both APIs for duplicate, missing, NaN, zero divisor, log domain, overflow and success. Invalid precision leaves the record unchanged. Six existing scalar tests pass. |
| S06 | All gates above passed. The example prints both contexts and reversed inputs. Packaged source, documentation, tests and example were inspected. |
| S07 | Intake, revisions, file scope, validation, failures and limits are recorded here. The inventory and arc handoff follow. CDC owns independent review. |

## Supporting-artifact inventory

No separate supporting artifacts were produced. This report is the canonical CC evidence. CDC owns the sibling cdc-verification.md.

## Bubble-up to the arc

- Delivered capability and integration state. Immutable successful evaluation records provide source, ordered bindings, raw value, symbolic and substituted LaTeX and bounded rounded output. Candidate bf4c242eac24262b9479f03ff71e916b725ebde1 is local on feature/scalar-expression and awaits independent CDC acceptance and later integration authority.
- Discoveries requiring an arc-plan decision. No arc-plan change was identified. The next slice can rely on the owned evaluation API and must keep display names distinct from binding identity. Negative operands and signed zero retain their grouping.
- Scope comparison. The specified record, precision policy, tests, worked examples and documentation were delivered. No Slice 02 deliverables were omitted. Named calculations and packaged consumer work remain assigned to Slice 03.

## Limits and finding owners

Evidence covers the local Rust 1.95 toolchain and platform. Packaging verifies local construction and compilation without establishing publication or downstream adoption. No independent acceptance is claimed. No unresolved implementation finding was observed. CDC owns independent reproduction, disposition and retrospective. Source/index and this report are released on direct handoff.
