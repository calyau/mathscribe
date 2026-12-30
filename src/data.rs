use std::sync::Arc;

use sha2::{Digest, Sha256};

use crate::{DataError, DataErrorKind as Kind};

mod json {
    use std::{collections::BTreeMap, fmt};

    use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
    use serde_json::value::RawValue;

    use crate::{DataError, DataErrorKind as Kind};

    #[derive(Debug)]
    pub(super) enum Json {
        Object(BTreeMap<String, Json>),
        Array(Vec<Json>),
        Number(String),
        String(String),
        Bool(bool),
        Null,
    }

    struct Entries(Vec<(String, Box<RawValue>)>);

    impl<'de> Deserialize<'de> for Entries {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            struct ObjectVisitor;

            impl<'de> Visitor<'de> for ObjectVisitor {
                type Value = Entries;

                fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str("a JSON object")
                }

                fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Entries, M::Error> {
                    let mut entries = Vec::new();
                    while let Some(entry) = map.next_entry()? {
                        entries.push(entry);
                    }
                    Ok(Entries(entries))
                }
            }

            deserializer.deserialize_map(ObjectVisitor)
        }
    }

    // Count containers before invoking any recursive JSON deserialization.
    fn depth_check(text: &str, source: &str) -> Result<(), DataError> {
        let mut depth = 0usize;
        let mut quoted = false;
        let mut escaped = false;
        for byte in text.bytes() {
            if quoted {
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    quoted = false;
                }
            } else {
                match byte {
                    b'"' => quoted = true,
                    b'{' | b'[' => {
                        depth += 1;
                        if depth > 64 {
                            return Err(DataError::new(Kind::LimitExceeded, source));
                        }
                    }
                    b'}' | b']' => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
        }
        Ok(())
    }

    pub(super) fn parse(bytes: &[u8], source: &str) -> Result<Json, DataError> {
        let invalid = || DataError::new(Kind::InvalidJson, source);
        let text = std::str::from_utf8(bytes).map_err(|_| invalid())?;
        depth_check(text, source)?;
        let raw: Box<RawValue> = serde_json::from_str(text).map_err(|_| invalid())?;
        convert(raw.get(), source, "$")
    }

    fn location(parent: &str, key: &str) -> String {
        if key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') && !key.is_empty() {
            format!("{parent}.{key}")
        } else {
            let quoted = serde_json::to_string(key).unwrap_or_default();
            format!("{parent}[{quoted}]")
        }
    }

    fn convert(raw: &str, source: &str, path: &str) -> Result<Json, DataError> {
        let invalid = || DataError::new(Kind::InvalidJson, source);
        match raw.as_bytes().first() {
            Some(b'{') => {
                let Entries(entries) = serde_json::from_str(raw).map_err(|_| invalid())?;
                let mut object = BTreeMap::new();
                for (key, value) in entries {
                    let child = location(path, &key);
                    if object.contains_key(&key) {
                        return Err(DataError::new(Kind::DuplicateMember(child.clone()), source)
                            .at(&child, None, None));
                    }
                    let value = convert(value.get(), source, &child)?;
                    object.insert(key, value);
                }
                Ok(Json::Object(object))
            }
            Some(b'[') => {
                let entries: Vec<Box<RawValue>> =
                    serde_json::from_str(raw).map_err(|_| invalid())?;
                let mut array = Vec::with_capacity(entries.len());
                for (index, entry) in entries.iter().enumerate() {
                    array.push(convert(entry.get(), source, &format!("{path}[{index}]"))?);
                }
                Ok(Json::Array(array))
            }
            Some(b'"') => serde_json::from_str(raw)
                .map(Json::String)
                .map_err(|_| invalid()),
            Some(b't' | b'f') => serde_json::from_str(raw)
                .map(Json::Bool)
                .map_err(|_| invalid()),
            Some(b'n') => Ok(Json::Null),
            Some(b'-' | b'0'..=b'9') => {
                // RawValue preserves the exact token, including the sign of -0.
                // Validate its JSON number syntax without converting to f64.
                let _: serde_json::Number = serde_json::from_str(raw).map_err(|_| invalid())?;
                Ok(Json::Number(raw.to_owned()))
            }
            _ => Err(invalid()),
        }
    }

    impl Json {
        pub(super) fn write(&self, out: &mut String) {
            match self {
                Self::Object(object) => {
                    out.push('{');
                    for (i, (key, value)) in object.iter().enumerate() {
                        if i != 0 {
                            out.push(',');
                        }
                        out.push_str(&serde_json::to_string(key).unwrap_or_default());
                        out.push(':');
                        value.write(out);
                    }
                    out.push('}');
                }
                Self::Array(array) => {
                    out.push('[');
                    for (i, value) in array.iter().enumerate() {
                        if i != 0 {
                            out.push(',');
                        }
                        value.write(out);
                    }
                    out.push(']');
                }
                Self::Number(text) => out.push_str(text),
                Self::String(text) => {
                    out.push_str(&serde_json::to_string(text).unwrap_or_default())
                }
                Self::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
                Self::Null => out.push_str("null"),
            }
        }
    }
}

use json::Json;

const SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// Explicit source labels and a digest of the exact supplied bytes.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SourceIdentity {
    id: String,
    version: String,
    schema: String,
    sha256: String,
}

impl SourceIdentity {
    /// Return the source identifier.
    pub fn id(&self) -> &str {
        &self.id
    }
    /// Return the host-declared source version.
    pub fn version(&self) -> &str {
        &self.version
    }
    /// Return the host-declared schema label.
    pub fn schema(&self) -> &str {
        &self.schema
    }
    /// Return the lowercase SHA-256 digest of the exact bytes.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

/// Owned immutable input bytes and their identity.
#[derive(Debug, Clone)]
pub struct InputSource {
    identity: Arc<SourceIdentity>,
    bytes: Arc<[u8]>,
}

impl InputSource {
    /// Own bounded bytes with explicit identity labels.
    ///
    /// # Errors
    ///
    /// Returns an invalid metadata error for an empty, oversized or control-containing
    /// label, or a limit error for more than 1,048,576 bytes.
    pub fn new(id: &str, version: &str, schema: &str, bytes: &[u8]) -> Result<Self, DataError> {
        for (field, value) in [("id", id), ("version", version), ("schema", schema)] {
            if !(1..=256).contains(&value.len()) || value.chars().any(char::is_control) {
                return Err(
                    DataError::new(Kind::InvalidMetadata(field.into()), id).at(field, None, None)
                );
            }
        }
        if bytes.len() > 1_048_576 {
            return Err(DataError::new(Kind::LimitExceeded, id));
        }
        let identity = SourceIdentity {
            id: id.into(),
            version: version.into(),
            schema: schema.into(),
            sha256: format!("{:x}", Sha256::digest(bytes)),
        };
        Ok(Self {
            identity: Arc::new(identity),
            bytes: Arc::from(bytes),
        })
    }

    /// Return the source identity.
    pub fn identity(&self) -> &SourceIdentity {
        &self.identity
    }
    /// Return the exact supplied bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// Immutable rows in ascending coordinate order.
#[derive(Debug)]
pub struct OrderedData {
    source: Arc<SourceIdentity>,
    records: String,
    coordinate: String,
    step: Option<i64>,
    rows: Vec<OrderedRow>,
}

/// An ordered row retaining its original source position and payload.
#[derive(Debug)]
pub struct OrderedRow {
    source: Arc<SourceIdentity>,
    coordinate: i64,
    original_index: usize,
    record: Json,
    raw_json: String,
}

pub(crate) fn validate_path(path: &str, allow_empty: bool) -> Result<(), Kind> {
    if path.is_empty() {
        return if allow_empty {
            Ok(())
        } else {
            Err(Kind::InvalidPath)
        };
    }
    if path.len() > 255 || path.split('.').count() > 16 {
        return Err(Kind::LimitExceeded);
    }
    for segment in path.split('.') {
        let mut bytes = segment.bytes();
        if !bytes
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
            || !bytes.all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            return Err(Kind::InvalidPath);
        }
    }
    Ok(())
}

fn resolve<'a>(mut value: &'a Json, path: &str) -> Result<&'a Json, Kind> {
    if path.is_empty() {
        return Ok(value);
    }
    let mut remaining = path;
    loop {
        let Json::Object(object) = value else {
            return Err(if matches!(value, Json::Null) {
                Kind::NullField
            } else {
                Kind::WrongType
            });
        };
        // Literal keys matching any multi-segment prefix make descent ambiguous.
        if remaining
            .match_indices('.')
            .skip(1)
            .any(|(i, _)| object.contains_key(&remaining[..i]))
            || (remaining.contains('.') && object.contains_key(remaining))
        {
            return Err(Kind::AmbiguousPath);
        }
        let (head, tail) = remaining
            .split_once('.')
            .map_or((remaining, None), |(h, t)| (h, Some(t)));
        value = object.get(head).ok_or(Kind::MissingField)?;
        if matches!(value, Json::Null) {
            return Err(Kind::NullField);
        }
        match tail {
            Some(tail) => remaining = tail,
            None => return Ok(value),
        }
    }
}

fn integer_token(text: &str) -> bool {
    !text.bytes().any(|c| matches!(c, b'.' | b'e' | b'E'))
}

fn safe_integer(text: &str) -> Option<i64> {
    text.parse::<i64>()
        .ok()
        .filter(|n| (-SAFE_INTEGER..=SAFE_INTEGER).contains(n))
}

fn numeric(text: &str) -> Result<f64, Kind> {
    if integer_token(text) && safe_integer(text).is_none() {
        return Err(Kind::InexactInteger);
    }
    // Parsing the token also preserves the sign of a written -0.
    let value: f64 = text.parse().map_err(|_| Kind::NonFinite)?;
    if !value.is_finite() {
        return Err(Kind::NonFinite);
    }
    let significand = text.split(['e', 'E']).next().unwrap_or("");
    if value == 0.0 && significand.bytes().any(|c| matches!(c, b'1'..=b'9')) {
        return Err(Kind::UnrepresentableNumber);
    }
    Ok(value)
}

impl OrderedData {
    /// Parse, validate and order records from immutable JSON bytes.
    ///
    /// # Errors
    ///
    /// Returns contextual errors for invalid paths, limits, JSON, coordinates,
    /// duplicates or a failed declared step.
    pub fn from_json(
        source: InputSource,
        records: &str,
        coordinate: &str,
        step: Option<i64>,
    ) -> Result<Self, DataError> {
        let id = source.identity.id();
        for (path, allow_empty) in [(records, true), (coordinate, false)] {
            validate_path(path, allow_empty)
                .map_err(|kind| DataError::new(kind, id).at(path, None, None))?;
        }
        if step.is_some_and(|s| s <= 0) {
            return Err(DataError::new(Kind::InvalidStep, id));
        }
        let root = json::parse(source.bytes(), id)?;
        let array = resolve(&root, records)
            .map_err(|kind| DataError::new(kind, id).at(records, None, None))?;
        let Json::Array(array) = array else {
            return Err(DataError::new(Kind::WrongType, id).at(records, None, None));
        };
        if array.len() > 4096 {
            return Err(DataError::new(Kind::LimitExceeded, id).at(records, None, None));
        }
        // Move the array out after resolving it, retaining each original position.
        let mut rows = Vec::with_capacity(array.len());
        for (index, record) in array.iter().enumerate() {
            let context = |kind| DataError::new(kind, id).at(coordinate, Some(index), None);
            if !matches!(record, Json::Object(_)) {
                return Err(context(Kind::WrongType));
            }
            let value = resolve(record, coordinate).map_err(context)?;
            let coord = match value {
                Json::Number(text) if integer_token(text) => safe_integer(text),
                _ => None,
            }
            .ok_or_else(|| context(Kind::InvalidCoordinate))?;
            let mut raw_json = String::new();
            record.write(&mut raw_json);
            rows.push((index, coord, raw_json));
        }
        rows.sort_by_key(|row| row.1);
        for pair in rows.windows(2) {
            let (_, left, _) = &pair[0];
            let (index, right, _) = &pair[1];
            let context =
                |kind| DataError::new(kind, id).at(coordinate, Some(*index), Some(*right));
            if left == right {
                return Err(context(Kind::DuplicateCoordinate));
            }
        }
        if let Some(step) = step {
            for pair in rows.windows(2) {
                let (_, left, _) = &pair[0];
                let (index, right, _) = &pair[1];
                let context =
                    |kind| DataError::new(kind, id).at(coordinate, Some(*index), Some(*right));
                let expected = left
                    .checked_add(step)
                    .ok_or_else(|| context(Kind::StepOverflow))?;
                if expected != *right {
                    return Err(context(Kind::StepMismatch {
                        expected,
                        actual: *right,
                    }));
                }
            }
        }
        let mut ordered = Vec::with_capacity(rows.len());
        // Reuse the validated root, moving records by original position.
        let records_json = take_path(root, records);
        let Json::Array(mut payloads) = records_json else {
            return Err(DataError::new(Kind::WrongType, id).at(records, None, None));
        };
        let mut payloads: Vec<Option<Json>> = payloads.drain(..).map(Some).collect();
        for (index, coord, raw_json) in rows {
            let record = payloads[index]
                .take()
                .ok_or_else(|| DataError::new(Kind::InvalidJson, id))?;
            ordered.push(OrderedRow {
                source: Arc::clone(&source.identity),
                coordinate: coord,
                original_index: index,
                record,
                raw_json,
            });
        }
        Ok(Self {
            source: source.identity,
            records: records.into(),
            coordinate: coordinate.into(),
            step,
            rows: ordered,
        })
    }

    /// Return the source identity.
    pub fn source(&self) -> &SourceIdentity {
        &self.source
    }
    /// Return the records path, empty for a root array.
    pub fn records_path(&self) -> &str {
        &self.records
    }
    /// Return the coordinate path.
    pub fn coordinate_path(&self) -> &str {
        &self.coordinate
    }
    /// Return the declared step, if any.
    pub fn declared_step(&self) -> Option<i64> {
        self.step
    }
    /// Return whether at least one adjacent pair establishes a declared unit step.
    pub fn has_unit_step(&self) -> bool {
        self.step == Some(1) && self.rows.len() >= 2
    }
    /// Return the ordered rows.
    pub fn rows(&self) -> &[OrderedRow] {
        &self.rows
    }
    /// Return the number of rows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }
    /// Return whether there are no rows.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

fn take_path(mut value: Json, path: &str) -> Json {
    for segment in path.split('.').filter(|s| !s.is_empty()) {
        value = match value {
            Json::Object(mut object) => object.remove(segment).unwrap_or(Json::Null),
            _ => Json::Null,
        };
    }
    value
}

/// A scalar read from an input field.
#[derive(Debug, Clone, PartialEq)]
pub enum DataScalar {
    /// A finite binary64 number.
    Number(f64),
    /// An exactly representable integer token.
    Integer(i64),
    /// Text supplied by the input producer.
    Text(String),
}

impl OrderedRow {
    /// Return the source identity.
    pub fn source(&self) -> &SourceIdentity {
        &self.source
    }
    /// Return the validated exact coordinate.
    pub fn coordinate(&self) -> i64 {
        self.coordinate
    }
    /// Return the zero-based position in the original array.
    pub fn original_index(&self) -> usize {
        self.original_index
    }
    /// Return the complete row as reserialized JSON.
    pub fn raw_json(&self) -> &str {
        &self.raw_json
    }

    /// Read a number or text from a nested field.
    ///
    /// # Errors
    /// Returns a contextual path, type or numeric fidelity error.
    pub fn scalar(&self, field: &str) -> Result<DataScalar, DataError> {
        let context = |kind| {
            DataError::new(kind, self.source.id()).at(
                field,
                Some(self.original_index),
                Some(self.coordinate),
            )
        };
        validate_path(field, false).map_err(context)?;
        match resolve(&self.record, field).map_err(context)? {
            Json::Number(text) => {
                let value = numeric(text).map_err(context)?;
                if integer_token(text) && text != "-0" {
                    safe_integer(text)
                        .map(DataScalar::Integer)
                        .ok_or_else(|| context(Kind::InexactInteger))
                } else {
                    Ok(DataScalar::Number(value))
                }
            }
            Json::String(text) => Ok(DataScalar::Text(text.clone())),
            _ => Err(context(Kind::WrongType)),
        }
    }

    /// Read a finite binary64 number from a nested field.
    ///
    /// # Errors
    ///
    /// Returns a contextual path, type, integer fidelity, overflow or underflow error.
    pub fn number(&self, field: &str) -> Result<f64, DataError> {
        let context = |kind| {
            DataError::new(kind, self.source.id()).at(
                field,
                Some(self.original_index),
                Some(self.coordinate),
            )
        };
        validate_path(field, false).map_err(context)?;
        let value = resolve(&self.record, field).map_err(context)?;
        match value {
            Json::Number(text) => numeric(text).map_err(context),
            _ => Err(context(Kind::WrongType)),
        }
    }
}

impl OrderedRow {
    pub(crate) fn contains_path(&self, path: &str) -> bool {
        let mut value = &self.record;
        for segment in path.split('.') {
            let Json::Object(object) = value else {
                return false;
            };
            let Some(child) = object.get(segment) else {
                return false;
            };
            value = child;
        }
        true
    }
}
