//! Structured views of a captured document evaluation.
mod math;
use super::{DisplaySettings, DocumentEvaluation, DocumentMatch, DocumentRow};
use crate::{DataError, DataScalar, Error, RowOffset, SourceIdentity, calculation::text_latex};
pub use math::PublishedMath;
use std::{error::Error as StdError, fmt};

/// A borrowed reference to existing document meaning.
#[derive(Debug, Clone, Copy)]
pub enum ValueRef<'a> {
    /// An effective parameter.
    Parameter(&'a str),
    /// An input coordinate.
    Coordinate(i64),
    /// An input field at a coordinate.
    Field {
        /// Dotted path within the input record, such as `midi.number`.
        path: &'a str,
        /// Value of the input ordering key.
        coordinate: i64,
    },
    /// A derived column at a coordinate.
    Column {
        /// Name declared in the document's `derive` section.
        name: &'a str,
        /// Input coordinate at which the column must have a value.
        coordinate: i64,
    },
    /// The first matching coordinate.
    SelectedCoordinate(&'a str),
    /// An input field relative to the first match.
    SelectedField {
        /// Name of the selection whose first match anchors the lookup.
        selection: &'a str,
        /// Dotted field path within the chosen input record.
        path: &'a str,
        /// Read the matching row or its successor in input coordinate order.
        offset: RowOffset,
    },
    /// A derived value at the first match.
    SelectedColumn {
        /// Name of the selection supplying the first matching coordinate.
        selection: &'a str,
        /// Name of the derived column to read at that coordinate.
        column: &'a str,
    },
}

/// A table projection in the caller's requested order.
#[derive(Debug, Clone, Copy)]
pub enum TableColumn<'a> {
    /// The exact input coordinate.
    Coordinate,
    /// An input field.
    Field(&'a str),
    /// A derived column.
    Column(&'a str),
}

/// A numeric series projection.
#[derive(Debug, Clone, Copy)]
pub enum NumericColumn<'a> {
    /// An input field, required to be numeric.
    Field(&'a str),
    /// A derived column.
    Column(&'a str),
}

/// Inclusive coordinate viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoordinateRange {
    first: i64,
    last: i64,
}
impl CoordinateRange {
    /// Construct an inclusive range.
    /// # Errors
    /// Returns InvalidRange when the endpoints are reversed.
    pub fn new(first: i64, last: i64) -> Result<Self, PublicationError> {
        if first > last {
            return Err(PublicationError::InvalidRange { first, last });
        }
        Ok(Self { first, last })
    }
    /// Return the first coordinate.
    pub fn first(self) -> i64 {
        self.first
    }
    /// Return the last coordinate.
    pub fn last(self) -> i64 {
        self.last
    }
    /// Test membership in the viewport.
    pub fn contains(self, coordinate: i64) -> bool {
        (self.first..=self.last).contains(&coordinate)
    }
}

/// A scalar value, retained independently of its formatted text.
pub type PublishedScalar = DataScalar;

/// The origin of a published cell.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum CellOrigin {
    /// An effective parameter.
    Parameter {
        /// Name of the parameter whose effective value was published.
        name: String,
    },
    /// A source field, including coordinates and positions in the captured input.
    Raw {
        /// Identity of the input captured by the evaluation.
        source: SourceIdentity,
        /// Dotted path to the field in its source record.
        path: String,
        /// Value of the ordering key for the source record.
        coordinate: i64,
        /// Zero-based position before sorting the input.
        original_index: usize,
        /// Zero-based position after sorting by coordinate, before clipping.
        ordered_index: usize,
    },
    /// An evaluated row with its actual operands.
    Derived(DocumentRow),
}

/// A self-contained published value.
#[derive(Debug, Clone)]
pub struct PublishedCell {
    value: PublishedScalar,
    text: String,
    unit: Option<String>,
    display: DisplaySettings,
    run_identity: String,
    origin: CellOrigin,
}
impl PublishedCell {
    /// Return the unrounded value.
    pub fn value(&self) -> &PublishedScalar {
        &self.value
    }
    /// Return plain text at the captured display precision, without the unit.
    pub fn text(&self) -> &str {
        &self.text
    }
    /// Return the optional unit label.
    pub fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }
    /// Return the display settings.
    pub fn display(&self) -> DisplaySettings {
        self.display
    }
    /// Return the identity of the captured run.
    pub fn run_identity(&self) -> &str {
        &self.run_identity
    }
    /// Return the actual origin.
    pub fn origin(&self) -> &CellOrigin {
        &self.origin
    }
    /// Render text and its optional unit as escaped HTML text.
    pub fn to_html(&self) -> String {
        let mut out = String::new();
        for c in self.labelled_text().chars() {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&#39;"),
                other => out.push(other),
            }
        }
        out
    }
    /// Render escaped LaTeX text without math delimiters.
    pub fn to_latex(&self) -> String {
        text_latex(&self.labelled_text())
    }
    fn labelled_text(&self) -> String {
        self.unit
            .as_ref()
            .map_or_else(|| self.text.clone(), |u| format!("{} {u}", self.text))
    }
}

/// A row of a published table.
#[derive(Debug, Clone)]
pub struct TableRow {
    coordinate: i64,
    cells: Vec<PublishedCell>,
}
impl TableRow {
    /// Return the anchor coordinate.
    pub fn coordinate(&self) -> i64 {
        self.coordinate
    }
    /// Return cells in projection order.
    pub fn cells(&self) -> &[PublishedCell] {
        &self.cells
    }
}

/// A table with its complete pre-viewport domain.
#[derive(Debug, Clone)]
pub struct PublishedTable {
    domain: Vec<i64>,
    rows: Vec<TableRow>,
    run_identity: String,
    display: DisplaySettings,
}
impl PublishedTable {
    /// Return all valid coordinates before clipping.
    pub fn domain(&self) -> &[i64] {
        &self.domain
    }
    /// Return visible rows.
    pub fn rows(&self) -> &[TableRow] {
        &self.rows
    }
    /// Return the run identity.
    pub fn run_identity(&self) -> &str {
        &self.run_identity
    }
    /// Return the display settings.
    pub fn display(&self) -> DisplaySettings {
        self.display
    }
}

/// An unrounded numeric point and its cell lineage.
#[derive(Debug, Clone)]
pub struct ChartPoint {
    coordinate: i64,
    y: f64,
    original_index: usize,
    ordered_index: usize,
    cell: PublishedCell,
}
impl ChartPoint {
    /// Return the exact integer x coordinate.
    pub fn coordinate(&self) -> i64 {
        self.coordinate
    }
    /// Return the unrounded y value.
    pub fn y(&self) -> f64 {
        self.y
    }
    /// Return the original input position.
    pub fn original_index(&self) -> usize {
        self.original_index
    }
    /// Return the ordered input position.
    pub fn ordered_index(&self) -> usize {
        self.ordered_index
    }
    /// Return the typed cell.
    pub fn cell(&self) -> &PublishedCell {
        &self.cell
    }
}

/// A numeric series with its complete pre-viewport domain.
#[derive(Debug, Clone)]
pub struct PublishedSeries {
    domain: Vec<i64>,
    points: Vec<ChartPoint>,
    run_identity: String,
    display: DisplaySettings,
}
impl PublishedSeries {
    /// Return all valid coordinates before clipping.
    pub fn domain(&self) -> &[i64] {
        &self.domain
    }
    /// Return visible points.
    pub fn points(&self) -> &[ChartPoint] {
        &self.points
    }
    /// Return the run identity.
    pub fn run_identity(&self) -> &str {
        &self.run_identity
    }
    /// Return the display settings.
    pub fn display(&self) -> DisplaySettings {
        self.display
    }
}

/// A globally selected point, including when it is outside the viewport.
#[derive(Debug, Clone)]
pub struct Annotation {
    selection: String,
    matched: DocumentMatch,
    point: ChartPoint,
    run_identity: String,
    visible: bool,
}
impl Annotation {
    /// Return the selection name.
    pub fn selection(&self) -> &str {
        &self.selection
    }
    /// Return the actual first match.
    pub fn matched(&self) -> &DocumentMatch {
        &self.matched
    }
    /// Return the point at the match.
    pub fn point(&self) -> &ChartPoint {
        &self.point
    }
    /// Return the run identity.
    pub fn run_identity(&self) -> &str {
        &self.run_identity
    }
    /// Return whether the point lies inside the viewport.
    pub fn visible(&self) -> bool {
        self.visible
    }
}

/// A structured publication failure.
#[derive(Debug)]
#[non_exhaustive]
pub enum PublicationError {
    /// An unknown parameter, column or selection.
    UnknownName(String),
    /// No input or derived row at the requested coordinate.
    UnavailableCoordinate(i64),
    /// A reversed viewport.
    InvalidRange {
        /// Requested inclusive start, greater than the end.
        first: i64,
        /// Requested inclusive end.
        last: i64,
    },
    /// An invalid projection such as an empty table.
    InvalidProjection,
    /// A referenced selection has no match.
    NoMatch(String),
    /// A contextual source data error.
    Data(DataError),
    /// A character forbidden by XML 1.0.
    InvalidXmlText(char),
    /// A formatting failure.
    Format(Error),
}
impl fmt::Display for PublicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownName(n) => write!(f, "unknown name {n}"),
            Self::UnavailableCoordinate(n) => write!(f, "unavailable coordinate {n}"),
            Self::InvalidRange { first, last } => write!(f, "invalid range {first}..={last}"),
            Self::InvalidProjection => f.write_str("invalid projection"),
            Self::NoMatch(n) => write!(f, "no match for {n}"),
            Self::InvalidXmlText(c) => write!(f, "character {c:?} is forbidden in XML 1.0"),
            Self::Data(e) => write!(f, "{e}"),
            Self::Format(e) => write!(f, "{e}"),
        }
    }
}
impl StdError for PublicationError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Data(e) => Some(e),
            Self::Format(e) => Some(e),
            _ => None,
        }
    }
}
impl From<DataError> for PublicationError {
    fn from(e: DataError) -> Self {
        Self::Data(e)
    }
}

/// A borrowed facade over one successful evaluation.
#[derive(Debug, Clone, Copy)]
pub struct Publication<'a> {
    run: &'a DocumentEvaluation,
}
impl<'a> Publication<'a> {
    pub(super) fn new(run: &'a DocumentEvaluation) -> Self {
        Self { run }
    }
    fn display(self) -> DisplaySettings {
        self.run.provenance.display()
    }
    fn identity(self) -> &'a str {
        self.run.provenance.identity()
    }
    fn cell(
        self,
        value: PublishedScalar,
        unit: Option<String>,
        origin: CellOrigin,
    ) -> PublishedCell {
        let text = match &value {
            DataScalar::Number(n) => {
                format!("{:.*}", usize::from(self.display().decimal_places()), n)
            }
            DataScalar::Integer(n) => n.to_string(),
            DataScalar::Text(s) => s.clone(),
        };
        PublishedCell {
            value,
            text,
            unit,
            display: self.display(),
            run_identity: self.identity().into(),
            origin,
        }
    }
    fn index(self, coordinate: i64) -> Result<usize, PublicationError> {
        self.run
            .data
            .rows()
            .binary_search_by_key(&coordinate, |r| r.coordinate())
            .map_err(|_| PublicationError::UnavailableCoordinate(coordinate))
    }
    fn raw(
        self,
        path: &str,
        coordinate: i64,
        coordinate_cell: bool,
    ) -> Result<PublishedCell, PublicationError> {
        let i = self.index(coordinate)?;
        let row = &self.run.data.rows()[i];
        let path = if coordinate_cell {
            self.run.data.coordinate_path()
        } else {
            path
        };
        let value = if coordinate_cell {
            DataScalar::Integer(coordinate)
        } else {
            row.scalar(path)?
        };
        Ok(self.cell(
            value,
            None,
            CellOrigin::Raw {
                source: row.source().clone(),
                path: path.into(),
                coordinate,
                original_index: row.original_index(),
                ordered_index: i,
            },
        ))
    }
    fn column(self, name: &str) -> Result<&'a super::DocumentColumn, PublicationError> {
        self.run
            .column(name)
            .ok_or_else(|| PublicationError::UnknownName(name.into()))
    }
    fn selected(self, name: &str) -> Result<&'a DocumentMatch, PublicationError> {
        self.run
            .selection(name)
            .ok_or_else(|| PublicationError::UnknownName(name.into()))?
            .first()
            .ok_or_else(|| PublicationError::NoMatch(name.into()))
    }
    fn derived(self, name: &str, coordinate: i64) -> Result<PublishedCell, PublicationError> {
        let column = self.column(name)?;
        let row = column
            .row(coordinate)
            .ok_or(PublicationError::UnavailableCoordinate(coordinate))?;
        Ok(self.cell(
            DataScalar::Number(row.value()),
            column.unit().map(str::to_owned),
            CellOrigin::Derived(row.clone()),
        ))
    }
    /// Resolve a reference against the complete run.
    /// # Errors
    /// Returns an unknown name, unavailable coordinate, absent match or contextual data failure.
    pub fn resolve(self, reference: ValueRef<'_>) -> Result<PublishedCell, PublicationError> {
        match reference {
            ValueRef::Parameter(name) => {
                let (_, value) = self
                    .run
                    .parameters()
                    .iter()
                    .find(|(n, _)| n == name)
                    .ok_or_else(|| PublicationError::UnknownName(name.into()))?;
                Ok(self.cell(
                    DataScalar::Number(*value),
                    None,
                    CellOrigin::Parameter { name: name.into() },
                ))
            }
            ValueRef::Coordinate(c) => self.raw("", c, true),
            ValueRef::Field { path, coordinate } => self.raw(path, coordinate, false),
            ValueRef::Column { name, coordinate } => self.derived(name, coordinate),
            ValueRef::SelectedCoordinate(s) => self.raw("", self.selected(s)?.coordinate(), true),
            ValueRef::SelectedField {
                selection,
                path,
                offset,
            } => {
                let matched = self.selected(selection)?;
                let i = matched.ordered_index() + usize::from(offset == RowOffset::Next);
                let coordinate = self
                    .run
                    .data
                    .rows()
                    .get(i)
                    .ok_or(PublicationError::UnavailableCoordinate(
                        matched.coordinate(),
                    ))?
                    .coordinate();
                self.raw(path, coordinate, false)
            }
            ValueRef::SelectedColumn { selection, column } => {
                self.derived(column, self.selected(selection)?.coordinate())
            }
        }
    }
    fn validate(self, columns: &[TableColumn<'_>]) -> Result<(), PublicationError> {
        if columns.is_empty() {
            return Err(PublicationError::InvalidProjection);
        }
        for c in columns {
            match c {
                TableColumn::Column(n) => {
                    self.column(n)?;
                }
                TableColumn::Field(p) => {
                    crate::data::validate_path(p, false).map_err(|kind| {
                        DataError::new(kind, self.run.data.source().id()).at(p, None, None)
                    })?;
                }
                TableColumn::Coordinate => {}
            }
        }
        Ok(())
    }
    fn domain(self, columns: &[TableColumn<'_>]) -> Vec<i64> {
        self.run
            .data
            .rows()
            .iter()
            .map(|r| r.coordinate())
            .filter(|&coordinate| {
                columns.iter().all(|c| match c {
                    TableColumn::Column(n) => self
                        .run
                        .column(n)
                        .and_then(|col| col.row(coordinate))
                        .is_some(),
                    _ => true,
                })
            })
            .collect()
    }
    fn at(
        self,
        column: TableColumn<'_>,
        coordinate: i64,
    ) -> Result<PublishedCell, PublicationError> {
        self.resolve(match column {
            TableColumn::Coordinate => ValueRef::Coordinate(coordinate),
            TableColumn::Field(path) => ValueRef::Field { path, coordinate },
            TableColumn::Column(name) => ValueRef::Column { name, coordinate },
        })
    }
    /// Project a table over the intersection of requested derived domains.
    /// # Errors
    /// Returns an invalid projection, unknown name or contextual data error.
    pub fn table(
        self,
        columns: &[TableColumn<'_>],
        viewport: Option<CoordinateRange>,
    ) -> Result<PublishedTable, PublicationError> {
        self.validate(columns)?;
        let domain = self.domain(columns);
        let rows = domain
            .iter()
            .copied()
            .filter(|&c| viewport.is_none_or(|v| v.contains(c)))
            .map(|coordinate| {
                Ok(TableRow {
                    coordinate,
                    cells: columns
                        .iter()
                        .map(|&c| self.at(c, coordinate))
                        .collect::<Result<_, PublicationError>>()?,
                })
            })
            .collect::<Result<_, PublicationError>>()?;
        Ok(PublishedTable {
            domain,
            rows,
            run_identity: self.identity().into(),
            display: self.display(),
        })
    }
    fn numeric_column(column: NumericColumn<'_>) -> TableColumn<'_> {
        match column {
            NumericColumn::Field(p) => TableColumn::Field(p),
            NumericColumn::Column(n) => TableColumn::Column(n),
        }
    }
    fn point(
        self,
        column: TableColumn<'_>,
        coordinate: i64,
    ) -> Result<ChartPoint, PublicationError> {
        let ordered_index = self.index(coordinate)?;
        let row = &self.run.data.rows()[ordered_index];
        let cell = self.at(column, coordinate)?;
        let y = match cell.value() {
            DataScalar::Number(n) => *n,
            DataScalar::Integer(n) => *n as f64,
            DataScalar::Text(_) => {
                let path = match column {
                    TableColumn::Field(p) => p,
                    _ => return Err(PublicationError::InvalidProjection),
                };
                return Err(
                    DataError::new(crate::DataErrorKind::WrongType, row.source().id())
                        .at(path, Some(row.original_index()), Some(coordinate))
                        .into(),
                );
            }
        };
        Ok(ChartPoint {
            coordinate,
            y,
            original_index: row.original_index(),
            ordered_index,
            cell,
        })
    }
    /// Project unrounded numeric points, preserving the full valid domain.
    /// # Errors
    /// Returns unknown name, invalid path or a contextual numeric data error.
    pub fn series(
        self,
        column: NumericColumn<'_>,
        viewport: Option<CoordinateRange>,
    ) -> Result<PublishedSeries, PublicationError> {
        let column = Self::numeric_column(column);
        self.validate(&[column])?;
        let domain = self.domain(&[column]);
        // Validate every value in the complete domain before clipping.
        let points = domain
            .iter()
            .map(|&c| self.point(column, c))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .filter(|p| viewport.is_none_or(|v| v.contains(p.coordinate)))
            .collect();
        Ok(PublishedSeries {
            domain,
            points,
            run_identity: self.identity().into(),
            display: self.display(),
        })
    }
    /// Resolve the first global match, then determine visibility.
    /// # Errors
    /// Returns an unknown name, absent match, unavailable coordinate or data failure.
    pub fn annotation(
        self,
        selection: &str,
        column: NumericColumn<'_>,
        viewport: Option<CoordinateRange>,
    ) -> Result<Annotation, PublicationError> {
        let matched = self.selected(selection)?.clone();
        let column = Self::numeric_column(column);
        self.validate(&[column])?;
        let point = self.point(column, matched.coordinate())?;
        Ok(Annotation {
            selection: selection.into(),
            visible: viewport.is_none_or(|v| v.contains(matched.coordinate())),
            matched,
            point,
            run_identity: self.identity().into(),
        })
    }
}
