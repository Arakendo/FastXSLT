//! Selected number instruction eligibility. Shared lowering owns all formatting semantics.
use super::{
    CompileFailure, Document, Instruction, NodeId, compiler, invalid, is_ascii_ncname,
    number_compiler, optional_attribute, require_probe_attribute_set,
    selected_positive_integer_literal, value_admission,
};

fn static_token(format: &str) -> Option<&str> {
    (format.len() <= 64 && !format.contains(['{', '}']))
        .then(|| format.trim_matches(|c: char| c == ' ' || c.is_ascii_punctuation()))
}

fn selected_decimal_number_format(format: &str) -> bool {
    static_token(format)
        .and_then(|token| token.strip_suffix('1'))
        .is_some_and(|padding| padding.bytes().all(|b| b == b'0'))
}

fn formatted_fraction(value: &str, format: Option<&str>) -> bool {
    // Keep even a rounded-up value in the shared Roman formatter's range.
    matches!(format, Some("1" | "01" | "A" | "a" | "I" | "i")) && positive_fraction(value, 3)
}

fn positive_fraction(value: &str, whole_digits: usize) -> bool {
    value.len() <= 16
        && value.split_once('.').is_some_and(|(whole, fraction)| {
            whole.len() <= whole_digits
                && selected_positive_integer_literal(whole)
                && (1..=12).contains(&fraction.len())
                && fraction.bytes().all(|digit| digit.is_ascii_digit())
        })
}

fn selected_multiple_number_format(format: &str) -> bool {
    format.len() <= 9 && format.split(['+', '-']).all(|token| token == "1")
}

fn alphabetic_sequence(format: &str) -> bool {
    (3..=9).contains(&format.len())
        && format
            .split(['.', '+', '-'])
            .all(|token| matches!(token, "A" | "a"))
}

fn qualified_count_union(pattern: &str) -> bool {
    pattern.len() <= 4096
        && pattern.is_ascii()
        && pattern.contains(':')
        && (2..=4).contains(&pattern.split('|').count())
        && pattern
            .split('|')
            .map(str::trim)
            .all(|arm| is_ascii_ncname(arm) || super::selected_qualified_element_pattern(arm))
}

fn qualified_document_union(pattern: &str) -> bool {
    if pattern.len() > 4096 || !pattern.is_ascii() || !pattern.contains(':') {
        return false;
    }
    let mut document_seen = false;
    for (index, arm) in pattern.split('|').map(str::trim).enumerate() {
        if index >= 7 {
            return false;
        }
        match arm {
            "/" if !document_seen => document_seen = true,
            name if is_ascii_ncname(name) || super::selected_qualified_element_pattern(name) => {}
            _ => return false,
        }
    }
    document_seen
}

fn selected_number_names(pattern: &str) -> bool {
    pattern.len() <= 4096
        && pattern.is_ascii()
        && pattern
            .split('|')
            .enumerate()
            .all(|(index, name)| index < 5 && is_ascii_ncname(name))
}

fn selected_position_modulo(pattern: &str) -> bool {
    if pattern.len() > 4096 || !pattern.is_ascii() {
        return false;
    }
    let Some((name, predicate)) = pattern.strip_suffix(']').and_then(|p| p.split_once('[')) else {
        return false;
    };
    let mut words = predicate.split_ascii_whitespace();
    is_ascii_ncname(name)
        && words.next() == Some("position()")
        && words.next() == Some("mod")
        && words
            .next()
            .is_some_and(|n| matches!(n.as_bytes(), [b'1'..=b'9']))
        && words.next() == Some("=")
        && words
            .next()
            .is_some_and(|n| matches!(n.as_bytes(), [b'0'..=b'9']))
        && words.next().is_none()
}

fn selected_any_format(document: &Document, element: NodeId, format: &str) -> bool {
    if document.attributes(element).len() == 3 {
        return static_token(format).is_some_and(|tokens| match tokens.as_bytes() {
            [b'A' | b'I'] => true,
            [b'A' | b'I' | b'1', separator, b'A' | b'I' | b'1'] => {
                *separator == b' ' || separator.is_ascii_punctuation()
            }
            _ => false,
        });
    }
    let size = optional_attribute(document, element, None, "grouping-size");
    let separator = optional_attribute(document, element, None, "grouping-separator");
    let attributes = usize::from(size.is_some()) + usize::from(separator.is_some());
    attributes > 0
        && document.attributes(element).len() == 3 + attributes
        && size.is_none_or(|s| matches!(s.as_bytes(), [b'1'..=b'9']))
        && separator.is_none_or(|s| {
            matches!(s.as_bytes(), [b' '])
                || (s.len() == 1
                    && s.as_bytes()[0].is_ascii_punctuation()
                    && !s.contains(['{', '}']))
        })
        && static_token(format) == Some("1")
}

fn unformatted_count_pattern(level: &str, count: &str, from: Option<&str>) -> bool {
    let plain_name = |name: &str| name.len() <= 4096 && name.is_ascii() && is_ascii_ncname(name);
    match level {
        "single" => {
            qualified_count_union(count)
                && from.is_none_or(|name| {
                    name.is_ascii() && super::selected_qualified_element_pattern(name)
                })
        }
        "multiple" => qualified_document_union(count) && from.is_none_or(plain_name),
        "any" => {
            (count == "*" && from.is_none_or(plain_name))
                || (from == Some("*") && plain_name(count))
        }
        _ => false,
    }
}

fn number_level_admitted(
    document: &Document,
    element: NodeId,
    version: super::LocalVersion,
    level: Option<&str>,
    format: Option<&str>,
) -> bool {
    let from = optional_attribute(document, element, None, "from");
    let count = optional_attribute(document, element, None, "count");
    match (level, from, count) {
        (Some(level), boundary, Some(pattern))
            if matches!(version, super::LocalVersion::LegacyNormal)
                && unformatted_count_pattern(level, pattern, boundary) =>
        {
            document.attributes(element).len() == 2 + usize::from(boundary.is_some())
                && compiler::effective_xpath_default_namespace(document, element).is_none()
        }
        (Some("multiple"), Some("/"), None) => {
            matches!(version, super::LocalVersion::LegacyNormal)
                && document.attributes(element).len() == 2
                && compiler::effective_xpath_default_namespace(document, element).is_none()
        }
        (Some("any"), Some(name), None)
            if name.len() <= 4096
                && name.is_ascii()
                && is_ascii_ncname(name)
                && format.is_some_and(|f| selected_any_format(document, element, f)) =>
        {
            compiler::effective_xpath_default_namespace(document, element).is_none()
        }
        (Some("single" | "any"), None, None) => {
            document.attributes(element).len() == 1 + usize::from(format.is_some())
                && format.is_none_or(selected_decimal_number_format)
        }
        (Some("multiple"), _, _)
        | (Some("single" | "any"), Some(_), _)
        | (None | Some("single" | "any"), None, Some(_)) => {
            document.attributes(element).len()
                == [level, from, count, format].into_iter().flatten().count()
                && from.is_none_or(selected_number_names)
                && count.is_none_or(|pattern| {
                    selected_number_names(pattern)
                        || (matches!(level, Some("single" | "multiple"))
                            && from.is_none()
                            && matches!(format, None | Some("1"))
                            && selected_position_modulo(pattern))
                        || (level == Some("multiple")
                            && from.is_none()
                            && matches!(format, None | Some("1"))
                            && pattern.len() <= 4096
                            && pattern.is_ascii()
                            && pattern.split_once('/').is_some_and(|(parent, child)| {
                                is_ascii_ncname(parent) && is_ascii_ncname(child)
                            }))
                        || (matches!(level, Some("single" | "any"))
                            && pattern.len() <= 4096
                            && pattern.is_ascii()
                            && !pattern.contains(['|', '/'])
                            && value_admission::child_attribute_equality(pattern))
                })
                && compiler::effective_xpath_default_namespace(document, element).is_none()
                && if level == Some("multiple") {
                    format.is_none_or(selected_multiple_number_format)
                        || (matches!(version, super::LocalVersion::LegacyNormal)
                            && count.is_none()
                            && from.is_some_and(is_ascii_ncname)
                            && format.is_some_and(selected_decimal_number_format))
                        || (from.is_none()
                            && count.is_some_and(selected_number_names)
                            && format.is_some_and(|f| {
                                alphabetic_sequence(f)
                                    || (matches!(version, super::LocalVersion::LegacyNormal)
                                        && f.len() > 1
                                        && static_token(f) == Some("A"))
                            }))
                } else {
                    format.is_none_or(selected_decimal_number_format)
                        || (matches!(version, super::LocalVersion::LegacyNormal)
                            && from.is_none()
                            && count.is_some_and(is_ascii_ncname)
                            && matches!(
                                (level, format),
                                (None, Some("A." | "a.")) | (Some("any"), Some("I." | "i."))
                            ))
                }
        }
        _ => false,
    }
}

pub(super) fn compile(
    document: &Document,
    element: NodeId,
    version: super::LocalVersion,
    bindings: &[String],
) -> Result<Instruction, CompileFailure> {
    let format = optional_attribute(document, element, None, "format");
    let level = optional_attribute(document, element, None, "level");
    if !number_level_admitted(document, element, version, level, format)
        && !number_value_admitted(document, element, version, level, format)
    {
        require_probe_attribute_set(document, element, "format")?;
    }
    let instruction = number_compiler::compile_with_format_compatibility(document, element, true)?;
    if let Instruction::Number {
        format: crate::xslt::golden_semantics_experiment::NumberFormatPlan::Xslt10Variable(name),
        ..
    } = &instruction
        && !bindings.contains(name)
    {
        return Err(invalid(
            "XPST0008",
            format!("unbound numbering format variable: ${name}"),
            document.location(element),
        ));
    }
    Ok(instruction)
}

fn number_value_admitted(
    document: &Document,
    element: NodeId,
    version: super::LocalVersion,
    level: Option<&str>,
    format: Option<&str>,
) -> bool {
    let Some(value) = optional_attribute(document, element, None, "value") else {
        return false;
    };
    let attributes = document.attributes(element).len();
    if attributes == 2 && formatted_fraction(value, format) {
        return true;
    }
    if !format.is_none_or(selected_decimal_number_format) {
        return false;
    }
    let legacy = matches!(version, super::LocalVersion::LegacyNormal);
    if let Some(level) = level {
        return legacy
            && level == "single"
            && value == "position()"
            && attributes == 2 + usize::from(format.is_some());
    }
    let literal = if legacy && attributes == 1 && value.len() <= 18 {
        crate::xpath::static_string_experiment::quoted_literal(value).unwrap_or(value)
    } else {
        value
    };
    attributes == 1 + usize::from(format.is_some())
        && (matches!(value, "position()" | ".")
            || selected_positive_integer_literal(literal)
            || (legacy
                && attributes == 1
                && value
                    .strip_prefix('-')
                    .is_some_and(selected_positive_integer_literal))
            || (legacy && attributes == 1 && positive_fraction(literal, 14))
            || (legacy
                && attributes == 1
                && value.strip_prefix('.').is_some_and(|digits| {
                    (1..=32).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
                }))
            || (legacy
                && value.len() <= 4096
                && value.is_ascii()
                && is_ascii_ncname(value)
                && super::super::super::uses_xslt10_compatibility(document, element)
                && compiler::effective_xpath_default_namespace(document, element).is_none()))
}

/// Only a direct, unnamed element rule proves source focus for this constructor.
/// The shared computed attribute compiler owns number pattern lowering.
pub(super) fn numbered_attribute(document: &Document, parent: NodeId, attribute: NodeId) -> bool {
    let Some(template) = document.parent(parent) else {
        return false;
    };
    let Some((_, number)) = attribute_instruction(document, attribute) else {
        return false;
    };
    super::is_xslt_element(document, template, "template")
        && document.attributes(template).len() == 1
        && optional_attribute(document, template, None, "match").is_some_and(|name| {
            plain_name(name) || super::bound_prefixed_qname(document, template, name)
        })
        && super::is_xslt_element(document, number, "number")
        && document.attributes(number).len() == 2
        && matches!(
            optional_attribute(document, number, None, "level"),
            Some("single" | "any")
        )
        && optional_attribute(document, number, None, "from")
            .is_some_and(|name| super::bound_prefixed_qname(document, number, name))
}

fn plain_name(name: &str) -> bool {
    name.len() <= 4096 && name.is_ascii() && is_ascii_ncname(name)
}

fn attribute_instruction(document: &Document, attribute: NodeId) -> Option<(&str, NodeId)> {
    let name = optional_attribute(document, attribute, None, "name")?;
    if !super::is_xslt_element(document, attribute, "attribute")
        || document.attributes(attribute).len() != 1
        || !plain_name(name)
        || name == "xmlns"
    {
        return None;
    }
    match super::meaningful_children(document, attribute).as_slice() {
        [child] if document.children(*child).is_empty() => Some((name, *child)),
        _ => None,
    }
}

/// The attributes use the same focus but only position depends on dispatch.
/// The normal sequence compiler still checks and lowers both tail instructions.
pub(super) fn number_position_pair(
    document: &Document,
    parent: NodeId,
    children: &[NodeId],
) -> bool {
    let [first, second, tail @ ..] = children else {
        return false;
    };
    let Some((a, number)) = attribute_instruction(document, *first) else {
        return false;
    };
    let Some((b, position)) = attribute_instruction(document, *second) else {
        return false;
    };
    let Some(template) = document.parent(parent) else {
        return false;
    };
    let mode = optional_attribute(document, template, None, "mode");
    let pattern = optional_attribute(document, template, None, "match");
    let mode_text = pattern == Some("text()") && mode.is_some() && tail.is_empty();
    if a == b
        || !super::is_xslt_element(document, template, "template")
        || !(pattern.is_some_and(plain_name) || mode_text)
        || document.attributes(template).len() != 1 + usize::from(mode.is_some())
        || !mode.is_none_or(plain_name)
        || !super::is_xslt_element(document, number, "number")
        || !document.attributes(number).is_empty()
        || !super::is_xslt_element(document, position, "value-of")
        || document.attributes(position).len() != 1
        || optional_attribute(document, position, None, "select") != Some("position()")
    {
        return false;
    }
    tail.is_empty()
        || matches!(tail, [value, dispatch]
        if super::is_xslt_element(document,*value,"value-of")
        && document.attributes(*value).len()==1 && document.children(*value).is_empty()
        && optional_attribute(document,*value,None,"select").and_then(|s|s.strip_suffix("[1]")).is_some_and(plain_name)
        && super::is_xslt_element(document,*dispatch,"apply-templates")
        && document.attributes(*dispatch).len()==2 && document.children(*dispatch).is_empty()
        && matches!(optional_attribute(document,*dispatch,None,"select"),Some("." | "../node()"))
        && optional_attribute(document,*dispatch,None,"mode").is_some_and(plain_name))
}
