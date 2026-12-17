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
    matches!(format, Some("1" | "01" | "A" | "a" | "I" | "i"))
        && value.len() <= 16
        && value.split_once('.').is_some_and(|(whole, fraction)| {
            whole.len() <= 3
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

pub(super) fn compile(
    document: &Document,
    element: NodeId,
    version: super::LocalVersion,
    bindings: &[String],
) -> Result<Instruction, CompileFailure> {
    let format = optional_attribute(document, element, None, "format");
    let level = optional_attribute(document, element, None, "level");
    let from = optional_attribute(document, element, None, "from");
    let count = optional_attribute(document, element, None, "count");
    let admitted_level = match (level, from, count) {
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
                            && format.is_some_and(alphabetic_sequence))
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
    };
    if !admitted_level && !number_value_admitted(document, element, version, level, format) {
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
    attributes == 1 + usize::from(format.is_some())
        && (matches!(value, "position()" | ".")
            || selected_positive_integer_literal(value)
            || (legacy
                && value.len() <= 4096
                && value.is_ascii()
                && is_ascii_ncname(value)
                && super::super::super::uses_xslt10_compatibility(document, element)
                && compiler::effective_xpath_default_namespace(document, element).is_none()))
}
