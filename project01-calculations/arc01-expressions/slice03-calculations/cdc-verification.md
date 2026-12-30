# Slice 03 independent verification

Current verdict is accepted locally at `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235` after iteration 01. The initial review below remains preserved.

## Initial review at 34c2366

CDC `/root/cdc` inspected all seven changed files, the retained numeric modules and prior test contracts against base `bf4c242eac24262b9479f03ff71e916b725ebde1`. CC returned source `34c2366e45673afa817a8e770560845ae49658c4` and a complete eight-row proposed report under the initial prompt issued at planning `36e9ff7c463fd4e562bacee418dc454bedc093fd`. Ownership was explicitly released. Review occurred on 2026-12-29. This is a pending verdict, with source and package gates to reproduce after the bounded correction below.

Two concrete gaps require iteration 01. First, examples/ratio.rs prints the standalone cents line with literal `98.95 cents`. The accepted Slice 01 example contract required this numeric display to derive from the full computed value. The worked fragment does derive correctly, but the separate printed line could become stale. Restore formatting from first.value() and its recorded unit. This affects S05–S07 and the packaged consumer that copies the example.

Second, metadata_boundaries_and_order tests valid 1024-byte description and 64-byte unit with multibyte text, then rejects 1026 and 66 bytes. S02 explicitly requires the immediately past boundaries of 1025 and 65 bytes as well. The implementation’s byte-length checks look correct. Add those exact witnesses while preserving the multibyte checks. This is an evidence gap, not a demonstrated constructor defect.

The preserved assignment is `cc-prompt-iteration01.md`. Source repair is limited to the example and exact boundary witnesses, followed by all required clean-candidate checks and a fresh packaged consumer. Existing initial report and development failures remain historical evidence. Acceptance stays pending until the corrected candidate and affected evidence are independently reproduced. CDC has made no implementation changes.

## Iteration 01 final review

CC returned clean corrected source `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235` under `cc-prompt-iteration01.md`, issued at planning `72645baa0a4ec9ddb9ec65020f2c8bc841fefa93`. CDC inspected the complete two-file correction and the iteration-labelled return. The example now formats first.value() and its recorded unit. Exact 1025- and 65-byte witnesses append one ASCII byte to the accepted multibyte boundary specimens. Both initial findings are resolved without changing library behavior. The source commit includes both co-author trailers.

Independently ran every initial gate on the corrected candidate. Format, locked all-target check, Clippy with warnings denied, all-target tests, doctests, ratio example, package list, package build, base-to-head diff check and clean status all exited zero. Tests selected five calculation, six scalar and five substitution integration tests plus two doctests. The computed example printed 98.95 cents, reverse −98.95 and 3 growth doublings, preserving the actual substituted values, raw result, output units and logarithm base. The package listed 16 files, verified the extracted build and matched checked source, tests, example, README, consumer guide and licence bytes.

Executed the entire shell block from docs/packaged-consumer.md through bash from the clean source root. It packaged offline, extracted into `/private/tmp/mathscribe-consumer.65gryj/mathscribe-0.1.0`, created a separate consumer at `/private/tmp/mathscribe-consumer.65gryj/consumer`, generated its lockfile and checked cargo metadata. Metadata selected mathscribe 0.1.0 from the extracted Cargo.toml. The external consumer compiled and ran with --offline --locked and exit zero, including all example assertions and computed output. This is a separate reproduction from CC’s two recorded temporary consumers.

| Row | Status | Reproduced evidence |
|---|---|---|
| S01 | done | owned_named_snapshots plus ownership/getter source inspection preserves exact metadata and Evaluation after owner drops, reuse and failure. |
| S02 | done | metadata_boundaries_and_order covers exact inclusive and immediate-past byte domains, symbol/identifier syntax, controls and constructor error order. |
| S03 | done | identity_and_binding_are_independent keeps same-symbol IDs and expression bindings distinct, with typed zero failure and recovery. |
| S04 | done | escaping_is_applied_to_final_output compares every mapped special character through description and final unit outputs. Shared character-wise escape implementation excludes raw command splicing. No-unit output is checked. |
| S05 | done | flagship_and_growth, retained scalar/substitution tests and corrected example verify raw and rounded values, original trace, errors, units and fixed base. |
| S06 | done | Fresh external package-consumer reproduction and actual extracted dependency identity above. |
| S07 | done | All clean-candidate gates and package byte comparisons, including runnable documentation and preserved dependency/licence boundaries. |
| S08 | done | Eight rows in each attempt are accounted for. Both issued prompts, initial failures, correction findings, inventory, bubble-up and limits remain visible. |

No substantive implementation was written by CDC. The independent review accepts CC’s final local candidate. No unresolved source finding remains. No new supporting artifact was needed. The final source is unmerged and unpublished, and external CI, older MSRV and other platforms were not checked. Optional Cargo URL metadata remains absent. Slice 03 supplies the final planned arc increment, with no silent omission or sequence/scope change. Fresh independent arc composition review remains a separate gate. See cdc-retrospective.md.
