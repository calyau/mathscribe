# CC assignment · Arc 01 / Slice 02

Implement immutable successful evaluation records and worked substitution on accepted source `afdc30918bc0663fb7a772db1b2ec649fa4e8cb5`. You are CC `/root/cdc/cc`, OpenAI gpt-6-luna high. CDC `/root/cdc` uses gpt-6.1-sol high and independently reviews your result. Duncan authorized Autonomous Mode through Arc 01. Continue on `feature/scalar-expression` without new permission.

## Intake and authority

Use `/Users/oubiwann/lab/calyau/mathscribe` for source and `.worktrees/planning` for planning. Verify clean source at the exact baseline and branch. Record the clean issuing planning revision, source state, complete loaded extents and a source-cited contract readback in this slice’s `closing-report.md` before dependent implementation. Recover truncated reads. Explain why a record remains valid after changing bindings and why a negative operand requires grouping. Missing or contradictory required material blocks affected edits.

1. Required-full · Planning AGENTS.md, this prompt, slice-plan.md and ledger.md at the issuing planning revision. Read baseline Cargo.toml, src/lib.rs, src/expression.rs, tests/scalar.rs, examples/ratio.rs and README.md completely. They define the extension points and compatibility surface.
2. Required-section · Project plan Arc 01 execution authorization, arc plan Slices and Integration and checks, and design What belongs together. Load the collaboration-framework and rust-guidelines entrypoints from the installed skills root at `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/` and apply their relevant intake, ownership, API and error chapters. The exact applied Rust sections are in slice-plan.md Guidance applied and readiness.
3. Required-data · None. The constants in the plan and ledger are the complete inputs.
4. Conditional · Read any new local directive completely before editing its scope. Dependency source intake is not triggered if the accepted adapter is unchanged. A dependency change is outside this assignment and requires CDC resolution.
5. Reference-only · Slice 01 return and verification are prior evidence. The archived experiment is background and stays outside the package.

You exclusively own source/index and this slice’s closing-report.md until explicit return. CDC suspends planning mutations. You may edit `src/*.rs`, create `tests/substitution.rs`, update `tests/scalar.rs` only to preserve its existing observations, and update `examples/ratio.rs` and `README.md`. Cargo.toml/Cargo.lock changes are not expected and require a concrete need reported to CDC before editing. Preserve LICENSE and .gitignore. Do not edit plans, ledgers or prompts, stage planning files, change main, push, merge, open PRs, publish or implement Slice 03.

## Implementation spine

The slice plan Binding public contract governs the exact new signatures and observable rules. Add `Expression::evaluate_record`, root-export `Evaluation` with the six stated getters/rendering methods, and add `Error::InvalidPrecision`. Keep scalar evaluate and to_latex unchanged. Reuse one binding validator and the validated Node tree. Evaluate once, then snapshot exact source, ordered owned binding names and f64 values, raw result, symbolic TeX and substituted TeX. Render operands from actual values with shortest round-trip Display spelling, preserving numeric literal spelling and all explicit groups. Group every negative binding, including negative zero. Use bounded fixed-decimal formatting for the final stage, with `\approx` and 0–15 places. No reevaluation or independent syntax route during printing.

The plan’s Source-grounded recipe supplies the inspected functions and module wiring. Private helper layout is your discretion when the public contract holds. Explain any evidence-backed alternative within the contract on return. Escalate public behavior, lifecycle, scope or evidence changes before affected work. Use S01–S05’s independent constants and edge cases, including owned caller names, swapped inputs, 2.00, negative subtraction, ties and very large/small finite values. Extend the same ratio example and preserve the growth context. Document the rounding convention and fallible APIs.

## Gates and return

Run from the candidate root. Commit explicitly listed changed source paths locally with both trailers `Co-authored-by: Codex <noreply@openai.com>` and `Co-authored-by: Billo AI <ai-engineering@billo.systems>`. Do not use git add all. Run packaging on a clean committed candidate. All commands are required.

```sh
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --locked --doc
cargo run --locked --example ratio
cargo package --locked --list
cargo package --locked
git diff --check afdc309 HEAD
git status --short --branch
```

Inspect packaged source, example, tests and README and record real selected test counts. In closing-report.md preserve intake and failed attempts, identify exact base/candidate/planning revisions and explicit source/planning file lists, and walk every S01–S07 row with proposed status and attested evidence. Include a supporting-artifact inventory, explicitly none if none. Supporting evidence belongs under this slice’s artifacts/ only for a stated unmet evidence need. Add Bubble-up to the arc answering delivered capability and integration state, discoveries that require an arc-plan decision, and scope-as-specified versus scope-as-delivered with every omission named. Record limitations and finding owners. CDC writes independent verification and retrospective after your return. Stop at proposed closure, return the exact candidate/report paths directly to CDC and explicitly release ownership.
