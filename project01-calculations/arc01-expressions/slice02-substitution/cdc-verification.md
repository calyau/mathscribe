# Slice 02 independent verification

CDC `/root/cdc` independently reviewed CC `/root/cdc/cc` at clean source `bf4c242eac24262b9479f03ff71e916b725ebde1` on `feature/scalar-expression`, based on accepted `afdc30918bc0663fb7a772db1b2ec649fa4e8cb5`. Assignment `cc-prompt.md` was issued at planning `60ef8699313404d601ef2b2c9936f8dfd00febfc`. Review occurred on 2026-12-29 after CC explicitly released mutation ownership.

## Inspection and reproduced checks

Read all six changed files completely and checked the unchanged scalar tests, manifest, lockfile and protected licence/ignore status against the prior baseline. Inspected binding preparation, the shared numeric visitor, the shared symbolic/substitution renderer, owned snapshot fields and precision formatting. A successful numeric traversal establishes that every variable in the subsequent substitution traversal has a finite binding. Rendering uses that same immutable map. Snapshot construction copies every input name and value in order. No record borrows the expression or caller. Fixed formatting does not rescale the numeric value.

Independently ran all ten assigned commands. Format, locked all-target check, Clippy with warnings denied, all-target tests, doctest, ratio example, package list, clean package build, base-to-head whitespace check and clean branch status all exited zero. Selected tests were six scalar plus five substitution integration tests and one doctest. Example output showed the exact actual operands, 98.95 cents, reversed −98.95 and 3 doublings. Package contained 13 files and verified the extracted build. Compared packaged source, both integration tests, example, README and LICENSE byte-for-byte to source. Rust/Cargo 1.95.0 was used.

## Row walk

| Row | Status | Reproduced evidence |
|---|---|---|
| S01 | done | snapshot_owns_every_input checks caller mutation and drop, expression drop, reuse and failure, old bindings/order/source/result/renderings and Debug. |
| S02 | done | flagship_and_reversed_records checks exact stages and independent signed results. |
| S03 | done | groups_and_signed_operands checks nested divisions, 2.00, negative multiplication/subtraction and signed zero. |
| S04 | done | precision_and_binary64_rounding checks each precision boundary, ties, signed rounded zero, MAX and smallest subnormal without loss of raw bits. |
| S05 | done | evaluation_parity_and_recovery and all retained scalar tests preserve numeric failure order and recovery. |
| S06 | done | Full gate replay, example, documented policy and package-byte checks above. |
| S07 | done | Seven opening rows equal seven return rows. Complete intake, failed development attempts, artifact inventory and three-part bubble-up are present. |

## Findings and bubble-up

No blocking issue found. CC recorded a malformed lifetime signature and an intermediate unclosed delimiter during development. The committed function is a valid borrowed slice signature and all final checks pass. No review repair was needed. The complete first closing return follows the preceding retrospective recommendation. No separate supporting artifact exists or is needed.

The delivered snapshot and substitution surface is the baseline for the planned named calculation increment. No capability, sequencing or scope amendment is needed. The local candidate remains unmerged and unpublished. All seven rows are accepted with reproduced evidence. Package metadata warning about optional documentation/homepage/repository fields remains informational. No remote CI, earlier MSRV or external integration was checked. See `cdc-retrospective.md` for process observations, which do not replace this verdict.
