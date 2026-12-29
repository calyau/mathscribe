# CC assignment · Project 01 / Arc 01 / Slice 01

Deliver a local Rust library candidate that takes `1200 * log2(b / a)` once and supplies both its numerical value and its LaTeX. Follow the Two-Contributor Workflow in Duncan-authorized Autonomous Mode. You are the separate CC. Return proposed closure directly to CDC context `/root/cdc`. The project’s Arc 01 execution authorization supersedes the founding human-relay language for this arc.

## Intake before edits

Use `~/lab/calyau/mathscribe` as source and its `.worktrees/planning` as planning root. Record the actual clean planning revision containing this assignment, current source revision, branch and status in the slice's `closing-report.md`. Treat paths below as relative to this prompt unless explicitly rooted. Use the same recorded planning revision throughout. Report drift or conflicting directives before dependent edits.

1. **Required-full** · Planning root `AGENTS.md` for ownership, then this prompt, [slice plan](slice-plan.md) and [ledger](ledger.md) for the complete contract and gates. Read the source README.md, LICENSE and .gitignore at `2808c716164de0a5dd51db67e255ce1789c9c561` for the content to retain.
2. **Required-section** · [Project](../../project-plan.md) “Boundaries and authority”, [arc](../arc-plan.md) “Integration and checks”, and [design](../../design.md) “What belongs together” for separation of roles, delivery and the shared meaning of both outputs. The slice plan includes the scoped Rust guidance needed here.
3. **Required-data** · None. The two scalar constants in S02 are the complete music input. There is no JSON parsing in this assignment.
4. **Conditional** · When using the recommended dependency, check `eqn-parser-0.3.0/src/ast.rs` enum Ast, `parser.rs` Grammar::parse, `grammar.rs` Grammar::infix and `lexer.rs` Grammar::tokenize in the resolved registry source before depending on its accepted syntax. When local directives exist in the source tree, read them fully.
5. **Reference-only** · The founding proposal and archived comparison programs in the planning root's `artifacts/` explain motivation. They are outside the source package.

Read each required text completely within those boundaries. Recover truncated output in contiguous chunks. Record loaded ranges, source states, conditional triggers and gaps, with tool evidence where available. In the same closing report give a short readback citing plan sections and ledger IDs. Explain what survives parsing, what fails at evaluation, and how you will detect a plausible but inverted logarithm. This is evidence of intake. It cannot replace the tests. Resolve missing or contradictory requirements before affected work. Once intake is coherent continue directly.

## Implementation

**Binding on handoff.** Follow the slice plan's public API, grammar, bounds, failure order, notation, filenames and test observations. CDC has already created `feature/scalar-expression` at the clean source baseline. Verify that branch and revision before edits. Stop if source has diverged or is dirty. Keep main and planning separate. No unrelated source edits, merges, pushes, tags, publishing or new investigation.

**Recommended path.** Create Cargo.toml and Cargo.lock, implement the public surface and re-exports in src/lib.rs and keep the tree and error implementation private behind those exports. Follow “Recipe and decisions” in the slice plan. Count limits before recursive parsing. Lower accepted syntax once to nodes retaining groups and number spelling. Resolve borrowed bindings once per call, check every operation and visit those very nodes for LaTeX. Build the equation with a string writer. Preserve the grouping in `8 / (4 / 2)` even where braces alone would suffice. Never simplify away a division by zero. Avoid a separate parser for printing. Private helpers and file breakdown within src/ are local choices. Explain evidence-backed alternatives within the same contract. Escalate changes to observable behaviour or deliverable scope to CDC and Duncan.

Create tests/scalar.rs and examples/ratio.rs. Expand the existing README and add executable rustdoc. In the example print the flagship equation and 98.95 cents to two decimals, deriving that display from the full value. Check the independent expected constants, error variants, binding reuse and reversed ratio in S01–S06. For limit tests use trailing spaces to fill 4096 bytes, 64 nested groups around 1, and a chain of 65 ones with 64 plus signs. Add one unit in each case. A 400-digit positive integer of nines should be non-finite. For a second context show log2 of a growth ratio of 8 as 3 doublings.

## Validation and return

Run from the candidate crate root on Rust 1.95.0 with rustfmt and Clippy. Generate the lockfile before locked checks. Run package checks on the clean local candidate. Keep failed attempts identifiable.

```sh
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --locked --doc
cargo run --locked --example ratio
cargo package --locked --list
cargo package --locked
git diff --check 2808c71 HEAD
git status --short --branch
```

Inspect the packaged files and documentation. No special features or existing CI matrix. A successful package check establishes only local package construction and build. Commit the scoped source candidate locally, respecting the repository's authorship rules. Keep planning evidence here, apart from the candidate. Report exact revisions, diff scope, tool versions, commands, observations, evidence strength, remaining limits and findings by row in `closing-report.md`. Use `artifacts/` here for any durable supporting output. Preserve this assignment. CDC independently reproduces the result and owns `cdc-verification.md`. Return the candidate and report paths directly to CDC. Stop at proposed closure and release mutation ownership.

## Authorized ownership and commits

Duncan selected OpenAI gpt-6-luna high for CC and gpt-6.1-sol high for CDC. This assignment covers Slice 01 only. Load the installed collaboration-framework and rust-guidelines skills and their applicable chapters in addition to the manifest. Paths are under `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/`.

You exclusively own the source worktree and index during this handoff. Permitted source files are `Cargo.toml`, `Cargo.lock`, `src/*.rs`, `tests/scalar.rs`, `examples/ratio.rs` and `README.md`. Preserve LICENSE and .gitignore unchanged. You may create and update only this slice’s `closing-report.md` in planning. Do not stage or commit planning files. CDC suspends planning mutations until your explicit return. Do not change plans, ledgers or issued prompts. Supporting artifacts are optional under this slice’s `artifacts/` only if a concrete evidence need arises and is recorded. Do not add automated infrastructure unrelated to this slice.

Commit the explicitly listed changed source paths locally with trailers `Co-authored-by: Codex <noreply@openai.com>` and `Co-authored-by: Billo AI <ai-engineering@billo.systems>`. Run packaging on a clean committed candidate. Report any failed attempt and its correction. Every gate in the validation block remains required. No pushes, PRs, merges, main edits, publishing or later-slice implementation. Report a blocker directly to CDC and release ownership if execution cannot continue under this contract.
