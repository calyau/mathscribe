# Project 01 · Publish a calculation from a single source

**Accepted and closed by Duncan · 30 December 2026.** Sofie (`/root`) assembled this report from the [project plan](project-plan.md), [design](design.md), [ledger](ledger.md) and the integrated Rust package. The original [proposal](../artifacts/mathscribe-proposal.md) supplies the motivating Chapter 65 example. The [independent reproduction](#independent-project-reproduction) addressed the assembly at `41ccd68`.

## Integrated candidate

The task is to let a downstream Rust author change one calculation and trust every published reference to it. The endpoint is a local package and a working demonstration. The GitHub branches after the requested atomic push were main `b5e3a69291c853e399bf307c0e43ce043c6019a0` and planning `21b68a09b7aad82c0e53c05e16a6781bac0c48ba`. The package identifies that exact clean source. The project review follows on local planning.

## Roadmap and evidence

All five revisions are ancestors of main, including its tip. Each arc has three slices. I checked the child ledgers, reports, independent records and retrospectives against the repository. An initial lookup that guessed the first feature branch from the folder name failed. The checks below use the accepted revisions directly.

| Row | Delivered capability | Integrated revision | Arc criteria | Slice criteria |
|---|---|---|---:|---:|
| P01 | [Authored expression, evaluation and substitution](arc01-expressions/closing-report.md) | `4a9875d` | 6 | 23 |
| P02 | [Ordered input, successors and operand lineage](arc02-ordered-data/closing-report.md) | `cab904a` | 7 | 24 |
| P03 | [Selections, empty results and reductions](arc03-selection-aggregation/closing-report.md) | `b872337` | 7 | 22 |
| P04 | [Documents, bounded domains and replay](arc04-reusable-documents/closing-report.md) | `ed25dfd` | 8 | 24 |
| P05 | [Prose, tables, plots, LaTeX and MathML](arc05-publishing/closing-report.md) | `b5e3a69` | 8 | 23 |

## Project demonstration

I ran formatting, locked offline all-target tests and doctests (78 + 6), Clippy and rustdoc with warnings denied on the merged source. I executed the Bash block in [the package recipe](https://github.com/calyau/mathscribe/blob/b5e3a69291c853e399bf307c0e43ce043c6019a0/docs/publishing-consumer.md). A new consumer outside the repository compiled against the extracted crate, checked its resolved path and wrote an offline chapter. Cargo 1.95.0 packaged 63 files. The archive SHA-256 was `405057ca3be3e201f8e1efd1cbb6cf778f6891a25c6eba1c39a801aacf48633d`.

| Row | Project check and outcome |
|---|---|
| P06 | One document supplies 33 input rows and 32 intervals. The first interval below 100 cents spans 17–18 and measures 98.95 cents. The first repeated rounded key is 22–23, F♯6 (MIDI 90). The prose, table, plotted coordinates and actual operands agree. |
| P07 | Editing just 100 to 90 selects 19–20 at 88.80 cents. Replaying the override agrees. Raw series, rule and rounded key remain stable. A 20–24 view preserves the global selection and successor 25. |
| P08 | All 32 intervals agree with the ideal series within 1e-9 cents. The non-musical use and the dependency check passed. |
| P09 | Replay, changed content, provenance, validation errors, empty selections, missing references and escaping passed. |
| P10 | Done. Duncan formally accepted the independently verified result on 30 December 2026. |

The example is a distribution check for a Rust library. The two mdBook plugins, registry publication and broader authoring language are outside Project 01. Cargo reports the absence of optional documentation, homepage and repository metadata. The package demonstration establishes local usability.

## Checks on the delivered chapter

I compared the ten original project IDs, criteria, verification instructions, significance and origin fields at planning `a140652` with the current ledger. They match. The 36 arc rows and 116 slice rows have recorded evidence across 15 slices. The checks below address the additional question of what a reader actually receives.

- **Distribution.** I compared the full archive member set against all 61 tracked source files, accounted for Cargo’s normalised manifest and VCS file, and compared the packaged originals with Git. All 84 tests passed again inside the extracted crate and all ten packaged examples ran. The external consumer and the archive’s own example produced byte-identical HTML after substituting the different fixture locations and their five one-to-one run IDs. The document and input digests stayed unchanged.
- **Numerical reproduction.** From the original C2 JSON I recomputed each interval as `1200 * log2(f[n+1] / f[n])` in Python and compared all 32 with `1200 * log2((n+1) / n)`. The maximum difference was about 3.70 × 10⁻¹³ cents, within the 10⁻⁹ limit. The first two crossings were 98.95459223036794 and 88.8006977325325 cents. Equal MIDI neighbours begin at 22, 25, 28 and 30. These are two distinct questions about the source data. Neither establishes a hearing limit.
- **Output.** I parsed the resulting HTML as XML. I checked all 33 coordinates, frequencies and MIDI numbers, all 32 interval cells, and the explicit absence of a successor at 33. For 14–24, projecting the independent results into the two declared chart scales reproduced both polylines, all 22 dots, both threshold lines and all three markers at the emitted precision. The threshold markers are at (264, 132.30) and (388, 154.64). The repeated key is at (574, 322.14).
- **Discriminating cases.** At 98.953 cents a two-place comparison would select 17. The raw comparison selects 18. The packaged example tests display settings 0, 2 and 15. In `tests/document_composition.rs`, changing the frequency at partial 18 changes exactly the intervals at 17 and 18. Permuting the records changes identity without changing the ordered interval values. The tests and example distinguish a valid empty selection from a requested reference to that missing result.

## Independent project reproduction

A fresh context (`/root/project_reproduction`) reproduced the project evidence from main `b5e3a69` and the assembled close at planning `41ccd683eebd42e77462831cd158bad02d65f539`. Sofie records its returned observations here. The context had no implementation or assembly role. It used a clean local clone without hardlinks, a fresh extracted package, an external build of the unmodified consumer recipe and a separate public-API probe. I inspected the returned probe and reconciled these observations with the source, published output and ledger. The independent review covered the substantive product and assembly. The planning updates and retrospective that follow are my responsibility.

| Scope | Independent observations | Disposition |
|---|---|---|
| Child work | Verified integrated ancestry, all 15 slice revisions and 20 sets of closing, review and retrospective records. Found 36 arc and 116 slice criteria done. | Reconciled |
| Package | Reproduced the archive hash, member mapping, exact VCS identity, native checks, 78 integration tests and six doctests on both clone and package, and all ten extracted examples. | Reconciled |
| Published result | The external build resolved the extracted crate. An independent JSON binary64 oracle matched 297 numeric leaves through direct references, tables and series for each of the three runs. Six tables and 17 MathML expressions were present. The reviewer matched prose, operands, coordinates, 22 dots and three markers to the supplied data. | Reconciled |
| Change and replay | All 32 interval bit patterns, both equation encodings and the repeated key survived the threshold edit. Each clipped view retained its offscreen match (17, 19, 19) and source 25 for row 24. The edited document and override agree on the result while preserving different histories. | Reconciled |
| Independent reuse | The example checked 128 generated intervals. The independent maximum error over the 32 physical pairs matched the value above. The unrelated rates changed from 1 and 2/3 to 2 and 4/3. The slow selection moved from sample 2 to empty. The resolved graph contained 38 packages including the consumer, whose sole direct dependency was the extracted Mathscribe. No mdBook, Plotters or music dependency was present. | Reconciled |
| Input identity | Holding location and labels fixed, replacing the frequency at 17 with 1100 Hz changed only intervals 16 and 17 and moved the first match to 16. The input digest and run changed while the TOML digest stayed fixed. A trailing space alone changed the input identity with identical numbers. Four captured replays preserved their respective run IDs and all interval bits. | Reproduced |
| Failures | Missing frequency at 17, duplicate 16 and zero frequency at 17 gave a missing field, a duplicate coordinate and an interval 16 logarithm error. Threshold zero gave an empty selection and a typed missing-reference error. Unknown names, unavailable interval 33, hostile labels across HTML, LaTeX and MathML, and invalid XML text were exercised. | Reproduced |

The reviewer reported no discrepancy against the project definition of done and released its temporary outputs. Temporary paths are dispensable. To repeat the demonstration, check out the integrated revision, follow the package recipe above, and run `cargo test --offline --locked --all-targets` and `cargo test --offline --locked --doc` with the cached dependencies. The input modifications above describe the separate reviewer checks. The public examples and tests in the crate supply the permanent reproduction materials.

## Findings and acceptance

All original capabilities are accounted for. The five arc reports preserve their corrections. Earlier issues with a literal display value, worked indices, row representation, reader wording, layout and unit spacing were repaired before integration. The [project retrospective](cdc-retrospective.md) records the historical reporting, trailer and intake gaps. There is no remaining product finding requiring a remediation arc.

| Remaining decision or limit | Owner and point to revisit |
|---|---|
| Optional Cargo URL metadata | Crate maintainer during release preparation, before choosing registry publication. The warning did not prevent independent use of the archive. |
| Compatibility beyond this host | Maintainer before claiming additional toolchain or platform support. Current runs used Rust and Cargo 1.95.0 on Apple Silicon macOS. No remote CI claim. |
| Target publication formats | Publisher maintainers when integrating the readers. This review inspected emitted HTML, SVG, MathML and LaTeX. The [Arc 05 native checks](arc05-publishing/cdc-verification.md) cover WebKit on the same source. Other browsers, a TeX engine and accessibility conformance remain unverified. |

### Operator decision

On 30 December 2026 Duncan McGreggor confirmed in this conversation, “I formally accept Mathscribe Project 01!” This decision applies to main `b5e3a69291c853e399bf307c0e43ce043c6019a0` after independent reproduction and the findings review at planning `2f8c7ff`. It completes P10. All ten criteria are done and Project 01 is closed.

Duncan authorised the planning push and preparation for the first release. Tagging and publication remain separate decisions.
