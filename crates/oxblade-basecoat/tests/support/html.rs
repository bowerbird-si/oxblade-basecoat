//! Strict fragment parser for the markup emitted by these tests, not a browser HTML parser.
//! In particular, never repair invalid nesting or discard duplicate attributes like a browser.

use std::{collections::BTreeMap, iter};

#[derive(Debug, PartialEq, Eq)]
pub enum Node {
    Text(String),
    Element(Element),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Element {
    pub tag: String,
    pub attrs: BTreeMap<String, String>,
    pub children: Vec<Node>,
}

impl Element {
    fn new(tag: &str) -> Self {
        Self {
            tag: tag.to_ascii_lowercase(),
            attrs: BTreeMap::new(),
            children: Vec::new(),
        }
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.get(name).map(String::as_str)
    }

    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        let descendants: Box<dyn Iterator<Item = &Element>> = Box::new(
            self.children
                .iter()
                .flat_map(|node| match node {
                    Node::Element(element) => Some(element.elements()),
                    Node::Text(_) => None,
                })
                .flatten(),
        );
        iter::once(self).chain(descendants)
    }
}

// Some suites share the parser without running the label audit.
#[allow(dead_code)]
pub fn assert_label_targets(root: &Element, context: &str) {
    for label in root.elements().filter(|el| el.tag == "label") {
        let Some(id) = label.attr("for") else { continue };
        let target = root.elements().find(|el| el.attr("id") == Some(id));
        let target = target.unwrap_or_else(|| panic!("{context}: label for={id:?} has no target"));
        let labelable = match target.tag.as_str() {
            "button" | "meter" | "output" | "progress" | "select" | "textarea" => true,
            "input" => !target
                .attr("type")
                .is_some_and(|ty| ty.eq_ignore_ascii_case("hidden")),
            _ => false,
        };
        assert!(
            labelable,
            "{context}: label for={id:?} targets a non-labelable element {target:?}"
        );
    }
}

enum Token {
    Text(String),
    Open(Element, bool),
    Close(String),
}

pub fn parse(mut html: &str) -> Result<Element, String> {
    // Scan the raw source before building or normalizing the DOM. Even discarded
    // SVG subtrees are checked for duplicates.
    let mut tokens = Vec::new();
    while !html.is_empty() {
        if let Some(comment) = html.strip_prefix("<!--") {
            html = comment.split_once("-->").ok_or("unclosed comment")?.1;
        } else if let Some(end) = html.strip_prefix("</") {
            let (tag, rest) = end.split_once('>').ok_or("unclosed end tag")?;
            tokens.push(Token::Close(tag.trim_end().to_ascii_lowercase()));
            html = rest;
        } else if let Some(start) = html.strip_prefix('<') {
            let (element, self_closing, rest) = opening_tag(start)?;
            let raw_text = !self_closing && matches!(element.tag.as_str(), "script" | "style");
            let tag = element.tag.clone();
            tokens.push(Token::Open(element, self_closing));
            html = rest;
            if raw_text {
                let end_tag = format!("</{tag}>");
                let end = html
                    .to_ascii_lowercase()
                    .find(&end_tag)
                    .ok_or("unclosed raw-text tag")?;
                tokens.push(Token::Text(html[..end].to_owned()));
                html = &html[end..];
            }
        } else {
            let (text, rest) = html.split_at(html.find('<').unwrap_or(html.len()));
            tokens.push(Token::Text(decode(text)));
            html = rest;
        }
    }

    let mut stack = vec![Element::new("#fragment")];
    for token in tokens {
        match token {
            Token::Open(element, self_closing) if self_closing || is_void(&element.tag) => {
                current(&mut stack)?.children.push(Node::Element(element));
            }
            Token::Open(element, _) => stack.push(element),
            Token::Close(tag) => {
                let element = stack
                    .pop()
                    .filter(|_| !stack.is_empty())
                    .ok_or_else(|| format!("unexpected closing tag </{tag}>"))?;
                if element.tag != tag {
                    return Err(format!("expected </{}>, found </{tag}>", element.tag));
                }
                current(&mut stack)?.children.push(Node::Element(element));
            }
            Token::Text(text) => current(&mut stack)?.children.push(Node::Text(text)),
        }
    }
    if stack.len() != 1 {
        return Err(format!("unclosed <{}>", current(&mut stack)?.tag));
    }
    stack.pop().ok_or_else(|| "missing fragment root".into())
}

fn current(stack: &mut [Element]) -> Result<&mut Element, String> {
    stack.last_mut().ok_or_else(|| "missing fragment root".into())
}

fn is_void(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn opening_tag(src: &str) -> Result<(Element, bool, &str), String> {
    let (tag, mut rest) = split_at_first(src, |c| c.is_ascii_whitespace() || matches!(c, '/' | '>'));
    if !tag.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return Err(format!("invalid opening tag <{tag}>"));
    }
    let mut element = Element::new(tag);
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace());
        if let Some(tail) = rest.strip_prefix("/>") {
            return Ok((element, true, tail));
        }
        if let Some(tail) = rest.strip_prefix('>') {
            return Ok((element, false, tail));
        }
        let (name, tail) = split_at_first(rest, |c| {
            c.is_ascii_whitespace() || matches!(c, '=' | '/' | '>' | '<' | '\'' | '"')
        });
        if name.is_empty() {
            return Err(format!("invalid attribute or unclosed opening tag <{tag}>"));
        }
        let name = name.to_ascii_lowercase();
        if element.attrs.contains_key(&name) {
            return Err(format!("duplicate attribute {name:?} on <{tag}>"));
        }
        rest = tail.trim_start_matches(|c: char| c.is_ascii_whitespace());
        let value = if let Some(value) = rest.strip_prefix('=') {
            let value = value.trim_start_matches(|c: char| c.is_ascii_whitespace());
            if let Some(quote) = value.chars().next().filter(|c| matches!(c, '\'' | '"')) {
                let (value, tail) = value[1..]
                    .split_once(quote)
                    .ok_or_else(|| format!("unclosed quoted attribute {name:?} on <{tag}>"))?;
                rest = tail;
                value
            } else {
                let (value, tail) = split_at_first(value, |c| c.is_ascii_whitespace() || c == '>');
                if value.is_empty() {
                    return Err(format!("missing value for {name:?} on <{tag}>"));
                }
                rest = tail;
                value
            }
        } else {
            ""
        };
        element.attrs.insert(name, decode(value));
    }
}

fn split_at_first(src: &str, predicate: impl FnMut(char) -> bool) -> (&str, &str) {
    src.split_at(src.find(predicate).unwrap_or(src.len()))
}

// Only the named entities used by the fixture generator, oxblade and these templates.
fn decode(mut value: &str) -> String {
    let mut output = String::new();
    while let Some((before, after)) = value.split_once('&') {
        output.push_str(before);
        let reference = after.split_once(';').and_then(|(name, rest)| {
            let c = match name {
                "amp" => '&',
                "quot" => '"',
                "apos" => '\'',
                "lt" => '<',
                "gt" => '>',
                "nbsp" => '\u{a0}',
                _ => {
                    let number = name.strip_prefix('#')?;
                    let code = if let Some(hex) = number.strip_prefix(['x', 'X']) {
                        u32::from_str_radix(hex, 16).ok()?
                    } else {
                        number.parse().ok()?
                    };
                    char::from_u32(code)?
                }
            };
            Some((c, rest))
        });
        if let Some((decoded, rest)) = reference {
            output.push(decoded);
            value = rest;
        } else {
            output.push('&');
            value = after;
        }
    }
    output.push_str(value);
    output
}
