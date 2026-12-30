use std::fmt;

/// The category of a bounded data ingestion or numeric field failure.
#[derive(Debug, PartialEq)]
#[non_exhaustive]
pub enum DataErrorKind {
    /// A resource limit was exceeded.
    LimitExceeded,
    /// The supplied bytes are not valid JSON.
    InvalidJson,
    /// A dotted object path is invalid.
    InvalidPath,
    /// A required object member is absent.
    MissingField,
    /// A required member is null.
    NullField,
    /// A literal dotted member makes descent ambiguous.
    AmbiguousPath,
    /// A value has an unexpected JSON type.
    WrongType,
    /// A coordinate is not a safe integer token.
    InvalidCoordinate,
    /// Two rows have the same coordinate.
    DuplicateCoordinate,
    /// The declared step is nonpositive.
    InvalidStep,
    /// A checked adjacent step overflowed.
    StepOverflow,
    /// A non-finite numeric conversion was requested.
    NonFinite,
    /// An integer cannot be represented in the safe integer range.
    InexactInteger,
    /// A nonzero decimal underflowed to zero.
    UnrepresentableNumber,
    /// A scalar alias is not one ASCII letter.
    InvalidBinding(String),
    /// A supplied alias is unused by the expression.
    UnexpectedBinding(String),
    /// The scalar calculation failed.
    Evaluation {
        /// Stable calculation identifier.
        calculation_id: String,
        /// Underlying scalar error.
        error: crate::Error,
    },
    /// The named source metadata field is invalid.
    InvalidMetadata(String),
    /// A JSON object contains a duplicate member at this qualified location.
    DuplicateMember(String),
    /// An adjacent coordinate differs from the declared step.
    StepMismatch {
        /// Expected next coordinate.
        expected: i64,
        /// Actual next coordinate.
        actual: i64,
    },
}

/// A data failure with all available source and row context.
#[derive(Debug, PartialEq)]
pub struct DataError {
    kind: DataErrorKind,
    source_id: Option<Box<str>>,
    field: Option<Box<str>>,
    original_index: Option<usize>,
    coordinate: Option<i64>,
}

impl DataError {
    pub(crate) fn unbound(kind: DataErrorKind) -> Self {
        Self {
            kind,
            source_id: None,
            field: None,
            original_index: None,
            coordinate: None,
        }
    }

    pub(crate) fn at_row(mut self, index: usize, coordinate: i64) -> Self {
        self.original_index = Some(index);
        self.coordinate = Some(coordinate);
        self
    }

    pub(crate) fn new(kind: DataErrorKind, source: &str) -> Self {
        Self {
            kind,
            source_id: Some(source.into()),
            field: None,
            original_index: None,
            coordinate: None,
        }
    }

    pub(crate) fn at(mut self, field: &str, index: Option<usize>, coordinate: Option<i64>) -> Self {
        self.field = Some(field.into());
        self.original_index = index;
        self.coordinate = coordinate;
        self
    }

    /// Return the failure category.
    pub fn kind(&self) -> &DataErrorKind {
        &self.kind
    }

    /// Return the known source identifier.
    pub fn source_id(&self) -> Option<&str> {
        self.source_id.as_deref()
    }

    /// Return the requested field or qualified location, when known.
    pub fn field(&self) -> Option<&str> {
        self.field.as_deref()
    }

    /// Return the original zero-based row position, when known.
    pub fn original_index(&self) -> Option<usize> {
        self.original_index
    }

    /// Return the validated coordinate, when known.
    pub fn coordinate(&self) -> Option<i64> {
        self.coordinate
    }
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.kind)?;
        if let Some(source) = &self.source_id {
            write!(f, ", source {source}")?;
        }
        if let Some(field) = &self.field {
            write!(f, ", field {field}")?;
        }
        if let Some(index) = self.original_index {
            write!(f, ", original index {index}")?;
        }
        if let Some(coordinate) = self.coordinate {
            write!(f, ", coordinate {coordinate}")?;
        }
        Ok(())
    }
}

impl std::error::Error for DataError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            DataErrorKind::Evaluation { error, .. } => Some(error),
            _ => None,
        }
    }
}
