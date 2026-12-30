# Arc 03 · Selection and aggregation

**Active · v1.2** · [Project](../project-plan.md) · [Design](../design.md) · [Ledger](ledger.md)

A Rust author compares unrounded results or bound operands, filters their complete valid ordered domain, obtains the first match or an explicit empty outcome and reduces explicitly selected values. Every selected row retains its actual operands and source positions. Mathematical output states the actual predicate, domain and operation, with no minimum asserted for an empty set. The complete C2 fixture demonstrates the two original piano questions through the public API and an extracted local package.

## Authority and prerequisites

Project-plan.md Arc 03 execution authorization governs. Source feature/selection-aggregation starts from clean accepted main `cab904a18712722c625e549c5a0cb4f52385b996`, planning from clean `ef745775177ec12c342fbe41f960a82245b64ffe`. CDC /root/cdc03 uses explicitly selected OpenAI gpt-6.1-sol high; CC is separately dispatched OpenAI gpt-6-luna high. A fresh no-history gpt-6.1-sol high context gates arc composition. Source and planning ownership are sequenced as in the project authorization. Local closure is the endpoint. External actions and Arc 04 remain held.

## Usable slices

1. [Select values and retain their meaning](slice01-selection/slice-plan.md). Add typed comparisons over a result, bound operand alias or finite constant, immutable filters and first-match access, complete selected rows and truthful selection notation. Own public documentation and discriminating ordering, precision, empty, irregular and alias-validation tests.
2. **Reduce explicitly selected finite values.** Add count, minimum, maximum and numerically responsible arithmetic mean with operation descriptions. Count is zero on empty; the other reductions return explicit absence. Extrema retain the first coordinate on equal numeric values and expose value separately from row identity. Test negative values, duplicates, extreme magnitudes, cancellation and empty/singleton domains.
3. **Answer both piano questions from the package.** Ship a runnable selection example and separate consumer procedure. From actual complete C2 bytes, strict 100→90 changes first interval anchors 17→19 with upper operands 18→20 and displayed 98.95→88.80; first equal adjacent MIDI keys remains 22/23, MIDI 90, supplied F♯6. Keep raw series/definition and earlier snapshots intact, selection before any viewport or rounding, complete original lineage under permutation, and unrelated-domain use. No hardcoded published results.

Each slice fits a bounded implementation/review context and owns examples, errors, native and local package checks for its increment. Detail only the next usable slice after independent acceptance. No document frontend, predicate parser, generated domain, MathML, chart/book integration, callbacks or general algebra is added. Arc 04 will map author predicates to these typed meanings.

## Design decisions

Binding: operate over the accepted immutable SeriesEvaluation and existing complete-domain validation. A typed Predicate combines two PredicateValue operands and a Comparison. PredicateValue distinguishes the derived result, an existing scalar operand alias and a finite constant. Filter returns an owned SelectionEvaluation snapshot containing selected cloned SeriesRows plus input/calculation/domain/predicate metadata. Clone derives on existing owned evaluation records are additive and intentional. SelectionEvaluation::first returns Option<&SeriesRow>; absence is normal and typed. SeriesEvaluation::first_match may return an owned Option<SeriesRow> convenience, but is optional because filter(...).first() already exposes the operation.

Binding: validate predicate aliases against bindings before walking rows, including an empty domain. Do not silently interpret a display label as a binding. No tolerance-based equality. IEEE finite numeric comparison treats signed zeros as equal. Preserve distinct rows and multiplicity even when values coincide. A filter preserves ascending validated coordinate order; presentation copies cannot change the original full-domain query. Expose full selected rows so callers never scrape TeX for operands or coordinates.

Binding: predicate mathematics uses the actual result identifier or actual bound field and validated current/next index. Retain unit-step/successor policy from Arc 02. The selection carries its exact applicable coordinate domain D and selected coordinates. A nonempty first can be written min{n in D | predicate} because coordinate order is established. An empty selection must state no match and cannot show a bare min of the empty set. Filters select indices/rows, not a deduplicated mathematical set of numeric values. Aggregates operate on the selected values with multiplicity and distinguish argmin/argmax witnesses from min/max values. Finite constants render accurately as mathematical numeric literals, grouping negative values; no authored raw TeX is accepted.

Recommendation: isolate selection.rs and aggregation.rs behind root exports; reuse existing row snapshots, safe text rendering and field-label owner rather than create another evaluator. The original v1.0 recommendation was max-magnitude scaling with compensated accumulation. Before Slice 02, the witness [MAX,1e-100,-MAX] showed that scaling can discard a representable residual. Superseding that implementation recommendation, use a bounded exact signed binary accumulator, divide exactly by count and round once to nearest binary64 with ties to even. Slice 02 details the private recipe and independent rational witnesses; the numerically responsible mean capability is unchanged.

## Verification and closure

All existing tests and examples remain preservation gates. Each slice runs fmt, check, all-target tests, doctests, Clippy with warnings denied, rustdoc and local package construction. Final composition runs actual extracted-package use, complete data/provenance tests and both piano questions with strict thresholds. Review all current/operand metadata, signed-zero ties, empty/singleton, irregular coordinate and reordering cases. Source contains all deliverables; planning holds canonical evidence. Artifacts: none expected; a concrete unmet supporting need uses the owning slice artifacts/ and is explained there. No routine per-command archives.

At every close, account for all rows, inventory and three bubble-up answers, write independent cdc-verification.md and CDC retrospective, and decide whether this plan needs amendment. At arc end a fresh reviewer independently reconciles actual source/package, all child rows, every arc criterion, finding and project bubble-up. CDC then completes retrospective and P03/status follow-through without starting Arc 04.

## Current execution

Slice 01 is independently accepted at a0aaeac0ee45e8a5d82d0c1fd9f6a55254120229. All seven child rows are done. Slice 02 is independently accepted at ab606a48c3baf0bf58fdc98bc505c249e0dc2966 with seven rows done. Slice 03 is prepared next. CDC holds both worktrees until its direct handoff; no open design decision blocks it.

## Version History

- v1.0 · 2026-12-29 · Detailed authorized Arc 03 into typed selection, explicit reductions and the actual two-question/package demonstration, preserving the earlier plans and later frontends.

- v1.1 · 2026-12-29 · Slice 01 accepted with all seven rows and no source repair. Corrected the provisional mean recipe before Slice 02 after the representable-residual witness; scope and sequence unchanged.

- v1.2 · 2026-12-29 · Slice 02 accepted after full gates and separate exact-rational consumer; selected reductions compose without source repair. Open the planned full C2/package demonstration with unchanged scope.
