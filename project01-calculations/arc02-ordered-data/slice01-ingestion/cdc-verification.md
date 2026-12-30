# Slice 01 independent verification

CDC /root/cdc accepts all eight ingestion rows at clean source `a438b8fe9b57ef03381adeaaaeab05c99aa558eb` on feature/ordered-data. The actual source ID is derived from Git, including the ab segment missing from a redundant primary CC report transcription. Initial implementation assignment was issued at cef1e5351275727a34f25c9663e108ddbe4f3123. Corrected report assignment is cc-prompt-iteration02.md at ec5dc20f1eed50afd76813253b0bde44d9ea46a3. The exact issuing revision is also recorded by CC’s current report. Review was on 2026-12-29 after explicit mutation ownership return.

## Source and complete-data inspection

Read the complete two new modules, all new public tests, example, manifest/lockfile and additive root/README changes. Checked preserved scalar modules, old tests, ratio example, licence and ignore rules against 4a9875d. Private raw JSON tokens retain signed integer zero and producer decimal text. The bounded scan handles quoted/escaped brackets before recursive conversion. RawValue validates complete JSON, and every object is converted through duplicate-aware entries. Literal dotted prefixes are checked before descent. Coordinates are validated before stable sorting, duplicates before declared-step checks, and checked addition only on actual pairs. Integer conversion uses range containment without an abs overflow. Rows own immutable shared source identity and their original positions/payloads.

Independently compared the source fixture bytes to the founding input and its digest b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5. Recomputed the complete Python standard-json/struct projection from the original input and compared every tuple with the committed witness. All 297 numeric cells across all 33 rows and all nine paths agree. Nonnumeric leaves and metadata outside series are the stated exclusions. The actual Rust test then checks each numeric field’s bits against that independent fixture, with nine observations per row.

## Reproduced gates and row walk

Independently ran all eleven assigned commands on the clean candidate. Format, locked all-target check, Clippy with warnings denied, all-target tests, doctests, ratio example, ordered example, package list, package build, whitespace diff and status all exited zero. Selected population was 23 public integration tests, including seven ordered-data tests and all 16 prior tests, plus three doctests. The ordered example prints ascending coordinates 1,2,3 with original positions 1,2,0 and computed 2.5,4.5,6.5. The ratio example retains original scalar outputs and metadata. Packaging listed 22 files and verified the extracted crate. Compared every source-corresponding package file byte-for-byte, mapping Cargo.toml to Cargo.toml.orig. Pinned dependencies and features match the plan. Optional Cargo URL metadata remains absent.

| Row | Status | Independently reproduced evidence |
|---|---|---|
| S01 | done | source_identity_and_ownership, known SHA-256, owned bytes, labels and changed content/version identity. |
| S02 | done | nested_rows_and_original_positions, complete payload preservation and root/empty/singleton domains. |
| S03 | done | Complete independent 297-cell witness regeneration and all_producer_bits plus numeric_edges, including signed integer/decimal zero. |
| S04 | done | coordinate_and_step_safety and direct checked-add/duplicate-order source inspection. |
| S05 | done | duplicate_and_ambiguous_members, private-number forgery rejection, location-aware numeric errors and readable context. |
| S06 | done | exact_resource_limits and shared validation source cover exact UTF-8 metadata, bytes, nested containers, rows and path limits. |
| S07 | done | Full native gate replay, two examples, three doctests and complete package byte comparison. |
| S08 | done | Eight initial rows retained, complete query/intake/return and explicit report identity reconciliation. |

## Provenance correction and bubble-up

CC’s primary report/update omitted ab from the full hash. Its original bubble-up had the correct Git hash. CDC initially reversed the diagnosis while copying the shortened update hash into iteration01. CC compared the report strings programmatically to Git and returned ownership before any edit. The superseding iteration02 preserved that history and corrected the authoritative identity in an appended report section. No source, data, dependency or test changed. The independently run gates therefore retain their exact candidate applicability. This is a resolved reporting finding and a recorded CDC error, with no implemented repair by the reviewer.

The slice delivers immutable bounded ingestion and all 33 bit-faithful raw rows for the planned series increment. No source capability is omitted. Private raw-token retention is a justified contract-preserving implementation choice that additionally preserves written integer zero sign. No arc scope or sequence change is needed. No separate supporting artifact was needed. Main integration and publication remain unperformed. Independent source evidence is limited to local Rust/Cargo 1.95 and this platform. See cdc-retrospective.md for the distinct process analysis.
