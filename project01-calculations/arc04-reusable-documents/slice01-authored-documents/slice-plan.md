# Slice 01 · Authored documents

**Status · v1.3** · Accepted and closed locally at 6930b66b537b456de801393472a555e2063043e1. Final assignment cc-prompt-iteration02.md, independently accepted after the second refinement. Baseline b872337c2b30d85983cf499832823dffcb99d227 on feature/reusable-documents. Main stays unchanged. [Arc](../arc-plan.md), [ledger](ledger.md).

A Rust host can evaluate the unchanged founding harmonics TOML and an unrelated named dependent document. It controls resolution and obtains owned columns/selections, actual substituted operands, definition and predicate notation and clear errors. Include parse/validate/evaluate APIs, docs and runnable host example now. Generated domains, replay and final package consumer belong to the next slices, without weakening the current source-preservation/ownership boundary.

## Implementation route

Add private document frontend modules behind public Document, DataRequest, DataResolver, DocumentError and owned DocumentEvaluation/column/row/selection types. Parse with pinned toml =0.9.8 with preserve_order (cached locally) and retain exact source plus expression spans. Recommended frontend lowering tokenizes named refs/next into deterministic single-letter slots then uses Expression::parse and its existing arithmetic, group/literal and substitution visitors. Do not implement another arithmetic visitor. Resolve all slot kinds before execution. Shared Comparison test/LaTeX helpers can become pub(crate), as can exact-mean owner for document selections. New orchestration and richer operand origin types are appropriate because parameters/dependencies are not raw fields. Never forge FieldBinding/SourceIdentity for parameters or dependent values.

Use Document::parse(location: impl AsRef<Path>, source: &str) -> Result<Document, DocumentError>. Location is explicit identity metadata, not an instruction to read. Use DataResolver with associated Error implementing std::error::Error + Send + Sync + 'static and resolve(&mut self, request: &DataRequest) -> Result<InputSource, Self::Error>. Request exposes document_location, authored source_reference and document-relative resolved_path. Document::evaluate(&self, resolver: &mut impl DataResolver, overrides: &[(&str,f64)]) returns an owned DocumentEvaluation. Duplicate, unknown, nonfinite overrides reject before resolving data. Overrides replace declared defaults only. Evaluation owns effective parameters, data bytes/identity, parsed spec and outputs so next slice can implement replay without re-resolution. Internal Arc ownership is permitted but public fields remain private.

Expose by-name columns and selections with Option lookups, declaration/evaluation order and dependency identifiers. Expose each numeric row's coordinate, original/ordered positions, value, Evaluation, and typed operand origins. Field origins retain full accepted data identity/path/offset/position/value. Parameter origins retain effective name/value. Derived origins name definition and coordinate and preserve inspectable upstream lineage through the immutable result. Expose selection valid domain, full matching rows, first Option, predicate source/notation and its symbol. No implicit unwrap for absent matches. The original interval selection's selected rows must retain interval values and actual source operands. For direct field comparison, expose both actual MIDI operands. Reductions over explicit matching result values may reuse existing owners. Typed scalar/column/predicate distinctions reject selection-as-number and next(parameter).

Follow all architecture/limits in arc-plan. Stable topo order uses declaration order for independent ties. Before arithmetic validate all referenced input fields across all input rows in deterministic order, retaining field errors even when the final neighbour does not produce an output. Name shadow checks cover actual input paths, including unreferenced parameter or derived names. Cycles fail before resolver invocation. Unknown symbol keys/fields fail contextually; symbols cannot create fields.

## Applied guidance and readiness

CDC inspected manifest, lib, expression, calculation, evaluation, series, selection, aggregation, data, complete original TOML/proposal and relevant tests. Existing slots are single-letter, hence frontend alias lowering. Node arithmetic/log domain and substitution remain in expression.rs. Comparison::test and latex currently private, so narrowly expose shared internal helpers. SourceIdentity and raw OrderedData stay untouched rather than synthesizing augmented JSON for derived definitions. Rust EH-01/EH-04/EH-12/EH-13/EH-14 support contextual named non-exhaustive errors and propagation. API-26/27/28 support owned result structs and useful intermediate access. AP summary discourages panic/default swallowing, public invariant fields, leaked dependency types and unnecessary clones. Software-design Finding shared rules and Boundaries and knowledge support shared numeric owners and host-controlled I/O. Detailed signatures above resolve public lifecycle, failure order and observation points; private modules/helpers are local discretion.

The source-grounded recipe, bounded manifest, deterministic errors, oracles and current source state satisfy author readiness. No unresolved design choice is handed to CC. CC should challenge a mismatch before affected edits. Public type names may improve ergonomically without changing the stated contract, with the difference explained on return.

## Verification

The public tests must load the exact original specimen unchanged, obtain33/32 rows and first17/22, compare every interval with the ideal formula and check exact original expressions and n/f/m/τ/I/n_s/n_r notation. Test forward multi-definition reuse with a diamond, differing source/declaration orders and two successive next-derived narrowing stages. Use a small unrelated nested sensor whose expected values and positions are explicit. Exercise named cycles, scalar/column/predicate misuse, next arity/type, undefined fields, collisions/shadowing, host denial/root escape, unknown TOML keys/schema/wrong types, literal/group preservation, display escaping, duplicate/unknown/nonfinite overrides, arithmetic failure and all exact caps. Compare document numeric results against the accepted typed Rust path on the full fixture, with an independent ideal oracle as well. A98.953 threshold must select18 while a deliberately rounded comparator selects17. Raw values and previous results stay unchanged. Native gates and examples listed in arc-plan run now. Full package consumption is Slice03.

Artifacts none expected. The canonical closing-report.md records intake, actual commands/failures, source files/commit, every row, inventory and all three bubble-up answers. CDC independently reviews and owns planning updates. During assignment CC exclusively owns source/index and this closing report; CDC suspends planning writes. Use escalation for all writes outside writable roots. No remote/main/Arc05 action.

## Assignment history

- 2026-12-29 · cc-prompt.md · Initial implementation, no predecessor. Issued for the complete authored-document increment. Returned at c13edae38725b310e2f4abea17498fb685aadeb6, independently reviewed with S05/S08 corrections pending.

- 2026-12-29 · cc-prompt-iteration01.md · Predecessor cc-prompt.md. First refinement for actual-coordinate intermediate notation and missing-guide applicability review. Returned at d31158c3ce41e40fc537bf421a62bb550f308b48; coordinate correction independently reproduced.

## Version History

- v1.0 · Initial authored-document open set.
- v1.1 · Independent review reproduced the source and native gates, and retained a focused selected-coordinate notation defect plus disclosed intake deviation for correction. Product scope and all eight rows unchanged.

- 2026-12-29 · cc-prompt-iteration02.md · Predecessor cc-prompt-iteration01.md. Second refinement for the guideline review's public sharing-wrapper finding. Returned and independently accepted at 6930b66b537b456de801393472a555e2063043e1.
- v1.2 · Guideline applicability review surfaced API-07 and AP-20. Keep sharing private behind owned row handles, preserving existing Arc03 APIs and current numeric/notation contracts. No new capability or slice.

- v1.3 · Final source independently accepted, eight rows done, retrospective complete and Slice01 bubbled up. No new scope or sequencing change.
