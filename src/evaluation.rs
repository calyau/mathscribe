use crate::Error;

/// An owned snapshot of a successful scalar evaluation.
#[derive(Debug, Clone)]
pub struct Evaluation {
    source: String,
    value: f64,
    bindings: Vec<(String, f64)>,
    symbolic: String,
    substituted: String,
}

impl Evaluation {
    pub(crate) fn new(
        source: String,
        value: f64,
        bindings: &[(&str, f64)],
        symbolic: String,
        substituted: String,
    ) -> Self {
        Self {
            source,
            value,
            bindings: bindings
                .iter()
                .map(|&(name, v)| (name.to_owned(), v))
                .collect(),
            symbolic,
            substituted,
        }
    }

    /// Return the exact authored source.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Return the unrounded binary64 result.
    pub fn value(&self) -> f64 {
        self.value
    }

    /// Return all supplied bindings in caller order.
    pub fn bindings(&self) -> &[(String, f64)] {
        &self.bindings
    }

    /// Return the symbolic LaTeX fragment.
    pub fn symbolic_latex(&self) -> &str {
        &self.symbolic
    }

    /// Return the LaTeX fragment with the actual operands substituted.
    pub fn substituted_latex(&self) -> &str {
        &self.substituted
    }

    /// Render the symbolic, substituted and approximate fixed-decimal stages.
    ///
    /// Formatting rounds the represented binary64 value to nearest, with ties
    /// to even, and preserves the sign of a rounded negative zero.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidPrecision`] when decimal_places exceeds 15.
    pub fn to_latex(&self, decimal_places: u8) -> Result<String, Error> {
        self.render_with_symbolic(&self.symbolic, decimal_places)
    }

    pub(crate) fn render_with_symbolic(
        &self,
        symbolic: &str,
        decimal_places: u8,
    ) -> Result<String, Error> {
        if decimal_places > 15 {
            return Err(Error::InvalidPrecision);
        }
        let rounded = format!("{:.*}", usize::from(decimal_places), self.value);
        Ok(format!(
            "{} = {} \\approx {rounded}",
            symbolic, self.substituted
        ))
    }
}
