use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use crate::{
    CalculationEvaluation, DataError, DataErrorKind as Kind, Error, OrderedData, ScalarCalculation,
    SourceIdentity, calculation::text_latex, data::validate_path,
};

/// The ordered row supplying a scalar operand relative to the output anchor.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum RowOffset {
    /// The anchor row.
    Current,
    /// The next row in ascending coordinate order.
    Next,
}

/// A scalar slot bound to a numeric field at an ordered row offset.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FieldBinding {
    alias: String,
    field: String,
    offset: RowOffset,
}

impl FieldBinding {
    fn new(alias: &str, field: &str, offset: RowOffset) -> Result<Self, DataError> {
        if alias.len() != 1 || !alias.as_bytes()[0].is_ascii_alphabetic() {
            return Err(DataError::unbound(Kind::InvalidBinding(alias.into())));
        }
        validate_path(field, false)
            .map_err(|kind| DataError::unbound(kind).at(field, None, None))?;
        Ok(Self {
            alias: alias.into(),
            field: field.into(),
            offset,
        })
    }

    /// Bind an alias to a numeric field of the current row.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid alias or field path.
    pub fn current(alias: &str, field: &str) -> Result<Self, DataError> {
        Self::new(alias, field, RowOffset::Current)
    }

    /// Bind an alias to a numeric field of the next ordered row.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid alias or field path.
    pub fn next(alias: &str, field: &str) -> Result<Self, DataError> {
        Self::new(alias, field, RowOffset::Next)
    }

    /// Return the scalar slot name.
    pub fn alias(&self) -> &str {
        &self.alias
    }
    /// Return the dotted object path.
    pub fn field(&self) -> &str {
        &self.field
    }
    /// Return the ordered row offset.
    pub fn offset(&self) -> RowOffset {
        self.offset
    }
}

pub(crate) fn binding_latex(binding: &FieldBinding, unit_step: bool) -> String {
    let index = match binding.offset() {
        RowOffset::Current => "n",
        RowOffset::Next if unit_step => "n+1",
        RowOffset::Next => r"\operatorname{succ}(n)",
    };
    format!("{}_{{{index}}}", text_latex(binding.field()))
}

/// A scalar calculation with an exact set of typed field bindings.
#[derive(Debug)]
pub struct SeriesCalculation {
    calculation: ScalarCalculation,
    bindings: Vec<FieldBinding>,
}

impl SeriesCalculation {
    /// Construct a series calculation with exactly the expression's aliases.
    ///
    /// # Errors
    ///
    /// Returns a limit, duplicate, missing or unexpected binding error.
    pub fn new(
        calculation: ScalarCalculation,
        bindings: Vec<FieldBinding>,
    ) -> Result<Self, DataError> {
        if bindings.len() > 52 {
            return Err(DataError::unbound(Kind::LimitExceeded));
        }
        let wrapped = |error| {
            DataError::unbound(Kind::Evaluation {
                calculation_id: calculation.id().into(),
                error,
            })
        };
        let mut supplied = HashSet::with_capacity(bindings.len());
        for binding in &bindings {
            if !supplied.insert(binding.alias()) {
                return Err(wrapped(Error::DuplicateBinding(binding.alias().into())));
            }
        }
        let referenced = calculation.expression().variables();
        for &alias in &referenced {
            if !supplied.contains(alias) {
                return Err(wrapped(Error::MissingBinding(alias.into())));
            }
        }
        for binding in &bindings {
            if !referenced.contains(&binding.alias()) {
                return Err(DataError::unbound(Kind::UnexpectedBinding(
                    binding.alias().into(),
                )));
            }
        }
        Ok(Self {
            calculation,
            bindings,
        })
    }

    /// Return the owned scalar calculation.
    pub fn calculation(&self) -> &ScalarCalculation {
        &self.calculation
    }
    /// Return the bindings in caller order.
    pub fn bindings(&self) -> &[FieldBinding] {
        &self.bindings
    }

    /// Render the expression using fields and the justified ordered offsets.
    pub fn symbolic_latex(&self, data: &OrderedData) -> String {
        let labels: HashMap<&str, String> = self
            .bindings
            .iter()
            .map(|binding| {
                (
                    binding.alias(),
                    binding_latex(binding, data.has_unit_step()),
                )
            })
            .collect();
        self.calculation.expression().labeled_latex(&labels)
    }

    /// Render the safe output symbol and binding-aware expression.
    pub fn definition_latex(&self, data: &OrderedData) -> String {
        format!(
            "{} = {}",
            self.calculation.symbol_latex(),
            self.symbolic_latex(data)
        )
    }

    /// Validate all input fields and evaluate every row of the resulting domain.
    ///
    /// # Errors
    ///
    /// Returns the first field error in row and binding order, or a contextual
    /// scalar error at the failing anchor. No partial result is returned.
    pub fn evaluate(&self, data: &OrderedData) -> Result<SeriesEvaluation, DataError> {
        let mut values = Vec::with_capacity(data.len());
        for row in data.rows() {
            let mut cells = Vec::with_capacity(self.bindings.len());
            for binding in &self.bindings {
                cells.push(row.number(binding.field())?);
            }
            values.push(cells);
        }
        let needs_next = self.bindings.iter().any(|b| b.offset() == RowOffset::Next);
        let len = if needs_next {
            data.len().saturating_sub(1)
        } else {
            data.len()
        };
        let symbolic: Arc<str> = self.symbolic_latex(data).into();
        let definition: Arc<str> =
            format!("{} = {symbolic}", self.calculation.symbol_latex()).into();
        let source = Arc::new(data.source().clone());
        let mut rows = Vec::with_capacity(len);
        for i in 0..len {
            let anchor = &data.rows()[i];
            let mut operands = Vec::with_capacity(self.bindings.len());
            let mut lineage = Vec::with_capacity(self.bindings.len());
            for (column, binding) in self.bindings.iter().enumerate() {
                let index = i + usize::from(binding.offset() == RowOffset::Next);
                let row = &data.rows()[index];
                let value = values[index][column];
                operands.push((binding.alias(), value));
                lineage.push(OperandOrigin {
                    binding: binding.clone(),
                    source: Arc::clone(&source),
                    coordinate: row.coordinate(),
                    original_index: row.original_index(),
                    ordered_index: index,
                    value,
                });
            }
            let evaluation = self.calculation.evaluate(&operands).map_err(|error| {
                DataError::new(
                    Kind::Evaluation {
                        calculation_id: self.calculation.id().into(),
                        error,
                    },
                    data.source().id(),
                )
                .at_row(anchor.original_index(), anchor.coordinate())
            })?;
            rows.push(SeriesRow {
                coordinate: anchor.coordinate(),
                original_index: anchor.original_index(),
                ordered_index: i,
                evaluation,
                lineage,
                symbolic: Arc::clone(&symbolic),
                definition: Arc::clone(&definition),
            });
        }
        Ok(SeriesEvaluation {
            source,
            id: self.calculation.id().into(),
            unit: self.calculation.unit().map(str::to_owned),
            expression_source: self.calculation.expression().source().into(),
            records_path: data.records_path().into(),
            coordinate_path: data.coordinate_path().into(),
            declared_step: data.declared_step(),
            bindings: self.bindings.clone(),
            symbolic,
            definition,
            input_len: data.len(),
            rows,
        })
    }
}

/// An owned successful series and its input and calculation metadata.
#[derive(Debug)]
pub struct SeriesEvaluation {
    source: Arc<SourceIdentity>,
    id: String,
    unit: Option<String>,
    expression_source: String,
    records_path: String,
    coordinate_path: String,
    declared_step: Option<i64>,
    bindings: Vec<FieldBinding>,
    symbolic: Arc<str>,
    definition: Arc<str>,
    input_len: usize,
    rows: Vec<SeriesRow>,
}

impl SeriesEvaluation {
    /// Select matching rows across the complete validated output domain.
    ///
    /// # Errors
    ///
    /// Returns an error if a predicate references an unbound operand alias,
    /// including when the output domain is empty.
    pub fn filter(
        &self,
        predicate: &crate::Predicate,
    ) -> Result<crate::SelectionEvaluation, crate::SelectionError> {
        crate::selection::select(self, predicate)
    }

    /// Return the input source identity.
    pub fn source(&self) -> &SourceIdentity {
        &self.source
    }
    /// Return the calculation identifier.
    pub fn id(&self) -> &str {
        &self.id
    }
    /// Return the optional unit label.
    pub fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }
    /// Return the exact authored scalar expression.
    pub fn expression_source(&self) -> &str {
        &self.expression_source
    }
    /// Return the input records path.
    pub fn records_path(&self) -> &str {
        &self.records_path
    }
    /// Return the input coordinate path.
    pub fn coordinate_path(&self) -> &str {
        &self.coordinate_path
    }
    /// Return the declared input step.
    pub fn declared_step(&self) -> Option<i64> {
        self.declared_step
    }
    /// Return the field bindings in caller order.
    pub fn bindings(&self) -> &[FieldBinding] {
        &self.bindings
    }
    /// Return the version of the evaluating library.
    pub fn software_version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }
    /// Return the binding-aware expression.
    pub fn symbolic_latex(&self) -> &str {
        &self.symbolic
    }
    /// Return the binding-aware named definition.
    pub fn definition_latex(&self) -> &str {
        &self.definition
    }
    /// Return the number of input rows.
    pub fn input_len(&self) -> usize {
        self.input_len
    }
    /// Return the ordered output rows.
    pub fn rows(&self) -> &[SeriesRow] {
        &self.rows
    }
    /// Return the number of output rows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }
    /// Return whether the output domain is empty.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// A successful scalar result anchored to an ordered input row.
#[derive(Debug, Clone)]
pub struct SeriesRow {
    coordinate: i64,
    original_index: usize,
    ordered_index: usize,
    evaluation: CalculationEvaluation,
    lineage: Vec<OperandOrigin>,
    symbolic: Arc<str>,
    definition: Arc<str>,
}

impl SeriesRow {
    /// Return the anchor coordinate.
    pub fn coordinate(&self) -> i64 {
        self.coordinate
    }
    /// Return the anchor's original input position.
    pub fn original_index(&self) -> usize {
        self.original_index
    }
    /// Return the anchor's sorted position.
    pub fn ordered_index(&self) -> usize {
        self.ordered_index
    }
    /// Return the unrounded result.
    pub fn value(&self) -> f64 {
        self.evaluation.value()
    }
    /// Return the original alias-based scalar evaluation.
    pub fn evaluation(&self) -> &CalculationEvaluation {
        &self.evaluation
    }
    /// Return the operand origins in binding order.
    pub fn lineage(&self) -> &[OperandOrigin] {
        &self.lineage
    }
    /// Return the binding-aware expression.
    pub fn symbolic_latex(&self) -> &str {
        &self.symbolic
    }
    /// Return the binding-aware named definition.
    pub fn definition_latex(&self) -> &str {
        &self.definition
    }

    /// Render the binding-aware worked calculation.
    ///
    /// # Errors
    ///
    /// Returns [Error::InvalidPrecision] for more than 15 decimal places.
    pub fn to_latex(&self, decimal_places: u8) -> Result<String, Error> {
        self.evaluation
            .render_with_symbolic(&self.symbolic, decimal_places)
    }
}

/// The exact source and position of one scalar operand.
#[derive(Debug, Clone)]
pub struct OperandOrigin {
    binding: FieldBinding,
    source: Arc<SourceIdentity>,
    coordinate: i64,
    original_index: usize,
    ordered_index: usize,
    value: f64,
}

impl OperandOrigin {
    /// Return the scalar alias.
    pub fn alias(&self) -> &str {
        self.binding.alias()
    }
    /// Return the numeric field path.
    pub fn field(&self) -> &str {
        self.binding.field()
    }
    /// Return the offset relative to the anchor.
    pub fn offset(&self) -> RowOffset {
        self.binding.offset()
    }
    /// Return the immutable source identity.
    pub fn source(&self) -> &SourceIdentity {
        &self.source
    }
    /// Return the operand's coordinate.
    pub fn coordinate(&self) -> i64 {
        self.coordinate
    }
    /// Return the operand's original input position.
    pub fn original_index(&self) -> usize {
        self.original_index
    }
    /// Return the operand's sorted position.
    pub fn ordered_index(&self) -> usize {
        self.ordered_index
    }
    /// Return the exact binary64 operand.
    pub fn value(&self) -> f64 {
        self.value
    }
}
