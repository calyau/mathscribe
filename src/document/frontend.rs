use super::{Comparison, DocumentError, Error, Expression, valid_name};
use std::{collections::HashMap, ops::Range};

use super::DocumentReference as Reference;
#[derive(Debug)]
pub(super) struct Compiled {
    pub expression: Expression,
    pub source: String,
    pub span: Range<usize>,
    pub slots: Vec<Reference>,
    pub occurrences: Vec<Reference>,
}
impl Compiled {
    pub fn refs(&self) -> impl Iterator<Item = &Reference> {
        self.slots.iter()
    }
    pub fn parse(source: &str, name: &str, span: Range<usize>) -> Result<Self, DocumentError> {
        let fail = |error| DocumentError::Expression {
            name: name.into(),
            span: span.clone(),
            error,
        };
        if source.len() > 4096
            || source.bytes().filter(|&b| b == b'(').count() > 64
            || source.bytes().filter(|b| b"+-*/".contains(b)).count() > 64
        {
            return Err(fail(Error::LimitExceeded));
        }
        let mut parser = Parser {
            source,
            pos: 0,
            slots: Vec::new(),
            occurrences: Vec::new(),
            aliases: HashMap::new(),
            out: String::new(),
        };
        parser.sum().map_err(fail)?;
        parser.space();
        if parser.pos != source.len() {
            return Err(fail(Error::InvalidSyntax));
        }
        let expression = Expression::parse(&parser.out).map_err(fail)?;
        Ok(Self {
            expression,
            source: source.into(),
            span,
            slots: parser.slots,
            occurrences: parser.occurrences,
        })
    }
    pub fn latex(&self, mut label: impl FnMut(&Reference) -> String) -> String {
        self.latex_with_slots(|_, reference| label(reference))
    }
    pub fn latex_with_slots(&self, mut label: impl FnMut(usize, &Reference) -> String) -> String {
        let labels: HashMap<&str, String> = self
            .slots
            .iter()
            .enumerate()
            .map(|(i, r)| (alias(i), label(i, r)))
            .collect();
        self.expression.labeled_latex(&labels)
    }
    pub fn mathml_with_slots(
        &self,
        mut label: impl FnMut(usize, &Reference) -> Result<String, crate::PublicationError>,
    ) -> Result<String, crate::PublicationError> {
        crate::mathml::expression(&self.expression, |name| {
            let i = (0..self.slots.len())
                .find(|&i| alias(i) == name)
                .ok_or(crate::PublicationError::InvalidProjection)?;
            label(i, &self.slots[i])
        })
    }
    pub fn evaluate(&self, values: &[(String, f64)]) -> Result<Evaluation, Error> {
        let bindings: Vec<_> = values
            .iter()
            .map(|(name, value)| (name.as_str(), *value))
            .collect();
        let eval = self.expression.evaluate_record(&bindings)?;
        Ok(Evaluation::new(
            self.source.clone(),
            eval.value(),
            &bindings,
            eval.symbolic_latex().into(),
            eval.substituted_latex().into(),
        ))
    }
}
use crate::Evaluation;
fn alias(i: usize) -> &'static str {
    const LETTERS: [&str; 52] = [
        "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r",
        "s", "t", "u", "v", "w", "x", "y", "z", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J",
        "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z",
    ];
    LETTERS[i]
}
struct Parser<'a> {
    source: &'a str,
    pos: usize,
    slots: Vec<Reference>,
    occurrences: Vec<Reference>,
    aliases: HashMap<(String, bool), usize>,
    out: String,
}
impl Parser<'_> {
    fn space(&mut self) {
        while self
            .source
            .as_bytes()
            .get(self.pos)
            .is_some_and(u8::is_ascii_whitespace)
        {
            self.pos += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.space();
        self.source.as_bytes().get(self.pos).copied()
    }
    fn eat(&mut self, b: u8) -> bool {
        if self.peek() == Some(b) {
            self.pos += 1;
            self.out.push(b as char);
            true
        } else {
            false
        }
    }
    fn sum(&mut self) -> Result<(), Error> {
        self.product()?;
        while matches!(self.peek(), Some(b'+' | b'-')) {
            let b = self.peek().ok_or(Error::InvalidSyntax)?;
            self.eat(b);
            self.product()?;
        }
        Ok(())
    }
    fn product(&mut self) -> Result<(), Error> {
        self.atom()?;
        while matches!(self.peek(), Some(b'*' | b'/')) {
            let b = self.peek().ok_or(Error::InvalidSyntax)?;
            self.eat(b);
            self.atom()?;
        }
        Ok(())
    }
    fn name(&mut self) -> String {
        self.space();
        let start = self.pos;
        while self
            .source
            .as_bytes()
            .get(self.pos)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'.')
        {
            self.pos += 1;
        }
        self.source[start..self.pos].into()
    }
    fn atom(&mut self) -> Result<(), Error> {
        match self.peek() {
            Some(b'(') => {
                self.eat(b'(');
                self.sum()?;
                if !self.eat(b')') {
                    return Err(Error::InvalidSyntax);
                }
            }
            Some(b'0'..=b'9') => {
                let start = self.pos;
                while self
                    .source
                    .as_bytes()
                    .get(self.pos)
                    .is_some_and(|b| b.is_ascii_digit() || *b == b'.')
                {
                    self.pos += 1;
                }
                self.out.push_str(&self.source[start..self.pos]);
            }
            Some(b'a'..=b'z' | b'A'..=b'Z' | b'_') => {
                let start = self.pos;
                let name = self.name();
                let end = self.pos;
                if name == "log2" {
                    self.out.push_str("log2");
                    if !self.eat(b'(') {
                        return Err(Error::InvalidSyntax);
                    }
                    self.sum()?;
                    if !self.eat(b')') {
                        return Err(Error::InvalidSyntax);
                    }
                } else if name == "next" {
                    if self.peek() != Some(b'(') {
                        return Err(Error::InvalidSyntax);
                    }
                    self.pos += 1;
                    self.space();
                    let ref_start = self.pos;
                    let inner = self.name();
                    let end = self.pos;
                    if !valid_name(&inner) || self.peek() != Some(b')') {
                        return Err(Error::WrongArity(name));
                    }
                    self.pos += 1;
                    self.slot(inner, true, ref_start..end)?;
                } else {
                    if !valid_name(&name) || self.peek() == Some(b'(') {
                        return Err(Error::UnknownFunction(name));
                    }
                    self.slot(name, false, start..end)?;
                }
            }
            _ => return Err(Error::InvalidSyntax),
        }
        Ok(())
    }
    fn slot(&mut self, name: String, next: bool, span: Range<usize>) -> Result<(), Error> {
        self.occurrences.push(Reference {
            name: name.clone(),
            next,
            span: span.clone(),
        });
        let key = (name.clone(), next);
        let i = if let Some(&i) = self.aliases.get(&key) {
            i
        } else {
            let i = self.slots.len();
            if i >= 52 {
                return Err(Error::LimitExceeded);
            }
            self.slots.push(Reference { name, next, span });
            self.aliases.insert(key, i);
            i
        };
        self.out.push_str(alias(i));
        Ok(())
    }
}
pub(super) fn predicate(
    source: &str,
    name: &str,
    span: Range<usize>,
) -> Result<(Compiled, Comparison, Compiled), DocumentError> {
    if source.len() > 4096
        || source.bytes().filter(|&b| b == b'(').count() > 64
        || source.bytes().filter(|b| b"+-*/".contains(b)).count() > 64
    {
        return Err(DocumentError::Expression {
            name: name.into(),
            span,
            error: Error::LimitExceeded,
        });
    }
    let fail = || DocumentError::Expression {
        name: name.into(),
        span: span.clone(),
        error: Error::InvalidSyntax,
    };
    let mut found = None;
    for (i, _) in source.char_indices() {
        if found.is_some_and(|(start, len, _)| i < start + len) {
            continue;
        }
        let tail = &source[i..];
        let op = [
            ("<=", Comparison::LessOrEqual),
            (">=", Comparison::GreaterOrEqual),
            ("==", Comparison::Equal),
            ("!=", Comparison::NotEqual),
            ("<", Comparison::Less),
            (">", Comparison::Greater),
        ];
        if let Some((s, c)) = op.into_iter().find(|(s, _)| tail.starts_with(s)) {
            if found.is_some() {
                return Err(fail());
            }
            found = Some((i, s.len(), c));
        }
    }
    let (i, len, comparison) = found.ok_or_else(fail)?;
    let left = Compiled::parse(&source[..i], name, span.clone())?;
    let mut right = Compiled::parse(&source[i + len..], name, span)?;
    for token in &mut right.occurrences {
        token.span = (token.span.start + i + len)..(token.span.end + i + len);
    }
    Ok((left, comparison, right))
}
