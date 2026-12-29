//! Evaluate and typeset the same authored scalar expression.
//!
//! ```
//! use mathscribe::Expression;
//! let expression = Expression::parse("log2(b / a)")?;
//! assert_eq!(expression.evaluate(&[("a", 1.0), ("b", 8.0)])?, 3.0);
//! assert_eq!(expression.to_latex(), r"\log_{2}\left(\frac{b}{a}\right)");
//! # Ok::<(), mathscribe::Error>(())
//! ```

mod expression;

pub use expression::Error;
use expression::Node;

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

    /// Render a LaTeX fragment without math delimiters.
    pub fn to_latex(&self) -> String {
        expression::latex(&self.root)
    }
}
