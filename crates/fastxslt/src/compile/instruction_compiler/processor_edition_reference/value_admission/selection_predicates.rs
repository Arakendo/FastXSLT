//! Bounded selected-profile selection eligibility; shared `XPath` owns semantics.
use super::{is_ascii_ncname, xpath_string_literal};

pub(in super::super) fn child_name_prefix(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("*[starts-with(")
            .and_then(|s| s.strip_suffix(")]"))
            .and_then(|s| s.split_once(','))
            .is_some_and(|(name, prefix)| {
                matches!(name.trim(), "name()" | "name(.)")
                    && xpath_string_literal(prefix.trim()).is_some_and(|s| s.len() <= 128)
            })
}

pub(in super::super) fn descendant_name_length(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("descendant::*[")
            .and_then(|s| s.strip_suffix(']'))
            .and_then(|s| s.split_once('='))
            .is_some_and(|(function, length)| {
                let length = length.trim();
                matches!(
                    function.trim(),
                    "string-length(name())" | "string-length(name(.))"
                ) && !length.is_empty()
                    && length.bytes().all(|b| b.is_ascii_digit())
                    && length.parse::<u8>().is_ok_and(|v| v <= 128)
            })
}

pub(in super::super) fn child_descendant_or_attribute(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    expression
        .strip_suffix(']')
        .and_then(|s| s.split_once('['))
        .is_some_and(|(child, predicate)| {
            is_ascii_ncname(child) && descendant_or_attribute_predicate(predicate)
        })
}

pub(in super::super) fn child_negated_descendant_or_attribute(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    expression
        .strip_suffix(']')
        .and_then(|s| s.split_once('['))
        .is_some_and(|(child, predicate)| {
            is_ascii_ncname(child)
                && predicate
                    .strip_prefix("not(")
                    .and_then(|s| s.strip_suffix(')'))
                    .is_some_and(descendant_or_attribute_predicate)
        })
}

fn descendant_or_attribute_predicate(predicate: &str) -> bool {
    use super::super::super::boolean_expression_compiler as boolean;
    let Some((left, right)) = boolean::split_top_level_or(predicate) else {
        return false;
    };
    let equality = boolean::strip_enclosing_parentheses(left.trim());
    right.trim().strip_prefix('@').is_some_and(is_ascii_ncname)
        && equality.split_once('=').is_some_and(|(literal, axis)| {
            axis.trim() == "descendant::*"
                && xpath_string_literal(literal.trim()).is_some_and(|s| s.len() <= 128)
        })
}

pub(in super::super) fn descendant_child_count_filter(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    expression
        .strip_prefix("//")
        .and_then(|s| s.split_once("[count(./"))
        .is_some_and(|(name, rest)| {
            is_ascii_ncname(name)
                && rest
                    .strip_suffix(']')
                    .and_then(|s| s.split_once(')'))
                    .is_some_and(|(child, comparison)| {
                        is_ascii_ncname(child.trim())
                            && comparison.trim().strip_prefix('=').is_some_and(|value| {
                                let value = value.trim();
                                !value.is_empty()
                                    && value.bytes().all(|b| b.is_ascii_digit())
                                    && value.parse::<u8>().is_ok_and(|v| v <= 128)
                            })
                    })
        })
}

pub(in super::super) fn root_descendant_indexed_value(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("//")
            .and_then(|s| s.strip_suffix(']'))
            .and_then(|s| s.split_once('['))
            .is_some_and(|(name, index)| {
                is_ascii_ncname(name)
                    && !index.is_empty()
                    && index.bytes().all(|b| b.is_ascii_digit())
                    && index.parse::<u8>().is_ok_and(|v| v <= 128)
            })
}

pub(in super::super) fn child_descendant_indexed_iteration(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((path, index)) = expression.strip_suffix(']').and_then(|s| s.split_once('[')) else {
        return false;
    };
    let path = path
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(path);
    path.split_once("//")
        .or_else(|| {
            (!expression.starts_with('('))
                .then(|| path.split_once("/descendant::"))
                .flatten()
        })
        .is_some_and(|(parent, name)| {
            is_ascii_ncname(parent)
                && (is_ascii_ncname(name)
                    || expression.starts_with('(')
                        && name.strip_prefix('@').is_some_and(is_ascii_ncname))
        })
        && !index.is_empty()
        && index.bytes().all(|b| b.is_ascii_digit())
        && index.parse::<u8>().is_ok_and(|v| v <= 128)
}

pub(in super::super) fn named_descendant_union(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    if let Some((left, right)) = expression.split_once('|') {
        let descendant = |path: &str| path.trim().strip_prefix("//").is_some_and(is_ascii_ncname);
        let sibling = |path: &str| {
            path.trim()
                .strip_prefix("preceding-sibling::")
                .is_some_and(is_ascii_ncname)
        };
        if (descendant(left) && sibling(right)) || (sibling(left) && descendant(right)) {
            return true;
        }
    }
    let mut alternatives = expression.split('|');
    (2..=8).contains(&alternatives.clone().count())
        && alternatives.all(|path| {
            path.trim_matches([' ', '\t', '\r', '\n'])
                .strip_prefix("//")
                .is_some_and(is_ascii_ncname)
        })
}

pub(super) fn child_kind_count(expression: &str) -> bool {
    if expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("count(//child::node()[parent::")
            .or_else(|| {
                expression
                    .trim()
                    .strip_prefix("count(//self::node()[parent::")
            })
            .and_then(|s| s.strip_suffix("])"))
            .is_some_and(is_ascii_ncname)
    {
        return true;
    }
    if expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("count(")
            .and_then(|s| s.strip_suffix("/child::node())"))
            .is_some_and(is_ascii_ncname)
    {
        return true;
    }
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("count(")
            .and_then(|s| s.strip_suffix(')'))
            .and_then(|path| {
                path.trim()
                    .strip_suffix("/text()")
                    .or_else(|| path.trim().strip_suffix("/comment()"))
            })
            .is_some_and(|path| path.split('/').all(is_ascii_ncname))
}
