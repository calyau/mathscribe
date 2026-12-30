use std::{collections::HashMap, fmt};

use eqn_parser::{Assoc, Ast, Grammar};

/// A failure while defining, parsing or evaluating a scalar calculation.
#[derive(Debug, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// The source exceeds a parsing limit.
    LimitExceeded,
    /// The source is outside the supported grammar.
    InvalidSyntax,
    /// A function name is unsupported.
    UnknownFunction(String),
    /// A function has the wrong number of arguments.
    WrongArity(String),
    /// A binding name was supplied more than once.
    DuplicateBinding(String),
    /// A referenced name has no binding.
    MissingBinding(String),
    /// A divisor is positive or negative zero.
    DivisionByZero,
    /// A logarithm argument is nonpositive.
    LogDomain,
    /// The calculation identifier is invalid.
    InvalidIdentifier(String),
    /// The display symbol is invalid.
    InvalidSymbol(String),
    /// A metadata field is invalid.
    InvalidMetadata(String),
    /// The requested number of decimal places exceeds 15.
    InvalidPrecision,
    /// A literal, binding or arithmetic result is not finite.
    NonFinite,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LimitExceeded => f.write_str("expression limit exceeded"),
            Self::InvalidSyntax => f.write_str("invalid expression syntax"),
            Self::UnknownFunction(name) => write!(f, "unknown function: {name}"),
            Self::WrongArity(name) => write!(f, "wrong arity for function: {name}"),
            Self::DuplicateBinding(name) => write!(f, "duplicate binding: {name}"),
            Self::MissingBinding(name) => write!(f, "missing binding: {name}"),
            Self::DivisionByZero => f.write_str("division by zero"),
            Self::LogDomain => f.write_str("logarithm requires a positive argument"),
            Self::InvalidIdentifier(id) => write!(f, "invalid identifier: {id}"),
            Self::InvalidSymbol(symbol) => write!(f, "invalid symbol: {symbol}"),
            Self::InvalidMetadata(field) => write!(f, "invalid metadata: {field}"),
            Self::InvalidPrecision => f.write_str("decimal places must be between 0 and 15"),
            Self::NonFinite => f.write_str("non-finite number"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug)]
pub(crate) enum Node {
    Number(String, f64),
    Variable(String),
    Group(Box<Node>),
    Binary(Op, Box<Node>, Box<Node>),
    Log2(Box<Node>),
}

#[derive(Debug)]
pub(crate) enum Op {
    Add,
    Subtract,
    Multiply,
    Divide,
}

pub(crate) fn parse(source: &str) -> Result<Node, Error> {
    if source.len() > 4096
        || source.bytes().filter(|&c| c == b'(').count() > 64
        || source.bytes().filter(|c| b"+-*/".contains(c)).count() > 64
    {
        return Err(Error::LimitExceeded);
    }
    if !source
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || b".()+-*/, \t\r\n".contains(&c))
    {
        return Err(Error::InvalidSyntax);
    }
    let grammar = Grammar::new()
        .infix("+", 20, Assoc::Left)
        .and_then(|g| g.infix("-", 20, Assoc::Left))
        .and_then(|g| g.infix("*", 40, Assoc::Left))
        .and_then(|g| g.infix("/", 40, Assoc::Left))
        .map_err(|_| Error::InvalidSyntax)?;
    let ast = grammar.parse(source).map_err(|_| Error::InvalidSyntax)?;
    lower(ast)
}

fn lower(ast: Ast) -> Result<Node, Error> {
    match ast {
        Ast::Number(text) => {
            let mut parts = text.split('.');
            let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
            if !parts.next().is_some_and(digits)
                || parts.next().is_some_and(|part| !digits(part))
                || parts.next().is_some()
            {
                return Err(Error::InvalidSyntax);
            }
            let value = text.parse::<f64>().map_err(|_| Error::InvalidSyntax)?;
            if !value.is_finite() {
                return Err(Error::NonFinite);
            }
            Ok(Node::Number(text, value))
        }
        Ast::Ident(name) if name.len() == 1 && name.as_bytes()[0].is_ascii_alphabetic() => {
            Ok(Node::Variable(name))
        }
        Ast::Group(inner) => Ok(Node::Group(Box::new(lower(*inner)?))),
        Ast::Call(name, args) => {
            if name != "log2" {
                return Err(Error::UnknownFunction(name));
            }
            if args.len() != 1 {
                return Err(Error::WrongArity(name));
            }
            let mut args = args.into_iter();
            let arg = args.next().ok_or(Error::InvalidSyntax)?;
            Ok(Node::Log2(Box::new(lower(arg)?)))
        }
        Ast::Infix(op, left, right) => {
            let op = match op.as_str() {
                "+" => Op::Add,
                "-" => Op::Subtract,
                "*" => Op::Multiply,
                "/" => Op::Divide,
                _ => return Err(Error::InvalidSyntax),
            };
            Ok(Node::Binary(
                op,
                Box::new(lower(*left)?),
                Box::new(lower(*right)?),
            ))
        }
        Ast::Ident(_) | Ast::Prefix(..) | Ast::Postfix(..) => Err(Error::InvalidSyntax),
    }
}

pub(crate) fn evaluate(root: &Node, bindings: &[(&str, f64)]) -> Result<f64, Error> {
    let values = prepare_bindings(bindings)?;
    visit(root, &values)
}

fn prepare_bindings<'a>(bindings: &[(&'a str, f64)]) -> Result<HashMap<&'a str, f64>, Error> {
    let mut values = HashMap::with_capacity(bindings.len());
    for &(name, value) in bindings {
        if values.insert(name, value).is_some() {
            return Err(Error::DuplicateBinding(name.to_owned()));
        }
        if !value.is_finite() {
            return Err(Error::NonFinite);
        }
    }
    Ok(values)
}

pub(crate) fn evaluate_substituted(
    root: &Node,
    bindings: &[(&str, f64)],
) -> Result<(f64, String), Error> {
    let values = prepare_bindings(bindings)?;
    let value = visit(root, &values)?;
    let mut output = String::new();
    write_latex(root, &mut output, RenderMode::Values(&values));
    Ok((value, output))
}

fn visit(node: &Node, values: &HashMap<&str, f64>) -> Result<f64, Error> {
    let value = match node {
        Node::Number(_, value) => *value,
        Node::Variable(name) => *values
            .get(name.as_str())
            .ok_or_else(|| Error::MissingBinding(name.clone()))?,
        Node::Group(inner) => return visit(inner, values),
        Node::Log2(inner) => {
            let value = visit(inner, values)?;
            if value <= 0.0 {
                return Err(Error::LogDomain);
            }
            value.log2()
        }
        Node::Binary(op, left, right) => {
            let left = visit(left, values)?;
            let right = visit(right, values)?;
            match op {
                Op::Add => left + right,
                Op::Subtract => left - right,
                Op::Multiply => left * right,
                Op::Divide if right == 0.0 => return Err(Error::DivisionByZero),
                Op::Divide => left / right,
            }
        }
    };
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::NonFinite)
    }
}

pub(crate) fn latex(root: &Node) -> String {
    let mut output = String::new();
    write_latex(root, &mut output, RenderMode::Symbolic);
    output
}

#[derive(Clone, Copy)]
enum RenderMode<'a> {
    Symbolic,
    Values(&'a HashMap<&'a str, f64>),
    Labels(&'a HashMap<&'a str, String>),
}

pub(crate) fn variables(root: &Node) -> Vec<&str> {
    fn collect<'a>(node: &'a Node, names: &mut Vec<&'a str>) {
        match node {
            Node::Variable(name) if !names.contains(&name.as_str()) => names.push(name),
            Node::Group(inner) | Node::Log2(inner) => collect(inner, names),
            Node::Binary(_, left, right) => {
                collect(left, names);
                collect(right, names);
            }
            Node::Number(..) | Node::Variable(_) => {}
        }
    }
    let mut names = Vec::new();
    collect(root, &mut names);
    names
}

pub(crate) fn labeled_latex(root: &Node, labels: &HashMap<&str, String>) -> String {
    let mut output = String::new();
    write_latex(root, &mut output, RenderMode::Labels(labels));
    output
}

fn write_latex(node: &Node, out: &mut String, mode: RenderMode<'_>) {
    match node {
        Node::Number(text, _) => out.push_str(text),
        Node::Variable(name) => match mode {
            RenderMode::Symbolic => out.push_str(name),
            RenderMode::Values(values) => {
                if let Some(value) = values.get(name.as_str()) {
                    write_operand(*value, out);
                } else {
                    out.push_str(name);
                }
            }
            RenderMode::Labels(labels) => {
                out.push_str(
                    labels
                        .get(name.as_str())
                        .map_or(name.as_str(), String::as_str),
                );
            }
        },
        Node::Group(inner) => {
            out.push_str(r"\left(");
            write_latex(inner, out, mode);
            out.push_str(r"\right)");
        }
        Node::Log2(inner) => {
            out.push_str(r"\log_{2}\left(");
            write_latex(inner, out, mode);
            out.push_str(r"\right)");
        }
        Node::Binary(Op::Divide, left, right) => {
            out.push_str(r"\frac{");
            write_latex(left, out, mode);
            out.push_str("}{");
            write_latex(right, out, mode);
            out.push('}');
        }
        Node::Binary(op, left, right) => {
            write_latex(left, out, mode);
            out.push_str(match op {
                Op::Add => " + ",
                Op::Subtract => " - ",
                Op::Multiply => r" \cdot ",
                Op::Divide => unreachable!("division handled separately"),
            });
            write_latex(right, out, mode);
        }
    }
}

fn write_operand(value: f64, out: &mut String) {
    if value.is_sign_negative() {
        out.push_str(r"\left(");
        out.push_str(&value.to_string());
        out.push_str(r"\right)");
    } else {
        out.push_str(&value.to_string());
    }
}
