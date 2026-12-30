# Arc 02 · Ordered data and provenance

**Active · v1.2 · Autonomous Mode through local arc closure** · [Project](../project-plan.md) · [Design](../design.md) · [Ledger](ledger.md)

A Rust author loads immutable supplied JSON bytes, addresses named nested numeric fields, obtains a checked coordinate order and derives a complete ordered series with explicit current/successor lineage. Preserve all 33 chapter rows and produce all 32 adjacent intervals. The same API works outside music. No book, chart, registry or filesystem resolver is required by the library.

## Authority and baseline

Use project-plan.md Arc 02 execution authorization. Source is feature/ordered-data at accepted `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235`, created by CDC from the clean pushed feature/scalar-expression branch. Planning was clean at pushed `c09d33acfdf833936ba897372bf8136a61961f5c`. CDC `/root/cdc` is selected as gpt-6.1-sol high and CC `/root/cdc/cc` as gpt-6-luna high. Source and planning ownership handoffs and all independent gates remain binding. Endpoint is this local arc. No further remote mutation, integration, release or Arc 03 work.

## Slices and useful increments

1. [Load, validate and order supplied JSON](slice01-ingestion/slice-plan.md). Own explicit source identity and byte digest, preserve JSON numbers, resolve nested paths, reject ambiguous data and invalid coordinates, check sorting/steps and expose immutable rows with original positions. Ship the complete 33-row fixture and independent bit witnesses for all 297 numeric row cells. A caller can already read ordered numeric fields and their origins.
2. **Bind current and next fields to calculations.** From the accepted ingestion revision, wrap the accepted ScalarCalculation in a typed SeriesCalculation with current/next field bindings. Reuse its one numeric tree and snapshot/rounding owners. Return ordered immutable row results with every operand’s field, value, coordinate, original index and full source identity. Validate required columns over the whole supplied input and fail the complete evaluation on invalid required arithmetic. A next binding narrows the output domain by one while all raw rows stay intact. Symbolic notation distinguishes validated n+1 from an irregular successor.
3. **Reproduce the complete chapter series outside source.** From the accepted series API, ship a documented end-to-end harmonic example and unrelated measurement, all-row/full-interval oracle checks, reordering and source-revision witnesses, and an actual external consumer of the extracted local package. Reconcile all 33 raw rows, 32 intervals, 297 bit-exact numeric cells, pair 17’s worked value and lineage, terminal row handling and source changes. This is a useful reproducible data-backed calculation, with selectors and document features still reserved for later arcs.

## Architecture and preserved contracts

The accepted scalar grammar, public APIs, errors, metadata escaping, fixed precision, owned snapshots and examples remain valid. Use typed field bindings rather than extending Expression::parse. Parent CDC confirmed this choice. Record the Arc 04 mapping from next(frequency_hz) to the same typed next binding in the project design and roadmap. Field paths use deterministic object descent, never lossy flattening. Presentation labels never bind values. Reuse the existing scalar evaluator and worked record for each ordered result.

Inputs are bounded immutable bytes supplied by the caller. The library performs no I/O, network, callbacks or shared mutable registry. Source/version/schema labels plus the exact-byte SHA-256 digest distinguish input versions. Preserve original positions before sorting and carry them through every result. Coordinate tokens are exact checked integers. Required numeric cells cannot be null, strings, booleans, nonfinite or silently inexact integer conversions. Decimal binary64 conversion must preserve producer round-trip values, including the full nested chapter fixture.

Sort unique coordinates ascending before deriving neighbours. Validate positive declared step and checked addition on each actual adjacent pair, rejecting gaps and overflow. An undeclared step allows irregular successors. Unit-step mathematical notation needs a declared validated step of one with an actual pair domain. Final rows have no successor. A required operation failure aborts the whole evaluation with source, field where applicable, original index and coordinate where known. No partial success, sentinel zero or row skipping.

## Integration and independent checks

Each slice owns public docs, executable examples, diagnostic and boundary tests, clean native gates and package construction. Use all prior tests as preservation witnesses. Initial byte/nesting/row/path/coordinate limits and numeric policy are defined in Slice 01 before implementation. The fixture originates from the planning artifact and must be copied byte-for-byte into deliverable tests/fixtures, with no planning path dependency. Bit witnesses are independently generated from the complete supplied JSON using Python’s standard binary64 conversion and consumed by Rust tests. The full ideal interval oracle uses 1200*log2((n+1)/n) for n 1 through 32 independently of the provided frequency column.

At slice close compare every row, preserve correction history, write CDC independent verification and retrospective and bubble discoveries into this arc before detailing its next slice. At arc close obtain a fresh no-history gpt-6.1-sol high composition reviewer. It must inspect actual source and all child contracts, reproduce the complete fixture/oracle and external package consumer, reconcile every finding and all arc rows, then release its record for CDC’s final closure and project bubble-up. Main integration remains Duncan’s decision.

## Current execution

Slice 01 is accepted at `a438b8fe9b57ef03381adeaaaeab05c99aa558eb`. All eight rows passed independent review, with report-only provenance reconciliation. Slice 02 is accepted at `3148aae6abe13e5f5b764daf9800e3f3e0c48c5f`, with all eight rows done. Current assignment is slice03-reproduction/cc-prompt.md at its issuing planning commit. CDC created feature/ordered-data before dispatch. CC receives exclusive source/index ownership and only the slice closing report, with CDC planning mutations paused until explicit return. The accepted ordered ingestion surface is the source baseline for the series increment. No separate supporting artifacts are expected. Any concrete unmet evidence need uses the owning slice’s artifacts/ and is recorded.

## Version History

- v1.0 · 2026-12-29 · Detailed the authorized ordered-data arc into immutable ingestion, checked series and real complete-fixture/package composition, preserving scalar semantics and the later author-style frontend path.

- v1.1 · 2026-12-29 · Slice 01 accepted with all 33 raw rows and 297 bit-exact cells. Corrected reporting identity against Git with no source repair. Open the checked-series increment with unchanged scope and sequence.

- v1.2 · 2026-12-29 · Checked series accepted with full provenance, justified n+1/successor notation and all 32 ideal intervals. Open the planned complete fixture/distribution increment with no source or scope correction.
