use super::{DocumentError, identifier, valid_name};
use crate::{DataError, InputSource};

const SAFE: i64 = 9_007_199_254_740_991;

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawDomain {
    variable: String,
    start: i64,
    end: i64,
    step: i64,
}

/// A validated inclusive range of safe integer coordinates.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct GeneratedDomain {
    variable: String,
    start: i64,
    end: i64,
    step: i64,
    count: usize,
}

impl GeneratedDomain {
    pub(super) fn validate(raw: RawDomain) -> Result<Self, DocumentError> {
        if !identifier(&raw.variable)
            || !valid_name(&raw.variable)
            || raw.variable.contains('-')
            || !(-SAFE..=SAFE).contains(&raw.start)
            || !(-SAFE..=SAFE).contains(&raw.end)
            || !(1..=SAFE).contains(&raw.step)
            || raw.start > raw.end
        {
            return Err(DocumentError::Schema("invalid generated domain".into()));
        }
        let count = i128::from(raw.end)
            .checked_sub(i128::from(raw.start))
            .and_then(|span| span.checked_div(i128::from(raw.step)))
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| DocumentError::Limit("generated count".into()))?;
        if count > 4096 {
            return Err(DocumentError::Limit("generated count".into()));
        }
        Ok(Self {
            variable: raw.variable,
            start: raw.start,
            end: raw.end,
            step: raw.step,
            count: count as usize,
        })
    }
    /// Return the independent coordinate variable.
    pub fn variable(&self) -> &str {
        &self.variable
    }
    /// Return the inclusive lower bound.
    pub fn start(&self) -> i64 {
        self.start
    }
    /// Return the inclusive upper bound, which need not be reachable.
    pub fn end(&self) -> i64 {
        self.end
    }
    /// Return the positive step.
    pub fn step(&self) -> i64 {
        self.step
    }
    /// Return the number of reachable coordinates.
    pub fn count(&self) -> usize {
        self.count
    }
    pub(super) fn input(&self) -> Result<InputSource, DataError> {
        let mut json = String::from("[");
        for i in 0..self.count {
            if i != 0 {
                json.push(',');
            }
            let n = i128::from(self.start) + i as i128 * i128::from(self.step);
            json.push_str(&format!("{{\"{}\":{n}}}", self.variable));
        }
        json.push(']');
        InputSource::new(
            "generated-domain",
            "1",
            "integer-coordinate",
            json.as_bytes(),
        )
    }
}
