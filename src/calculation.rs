use crate::{Error, Evaluation, Expression};

#[derive(Debug, Clone)]
struct Metadata {
    id: String,
    symbol: String,
    description: String,
    unit: Option<String>,
}

impl Metadata {
    fn new(id: &str, symbol: &str, description: &str, unit: Option<&str>) -> Result<Self, Error> {
        let mut id_bytes = id.bytes();
        if id.len() > 64
            || !id_bytes.next().is_some_and(|c| c.is_ascii_alphabetic())
            || !id_bytes.all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
        {
            return Err(Error::InvalidIdentifier(id.to_owned()));
        }
        let mut parts = symbol.split('_');
        let valid_head = parts
            .next()
            .is_some_and(|s| s.len() == 1 && s.as_bytes()[0].is_ascii_alphabetic());
        let valid_subscript = parts.next().is_none_or(|s| {
            (1..=16).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_alphanumeric())
        });
        if !valid_head || !valid_subscript || parts.next().is_some() {
            return Err(Error::InvalidSymbol(symbol.to_owned()));
        }
        if !valid_text(description, 1024) {
            return Err(Error::InvalidMetadata("description".into()));
        }
        if unit.is_some_and(|s| !valid_text(s, 64)) {
            return Err(Error::InvalidMetadata("unit".into()));
        }
        Ok(Self {
            id: id.to_owned(),
            symbol: symbol.to_owned(),
            description: description.to_owned(),
            unit: unit.map(str::to_owned),
        })
    }

    fn symbol_latex(&self) -> String {
        match self.symbol.split_once('_') {
            Some((head, subscript)) => format!("{head}_{{{subscript}}}"),
            None => self.symbol.clone(),
        }
    }

    fn description_latex(&self) -> String {
        text_latex(&self.description)
    }
}

fn valid_text(text: &str, max_bytes: usize) -> bool {
    (1..=max_bytes).contains(&text.len()) && !text.chars().any(char::is_control)
}

pub(crate) fn text_latex(text: &str) -> String {
    let mut out = String::from(r"\text{");
    for c in text.chars() {
        match c {
            '\\' => out.push_str(r"\textbackslash{}"),
            '{' => out.push_str(r"\{"),
            '}' => out.push_str(r"\}"),
            '$' => out.push_str(r"\$"),
            '&' => out.push_str(r"\&"),
            '#' => out.push_str(r"\#"),
            '%' => out.push_str(r"\%"),
            '_' => out.push_str(r"\_"),
            '^' => out.push_str(r"\textasciicircum{}"),
            '~' => out.push_str(r"\textasciitilde{}"),
            other => out.push(other),
        }
    }
    out.push('}');
    out
}

/// A named scalar expression with independent identity and display metadata.
#[derive(Debug)]
pub struct ScalarCalculation {
    metadata: Metadata,
    expression: Expression,
}

impl ScalarCalculation {
    /// Construct a named calculation from an owned expression.
    ///
    /// # Errors
    ///
    /// Returns an invalid identifier, symbol or metadata error, checking in that
    /// order. Description is checked before unit. Unit labels do not convert values.
    pub fn new(
        id: &str,
        symbol: &str,
        description: &str,
        unit: Option<&str>,
        expression: Expression,
    ) -> Result<Self, Error> {
        Ok(Self {
            metadata: Metadata::new(id, symbol, description, unit)?,
            expression,
        })
    }

    /// Return the caller-supplied stable identifier.
    pub fn id(&self) -> &str {
        &self.metadata.id
    }

    /// Return the plain display symbol.
    pub fn symbol(&self) -> &str {
        &self.metadata.symbol
    }

    /// Return the plain description.
    pub fn description(&self) -> &str {
        &self.metadata.description
    }

    /// Return the optional plain unit label.
    pub fn unit(&self) -> Option<&str> {
        self.metadata.unit.as_deref()
    }

    pub(crate) fn symbol_latex(&self) -> String {
        self.metadata.symbol_latex()
    }

    /// Return the underlying expression.
    pub fn expression(&self) -> &Expression {
        &self.expression
    }

    /// Render the display symbol and symbolic expression.
    pub fn definition_latex(&self) -> String {
        format!(
            "{} = {}",
            self.metadata.symbol_latex(),
            self.expression.to_latex()
        )
    }

    /// Render the description as escaped LaTeX text.
    pub fn description_latex(&self) -> String {
        self.metadata.description_latex()
    }

    /// Evaluate and retain an independent named snapshot.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Expression::evaluate_record`].
    pub fn evaluate(&self, bindings: &[(&str, f64)]) -> Result<CalculationEvaluation, Error> {
        let evaluation = self.expression.evaluate_record(bindings)?;
        Ok(CalculationEvaluation {
            metadata: self.metadata.clone(),
            evaluation,
        })
    }
}

/// An owned snapshot of a successful named calculation.
#[derive(Debug, Clone)]
pub struct CalculationEvaluation {
    metadata: Metadata,
    evaluation: Evaluation,
}

impl CalculationEvaluation {
    /// Return the stable identifier.
    pub fn id(&self) -> &str {
        &self.metadata.id
    }

    /// Return the plain display symbol.
    pub fn symbol(&self) -> &str {
        &self.metadata.symbol
    }

    /// Return the plain description.
    pub fn description(&self) -> &str {
        &self.metadata.description
    }

    /// Return the optional plain unit label.
    pub fn unit(&self) -> Option<&str> {
        self.metadata.unit.as_deref()
    }

    /// Return the unrounded numeric result.
    pub fn value(&self) -> f64 {
        self.evaluation.value()
    }

    /// Return the underlying scalar evaluation and its trace.
    pub fn evaluation(&self) -> &Evaluation {
        &self.evaluation
    }

    /// Render the display symbol and symbolic expression.
    pub fn definition_latex(&self) -> String {
        format!(
            "{} = {}",
            self.metadata.symbol_latex(),
            self.evaluation.symbolic_latex()
        )
    }

    /// Render the description as escaped LaTeX text.
    pub fn description_latex(&self) -> String {
        self.metadata.description_latex()
    }

    /// Render the named worked calculation and optional escaped unit.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidPrecision`] for more than 15 decimal places.
    pub fn to_latex(&self, decimal_places: u8) -> Result<String, Error> {
        self.render_with_symbolic(self.evaluation.symbolic_latex(), decimal_places)
    }

    pub(crate) fn render_with_symbolic(
        &self,
        symbolic: &str,
        decimal_places: u8,
    ) -> Result<String, Error> {
        let body = self
            .evaluation
            .render_with_symbolic(symbolic, decimal_places)?;
        let mut out = format!("{} = {body}", self.metadata.symbol_latex());
        if let Some(unit) = self.unit() {
            out.push_str(r" \,");
            out.push_str(&text_latex(unit));
        }
        Ok(out)
    }
}
