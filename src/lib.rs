//! Evaluate a calculation once and use the same result in prose, tables,
//! charts and mathematical notation.
//!
//! Use [`Expression`] for a scalar formula or [`Document`] for a named set
//! of calculations over ordered data. A [`DocumentEvaluation`] captures
//! the inputs and results. Its [`Publication`] provides numeric series,
//! formatted cells, LaTeX and MathML.
//!
//! # Publish a worked calculation
//!
//! Find the first consecutive harmonics less than 100 cents apart.
//! Replay the same document with a 90-cent threshold, keeping the original
//! evaluation available for comparison.
//!
//! ```
//! use mathscribe::{Document, NumericColumn};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let source = r#"
//! schema = 1
//! id = "harmonics"
//! [domain]
//! variable = "n"
//! start = 1
//! end = 32
//! step = 1
//! [parameters]
//! threshold = 100
//! [symbols]
//! n = "n"
//! interval = "I"
//! threshold = "τ"
//! [derive.interval]
//! expression = "1200 * log2((n + 1) / n)"
//! description = "Interval between adjacent harmonics"
//! unit = "cents"
//! [select.below]
//! first = "interval < threshold"
//! symbol = "s"
//! "#;
//! let original = Document::parse("harmonics.toml", source)?.evaluate_generated(&[])?;
//! let edited = original.replay(&[("threshold", 90.0)])?;
//! for (run, n, cents) in [(&original, 17, "98.95"), (&edited, 19, "88.80")] {
//!     let views = run.publication();
//!     let mark = views.annotation("below", NumericColumn::Column("interval"), None)?;
//!     let point = mark.point();
//!     assert_eq!(point.coordinate(), n);
//!     assert_eq!(point.cell().text(), cents);
//!     let worked = views.worked("interval", point.coordinate())?;
//!     println!("{}", worked.latex());
//!     println!("{}", worked.mathml());
//! }
//! # Ok(())
//! # }
//! ```
//!
//! The selection compares unrounded values. Formatting controls how many
//! decimal places the reader sees. For external JSON data, supply a
//! [`DataResolver`] to [`Document::evaluate`].
//!
//! # Ordered input
//!
//! Load ordered data from owned JSON bytes.
//!
//! ```
//! use mathscribe::{InputSource, OrderedData};
//! let bytes = br#"[{"n":2,"v":4.5},{"n":1,"v":3.0}]"#;
//! let source = InputSource::new("measurements", "v1", "sample", bytes)?;
//! let data = OrderedData::from_json(source, "", "n", Some(1))?;
//! assert!(data.has_unit_step());
//! assert_eq!(data.rows()[0].original_index(), 1);
//! assert_eq!(data.rows()[0].number("v")?, 3.0);
//! # Ok::<(), mathscribe::DataError>(())
//! ```
//!
//! # Scalar expressions
//!
//! Evaluate and typeset the same authored scalar expression.
//!
//! ```
//! use mathscribe::Expression;
//! let expression = Expression::parse("log2(b / a)")?;
//! assert_eq!(expression.evaluate(&[("a", 1.0), ("b", 8.0)])?, 3.0);
//! assert_eq!(expression.to_latex(), r"\log_{2}\left(\frac{b}{a}\right)");
//! let record = expression.evaluate_record(&[("a", 1.0), ("b", 8.0)])?;
//! assert_eq!(record.value(), 3.0);
//! assert!(record.to_latex(2)?.ends_with(r"\approx 3.00"));
//! # Ok::<(), mathscribe::Error>(())
//! ```
//!
//! # Named calculations
//!
//! ```
//! use mathscribe::{Expression, ScalarCalculation};
//! let calculation = ScalarCalculation::new(
//!     "growth", "g", "Growth", Some("doublings"), Expression::parse("log2(b / a)")?
//! )?;
//! let result = calculation.evaluate(&[("a", 1.0), ("b", 8.0)])?;
//! assert_eq!(result.value(), 3.0);
//! assert!(result.to_latex(0)?.ends_with(r"\approx 3 \,\text{doublings}"));
//! # Ok::<(), mathscribe::Error>(())
//! ```
//!
//! # Ordered calculations
//!
//! Bind a scalar expression to adjacent ordered fields.
//!
//! ```
//! use mathscribe::{Expression, FieldBinding, InputSource, OrderedData, ScalarCalculation, SeriesCalculation};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let source = InputSource::new("sensor", "v1", "sample", br#"[{"n":2,"v":6},{"n":1,"v":3}]"#)?;
//! let data = OrderedData::from_json(source, "", "n", Some(1))?;
//! let scalar = ScalarCalculation::new("ratio", "r", "Ratio", None, Expression::parse("b / a")?)?;
//! let calculation = SeriesCalculation::new(scalar, vec![
//!     FieldBinding::current("a", "v")?, FieldBinding::next("b", "v")?,
//! ])?;
//! let result = calculation.evaluate(&data)?;
//! assert_eq!(result.rows()[0].value(), 2.0);
//! assert_eq!(result.rows()[0].lineage()[1].coordinate(), 2);
//! # Ok(())
//! # }
//! ```
//!
//! # Selections
//!
//! Select unrounded results while retaining their original operands.
//!
//! ```
//! use mathscribe::{Comparison, Expression, FieldBinding, InputSource, OrderedData,
//!     Predicate, PredicateValue, ScalarCalculation, SeriesCalculation};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let source = InputSource::new("sensor", "v1", "sample", br#"[{"n":2,"v":6},{"n":1,"v":3}]"#)?;
//! let data = OrderedData::from_json(source, "", "n", Some(1))?;
//! let scalar = ScalarCalculation::new("reading", "r", "Reading", None, Expression::parse("a")?)?;
//! let series = SeriesCalculation::new(scalar, vec![FieldBinding::current("a", "v")?])?.evaluate(&data)?;
//! let predicate = Predicate::new(PredicateValue::Result, Comparison::Greater, PredicateValue::Constant(4.0))?;
//! let selection = series.filter(&predicate)?;
//! let row = selection.first().expect("one reading exceeds four");
//! assert_eq!(row.coordinate(), 2);
//! assert_eq!(row.lineage()[0].value(), 6.0);
//! # Ok(())
//! # }
//! ```
//!
//! # Reductions
//!
//! Reduce an explicit selection of readings.
//!
//! ```
//! use mathscribe::{Comparison, Expression, FieldBinding, InputSource, OrderedData,
//!     Predicate, PredicateValue, ScalarCalculation, SeriesCalculation};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let source = InputSource::new("sensor", "v1", "sample", br#"[{"n":1,"v":3},{"n":2,"v":6}]"#)?;
//! let data = OrderedData::from_json(source, "", "n", Some(1))?;
//! let scalar = ScalarCalculation::new("reading", "r", "Reading", None, Expression::parse("a")?)?;
//! let series = SeriesCalculation::new(scalar, vec![FieldBinding::current("a", "v")?])?.evaluate(&data)?;
//! let predicate = Predicate::new(PredicateValue::Result, Comparison::Greater, PredicateValue::Constant(4.0))?;
//! let selected = series.filter(&predicate)?;
//! assert_eq!(selected.count(), 1);
//! assert_eq!(selected.minimum().map(|row| row.coordinate()), Some(2));
//! assert_eq!(selected.mean(), Some(6.0));
//! # Ok(())
//! # }
//! ```

mod aggregation;
mod calculation;
mod data;
mod data_error;
mod evaluation;
mod expression;
mod mathml;
mod selection;
mod series;

pub use calculation::{CalculationEvaluation, ScalarCalculation};
pub use data::{DataScalar, InputSource, OrderedData, OrderedRow, SourceIdentity};
pub use data_error::{DataError, DataErrorKind};
pub use evaluation::Evaluation;
pub use expression::Error;
use expression::Node;
pub use selection::{Comparison, Predicate, PredicateValue, SelectionError, SelectionEvaluation};
pub use series::{
    FieldBinding, OperandOrigin, RowOffset, SeriesCalculation, SeriesEvaluation, SeriesRow,
};

/// An immutable authored expression and its validated structure.
#[derive(Debug)]
pub struct Expression {
    source: String,
    root: Node,
}

impl Expression {
    /// Parse a scalar expression, retaining its exact source.
    ///
    /// # Errors
    ///
    /// Returns an error for exceeded limits, invalid syntax, unsupported
    /// functions, incorrect arity or non-finite literals.
    pub fn parse(source: &str) -> Result<Self, Error> {
        let root = expression::parse(source)?;
        Ok(Self {
            source: source.to_owned(),
            root,
        })
    }

    /// Return the exact authored source.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Evaluate with the supplied bindings in their given order.
    ///
    /// # Errors
    ///
    /// Returns an error for duplicate, missing or non-finite bindings,
    /// division by zero, an invalid logarithm domain or non-finite arithmetic.
    pub fn evaluate(&self, bindings: &[(&str, f64)]) -> Result<f64, Error> {
        expression::evaluate(&self.root, bindings)
    }

    /// Evaluate and retain an immutable snapshot of the successful calculation.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::evaluate`]. No record is produced on failure.
    pub fn evaluate_record(&self, bindings: &[(&str, f64)]) -> Result<Evaluation, Error> {
        let (value, substituted) = expression::evaluate_substituted(&self.root, bindings)?;
        Ok(Evaluation::new(
            self.source.clone(),
            value,
            bindings,
            self.to_latex(),
            substituted,
        ))
    }

    pub(crate) fn variables(&self) -> Vec<&str> {
        expression::variables(&self.root)
    }

    pub(crate) fn labeled_latex(&self, labels: &std::collections::HashMap<&str, String>) -> String {
        expression::labeled_latex(&self.root, labels)
    }

    /// Render a LaTeX fragment without math delimiters.
    pub fn to_latex(&self) -> String {
        expression::latex(&self.root)
    }
}

mod document;
pub use document::{
    Annotation, CellOrigin, ChartPoint, CoordinateRange, DataRequest, DataResolver,
    DisplaySettings, Document, DocumentColumn, DocumentError, DocumentEvaluation, DocumentMatch,
    DocumentOperand, DocumentOrigin, DocumentProvenance, DocumentReference, DocumentRow,
    DocumentSelection, FieldOrigin, GeneratedDomain, InputKind, NumericColumn, ParameterOrigin,
    ProvenanceNode, ProvenanceNodeKind, Publication, PublicationError, PublishedCell,
    PublishedMath, PublishedScalar, PublishedSeries, PublishedTable, TableColumn, TableRow,
    ValueRef,
};
