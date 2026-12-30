use std::fmt;

use crate::{
    FieldBinding, SeriesEvaluation, SeriesRow, SourceIdentity, calculation::text_latex,
    series::binding_latex,
};

/// A numeric comparison between two predicate values.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum Comparison {
    /// Strictly less than.
    Less,
    /// Less than or equal to.
    LessOrEqual,
    /// Numerically equal, including either sign of zero.
    Equal,
    /// Numerically unequal.
    NotEqual,
    /// Greater than or equal to.
    GreaterOrEqual,
    /// Strictly greater than.
    Greater,
}

impl Comparison {
    pub(crate) fn test(self, left: f64, right: f64) -> bool {
        match self {
            Self::Less => left < right,
            Self::LessOrEqual => left <= right,
            Self::Equal => left == right,
            Self::NotEqual => left != right,
            Self::GreaterOrEqual => left >= right,
            Self::Greater => left > right,
        }
    }

    pub(crate) fn latex(self) -> &'static str {
        match self {
            Self::Less => "<",
            Self::LessOrEqual => r"\le",
            Self::Equal => "=",
            Self::NotEqual => r"\ne",
            Self::GreaterOrEqual => r"\ge",
            Self::Greater => ">",
        }
    }
}

/// One side of a predicate, interpreted against the original series.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum PredicateValue {
    /// The unrounded calculated result.
    Result,
    /// A scalar operand alias in the series bindings.
    Operand(String),
    /// A finite binary64 constant.
    Constant(f64),
}

/// A validated comparison of two values.
#[derive(Debug, Clone, PartialEq)]
pub struct Predicate {
    left: PredicateValue,
    comparison: Comparison,
    right: PredicateValue,
}

impl Predicate {
    /// Construct a predicate with finite constants and single-letter aliases.
    ///
    /// # Errors
    ///
    /// Returns an error for a non-finite constant or an alias that is not one
    /// ASCII letter. Binding existence is checked when filtering a series.
    pub fn new(
        left: PredicateValue,
        comparison: Comparison,
        right: PredicateValue,
    ) -> Result<Self, SelectionError> {
        for value in [&left, &right] {
            match value {
                PredicateValue::Constant(n) if !n.is_finite() => {
                    return Err(SelectionError::NonFiniteConstant);
                }
                PredicateValue::Operand(alias)
                    if alias.len() != 1 || !alias.as_bytes()[0].is_ascii_alphabetic() =>
                {
                    return Err(SelectionError::InvalidAlias(alias.clone()));
                }
                _ => {}
            }
        }
        Ok(Self {
            left,
            comparison,
            right,
        })
    }

    /// Return the left operand.
    pub fn left(&self) -> &PredicateValue {
        &self.left
    }
    /// Return the comparison.
    pub fn comparison(&self) -> Comparison {
        self.comparison
    }
    /// Return the right operand.
    pub fn right(&self) -> &PredicateValue {
        &self.right
    }
}

/// A predicate construction or binding failure.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum SelectionError {
    /// A constant was infinite or NaN.
    NonFiniteConstant,
    /// An operand alias was not one ASCII letter.
    InvalidAlias(String),
    /// An operand alias was absent from the series bindings.
    UnknownAlias(String),
}

impl fmt::Display for SelectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteConstant => f.write_str("predicate constant must be finite"),
            Self::InvalidAlias(alias) => write!(f, "invalid predicate alias {alias:?}"),
            Self::UnknownAlias(alias) => write!(f, "unknown predicate alias {alias:?}"),
        }
    }
}

impl std::error::Error for SelectionError {}

/// An immutable selection with complete selected rows and original domain.
#[derive(Debug)]
pub struct SelectionEvaluation {
    predicate: Predicate,
    source: SourceIdentity,
    id: String,
    unit: Option<String>,
    expression_source: String,
    records_path: String,
    coordinate_path: String,
    declared_step: Option<i64>,
    bindings: Vec<FieldBinding>,
    input_len: usize,
    domain: Vec<i64>,
    rows: Vec<SeriesRow>,
    predicate_latex: String,
}

enum Resolved {
    Result,
    Operand(usize),
    Constant(f64),
}

impl Resolved {
    fn value(&self, row: &SeriesRow) -> f64 {
        match self {
            Self::Result => row.value(),
            Self::Operand(index) => row.lineage()[*index].value(),
            Self::Constant(value) => *value,
        }
    }
}

fn resolve(value: &PredicateValue, series: &SeriesEvaluation) -> Result<Resolved, SelectionError> {
    match value {
        PredicateValue::Result => Ok(Resolved::Result),
        PredicateValue::Constant(n) => Ok(Resolved::Constant(*n)),
        PredicateValue::Operand(alias) => series
            .bindings()
            .iter()
            .position(|b| b.alias() == alias)
            .map(Resolved::Operand)
            .ok_or_else(|| SelectionError::UnknownAlias(alias.clone())),
    }
}

pub(crate) fn constant_latex(value: f64) -> String {
    let magnitude = value.abs().to_string();
    let magnitude = if magnitude.len() > 20 {
        let scientific = format!("{:e}", value.abs());
        match scientific.split_once('e') {
            Some((mantissa, exponent)) => format!(r"{mantissa} \times 10^{{{exponent}}}"),
            None => magnitude,
        }
    } else {
        magnitude
    };
    if value.is_sign_negative() {
        format!(r"\left(-{magnitude}\right)")
    } else {
        magnitude
    }
}

fn value_latex(value: &Resolved, series: &SeriesEvaluation) -> String {
    match value {
        Resolved::Result => format!("{}_{{n}}", text_latex(series.id())),
        Resolved::Constant(n) => constant_latex(*n),
        Resolved::Operand(index) => binding_latex(
            &series.bindings()[*index],
            series.declared_step() == Some(1) && series.input_len() >= 2,
        ),
    }
}

pub(crate) fn select(
    series: &SeriesEvaluation,
    predicate: &Predicate,
) -> Result<SelectionEvaluation, SelectionError> {
    let left = resolve(predicate.left(), series)?;
    let right = resolve(predicate.right(), series)?;
    let domain = series.rows().iter().map(SeriesRow::coordinate).collect();
    let rows = series
        .rows()
        .iter()
        .filter(|row| {
            predicate
                .comparison()
                .test(left.value(row), right.value(row))
        })
        .cloned()
        .collect();
    let predicate_latex = format!(
        "{} {} {}",
        value_latex(&left, series),
        predicate.comparison().latex(),
        value_latex(&right, series)
    );
    Ok(SelectionEvaluation {
        predicate: predicate.clone(),
        source: series.source().clone(),
        id: series.id().into(),
        unit: series.unit().map(str::to_owned),
        expression_source: series.expression_source().into(),
        records_path: series.records_path().into(),
        coordinate_path: series.coordinate_path().into(),
        declared_step: series.declared_step(),
        bindings: series.bindings().to_vec(),
        input_len: series.input_len(),
        domain,
        rows,
        predicate_latex,
    })
}

pub(crate) fn coordinates_latex(coordinates: impl Iterator<Item = i64>) -> String {
    let items: Vec<_> = coordinates.map(|n| n.to_string()).collect();
    if items.is_empty() {
        r"\varnothing".into()
    } else {
        format!(r"\{{{}\}}", items.join(", "))
    }
}

impl SelectionEvaluation {
    /// Return the validated predicate.
    pub fn predicate(&self) -> &Predicate {
        &self.predicate
    }
    /// Return the original input identity.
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
    /// Return the authored scalar expression.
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
    /// Return the original field bindings.
    pub fn bindings(&self) -> &[FieldBinding] {
        &self.bindings
    }
    /// Return the number of input rows.
    pub fn input_len(&self) -> usize {
        self.input_len
    }
    /// Return the version of the evaluating library.
    pub fn software_version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }
    /// Return all valid output coordinates before selection.
    pub fn domain(&self) -> &[i64] {
        &self.domain
    }
    /// Return selected rows in ascending coordinate order.
    pub fn rows(&self) -> &[SeriesRow] {
        &self.rows
    }
    /// Return the first selected row, if any.
    pub fn first(&self) -> Option<&SeriesRow> {
        self.rows.first()
    }
    /// Return the number of selected rows, including equal-valued rows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }
    /// Return whether no rows matched.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    /// Render the predicate using its actual result or bound field labels.
    pub fn predicate_latex(&self) -> &str {
        &self.predicate_latex
    }
    /// Render the exact valid domain and selected coordinates.
    pub fn filter_latex(&self) -> String {
        format!(
            r"D = {},\quad \{{n \in D \mid {}\}} = {}",
            coordinates_latex(self.domain.iter().copied()),
            self.predicate_latex,
            coordinates_latex(self.rows.iter().map(SeriesRow::coordinate))
        )
    }
    /// Render the first matching coordinate, or an explicit no-match statement.
    pub fn first_latex(&self) -> String {
        match self.first() {
            Some(row) => format!(
                r"\min\{{n \in D \mid {}\}} = {}",
                self.predicate_latex,
                row.coordinate()
            ),
            None => format!(
                r"\text{{no match in }} D = {}",
                coordinates_latex(self.domain.iter().copied())
            ),
        }
    }
}
