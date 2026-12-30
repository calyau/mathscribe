# Slice 01 · Load and order immutable JSON

**Accepted locally · v1.1** · [Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

## Delivery and source

Starting from clean accepted `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235` on feature/ordered-data, a caller can load supplied bounded JSON bytes, sort exact unique coordinates and read nested numeric fields with immutable source identity and original row positions. Preserve every accepted scalar contract, module and example. This increment does not evaluate series, parse next syntax, select rows, read files, validate a global document schema or publish packages. Deliver a local reviewed source candidate.

## Binding public surface

Export these Debug types with private fields. SourceIdentity additionally implements Clone, Eq and PartialEq, and InputSource implements Clone. The signatures are interface sketches.

```rust
impl InputSource {
    pub fn new(id: &str, version: &str, schema: &str, bytes: &[u8]) -> Result<Self, DataError>;
    pub fn identity(&self) -> &SourceIdentity;
    pub fn bytes(&self) -> &[u8];
}
impl SourceIdentity {
    pub fn id(&self) -> &str;
    pub fn version(&self) -> &str;
    pub fn schema(&self) -> &str;
    pub fn sha256(&self) -> &str;
}
impl OrderedData {
    pub fn from_json(source: InputSource, records: &str, coordinate: &str,
                     step: Option<i64>) -> Result<Self, DataError>;
    pub fn source(&self) -> &SourceIdentity;
    pub fn records_path(&self) -> &str;
    pub fn coordinate_path(&self) -> &str;
    pub fn declared_step(&self) -> Option<i64>;
    pub fn has_unit_step(&self) -> bool;
    pub fn rows(&self) -> &[OrderedRow];
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
impl OrderedRow {
    pub fn source(&self) -> &SourceIdentity;
    pub fn coordinate(&self) -> i64;
    pub fn original_index(&self) -> usize;
    pub fn raw_json(&self) -> &str;
    pub fn number(&self, field: &str) -> Result<f64, DataError>;
}
impl DataError {
    pub fn kind(&self) -> &DataErrorKind;
    pub fn source_id(&self) -> Option<&str>;
    pub fn field(&self) -> Option<&str>;
    pub fn original_index(&self) -> Option<usize>;
    pub fn coordinate(&self) -> Option<i64>;
}
```

DataError is a named std::error::Error with Display and Debug. DataErrorKind is a non-exhaustive Debug/PartialEq enum with unit variants LimitExceeded, InvalidJson, InvalidPath, MissingField, NullField, AmbiguousPath, WrongType, InvalidCoordinate, DuplicateCoordinate, InvalidStep, StepOverflow, NonFinite, InexactInteger and UnrepresentableNumber, plus InvalidMetadata(String), DuplicateMember(String) and StepMismatch { expected: i64, actual: i64 }. Metadata variant carries id, version or schema. DuplicateMember carries the duplicate member’s qualified JSON location. Context getters are optional only when unavailable before parsing or validating that location. Known source ID and field always accompany field errors. A row numeric error has both original index and coordinate. Coordinate-validation errors include original index and coordinate field, with coordinate absent until trustworthy. Display names the kind and every known context in readable text. No serde or parser type escapes the public API.

## Immutable identity, limits and order

InputSource validates id, version and schema in that order as 1–256 UTF-8 bytes without Unicode control characters, then checks bytes at most 1,048,576 inclusive before copying and hashing. Empty bytes can be owned but fail JSON ingestion. SHA-256 is lower-case 64 hex digits over exact bytes, computed with the established library. Identity includes all three labels and digest. Caller mutation/drop cannot change the source or data. The schema label is explicit host identity metadata, without silently interpreting a schema registry or the fixture metadata object.

JSON permits at most 64 nested object/array containers, counted from one for a root container while ignoring brackets inside escaped strings. Check this before recursive conversion. The records array permits 0–4096 rows inclusive. Each record must be an object. Each nonempty path permits at most 255 ASCII bytes and 16 object segments, each `[A-Za-z_][A-Za-z0-9_]*`. Empty records path means the root array. Empty coordinate/numeric field paths are invalid. No array indexing, numeric coercion or flattening.

Validate records path, coordinate path and positive declared step before parsing data. Parse and reject duplicate object members anywhere, including irrelevant metadata, before binding rows. Preserve numeric lexemes with arbitrary_precision. Resolve records deterministically by object descent and require an array. Enforce row count, then validate each row and coordinate in original array order before sorting. Source original_index is zero-based in that array, never the later sorted index. Retain each entire record semantically, with raw_json a reserialized JSON object whose numeric meaning is preserved. It need not preserve whitespace or object key order. The exact original bytes remain owned by InputSource before consumption and identified by the digest thereafter.

At every object-descent step reject a literal key matching any multi-segment prefix of the remaining dotted path. Thus a literal midi.number key is ambiguous when resolving midi.number even if a nested midi object also exists or is absent. Apply the same rule to intermediate literal prefixes. Missing key is MissingField, explicit null is NullField and descent through a non-object is WrongType. Each error carries the requested field and available location. Duplicate-member parse failures may lack a valid coordinate but must identify source and qualified location.

Coordinates must be JSON integer tokens without decimal point or exponent, parse as i64 without loss and lie in [-9007199254740991, 9007199254740991]. Reject larger tokens before any f64 conversion. Sort ascending stably, reject duplicates and keep each original index/payload. If step is Some(s), require s > 0. For every actual adjacent pair compute left.coordinate.checked_add(s), reporting StepOverflow on failure, then require the result equals the right coordinate or report StepMismatch. No successor addition is performed after the final row, so a terminal valid coordinate cannot create a fictitious overflow. None permits irregular unique ascending coordinates. has_unit_step is true only for Some(1), validated pairs and at least two rows.

## Numeric conversion and exact producer values

number(field) validates the path and resolves it against the retained row. Only JSON Number is accepted. Null, missing and other types have distinct failures above. Plain integer tokens must parse exactly into the same safe-integer range as coordinates, otherwise InexactInteger. Decimal/exponent tokens convert by Rust’s standard str::parse::<f64> over the preserved Number::as_str lexeme. Reject nonfinite results as NonFinite. Reject a nonzero significand that underflows to either zero as UnrepresentableNumber. Written zero, including signed zero, is allowed and its binary64 sign is retained. Decimal conversion is ordinary correctly rounded binary64 rather than arbitrary-precision arithmetic. Finite exponent/decimal values such as f64::MAX are allowed. No producer float may pass through a lossy intermediate JSON parser.

Pin private dependencies serde = =1.0.228, serde_json = =1.0.157 with arbitrary_precision, float_roundtrip and raw_value, and sha2 = =0.10.9. Keep eqn-parser and the established scalar code intact. CDC inspected cached Number::as_str/as_f64/as_i64, RawValue::get and SHA-256 Digest APIs. Number::as_f64 uses standard parsing under arbitrary_precision, but implement the explicit integer/underflow checks before returning a value. Default serde_json object parsing overwrites duplicate members and therefore cannot be the ingestion contract by itself.

## Recommended implementation

Add private data and data-error modules and re-export the stated public types from lib.rs. Keep fields private, owned and immutable. A bounded depth pre-scan must understand string escapes. One viable duplicate-safe converter recursively handles raw JSON containers. Deserialize object entries through a small serde MapAccess visitor into ordered (String, Box<RawValue>) entries, reject duplicates before constructing a serde_json map, and recursively convert each raw entry. Arrays can similarly recurse over boxed RawValue entries. Scalars alone can use serde_json::from_str into Value, preserving arbitrary-precision number text. Do not deserialize objects through Value first and attempt to detect duplicates afterward. Reject a forged private-number map as an ordinary object when a numeric field is requested. The pre-scan and byte bound constrain recursive work. Equivalent contract-preserving mechanics are permitted with evidence.

Create immutable OrderedRow objects with original index, validated coordinate, source identity, private parsed record and reserialized raw JSON. Resolve numeric fields through one private path helper shared with records/coordinate binding. Separate syntax validation from location-aware descent, and numeric conversion from coordinate conversion. Stable sort only after all original coordinate checks. Stage no unrelated source files. No unsafe code, file reads, callbacks or global state.

Copy the complete founding fixture byte-for-byte to tests/fixtures/chapter65-c2.json. Its source is planning artifacts/chapter65/data/c2.json, SHA-256 b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5, 14,344 bytes, 33 rows. Independently generate tests/fixtures/chapter65-numeric-bits.json using Python standard json and struct, walking every numeric leaf under series in source order and storing [original_index, dotted_path, f64_bits_as_u64]. There are exactly 297 cells, nine paths per row. The nine paths are partial, frequency_hz, reduced_ratio.numerator, reduced_ratio.denominator, note.octave, note.frequency_hz, midi.number, midi.deviation_cents and deviation_cents. This static test witness is a deliverable required by the numeric-fidelity guarantee. Do not use production ingestion or the JSON-to-f64 code being tested to generate expected bits.

Add tests/ordered_data.rs covering every ledger row, including all 297 exact bits against the independent witness. Add examples/ordered.rs with an inline unsorted nested non-musical measurement, computed output and source/original-index explanation. Update README and executable crate docs while preserving all prior examples and module bodies. Every displayed value must derive from data. All old tests remain intact. Full fixture interval calculation is the next slice’s consumer, not part of this implementation.

## Guidance and readiness

Rust guide root is /Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/rust-guidelines/guides/. API-02 and OB-05/OB-07 SHOULD support borrowed constructor inputs, owned immutable results and borrowed getters. API-06 MUST requires meaningful Debug. API-23 and EH-01/EH-04 MUST support a matchable contextual error rather than strings or parser internals. EH-13 SHOULD keeps error growth possible. EH-14 MUST requires Errors sections on each fallible API. Units and valid models supports validating exact keys before conversion, keeping source identity separate from ordered position and checking step addition before use. Names as promises supports distinguishing raw preserved records from derived series.

CDC inspected the accepted source, full fixture, dependency APIs and the explicit roadmap/design before authoring. The public, numeric, ordering, failure and resource policies above settle current decisions. Falsifiable tests distinguish a lossy JSON float conversion, duplicate-member overwrite, sorted-index lineage, unsafe coordinate rounding and terminal successor errors. No consequential design choice remains open. Supporting artifacts are not expected. A specific unmet evidence need may use this slice’s artifacts/ with its need stated in the report.

## Assignment history

- Initial cc-prompt.md · 2026-12-29 · returned for review, based on 4a9875d. CC owns source/index and this slice’s closing report during dispatch. CDC suspends planning writes until explicit return. Initial assignment is cc-prompt.md.

- cc-prompt-iteration01.md · 2026-12-29 · superseded after intake, no report or source edit. Predecessor cc-prompt.md. Reconcile a malformed duplicate candidate hash in the report, retaining reproduced source evidence at a438b8f. CC found its diagnosis contradicted Git and returned ownership before editing.

- cc-prompt-iteration02.md · 2026-12-29 · accepted. Predecessor cc-prompt-iteration01.md, whose author diagnosis was incorrect. Reconcile the truncated primary report hash against actual Git HEAD while preserving the correct original bubble-up hash. Current assignment cc-prompt-iteration02.md is accepted. No active CC work remains in this slice. No implementation pass or source change is involved.

## Closure

All eight rows accepted at `a438b8fe9b57ef03381adeaaaeab05c99aa558eb` after independent reproduction and authoritative report reconciliation. Source required no review repair. See cdc-verification.md and cdc-retrospective.md. No capability or sequence change was required.
