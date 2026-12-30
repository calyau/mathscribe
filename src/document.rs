//! Versioned authored documents and host-controlled evaluation.
use crate::{
    Comparison, DataError, Error, Evaluation, Expression, InputSource, OrderedData, SourceIdentity,
    aggregation::exact_mean, calculation::text_latex,
};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    error::Error as StdError,
    fmt,
    ops::Range,
    path::{Path, PathBuf},
    sync::Arc,
};

mod domain;
mod frontend;
mod provenance;
mod publication;
use self::DocumentReference as Reference;
pub use domain::GeneratedDomain;
use frontend::Compiled;
pub use provenance::{
    DisplaySettings, DocumentProvenance, InputKind, ProvenanceNode, ProvenanceNodeKind,
};
pub use publication::{
    Annotation, CellOrigin, ChartPoint, CoordinateRange, NumericColumn, Publication,
    PublicationError, PublishedCell, PublishedMath, PublishedScalar, PublishedSeries,
    PublishedTable, TableColumn, TableRow, ValueRef,
};

/// A request for host-owned data, resolved relative to the authored document.
#[derive(Debug, Clone)]
pub struct DataRequest {
    location: PathBuf,
    reference: String,
    path: PathBuf,
}
impl DataRequest {
    /// The document identity supplied to parse.
    pub fn document_location(&self) -> &Path {
        &self.location
    }
    /// The reference exactly as authored in the document.
    pub fn source_reference(&self) -> &str {
        &self.reference
    }
    /// The joined path, without filesystem access or canonicalization.
    pub fn resolved_path(&self) -> &Path {
        &self.path
    }
}

/// A host controls access to data, including any root or virtual-path policy.
pub trait DataResolver {
    /// The host's resolution failure.
    type Error: StdError + Send + Sync + 'static;
    /// Supply immutable bytes and their identity for this request.
    fn resolve(&mut self, request: &DataRequest) -> Result<InputSource, Self::Error>;
}

/// A failure while parsing, binding or evaluating an authored document.
#[derive(Debug)]
#[non_exhaustive]
pub enum DocumentError {
    /// A resource bound was exceeded.
    Limit(String),
    /// Invalid TOML or a schema/type violation.
    Schema(String),
    /// Invalid name, collision, unknown name or type mismatch.
    Binding(String),
    /// An expression failed to compile, with its document literal span.
    Expression {
        /// Definition or selection name.
        name: String,
        /// Byte range of the TOML string literal.
        span: Range<usize>,
        /// Scalar syntax failure.
        error: Error,
    },
    /// A dependency cycle, including the repeated closing name.
    Cycle(Vec<String>),
    /// An override was duplicated, unknown or nonfinite.
    Override(String),
    /// The host rejected or could not resolve the request.
    Resolve {
        /// Request passed to the host.
        request: DataRequest,
        /// Host failure.
        error: Box<dyn StdError + Send + Sync>,
    },
    /// Input ingestion or field validation failed.
    Data(DataError),
    /// Arithmetic failed at a particular definition and coordinate.
    Evaluation {
        /// Definition name.
        name: String,
        /// Ordered coordinate.
        coordinate: i64,
        /// Scalar failure.
        error: Error,
    },
}
impl fmt::Display for DocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Limit(s) => write!(f, "document limit exceeded: {s}"),
            Self::Schema(s) => write!(f, "invalid document: {s}"),
            Self::Binding(s) => write!(f, "invalid binding: {s}"),
            Self::Expression { name, span, error } => {
                write!(f, "{name} at bytes {span:?}: {error}")
            }
            Self::Cycle(path) => write!(f, "dependency cycle: {}", path.join(" -> ")),
            Self::Override(s) => write!(f, "invalid parameter override: {s}"),
            Self::Resolve { request, error } => write!(
                f,
                "resolve {} for {}: {error}",
                request.reference,
                request.location.display()
            ),
            Self::Data(e) => write!(f, "{e}"),
            Self::Evaluation {
                name,
                coordinate,
                error,
            } => write!(f, "{name} at {coordinate}: {error}"),
        }
    }
}
impl StdError for DocumentError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Expression { error, .. } | Self::Evaluation { error, .. } => Some(error),
            Self::Resolve { error, .. } => Some(error.as_ref()),
            Self::Data(error) => Some(error),
            _ => None,
        }
    }
}
impl From<DataError> for DocumentError {
    fn from(value: DataError) -> Self {
        Self::Data(value)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    schema: i64,
    id: String,
    data: Option<RawData>,
    domain: Option<domain::RawDomain>,
    #[serde(default)]
    parameters: toml::Table,
    #[serde(default)]
    symbols: toml::Table,
    #[serde(default)]
    derive: BTreeMap<String, RawDefinition>,
    #[serde(default)]
    select: BTreeMap<String, RawSelection>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawData {
    source: String,
    records: String,
    #[serde(rename = "order-by")]
    order_by: String,
    step: Option<i64>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDefinition {
    expression: toml::Spanned<String>,
    description: String,
    unit: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSelection {
    first: toml::Spanned<String>,
    symbol: String,
}

#[derive(Debug)]
struct Definition {
    name: String,
    expression: Compiled,
    description: String,
    unit: Option<String>,
}
#[derive(Debug)]
struct Selection {
    name: String,
    expression: String,
    span: Range<usize>,
    left: Compiled,
    right: Compiled,
    comparison: Comparison,
    symbol: String,
}
#[derive(Debug)]
struct Spec {
    source: String,
    id: String,
    location: PathBuf,
    input: InputSpec,
    parameters: Vec<(String, f64)>,
    symbols: BTreeMap<String, String>,
    definitions: Vec<Definition>,
    selections: Vec<Selection>,
    order: Vec<usize>,
}

#[derive(Debug)]
enum InputSpec {
    External {
        request: DataRequest,
        records: String,
        coordinate: String,
        step: Option<i64>,
    },
    Generated(GeneratedDomain),
}
impl InputSpec {
    fn coordinate(&self) -> &str {
        match self {
            Self::External { coordinate, .. } => coordinate,
            Self::Generated(domain) => domain.variable(),
        }
    }
    fn unit_step(&self, data: &OrderedData) -> bool {
        data.has_unit_step()
    }
}

/// An owned, validated document. Parsing performs no I/O.
#[derive(Debug, Clone)]
pub struct Document {
    spec: Arc<Spec>,
}
fn identifier(s: &str) -> bool {
    let mut b = s.bytes();
    s.len() <= 64
        && b.next().is_some_and(|c| c.is_ascii_alphabetic())
        && b.all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}
fn text(s: &str, limit: usize) -> bool {
    !s.is_empty() && s.len() <= limit && !s.chars().any(char::is_control)
}
fn symbol(s: &str) -> bool {
    let mut parts = s.split('_');
    let head = parts.next().unwrap_or_default();
    (head == "τ" || (head.len() == 1 && head.as_bytes()[0].is_ascii_alphabetic()))
        && parts.next().is_none_or(|p| {
            (1..=16).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric())
        })
        && parts.next().is_none()
}
fn symbol_latex(s: &str) -> String {
    let (head, sub) = s.split_once('_').map_or((s, None), |(a, b)| (a, Some(b)));
    let head = if head == "τ" {
        r"\tau".to_owned()
    } else {
        head.to_owned()
    };
    sub.map_or(head.clone(), |sub| format!("{head}_{{{sub}}}"))
}
fn indexed_symbol(name: &str, spec: &Spec, index: &str) -> String {
    if let Some(symbol) = spec.symbols.get(name) {
        if let Some((head, sub)) = symbol.split_once('_') {
            return format!("{}_{{{sub},{index}}}", symbol_latex(head));
        }
        format!("{}_{{{index}}}", symbol_latex(symbol))
    } else {
        format!("{}_{{{index}}}", text_latex(name))
    }
}
fn ordered_keys(source: &str, section: &str) -> Result<Vec<String>, DocumentError> {
    let root: toml::Table =
        toml::from_str(source).map_err(|e| DocumentError::Schema(e.to_string()))?;
    Ok(root
        .get(section)
        .and_then(toml::Value::as_table)
        .map(|t| t.keys().cloned().collect())
        .unwrap_or_default())
}
impl Document {
    /// Parse a bounded schema-1 document at an explicit identity location.
    ///
    /// # Errors
    /// Returns a schema, expression, binding, limit or dependency-cycle error.
    pub fn parse(location: impl AsRef<Path>, source: &str) -> Result<Self, DocumentError> {
        if source.len() > 65_536 {
            return Err(DocumentError::Limit("source bytes".into()));
        }
        let raw: Raw = toml::from_str(source).map_err(|e| DocumentError::Schema(e.to_string()))?;
        if raw.schema != 1 || !identifier(&raw.id) {
            return Err(DocumentError::Schema("schema or id".into()));
        }
        if raw.parameters.len() > 64
            || raw.symbols.len() > 128
            || raw.derive.len() + raw.select.len() > 64
        {
            return Err(DocumentError::Limit("named entries".into()));
        }
        let input = match (raw.data, raw.domain) {
            (Some(data), None) => {
                if data.source.is_empty()
                    || data.source.contains('\0')
                    || data.step.is_some_and(|v| v <= 0)
                {
                    return Err(DocumentError::Schema("data source or step".into()));
                }
                crate::data::validate_path(&data.records, true)
                    .map_err(|_| DocumentError::Schema("records path".into()))?;
                crate::data::validate_path(&data.order_by, false)
                    .map_err(|_| DocumentError::Schema("order-by path".into()))?;
                let parent = location.as_ref().parent().unwrap_or_else(|| Path::new(""));
                InputSpec::External {
                    request: DataRequest {
                        location: location.as_ref().to_owned(),
                        path: parent.join(&data.source),
                        reference: data.source,
                    },
                    records: data.records,
                    coordinate: data.order_by,
                    step: data.step,
                }
            }
            (None, Some(domain)) => InputSpec::Generated(GeneratedDomain::validate(domain)?),
            _ => {
                return Err(DocumentError::Schema(
                    "exactly one of data or domain is required".into(),
                ));
            }
        };
        let mut names = HashSet::new();
        let mut parameters = Vec::new();
        for name in ordered_keys(source, "parameters")? {
            let value = &raw.parameters[&name];
            if !valid_name(&name) || !names.insert(name.clone()) {
                return Err(DocumentError::Binding(name.clone()));
            }
            let n = value
                .as_float()
                .or_else(|| value.as_integer().map(|i| i as f64))
                .filter(|n| n.is_finite())
                .ok_or_else(|| DocumentError::Schema(format!("parameter {name}")))?;
            parameters.push((name.clone(), n));
        }
        for name in raw.derive.keys() {
            if !identifier(name)
                || !valid_name(name)
                || name.contains('-')
                || !names.insert(name.clone())
            {
                return Err(DocumentError::Binding(name.clone()));
            }
        }
        for name in raw.select.keys() {
            if !identifier(name) || name == "next" || name == "log2" || !names.insert(name.clone())
            {
                return Err(DocumentError::Binding(name.clone()));
            }
        }
        let mut symbols = BTreeMap::new();
        for (name, value) in &raw.symbols {
            let s = value
                .as_str()
                .filter(|s| symbol(s))
                .ok_or_else(|| DocumentError::Binding(format!("symbol {name}")))?;
            if !valid_name(name) {
                return Err(DocumentError::Binding(name.clone()));
            }
            symbols.insert(name.clone(), s.to_owned());
        }
        let derive_order = ordered_keys(source, "derive")?;
        let select_order = ordered_keys(source, "select")?;
        let mut defs = raw.derive;
        let mut definitions = Vec::new();
        for name in derive_order {
            let d = defs
                .remove(&name)
                .ok_or_else(|| DocumentError::Schema(name.clone()))?;
            if !text(&d.description, 1024) || d.unit.as_deref().is_some_and(|s| !text(s, 64)) {
                return Err(DocumentError::Schema(format!("metadata for {name}")));
            }
            let expression = Compiled::parse(d.expression.get_ref(), &name, d.expression.span())?;
            definitions.push(Definition {
                name,
                expression,
                description: d.description,
                unit: d.unit,
            });
        }
        let mut sels = raw.select;
        let mut selections = Vec::new();
        for name in select_order {
            let s = sels
                .remove(&name)
                .ok_or_else(|| DocumentError::Schema(name.clone()))?;
            if !symbol(&s.symbol) {
                return Err(DocumentError::Binding(format!("symbol for {name}")));
            }
            let span = s.first.span();
            let expression = s.first.into_inner();
            let (left, comparison, right) = frontend::predicate(&expression, &name, span.clone())?;
            selections.push(Selection {
                name,
                expression,
                span,
                left,
                right,
                comparison,
                symbol: s.symbol,
            });
        }
        let selection_names: HashSet<_> = selections.iter().map(|s| s.name.as_str()).collect();
        let param_names: HashSet<_> = parameters.iter().map(|p| p.0.as_str()).collect();
        for r in definitions.iter().flat_map(|d| d.expression.refs()).chain(
            selections
                .iter()
                .flat_map(|s| s.left.refs().chain(s.right.refs())),
        ) {
            if selection_names.contains(r.name.as_str())
                || (r.next && param_names.contains(r.name.as_str()))
            {
                return Err(DocumentError::Binding(format!("wrong type for {}", r.name)));
            }
        }
        let order = topo(&definitions)?;
        if matches!(&input, InputSpec::Generated(_)) && names.contains(input.coordinate()) {
            return Err(DocumentError::Binding(format!(
                "coordinate collision {}",
                input.coordinate()
            )));
        }
        Ok(Self {
            spec: Arc::new(Spec {
                source: source.into(),
                id: raw.id,
                location: location.as_ref().to_owned(),
                input,
                parameters,
                symbols,
                definitions,
                selections,
                order,
            }),
        })
    }
    /// Return the exact original TOML.
    pub fn source(&self) -> &str {
        &self.spec.source
    }
    /// Return the document identifier.
    pub fn id(&self) -> &str {
        &self.spec.id
    }
    /// Return the host data request.
    pub fn data_request(&self) -> Option<&DataRequest> {
        match &self.spec.input {
            InputSpec::External { request, .. } => Some(request),
            InputSpec::Generated(_) => None,
        }
    }
    /// Return the generated domain, when present.
    pub fn generated_domain(&self) -> Option<&GeneratedDomain> {
        match &self.spec.input {
            InputSpec::Generated(domain) => Some(domain),
            InputSpec::External { .. } => None,
        }
    }
    /// Return the supplied document location.
    pub fn location(&self) -> &Path {
        &self.spec.location
    }
}
fn valid_name(s: &str) -> bool {
    s != "next" && s != "log2" && crate::data::validate_path(s, false).is_ok()
}
fn topo(defs: &[Definition]) -> Result<Vec<usize>, DocumentError> {
    fn visit(
        i: usize,
        defs: &[Definition],
        stack: &mut Vec<usize>,
        depths: &mut [usize],
        result: &mut Vec<usize>,
    ) -> Result<usize, DocumentError> {
        if let Some(pos) = stack.iter().position(|&n| n == i) {
            let mut cycle: Vec<_> = stack[pos..].iter().map(|&n| defs[n].name.clone()).collect();
            cycle.push(defs[i].name.clone());
            return Err(DocumentError::Cycle(cycle));
        }
        if depths[i] != 0 {
            return Ok(depths[i]);
        }
        if stack.len() >= 32 {
            return Err(DocumentError::Limit("dependency depth".into()));
        }
        stack.push(i);
        let mut depth = 1;
        for r in defs[i].expression.refs() {
            if let Some(j) = defs.iter().position(|d| d.name == r.name) {
                depth = depth.max(1 + visit(j, defs, stack, depths, result)?);
            }
        }
        stack.pop();
        if depth > 32 {
            return Err(DocumentError::Limit("dependency depth".into()));
        }
        depths[i] = depth;
        result.push(i);
        Ok(depth)
    }
    // Select the earliest currently ready definition at every step.
    let mut checked = Vec::new();
    let mut depths = vec![0; defs.len()];
    for i in 0..defs.len() {
        visit(i, defs, &mut Vec::new(), &mut depths, &mut checked)?;
    }
    let mut result = Vec::new();
    while result.len() < defs.len() {
        let i = (0..defs.len())
            .find(|i| {
                !result.contains(i)
                    && defs[*i].expression.refs().all(|r| {
                        defs.iter()
                            .position(|d| d.name == r.name)
                            .is_none_or(|j| result.contains(&j))
                    })
            })
            .ok_or_else(|| DocumentError::Binding("dependency order".into()))?;
        result.push(i);
    }
    Ok(result)
}

/// A reference token in the decoded authored expression.
#[derive(Debug, Clone)]
pub struct DocumentReference {
    name: String,
    next: bool,
    span: Range<usize>,
}
impl DocumentReference {
    /// Return the authored name.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Return whether this token is inside next.
    pub fn is_next(&self) -> bool {
        self.next
    }
    /// Return the byte range within the decoded expression string.
    pub fn expression_span(&self) -> Range<usize> {
        self.span.clone()
    }
}

/// An actual field operand from an immutable input row.
#[derive(Debug, Clone)]
pub struct FieldOrigin {
    source: SourceIdentity,
    path: String,
    coordinate: i64,
    original: usize,
    ordered: usize,
    next: bool,
    value: f64,
}
impl FieldOrigin {
    /// Return the identity of the exact input bytes.
    pub fn source(&self) -> &SourceIdentity {
        &self.source
    }
    /// Return the authored field path.
    pub fn path(&self) -> &str {
        &self.path
    }
    /// Return the source coordinate.
    pub fn coordinate(&self) -> i64 {
        self.coordinate
    }
    /// Return the original source position.
    pub fn original_index(&self) -> usize {
        self.original
    }
    /// Return the sorted source position.
    pub fn ordered_index(&self) -> usize {
        self.ordered
    }
    /// Return whether this operand was requested through next.
    pub fn is_next(&self) -> bool {
        self.next
    }
    /// Return the actual numeric operand.
    pub fn value(&self) -> f64 {
        self.value
    }
}
/// An effective scalar parameter operand.
#[derive(Debug, Clone)]
pub struct ParameterOrigin {
    name: String,
    value: f64,
}
impl ParameterOrigin {
    /// Return the parameter name.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Return the effective value.
    pub fn value(&self) -> f64 {
        self.value
    }
}
/// The origin of an actual operand. Derived rows share their upstream lineage.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum DocumentOrigin {
    /// A numeric input field.
    Field(FieldOrigin),
    /// An effective parameter.
    Parameter(ParameterOrigin),
    /// A previously evaluated named column row.
    Derived(DocumentRow),
}
impl DocumentOrigin {
    /// Return the actual operand value.
    pub fn value(&self) -> f64 {
        match self {
            Self::Field(o) => o.value(),
            Self::Parameter(o) => o.value(),
            Self::Derived(o) => o.value(),
        }
    }
}
/// A named scalar slot and its actual origin.
#[derive(Debug, Clone)]
pub struct DocumentOperand {
    name: String,
    next: bool,
    origin: DocumentOrigin,
}
impl DocumentOperand {
    /// Return the authored reference name.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Return whether this reference used next.
    pub fn is_next(&self) -> bool {
        self.next
    }
    /// Return the typed origin.
    pub fn origin(&self) -> &DocumentOrigin {
        &self.origin
    }
    /// Return the full precision value.
    pub fn value(&self) -> f64 {
        self.origin.value()
    }
}
struct RowContents {
    name: String,
    coordinate: i64,
    original: usize,
    ordered: usize,
    evaluation: Evaluation,
    operands: Vec<DocumentOperand>,
    definition: String,
    worked_symbol: String,
    worked_symbolic: String,
    unit: Option<String>,
}
/// One evaluated numeric column row. Clones share immutable provenance.
#[derive(Clone)]
pub struct DocumentRow {
    contents: Arc<RowContents>,
}

impl fmt::Debug for DocumentRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocumentRow")
            .field("name", &self.name())
            .field("coordinate", &self.coordinate())
            .field("value", &self.value())
            .field("operand_count", &self.operands().len())
            .finish()
    }
}

impl DocumentRow {
    /// Return the defining column name.
    pub fn name(&self) -> &str {
        &self.contents.name
    }
    /// Return the anchor coordinate.
    pub fn coordinate(&self) -> i64 {
        self.contents.coordinate
    }
    /// Return the anchor's original input position.
    pub fn original_index(&self) -> usize {
        self.contents.original
    }
    /// Return the anchor's sorted input position.
    pub fn ordered_index(&self) -> usize {
        self.contents.ordered
    }
    /// Return the unrounded result.
    pub fn value(&self) -> f64 {
        self.contents.evaluation.value()
    }
    /// Return the scalar evaluation trace.
    pub fn evaluation(&self) -> &Evaluation {
        &self.contents.evaluation
    }
    /// Return the actual typed operands in first-use order.
    pub fn operands(&self) -> &[DocumentOperand] {
        &self.contents.operands
    }
    /// Return the symbolic definition.
    pub fn definition_latex(&self) -> &str {
        &self.contents.definition
    }
    /// Return the symbolic expression with actual operand coordinates.
    pub fn worked_symbolic_latex(&self) -> &str {
        &self.contents.worked_symbolic
    }
    /// Render the actual worked row with a fixed display precision.
    ///
    /// # Errors
    /// Returns an error for precision above 15.
    pub fn to_latex(&self, precision: u8) -> Result<String, Error> {
        let body = self
            .contents
            .evaluation
            .render_with_symbolic(&self.contents.worked_symbolic, precision)?;
        let mut out = format!("{} = {body}", self.contents.worked_symbol);
        if let Some(unit) = &self.contents.unit {
            out.push_str(r" \,");
            out.push_str(&text_latex(unit));
        }
        Ok(out)
    }
}
/// An evaluated named numeric column.
#[derive(Debug, Clone)]
pub struct DocumentColumn {
    name: String,
    source: String,
    span: Range<usize>,
    description: String,
    unit: Option<String>,
    dependencies: Vec<String>,
    references: Vec<DocumentReference>,
    definition: String,
    rows: Vec<DocumentRow>,
}
impl DocumentColumn {
    /// Return the column identifier.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Return the exact decoded authored expression.
    pub fn expression_source(&self) -> &str {
        &self.source
    }
    /// Return the byte span of the TOML expression literal.
    pub fn source_span(&self) -> Range<usize> {
        self.span.clone()
    }
    /// Return the authored description.
    pub fn description(&self) -> &str {
        &self.description
    }
    /// Return the unit label.
    pub fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }
    /// Return all reference tokens in authored order.
    pub fn references(&self) -> &[DocumentReference] {
        &self.references
    }
    /// Return the named numeric column dependencies in first-use order.
    pub fn dependencies(&self) -> &[String] {
        &self.dependencies
    }
    /// Return the symbolic definition.
    pub fn definition_latex(&self) -> &str {
        &self.definition
    }
    /// Return rows in ascending coordinate order.
    pub fn rows(&self) -> &[DocumentRow] {
        &self.rows
    }
    /// Return a row by coordinate.
    pub fn row(&self, coordinate: i64) -> Option<&DocumentRow> {
        self.rows
            .binary_search_by_key(&coordinate, DocumentRow::coordinate)
            .ok()
            .map(|i| &self.rows[i])
    }
}
/// A matching predicate row with both actual evaluated operands.
#[derive(Debug, Clone)]
pub struct DocumentMatch {
    coordinate: i64,
    original: usize,
    ordered: usize,
    left: Evaluation,
    right: Evaluation,
    left_operands: Vec<DocumentOperand>,
    right_operands: Vec<DocumentOperand>,
}
impl DocumentMatch {
    /// Return the matching anchor coordinate.
    pub fn coordinate(&self) -> i64 {
        self.coordinate
    }
    /// Return the original input position.
    pub fn original_index(&self) -> usize {
        self.original
    }
    /// Return the sorted input position.
    pub fn ordered_index(&self) -> usize {
        self.ordered
    }
    /// Return the left expression evaluation.
    pub fn left(&self) -> &Evaluation {
        &self.left
    }
    /// Return the right expression evaluation.
    pub fn right(&self) -> &Evaluation {
        &self.right
    }
    /// Return the left expression's actual operands.
    pub fn left_operands(&self) -> &[DocumentOperand] {
        &self.left_operands
    }
    /// Return the right expression's actual operands.
    pub fn right_operands(&self) -> &[DocumentOperand] {
        &self.right_operands
    }
}
/// An evaluated named selection over its complete valid domain.
#[derive(Debug, Clone)]
pub struct DocumentSelection {
    name: String,
    source: String,
    span: Range<usize>,
    symbol: String,
    predicate: String,
    index_symbol: String,
    references: Vec<DocumentReference>,
    dependencies: Vec<String>,
    comparison: Comparison,
    domain: Vec<i64>,
    rows: Vec<DocumentMatch>,
}
impl DocumentSelection {
    /// Return the selection identifier.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Return the exact decoded predicate.
    pub fn predicate_source(&self) -> &str {
        &self.source
    }
    /// Return the TOML literal's byte span.
    pub fn source_span(&self) -> Range<usize> {
        self.span.clone()
    }
    /// Return the authored result symbol.
    pub fn symbol(&self) -> &str {
        &self.symbol
    }
    /// Return the rendered predicate.
    pub fn predicate_latex(&self) -> &str {
        &self.predicate
    }
    /// Return reference tokens in decoded predicate order.
    pub fn references(&self) -> &[DocumentReference] {
        &self.references
    }
    /// Return the named numeric column dependencies in first-use order.
    pub fn dependencies(&self) -> &[String] {
        &self.dependencies
    }
    /// Return the comparison.
    pub fn comparison(&self) -> Comparison {
        self.comparison
    }
    /// Return the complete valid coordinate domain.
    pub fn domain(&self) -> &[i64] {
        &self.domain
    }
    /// Return all matching rows in ascending coordinate order.
    pub fn rows(&self) -> &[DocumentMatch] {
        &self.rows
    }
    /// Return the first match, if any.
    pub fn first(&self) -> Option<&DocumentMatch> {
        self.rows.first()
    }
    /// Return the mathematical first-match statement.
    pub fn first_latex(&self) -> String {
        let sym = symbol_latex(&self.symbol);
        if self.first().is_some() {
            format!(
                r"{sym} = \min\{{{} \in D \mid {}\}} = {}",
                self.index_symbol,
                self.predicate,
                self.first().map_or(0, |r| r.coordinate)
            )
        } else {
            r"\text{no match in } D".into()
        }
    }
    /// Return the exact rounded mean of the matching left values, if any.
    pub fn mean(&self) -> Option<f64> {
        exact_mean(self.rows.iter().map(|r| r.left.value()))
    }
}

/// An owned immutable evaluation, including the exact document and input.
#[derive(Debug, Clone)]
pub struct DocumentEvaluation {
    document: Document,
    input: InputSource,
    data: Arc<OrderedData>,
    provenance: DocumentProvenance,
    columns: Vec<DocumentColumn>,
    selections: Vec<DocumentSelection>,
    order: Vec<String>,
}
impl DocumentEvaluation {
    /// Borrow the structured publisher for this captured run.
    pub fn publication(&self) -> Publication<'_> {
        Publication::new(self)
    }
    /// Return the original validated document.
    pub fn document(&self) -> &Document {
        &self.document
    }
    /// Return the exact host-supplied input and identity.
    pub fn input(&self) -> &InputSource {
        &self.input
    }
    /// Return effective parameters.
    pub fn parameters(&self) -> &[(String, f64)] {
        self.provenance.parameters()
    }
    /// Return the captured run provenance.
    pub fn provenance(&self) -> &DocumentProvenance {
        &self.provenance
    }
    /// Recompute from captured input and effective parameters without a resolver.
    ///
    /// # Errors
    /// Returns an invalid override, data or evaluation error. This run remains unchanged.
    pub fn replay(&self, overrides: &[(&str, f64)]) -> Result<Self, DocumentError> {
        let parameters = effective_parameters(self.parameters(), overrides)?;
        self.document
            .evaluate_owned(self.input.clone(), parameters, self.provenance.display())
    }
    /// Return a snapshot with different display metadata and unchanged numeric results.
    pub fn with_display_settings(&self, settings: DisplaySettings) -> Self {
        let mut result = self.clone();
        result.provenance = self.provenance.with_display(settings);
        result
    }
    /// Render a row with the recorded display precision, or return None if absent.
    ///
    /// # Errors
    /// Returns a formatting error if the precision is invalid.
    pub fn worked_latex(&self, column: &str, coordinate: i64) -> Result<Option<String>, Error> {
        self.column(column)
            .and_then(|c| c.row(coordinate))
            .map(|r| r.to_latex(self.provenance.display().decimal_places()))
            .transpose()
    }
    /// Return columns in declaration order.
    pub fn columns(&self) -> &[DocumentColumn] {
        &self.columns
    }
    /// Return selections in declaration order.
    pub fn selections(&self) -> &[DocumentSelection] {
        &self.selections
    }
    /// Look up a numeric column.
    pub fn column(&self, name: &str) -> Option<&DocumentColumn> {
        self.columns.iter().find(|c| c.name == name)
    }
    /// Look up a selection.
    pub fn selection(&self, name: &str) -> Option<&DocumentSelection> {
        self.selections.iter().find(|c| c.name == name)
    }
    /// Return the stable dependency evaluation order.
    pub fn evaluation_order(&self) -> &[String] {
        &self.order
    }
}

fn label(r: &Reference, spec: &Spec, unit_step: bool) -> String {
    let symbol = |name: &str| {
        spec.symbols
            .get(name)
            .map_or_else(|| text_latex(name), |s| symbol_latex(s))
    };
    let is_parameter = spec.parameters.iter().any(|(n, _)| n == &r.name);
    if is_parameter || (r.name == spec.input.coordinate() && !r.next) {
        return symbol(&r.name);
    }
    let n = symbol(spec.input.coordinate());
    let index = if r.next && unit_step {
        format!("{n}+1")
    } else if r.next {
        format!(r"\operatorname{{succ}}({n})")
    } else {
        n
    };
    if r.name == spec.input.coordinate() {
        index
    } else {
        indexed_symbol(&r.name, spec, &index)
    }
}
fn coordinate_label(n: i64) -> String {
    if n < 0 {
        format!(r"\left({n}\right)")
    } else {
        n.to_string()
    }
}
fn worked_latex(expr: &Compiled, operands: &[DocumentOperand], spec: &Spec) -> String {
    // operands() collects exactly one origin per slot in the same first-use order.
    expr.latex_with_slots(|i, reference| match operands[i].origin() {
        DocumentOrigin::Parameter(_) => label(reference, spec, false),
        DocumentOrigin::Field(field) if reference.name == spec.input.coordinate() => {
            coordinate_label(field.coordinate())
        }
        DocumentOrigin::Field(field) => {
            indexed_symbol(&reference.name, spec, &field.coordinate().to_string())
        }
        DocumentOrigin::Derived(row) => {
            indexed_symbol(&reference.name, spec, &row.coordinate().to_string())
        }
    })
}

fn operands(
    expr: &Compiled,
    index: usize,
    data: &OrderedData,
    params: &[(String, f64)],
    fields: &HashMap<String, Vec<f64>>,
    columns: &HashMap<String, DocumentColumn>,
) -> Option<Vec<DocumentOperand>> {
    expr.refs()
        .map(|r| {
            let origin = if let Some((name, value)) = params.iter().find(|(n, _)| n == &r.name) {
                DocumentOrigin::Parameter(ParameterOrigin {
                    name: name.clone(),
                    value: *value,
                })
            } else if let Some(col) = columns.get(&r.name) {
                let i = col
                    .rows
                    .binary_search_by_key(&index, DocumentRow::ordered_index)
                    .ok()?;
                let row = col.rows.get(i + usize::from(r.next))?;
                DocumentOrigin::Derived(row.clone())
            } else {
                let i = index + usize::from(r.next);
                let row = data.rows().get(i)?;
                let value = *fields.get(&r.name)?.get(i)?;
                DocumentOrigin::Field(FieldOrigin {
                    source: row.source().clone(),
                    path: r.name.clone(),
                    coordinate: row.coordinate(),
                    original: row.original_index(),
                    ordered: i,
                    next: r.next,
                    value,
                })
            };
            Some(DocumentOperand {
                name: r.name.clone(),
                next: r.next,
                origin,
            })
        })
        .collect()
}
fn evaluate(
    expr: &Compiled,
    ops: &[DocumentOperand],
    spec: &Spec,
    unit_step: bool,
    name: &str,
    coordinate: i64,
) -> Result<Evaluation, DocumentError> {
    let values: Vec<_> = ops.iter().map(DocumentOperand::value).collect();
    // Slot names belong to the scalar expression, in first-use order.
    let bindings: Vec<_> = expr
        .expression
        .variables()
        .into_iter()
        .zip(values.iter().copied())
        .map(|(n, v)| (n.to_owned(), v))
        .collect();
    let eval = expr
        .evaluate(&bindings)
        .map_err(|error| DocumentError::Evaluation {
            name: name.into(),
            coordinate,
            error,
        })?;
    Ok(Evaluation::new(
        expr.source.clone(),
        eval.value(),
        &ops.iter()
            .map(|o| {
                (
                    if o.is_next() {
                        format!("next({})", o.name())
                    } else {
                        o.name().to_owned()
                    },
                    o.value(),
                )
            })
            .collect::<Vec<_>>()
            .iter()
            .map(|(n, v)| (n.as_str(), *v))
            .collect::<Vec<_>>(),
        expr.latex(|r| label(r, spec, unit_step)),
        eval.substituted_latex().into(),
    ))
}
impl Document {
    /// Resolve the input and evaluate the complete document with effective parameters.
    ///
    /// # Errors
    /// Rejects invalid overrides before resolution, then input, binding or arithmetic failures.
    pub fn evaluate(
        &self,
        resolver: &mut impl DataResolver,
        overrides: &[(&str, f64)],
    ) -> Result<DocumentEvaluation, DocumentError> {
        let parameters = effective_parameters(&self.spec.parameters, overrides)?;
        let input = match &self.spec.input {
            InputSpec::External { request, .. } => {
                resolver
                    .resolve(request)
                    .map_err(|error| DocumentError::Resolve {
                        request: request.clone(),
                        error: Box::new(error),
                    })?
            }
            InputSpec::Generated(domain) => domain.input()?,
        };
        self.evaluate_owned(input, parameters, DisplaySettings::default())
    }
    /// Evaluate a generated document without a resolver.
    ///
    /// # Errors
    /// Returns a schema error for external documents, or an override, data or evaluation error.
    pub fn evaluate_generated(
        &self,
        overrides: &[(&str, f64)],
    ) -> Result<DocumentEvaluation, DocumentError> {
        let InputSpec::Generated(domain) = &self.spec.input else {
            return Err(DocumentError::Schema("generated input required".into()));
        };
        let parameters = effective_parameters(&self.spec.parameters, overrides)?;
        self.evaluate_owned(domain.input()?, parameters, DisplaySettings::default())
    }
    fn evaluate_owned(
        &self,
        input: InputSource,
        parameters: Vec<(String, f64)>,
        display: DisplaySettings,
    ) -> Result<DocumentEvaluation, DocumentError> {
        let spec = &self.spec;
        let (records, step) = match &spec.input {
            InputSpec::External { records, step, .. } => (records.as_str(), *step),
            InputSpec::Generated(domain) => ("", Some(domain.step())),
        };
        let data = OrderedData::from_json(input.clone(), records, spec.input.coordinate(), step)?;
        for name in parameters
            .iter()
            .map(|p| &p.0)
            .chain(spec.definitions.iter().map(|d| &d.name))
            .chain(spec.selections.iter().map(|s| &s.name))
        {
            if data.rows().iter().any(|r| r.contains_path(name)) {
                return Err(DocumentError::Binding(format!(
                    "shadows input field {name}"
                )));
            }
        }
        let known = |name: &str| {
            parameters.iter().any(|p| p.0 == name)
                || spec.definitions.iter().any(|d| d.name == name)
        };
        let mut names = Vec::new();
        for r in spec
            .definitions
            .iter()
            .flat_map(|d| d.expression.refs())
            .chain(
                spec.selections
                    .iter()
                    .flat_map(|s| s.left.refs().chain(s.right.refs())),
            )
        {
            if !known(&r.name) && !names.contains(&r.name) {
                names.push(r.name.clone());
            }
        }
        let mut fields: HashMap<String, Vec<f64>> = names
            .iter()
            .map(|n| (n.clone(), Vec::with_capacity(data.len())))
            .collect();
        for row in data.rows() {
            for name in &names {
                let value = row.number(name)?;
                if let Some(values) = fields.get_mut(name) {
                    values.push(value);
                }
            }
        }
        for name in spec.symbols.keys() {
            if !known(name)
                && name != spec.input.coordinate()
                && !spec.selections.iter().any(|s| &s.name == name)
                && !names.contains(name)
                && !data.rows().is_empty()
                && !data.rows().iter().any(|r| r.contains_path(name))
            {
                return Err(DocumentError::Binding(format!(
                    "unknown symbol target {name}"
                )));
            }
        }
        let mut columns = HashMap::new();
        let mut order = Vec::new();
        let unit_step = spec.input.unit_step(&data);
        for &i in &spec.order {
            let d = &spec.definitions[i];
            let body = d.expression.latex(|r| label(r, spec, unit_step));
            let head = label(
                &Reference {
                    name: d.name.clone(),
                    next: false,
                    span: 0..0,
                },
                spec,
                unit_step,
            );
            let definition = format!("{head} = {body}");
            let mut rows = Vec::new();
            for (index, anchor) in data.rows().iter().enumerate() {
                if let Some(ops) =
                    operands(&d.expression, index, &data, &parameters, &fields, &columns)
                {
                    let evaluation = evaluate(
                        &d.expression,
                        &ops,
                        spec,
                        unit_step,
                        &d.name,
                        anchor.coordinate(),
                    )?;
                    rows.push(DocumentRow {
                        contents: Arc::new(RowContents {
                            name: d.name.clone(),
                            coordinate: anchor.coordinate(),
                            original: anchor.original_index(),
                            ordered: index,
                            evaluation,
                            worked_symbolic: worked_latex(&d.expression, &ops, spec),
                            operands: ops,
                            definition: definition.clone(),
                            worked_symbol: indexed_symbol(
                                &d.name,
                                spec,
                                &anchor.coordinate().to_string(),
                            ),
                            unit: d.unit.clone(),
                        }),
                    });
                }
            }
            let mut dependencies = Vec::new();
            for r in d.expression.refs() {
                if spec.definitions.iter().any(|d| d.name == r.name)
                    && !dependencies.contains(&r.name)
                {
                    dependencies.push(r.name.clone());
                }
            }
            columns.insert(
                d.name.clone(),
                DocumentColumn {
                    name: d.name.clone(),
                    source: d.expression.source.clone(),
                    span: d.expression.span.clone(),
                    description: d.description.clone(),
                    unit: d.unit.clone(),
                    dependencies,
                    references: d.expression.occurrences.clone(),
                    definition,
                    rows,
                },
            );
            order.push(d.name.clone());
        }
        let mut selections = Vec::new();
        for s in &spec.selections {
            let predicate = format!(
                "{} {} {}",
                s.left.latex(|r| label(r, spec, unit_step)),
                s.comparison.latex(),
                s.right.latex(|r| label(r, spec, unit_step))
            );
            let mut domain = Vec::new();
            let mut rows = Vec::new();
            for (index, anchor) in data.rows().iter().enumerate() {
                let (Some(left_ops), Some(right_ops)) = (
                    operands(&s.left, index, &data, &parameters, &fields, &columns),
                    operands(&s.right, index, &data, &parameters, &fields, &columns),
                ) else {
                    continue;
                };
                domain.push(anchor.coordinate());
                let left = evaluate(
                    &s.left,
                    &left_ops,
                    spec,
                    unit_step,
                    &s.name,
                    anchor.coordinate(),
                )?;
                let right = evaluate(
                    &s.right,
                    &right_ops,
                    spec,
                    unit_step,
                    &s.name,
                    anchor.coordinate(),
                )?;
                if s.comparison.test(left.value(), right.value()) {
                    rows.push(DocumentMatch {
                        coordinate: anchor.coordinate(),
                        original: anchor.original_index(),
                        ordered: index,
                        left,
                        right,
                        left_operands: left_ops,
                        right_operands: right_ops,
                    });
                }
            }
            selections.push(DocumentSelection {
                name: s.name.clone(),
                source: s.expression.clone(),
                span: s.span.clone(),
                symbol: s.symbol.clone(),
                predicate,
                index_symbol: spec
                    .symbols
                    .get(spec.input.coordinate())
                    .map_or_else(|| text_latex(spec.input.coordinate()), |s| symbol_latex(s)),
                references: s
                    .left
                    .occurrences
                    .iter()
                    .chain(&s.right.occurrences)
                    .cloned()
                    .collect(),
                dependencies: {
                    let mut names = Vec::new();
                    for r in s.left.refs().chain(s.right.refs()) {
                        if spec.definitions.iter().any(|d| d.name == r.name)
                            && !names.contains(&r.name)
                        {
                            names.push(r.name.clone());
                        }
                    }
                    names
                },
                comparison: s.comparison,
                domain,
                rows,
            });
        }
        let columns: Vec<DocumentColumn> = spec
            .definitions
            .iter()
            .filter_map(|d| columns.remove(&d.name))
            .collect();
        let provenance =
            DocumentProvenance::build(self, &input, parameters, &columns, &selections, display);
        Ok(DocumentEvaluation {
            document: self.clone(),
            input,
            data: Arc::new(data),
            provenance,
            columns,
            selections,
            order,
        })
    }
}

fn effective_parameters(
    base: &[(String, f64)],
    overrides: &[(&str, f64)],
) -> Result<Vec<(String, f64)>, DocumentError> {
    let mut parameters = base.to_vec();
    let mut seen = HashSet::new();
    for &(name, value) in overrides {
        if !seen.insert(name) || !value.is_finite() {
            return Err(DocumentError::Override(name.into()));
        }
        let (_, target) = parameters
            .iter_mut()
            .find(|(n, _)| n == name)
            .ok_or_else(|| DocumentError::Override(name.into()))?;
        *target = value;
    }
    Ok(parameters)
}
