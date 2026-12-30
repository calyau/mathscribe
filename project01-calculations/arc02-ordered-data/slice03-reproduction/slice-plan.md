# Slice 03 · Reproducible complete chapter calculation

**Accepted locally · v1.1** · [Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

## Delivery and baseline

From accepted 3148aae6abe13e5f5b764daf9800e3f3e0c48c5f on feature/ordered-data, make the complete data-backed calculation executable and reproducible from the extracted local package. Deliver all 33 raw/current rows, all 32 intervals, the actual coordinate-17 worked trace, complete provenance under reordering/content/version changes and the unrelated measurement through the same API. The established library behavior is already accepted. This increment adds a shipped example, integration witnesses and a complete external consumer procedure. It introduces no new library API, selector, aggregation, author-style parser, TOML, chart, generated-domain feature or remote action.

## Shipped executable example

Add examples/harmonics.rs using only mathscribe and Rust std. Load the exact shipped tests/fixtures/chapter65-c2.json with include_bytes!, explicit source/version/schema labels and declared step one. Construct one named current-frequency SeriesCalculation and one named current/next interval SeriesCalculation through the accepted APIs. Reuse the same OrderedData. The current calculation uses scalar a with current a mapped to frequency_hz. The interval calculation uses 1200 * log2(b / a), current a and next b mapped to frequency_hz, and unit cents.

Assert 33 raw rows, 33 current results and 32 intervals. Compare every interval at n=1..32 to the independent ideal 1200*log2((n+1)/n) within 1e-9. Print every raw/current row and every interval in coordinate order with computed coordinate, value and original source position. Include nested midi.number from the same raw row. Show each pair’s two operand coordinates/original positions, and print full binding-aware worked LaTeX for the explicitly chosen coordinate 17. This fixed demonstration coordinate is not a predicate or first-match selector. Assert its raw 98.95459223036794 within 1e-9, worked 98.95 cents, origins 17/18, retained row 33 and justified indexed base. Display source identity/version/schema/digest and software version from actual getters. Every displayed data value and unit derives from the computed row/metadata. Independent expected constants in assertions are fixture oracles, never printed substitutes.

Preserve examples/ordered.rs as the unrelated measurement using the same API and examples/ratio.rs as the scalar increment. No edits to either are expected. The harmonic example is a domain consumer. Keep music-specific constants and meanings outside the library and dependency graph.

## Complete integration and provenance witnesses

Add tests/chapter65.rs, reusing the accepted APIs and immutable fixture/witnesses. Cover the complete populations without sampling.

1. Load all 33 rows, verify full raw payloads and every one of 297 numeric-cell bit witnesses, derive 33 current values and 32 intervals, and reconcile every ideal value, coordinate, current/next field, actual operand bits, source identity and both positions. Check raw/current terminal coordinate 33 and pair 17’s complete worked result and old alias-based scalar trace.
2. Permute the complete source array deterministically, for example rotate then reverse. Derive expected coordinate-to-original-position mapping from the newly supplied raw array before production ingestion. Keep source ID/version/schema labels unchanged. Reuse the same current and pair SeriesCalculation instances on original and permuted data. All numeric outputs and coordinate order remain bit-identical, while every original index follows the actual new array and the content digest changes. Every one of 64 pair origins, all 33 current origins and all 297 numeric fields must reconcile. Complete raw row payloads remain equivalent to their original coordinate’s payload. Old snapshots retain their original source identity, positions and renderings after new evaluations and owner drops.
3. Change only frequency_hz at coordinate 18 by a finite 1 percent and keep coordinates and all other fields unchanged. Reuse the same calculations. Exactly one of 33 current values and exactly anchors 17 and 18 of 32 intervals change. Compute the two new expected ratios independently and compare within 1e-9. The remaining 30 intervals stay bit-identical. All fresh origins use the new full-source digest, even when their operand value is unchanged. Original results and definitions remain stable. This distinguishes input-version identity from which numeric dependencies changed.
4. Change only the explicit version label on identical bytes and, separately, only JSON whitespace with unchanged labels. Label change preserves digest but changes full identity, while whitespace changes digest. Values, coordinates and source positions stay unchanged in both cases, and old snapshots retain old identities. Confirm raw bytes are never rewritten by an evaluation.
5. After a successful run, evaluate a source with a required terminal field missing and another with invalid logarithm arithmetic. The complete operation returns typed error with the actual field/anchor/source/calculation context and no partial result. Earlier successful results remain usable. Existing complete boundary/domain/failure suites remain the preserved witnesses rather than being duplicated wholesale.

The existing static bits were independently generated from original JSON through Python json/struct and must remain unchanged. New test expectations derive from the original supplied data or direct mathematical oracle, not from the production binding/lineage code. No source/test result is accepted by parsing TeX.

## Actual extracted-package consumer

Add docs/ordered-consumer.md with one complete executable shell block from the clean source root. Package with --locked, create a fresh external temporary directory and canonicalize paths, reject a source-ancestry collision, and extract the .crate there. Create a separate Cargo consumer whose only runtime dependency is mathscribe at the extracted path. Copy the harmonic example from the extracted package to consumer/src/main.rs, copy its required fixture files from the extracted package to the consumer’s matching tests/fixtures path, and copy the shipped ordered measurement to a second consumer binary. Do not compile against the source checkout or planning tree.

Generate the consumer’s own lockfile offline. Inspect cargo metadata and assert exactly one mathscribe 0.1.0 package at the expected extracted manifest path, with no sibling workspace dependency. Run both harmonic and measurement binaries with --offline --locked, retaining all their assertions. Document expected counts, actual operand provenance, coordinate-17 display, measurement ratios and the meaning of the input/digest/version checks. Execute the complete block unchanged and record real consumer/package paths, metadata identity, command exits and observed output population. The crate needs no registry publication or publisher plugins. Preserve the earlier scalar packaged-consumer guide unchanged and link the new procedure from README alongside the earlier examples.

## Source scope, guidance and readiness

Allowed source files are new examples/harmonics.rs, new tests/chapter65.rs, new docs/ordered-consumer.md and README.md. No library module, old test, fixture, dependency, lockfile, licence, ignore rule, earlier example or earlier consumer-guide edit is expected or authorized by this assignment. If a real implementation defect blocks the consumer, stop affected work and return evidence for a preserved corrective assignment. Do not hide a library repair inside this integration increment.

CDC inspected the actual accepted library, all series tests, examples and helper ownership before authoring. SeriesCalculation and OrderedData already expose the full typed boundary needed by this example and consumer. Rust API-02 and OB-05/OB-07 ownership guidance supports immutable reuse/drop witnesses, API-23/EH-01 typed errors supports complete-run failure proof, and the package validation guide requires the actual extracted dependency. Names as promises and Units and valid models require numeric displays to derive from their value owner, positions to stay distinct and full source identity to be checked separately from unchanged values. The exact mutation, permutation, oracle, denominators and consumer destination above settle implementation and verification. No new public decision remains open. No separate supporting artifacts are expected. If a named unmet evidence need appears, use this slice artifacts/ home and record why.

## Assignment history

- Initial cc-prompt.md · 2026-12-29 · accepted, based on 3148aae6abe13e5f5b764daf9800e3f3e0c48c5f. CC owns source/index and this slice closing-report.md until explicit return, while CDC suspends planning writes. Current assignment cc-prompt.md is accepted, with no pending CC work.

## Closure

All eight rows accepted at `cab904a18712722c625e549c5a0cb4f52385b996` after independent full gate, source and external-consumer reproduction. No correction or capability change was required. See cdc-verification.md and cdc-retrospective.md. Fresh arc composition remains a separate gate.
