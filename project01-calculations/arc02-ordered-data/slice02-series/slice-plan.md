# Slice 02 · Checked ordered current/successor calculations

**Accepted locally · v1.1** · [Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

## Delivery and baseline

From accepted source a438b8fe9b57ef03381adeaaaeab05c99aa558eb on feature/ordered-data, bind the existing ScalarCalculation’s scalar slots to current or next nested fields, return an immutable ordered series and show every operand’s origin. This is the first usable data-backed series, including 33 current rows and 32 pair intervals over the shipped fixture. Preserve all scalar and ingestion APIs, numeric bits, limits, errors, examples and tests. No author-style next parser, selection, aggregation, TOML, generated domains, I/O or Arc 03 work. The Arc 04 frontend path remains explicit in the project design.

## Binding public API

Export Debug types FieldBinding, SeriesCalculation, SeriesEvaluation, SeriesRow and OperandOrigin with private fields. FieldBinding implements Clone, Eq and PartialEq. Export non-exhaustive RowOffset with Current and Next, implementing Debug, Clone, Copy, Eq and PartialEq. Interface sketch follows.

```rust
impl FieldBinding {
    pub fn current(alias: &str, field: &str) -> Result<Self, DataError>;
    pub fn next(alias: &str, field: &str) -> Result<Self, DataError>;
    pub fn alias(&self) -> &str;
    pub fn field(&self) -> &str;
    pub fn offset(&self) -> RowOffset;
}
impl SeriesCalculation {
    pub fn new(calculation: ScalarCalculation, bindings: Vec<FieldBinding>) -> Result<Self, DataError>;
    pub fn calculation(&self) -> &ScalarCalculation;
    pub fn bindings(&self) -> &[FieldBinding];
    pub fn symbolic_latex(&self, data: &OrderedData) -> String;
    pub fn definition_latex(&self, data: &OrderedData) -> String;
    pub fn evaluate(&self, data: &OrderedData) -> Result<SeriesEvaluation, DataError>;
}
impl SeriesEvaluation {
    pub fn source(&self) -> &SourceIdentity;
    pub fn id(&self) -> &str;
    pub fn unit(&self) -> Option<&str>;
    pub fn expression_source(&self) -> &str;
    pub fn records_path(&self) -> &str;
    pub fn coordinate_path(&self) -> &str;
    pub fn declared_step(&self) -> Option<i64>;
    pub fn bindings(&self) -> &[FieldBinding];
    pub fn software_version(&self) -> &str;
    pub fn symbolic_latex(&self) -> &str;
    pub fn definition_latex(&self) -> &str;
    pub fn input_len(&self) -> usize;
    pub fn rows(&self) -> &[SeriesRow];
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
impl SeriesRow {
    pub fn coordinate(&self) -> i64;
    pub fn original_index(&self) -> usize;
    pub fn ordered_index(&self) -> usize;
    pub fn value(&self) -> f64;
    pub fn evaluation(&self) -> &CalculationEvaluation;
    pub fn lineage(&self) -> &[OperandOrigin];
    pub fn symbolic_latex(&self) -> &str;
    pub fn definition_latex(&self) -> &str;
    pub fn to_latex(&self, decimal_places: u8) -> Result<String, Error>;
}
impl OperandOrigin {
    pub fn alias(&self) -> &str;
    pub fn field(&self) -> &str;
    pub fn offset(&self) -> RowOffset;
    pub fn source(&self) -> &SourceIdentity;
    pub fn coordinate(&self) -> i64;
    pub fn original_index(&self) -> usize;
    pub fn ordered_index(&self) -> usize;
    pub fn value(&self) -> f64;
}
```

## Construction, validation and complete-run failure

A scalar alias is exactly one ASCII letter, preserving the existing grammar. FieldBinding validates alias first, then the same nonempty path grammar/limits as OrderedRow::number, and owns both. Add DataErrorKind::InvalidBinding(String) for an invalid alias, UnexpectedBinding(String) for a supplied alias not referenced by the expression, and Evaluation { calculation_id: String, error: Error } for scalar binding/arithmetic errors. Constructor errors have unknown source/row context. Field-related errors still carry their field path. DataError::source returns the wrapped scalar Error for Evaluation and None for other kinds. Existing DataError/Scalar Error behavior remains intact.

SeriesCalculation::new accepts at most 52 bindings. Check the count first, then duplicate aliases in caller order using the wrapped Error::DuplicateBinding, then missing referenced aliases in expression’s first-occurrence left-to-right tree order using Error::MissingBinding, then unexpected aliases in caller order. Every scalar variable has exactly one binding and every binding is used. This exact-match rule makes the result domain transparent. A constant expression with zero bindings is valid. No source lookup or arithmetic occurs at construction.

For evaluate, first validate every required numeric field on every ordered input row in ascending row order and, within each row, binding caller order. This includes fields on rows that later fall outside a particular next/current output role. Required cells cannot silently escape validation at the terminal or initial row. Cache the resulting raw binary64 values. Data failures precede arithmetic failures, even if an earlier output row would divide by zero. The first numeric validation failure carries that actual field row’s source, original index and coordinate. Data with zero rows has an explicit empty result after valid binding construction.

After complete numeric input validation, the output domain is all N rows when every binding is Current, or the first N−1 rows when any binding is Next, with zero for N=0 or N=1 pair domains. Read Current at i and Next at i+1 in the sorted order, never by coordinate arithmetic or source-array position. Each output row is anchored at current row i and retains its coordinate, original index and ordered index. Its lineage has one entry per binding in original binding order, containing actual offset, field, value bits, coordinate, original index, ordered index and full immutable source identity. Current-only series preserves terminal row 33, while pair evaluation returns 32 and leaves the raw data intact.

Call ScalarCalculation::evaluate exactly once per output row with these aliases/values. Numeric order, domain and finite checking remain owned by the accepted scalar implementation. Wrap a failure with calculation ID, input source and current anchor original index/coordinate. Do not return a partial SeriesEvaluation, skip a row or replace a missing/invalid operand by zero. A later error cannot mutate a prior result or source. Result metadata, binding spec, source identity, input domain labels, original source expression and rows are owned snapshots usable after data/calculation/caller drop. Record software_version from env!("CARGO_PKG_VERSION"). No mutable cache or global state.

## Binding-aware mathematical output

Generate symbolic labels from the same scalar Node tree, replacing only variable nodes according to FieldBinding. A Current field p is `\text{escaped_p}_{n}`. A Next field is `\text{escaped_p}_{n+1}` only when data.has_unit_step() is true, otherwise `\text{escaped_p}_{\operatorname{succ}(n)}`. n denotes the actual coordinate, not the original or sorted position. Reuse the established text escaping helper for paths. It must never be a text replacement over already-rendered TeX. Keep written number spelling, groups, precedence, ratio, base and output display symbol intact.

symbolic_latex has no output symbol. definition_latex prefixes the existing safe output symbol and ` = `. SeriesRow::to_latex returns `safe_symbol = binding_aware_symbolic = actual_substitution \approx rounded` with the same optional escaped unit and precision policy as CalculationEvaluation. Reuse its numeric substitution and result formatter. The underlying public CalculationEvaluation and Evaluation returned by evaluation() retain the original scalar source, alias bindings and alias-based symbolic rendering. Binding-aware views are separate generated outputs and must not rewrite those accepted records.

For the flagship current a/next b field frequency_hz, the binding-aware ratio has numerator `\text{frequency\_hz}_{n+1}` and denominator `\text{frequency\_hz}_{n}` on a declared validated unit-step input. On step None, a nonunit declared step, or a singleton/empty input, use successor notation. Merely observing two consecutive coordinates without a declared step does not license n+1 in this API. The row at coordinate 17 has value 98.95459223036794 within 1e-9, two-decimal 98.95 cents and actual origins at coordinates 17/18. No field symbol can redirect an alias binding.

## Source-grounded recipe and guidance

Accepted ingestion lives in src/data.rs with private validate_path and Arc-backed identities, and src/data_error.rs with contextual constructors. Make private path validation crate-visible without changing its behavior and add an unbound error constructor for pre-data checks. Add a private series module and root re-exports. Add a private variable-name traversal over the existing Node tree and a label rendering mode to its exhaustive notation visitor in src/expression.rs. A closed internal rendering mode is recommended rather than unrelated boolean flags. Preserve existing parsing and numeric visitor behavior.

In src/evaluation.rs factor a crate-private render-with-symbolic-view helper that reuses its existing fixed precision formatting. In src/calculation.rs expose crate-private safe-symbol/text helpers or a composed render-with-symbolic-view method. Scalar public methods continue passing their original symbolic form, unchanged. Series rows pass only the validated tree-derived label form. Do not parse rendered output, overwrite stored symbolic fields, duplicate numeric evaluation, or add another precision policy. Private Arc sharing of immutable metadata/definitions is permitted to avoid repeated payloads, with borrowed public getters.

Tests go in tests/series.rs. Extend examples/ordered.rs to compute a named non-musical next/current ratio and print actual origins and worked view, alongside its existing ingestion output. Add runnable docs and preserve ratio example, all fixtures and previous test observations. No dependency change is required. All displayed data derives from actual values/metadata. Inspect complete affected modules after edits.

Rust API-02 and OB-05/OB-07 SHOULD support owned immutable snapshots with borrowed getters and caller-controlled ownership. API-06 MUST requires Debug, API-23 and EH-01/EH-04 MUST require typed context and recoverable failure, EH-14 MUST requires Errors sections. Software-design Names as promises and Units and valid models support distinct source/ordered positions, exact current/next domains and binding-aware views that preserve original records. Concrete proof is in the ledger and no consequential choice remains unresolved. CDC inspected every actual baseline module and public test and reproduced its gates before this packet. No separate supporting artifacts are expected. Any named unmet evidence need uses this slice artifacts/ home.

## Assignment history

- Initial cc-prompt.md · 2026-12-29 · accepted at a438b8fe9b57ef03381adeaaaeab05c99aa558eb. CC receives source/index and this slice’s closing report. CDC suspends planning writes until explicit return. Current assignment cc-prompt.md is accepted with no pending CC work.

## Closure

All eight rows accepted at `3148aae6abe13e5f5b764daf9800e3f3e0c48c5f` after independent complete gate and source review. No source or report correction was required. See cdc-verification.md and cdc-retrospective.md. No arc capability or sequencing change is needed.
