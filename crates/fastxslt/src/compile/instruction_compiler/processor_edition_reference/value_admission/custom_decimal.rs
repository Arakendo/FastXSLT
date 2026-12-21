//! Admission only. The shared formatter interprets the symbols and reports picture errors.
use super::super::{Document, NodeId, NodeKind, is_xslt_element, optional_attribute};
use super::{
    format_literal_product, format_numeric_literal, numeric_shape, passive_negative_prefix,
    xpath_string_literal,
};

enum Symbols {
    DigitAndPattern(char, char),
    DecimalAndGrouping(char, char),
}

fn symbols(document: &Document, element: NodeId) -> Option<Symbols> {
    let named = optional_attribute(document, element, None, "name").is_some();
    if document.attributes(element).len() != 2 + usize::from(named) {
        return None;
    }
    let symbol = |name| {
        optional_attribute(document, element, None, name)?
            .parse::<char>()
            .ok()
    };
    if !named && let Some(digit) = symbol("digit") {
        let separator = symbol("pattern-separator")?;
        return (digit != separator
            && passive_negative_prefix(digit)
            && passive_negative_prefix(separator))
        .then_some(Symbols::DigitAndPattern(digit, separator));
    }
    let decimal = symbol("decimal-separator")?;
    let grouping = symbol("grouping-separator")?;
    let punctuation = |c| matches!(c, '.' | ',') || passive_negative_prefix(c);
    // The shared declaration compiler diagnoses colliding separators.
    (punctuation(decimal) && (grouping == ' ' || punctuation(grouping)))
        .then_some(Symbols::DecimalAndGrouping(decimal, grouping))
}

pub(in super::super) fn paired_symbols(document: &Document, element: NodeId) -> bool {
    symbols(document, element).is_some()
}

// The module guard permits one standalone declaration. Bound each lookup.
fn declaration(document: &Document) -> Option<NodeId> {
    let root = document
        .children(document.document_node())
        .iter()
        .take(32)
        .copied()
        .find(|n| document.kind(*n) == NodeKind::Element)?;
    document
        .children(root)
        .iter()
        .take(32)
        .copied()
        .find(|n| is_xslt_element(document, *n, "decimal-format"))
}

fn separator_picture(picture: &str, decimal: char, grouping: char) -> bool {
    picture
        .chars()
        .all(|c| matches!(c, '0' | '#') || c == decimal || c == grouping)
}

fn named_picture(document: &Document, expression: &str) -> Option<bool> {
    let body = expression
        .strip_prefix("format-number(")?
        .strip_suffix(')')?;
    let args = crate::xpath::static_string_experiment::split_arguments(body, 3)?;
    let [number, picture, name] = args.as_slice() else {
        return None;
    };
    let picture = xpath_string_literal(picture)?;
    let name = xpath_string_literal(name)?;
    let element = declaration(document)?;
    if optional_attribute(document, element, None, "name") != Some(name)
        || !(1..=128).contains(&picture.len())
    {
        return Some(false);
    }
    if let Some(Symbols::DecimalAndGrouping(decimal, grouping)) = symbols(document, element) {
        return Some(
            format_numeric_literal(number) && separator_picture(picture, decimal, grouping),
        );
    }
    let sign = optional_attribute(document, element, None, "minus-sign")?;
    if optional_attribute(document, element, None, "infinity").is_some() {
        return Some(
            numeric_shape(picture)
                && number.split_once(" div ").is_some_and(|(left, right)| {
                    let left = left.trim();
                    !left.starts_with('+') && left.parse::<i32>().is_ok() && right.trim() == "0"
                }),
        );
    }
    let product = format_literal_product(number);
    Some(
        (format_numeric_literal(number) || product)
            && (numeric_shape(picture)
                || (!product
                    && picture
                        .strip_prefix('-')
                        .or_else(|| picture.strip_prefix(sign))
                        .is_some_and(numeric_shape))
                || (product
                    && picture.split_once(';').is_some_and(|(positive, negative)| {
                        numeric_shape(positive) && numeric_shape(negative)
                    }))),
    )
}

pub(in super::super) fn custom_decimal_picture(document: &Document, expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    if let Some(admitted) = named_picture(document, expression) {
        return admitted;
    }
    let Some((number, picture)) = expression
        .strip_prefix("format-number(")
        .and_then(|s| s.strip_suffix(')'))
        .and_then(|s| s.split_once(','))
    else {
        return false;
    };
    let Some(picture) = xpath_string_literal(picture.trim()) else {
        return false;
    };
    if !(1..=128).contains(&picture.len()) || !format_numeric_literal(number.trim()) {
        return false;
    }
    if picture.strip_prefix('-').is_some_and(numeric_shape) {
        return true;
    }
    let Some(pair) = declaration(document)
        .filter(|&n| optional_attribute(document, n, None, "name").is_none())
        .and_then(|n| symbols(document, n))
    else {
        return false;
    };
    let (digit, separator) = match pair {
        Symbols::DecimalAndGrouping(decimal, grouping) => {
            return separator_picture(picture, decimal, grouping);
        }
        Symbols::DigitAndPattern(digit, separator) => (digit, separator),
    };
    let numeric = |part: &str| {
        let body = part.strip_prefix(['+', '-']).unwrap_or(part);
        !body.is_empty()
            && body
                .chars()
                .all(|c| c == digit || matches!(c, '0' | ',' | '.'))
    };
    picture.split_once(separator).map_or_else(
        || numeric(picture),
        |(positive, negative)| numeric(positive) && numeric(negative),
    )
}
