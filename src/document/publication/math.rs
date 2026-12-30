//! Mathematical views of captured document meaning.
use super::{Publication, PublicationError, PublishedCell};
use crate::document::Spec;
use crate::{
    Comparison, DataScalar, DisplaySettings, DocumentOperand, DocumentOrigin, DocumentReference,
    mathml as m,
};

/// Owned dual notation and the complete domain it describes.
#[derive(Debug, Clone)]
pub struct PublishedMath {
    latex: String,
    mathml: String,
    run_identity: String,
    display: DisplaySettings,
    domain: Vec<i64>,
}
impl PublishedMath {
    /// Return the accepted LaTeX fragment.
    pub fn latex(&self) -> &str {
        &self.latex
    }
    /// Return a complete MathML element.
    pub fn mathml(&self) -> &str {
        &self.mathml
    }
    /// Return the captured run identity.
    pub fn run_identity(&self) -> &str {
        &self.run_identity
    }
    /// Return the captured display settings.
    pub fn display(&self) -> DisplaySettings {
        self.display
    }
    /// Return the complete valid coordinate domain.
    pub fn domain(&self) -> &[i64] {
        &self.domain
    }
}

fn symbol(s: &str) -> m::RenderResult {
    if let Some((head, sub)) = s.split_once('_') {
        Ok(m::sub(&m::ident(head)?, &m::text(sub)?))
    } else {
        m::ident(s)
    }
}
fn named(name: &str, spec: &Spec) -> m::RenderResult {
    spec.symbols
        .get(name)
        .map_or_else(|| m::text(name), |s| symbol(s))
}
fn indexed(name: &str, spec: &Spec, index: &str) -> m::RenderResult {
    if let Some(s) = spec.symbols.get(name)
        && let Some((head, sub)) = s.split_once('_')
    {
        return Ok(m::sub(
            &m::ident(head)?,
            &m::row(&format!("{}{}{}", m::text(sub)?, m::op(",")?, index)),
        ));
    }
    Ok(m::sub(&named(name, spec)?, index))
}
fn general(r: &DocumentReference, spec: &Spec, unit_step: bool) -> m::RenderResult {
    let coordinate = spec.input.coordinate();
    if spec.parameters.iter().any(|(n, _)| n == r.name())
        || (r.name() == coordinate && !r.is_next())
    {
        return named(r.name(), spec);
    }
    let n = named(coordinate, spec)?;
    let index = if !r.is_next() {
        n
    } else if unit_step {
        m::row(&format!("{n}{}{}", m::op("+")?, m::number("1")?))
    } else {
        m::row(&format!(
            "<mi mathvariant=\"normal\">succ</mi><mo>⁡</mo>{}",
            m::group(&n)
        ))
    };
    if r.name() == coordinate {
        Ok(index)
    } else {
        indexed(r.name(), spec, &index)
    }
}
fn worked_label(r: &DocumentReference, operand: &DocumentOperand, spec: &Spec) -> m::RenderResult {
    match operand.origin() {
        DocumentOrigin::Parameter(_) => named(r.name(), spec),
        DocumentOrigin::Field(f) if r.name() == spec.input.coordinate() => {
            m::signed(&f.coordinate().to_string(), true)
        }
        DocumentOrigin::Field(f) => indexed(
            r.name(),
            spec,
            &m::signed(&f.coordinate().to_string(), true)?,
        ),
        DocumentOrigin::Derived(row) => indexed(
            r.name(),
            spec,
            &m::signed(&row.coordinate().to_string(), true)?,
        ),
    }
}
fn comparison(c: Comparison) -> &'static str {
    match c {
        Comparison::Less => "<",
        Comparison::LessOrEqual => "≤",
        Comparison::Equal => "=",
        Comparison::NotEqual => "≠",
        Comparison::GreaterOrEqual => "≥",
        Comparison::Greater => ">",
    }
}
impl<'a> Publication<'a> {
    fn math(self, latex: String, body: String, domain: Vec<i64>) -> PublishedMath {
        PublishedMath {
            latex,
            mathml: m::root(&body),
            run_identity: self.identity().into(),
            display: self.display(),
            domain,
        }
    }
    /// Publish a column's general definition.
    /// # Errors
    /// Returns an unknown-name or invalid XML text error.
    pub fn equation(self, column: &str) -> Result<PublishedMath, PublicationError> {
        let col = self.column(column)?;
        let spec = &self.run.document.spec;
        let definition = spec
            .definitions
            .iter()
            .find(|d| d.name == column)
            .ok_or_else(|| PublicationError::UnknownName(column.into()))?;
        let step = self.run.data.has_unit_step();
        let head = indexed(column, spec, &named(spec.input.coordinate(), spec)?)?;
        let body = definition
            .expression
            .mathml_with_slots(|_, r| general(r, spec, step))?;
        Ok(self.math(
            col.definition_latex().into(),
            m::row(&format!("{head}{}{body}", m::op("=")?)),
            col.rows().iter().map(|r| r.coordinate()).collect(),
        ))
    }
    /// Publish the actual symbolic, substituted and rounded stages of a row.
    /// # Errors
    /// Returns an unknown name, unavailable coordinate, formatting or XML text error.
    pub fn worked(self, column: &str, coordinate: i64) -> Result<PublishedMath, PublicationError> {
        let col = self.column(column)?;
        let row = col
            .row(coordinate)
            .ok_or(PublicationError::UnavailableCoordinate(coordinate))?;
        let spec = &self.run.document.spec;
        let definition = spec
            .definitions
            .iter()
            .find(|d| d.name == column)
            .ok_or_else(|| PublicationError::UnknownName(column.into()))?;
        let head = indexed(column, spec, &m::signed(&coordinate.to_string(), true)?)?;
        let symbolic = definition.expression.mathml_with_slots(|i, r| {
            let operand = row
                .operands()
                .get(i)
                .ok_or(PublicationError::InvalidProjection)?;
            worked_label(r, operand, spec)
        })?;
        let substituted = definition.expression.mathml_with_slots(|i, _| {
            let operand = row
                .operands()
                .get(i)
                .ok_or(PublicationError::InvalidProjection)?;
            m::signed(&operand.value().to_string(), true)
        })?;
        let rounded = format!(
            "{:.*}",
            usize::from(self.display().decimal_places()),
            row.value()
        );
        let mut body = format!(
            "{head}{}{symbolic}{}{substituted}{}{}",
            m::op("=")?,
            m::op("=")?,
            m::op("≈")?,
            m::signed(&rounded, false)?
        );
        if let Some(unit) = col.unit() {
            body.push_str(&m::text(&format!(" {unit}"))?);
        }
        let latex = row
            .to_latex(self.display().decimal_places())
            .map_err(PublicationError::Format)?;
        Ok(self.math(
            latex,
            m::row(&body),
            col.rows().iter().map(|r| r.coordinate()).collect(),
        ))
    }
    /// Publish the global first-match statement or an explicit no-match outcome.
    /// # Errors
    /// Returns an unknown name or invalid XML text error.
    pub fn selection(self, name: &str) -> Result<PublishedMath, PublicationError> {
        let selected = self
            .run
            .selection(name)
            .ok_or_else(|| PublicationError::UnknownName(name.into()))?;
        let spec = &self.run.document.spec;
        let definition = spec
            .selections
            .iter()
            .find(|s| s.name == name)
            .ok_or_else(|| PublicationError::UnknownName(name.into()))?;
        let body = if let Some(first) = selected.first() {
            let step = self.run.data.has_unit_step();
            let index = named(spec.input.coordinate(), spec)?;
            let left = definition
                .left
                .mathml_with_slots(|_, r| general(r, spec, step))?;
            let right = definition
                .right
                .mathml_with_slots(|_, r| general(r, spec, step))?;
            m::row(&format!(
                "{}{}<mi mathvariant=\"normal\">min</mi><mo>{{</mo>{index}{}{}{}{}{}{}<mo>}}</mo>{}{}",
                symbol(selected.symbol())?,
                m::op("=")?,
                m::op("∈")?,
                m::ident("D")?,
                m::op("|")?,
                left,
                m::op(comparison(definition.comparison))?,
                right,
                m::op("=")?,
                m::signed(&first.coordinate().to_string(), false)?
            ))
        } else {
            m::text("no match in D")?
        };
        Ok(self.math(selected.first_latex(), body, selected.domain().into()))
    }
}
impl PublishedCell {
    /// Render the displayed scalar and optional unit as MathML.
    /// # Errors
    /// Returns InvalidXmlText if the text contains a character forbidden by XML 1.0.
    pub fn to_mathml(&self) -> Result<String, PublicationError> {
        let mut body = match self.value() {
            DataScalar::Text(_) => m::text(self.text())?,
            DataScalar::Number(_) | DataScalar::Integer(_) => m::signed(self.text(), false)?,
        };
        if let Some(unit) = self.unit() {
            body.push_str(&m::text(&format!(" {unit}"))?);
        }
        Ok(m::root(&m::row(&body)))
    }
}
