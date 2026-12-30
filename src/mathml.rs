//! Presentation MathML for the validated scalar tree.
use crate::{
    Expression, PublicationError,
    expression::{Node, Op},
};

pub(crate) type RenderResult = Result<String, PublicationError>;

pub(crate) fn escape(s: &str) -> RenderResult {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\r' => out.push_str("&#xD;"),
            '\t' => out.push_str("&#x9;"),
            '\n' => out.push_str("&#xA;"),
            '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}' => {
                out.push(c)
            }
            _ => return Err(PublicationError::InvalidXmlText(c)),
        }
    }
    Ok(out)
}
pub(crate) fn root(body: &str) -> String {
    format!("<math xmlns=\"http://www.w3.org/1998/Math/MathML\">{body}</math>")
}
pub(crate) fn row(body: &str) -> String {
    format!("<mrow>{body}</mrow>")
}
pub(crate) fn token(tag: &str, s: &str) -> RenderResult {
    // Tag names are internal constants. All content crosses the XML boundary here.
    Ok(format!("<{tag}>{}</{tag}>", escape(s)?))
}
pub(crate) fn ident(s: &str) -> RenderResult {
    token("mi", s)
}
pub(crate) fn text(s: &str) -> RenderResult {
    token("mtext", s)
}
// MathML token whitespace can be trimmed by renderers. Use explicit spacing
// between a value and its exact unit label.
pub(crate) fn unit(s: &str) -> RenderResult {
    Ok(format!("<mspace width=\"0.1667em\"/>{}", text(s)?))
}
pub(crate) fn op(s: &str) -> RenderResult {
    token("mo", s)
}
pub(crate) fn number(s: &str) -> RenderResult {
    token("mn", s)
}
pub(crate) fn sub(base: &str, index: &str) -> String {
    format!("<msub>{base}{index}</msub>")
}
pub(crate) fn group(body: &str) -> String {
    row(&format!("<mo>(</mo>{body}<mo>)</mo>"))
}
pub(crate) fn signed(s: &str, grouped: bool) -> RenderResult {
    if let Some(magnitude) = s.strip_prefix('-') {
        let body = row(&format!("<mo>−</mo>{}", number(magnitude)?));
        Ok(if grouped { group(&body) } else { body })
    } else {
        number(s)
    }
}
pub(crate) fn expression(
    expr: &Expression,
    mut label: impl FnMut(&str) -> RenderResult,
) -> RenderResult {
    fn walk(node: &Node, label: &mut impl FnMut(&str) -> RenderResult) -> RenderResult {
        Ok(match node {
            Node::Number(spelling, _) => number(spelling)?,
            Node::Variable(name) => label(name)?,
            Node::Group(inner) => group(&walk(inner, label)?),
            Node::Log2(inner) => {
                let base = "<msub><mi mathvariant=\"normal\">log</mi><mn>2</mn></msub>";
                row(&format!("{base}<mo>⁡</mo>{}", group(&walk(inner, label)?)))
            }
            Node::Binary(Op::Divide, left, right) => {
                format!(
                    "<mfrac>{}{}</mfrac>",
                    walk(left, label)?,
                    walk(right, label)?
                )
            }
            Node::Binary(op, left, right) => {
                let sign = match op {
                    Op::Add => "+",
                    Op::Subtract => "−",
                    Op::Multiply => "·",
                    Op::Divide => "/",
                };
                row(&format!(
                    "{}{}{}",
                    walk(left, label)?,
                    self::op(sign)?,
                    walk(right, label)?
                ))
            }
        })
    }
    walk(&expr.root, &mut label)
}
