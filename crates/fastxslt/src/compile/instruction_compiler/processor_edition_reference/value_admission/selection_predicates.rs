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

pub(in super::super) fn grouped_descendant_child(expression: &str) -> bool {
    if expression.len() > 4096 || !expression.is_ascii() {
        return false;
    }
    let Some((parent, step)) = expression
        .strip_prefix("(child::")
        .and_then(|s| s.split_once("/descendant-or-self::node())/"))
    else {
        return false;
    };
    is_ascii_ncname(parent)
        && step
            .strip_suffix(']')
            .and_then(|s| s.split_once('['))
            .is_some_and(|(name, index)| is_ascii_ncname(name) && bounded_child_index(index))
}

fn bounded_child_index(index: &str) -> bool {
    index.bytes().all(|b| b.is_ascii_digit()) && index.parse::<u8>().is_ok_and(|v| v <= 128)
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
        && bounded_child_index(index)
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

pub(super) fn following_text_count(expression: &str) -> bool {
    if expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("count(//following::text()[parent::")
            .and_then(|s| s.strip_suffix("])"))
            .is_some_and(is_ascii_ncname)
    {
        return true;
    }
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("count(")
            .and_then(|s| s.strip_suffix("/following::text())"))
            .is_some_and(is_ascii_ncname)
}

pub(super) fn qualified_preceding_text_count(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("count(")
            .and_then(|s| {
                s.strip_suffix("/preceding::text())")
                    .or_else(|| s.strip_suffix("/preceding-sibling::text())"))
            })
            .and_then(|s| s.split_once('/'))
            .is_some_and(|(parent, child)| {
                is_ascii_ncname(parent)
                    && child.split_once(':').is_some_and(|(prefix, local)| {
                        is_ascii_ncname(prefix) && is_ascii_ncname(local)
                    })
            })
}

pub(in super::super) fn qualified_child_step(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .split_once(':')
            .is_some_and(|(prefix, local)| is_ascii_ncname(prefix) && is_ascii_ncname(local))
}

pub(super) fn named_ancestor_union_count(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some(body) = expression
        .trim()
        .strip_prefix("count(")
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    named_ancestor_union(body)
}

pub(in super::super) fn grouped_ancestor_last(expression: &str) -> bool {
    expression.len() <= 4096
        && expression.is_ascii()
        && expression
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(")[last()]"))
            .is_some_and(named_ancestor_union)
}

fn named_ancestor_union(body: &str) -> bool {
    let mut branches = body.split('|');
    (2..=8).contains(&branches.clone().count())
        && branches.all(|s| {
            s.trim()
                .strip_prefix("ancestor::")
                .is_some_and(is_ascii_ncname)
        })
}

pub(super) fn named_ancestor_attribute(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    // These are eligibility shapes, not normalization: the shared parser retains
    // the distinction between reverse-axis and grouped document-order position.
    [
        ("ancestor::", "/@", ""),
        ("ancestor::", "[1]/@", ""),
        ("(ancestor::", "[1])/@", ""),
        ("(ancestor::", ")[1]/@", ""),
        ("((ancestor::", "))[1]/@", ""),
        ("(((ancestor::", ")[1])/@", ")"),
    ]
    .into_iter()
    .any(|(prefix, middle, suffix)| {
        expression
            .strip_prefix(prefix)
            .and_then(|s| s.strip_suffix(suffix))
            .and_then(|s| s.split_once(middle))
            .is_some_and(|(element, attribute)| {
                is_ascii_ncname(element) && is_ascii_ncname(attribute)
            })
    })
}

pub(super) fn last_child_name_count(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("count(")
            .and_then(|s| s.strip_suffix("])"))
            .and_then(|s| s.split_once("/*[last()][name()="))
            .is_some_and(|(parent, literal)| {
                is_ascii_ncname(parent)
                    && xpath_string_literal(literal.trim()).is_some_and(|s| s.len() <= 128)
            })
}

pub(in super::super) fn direct_node_string(path: &str) -> bool {
    matches!(path, "/" | ".." | "comment()" | "processing-instruction()")
        || path.len() <= 4096
            && path
                .strip_suffix("/@xml:space")
                .and_then(|s| s.split_once('/'))
                .is_some_and(|(first, second)| is_ascii_ncname(first) && is_ascii_ncname(second))
}

pub(in super::super) fn named_child_attribute_path(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .split_once("/@")
            .is_some_and(|(path, attribute)| {
                let mut steps = path.split('/');
                (1..=8).contains(&steps.clone().count())
                    && steps.all(is_ascii_ncname)
                    && is_ascii_ncname(attribute)
            })
}

pub(in super::super) fn grandparent_child_first(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("../../")
            .and_then(|s| s.strip_suffix("[1]"))
            .and_then(|s| s.split_once('/'))
            .is_some_and(|(parent, child)| is_ascii_ncname(parent) && is_ascii_ncname(child))
}

/// Narrow iteration admission; evaluation remains in the shared path predicate.
pub(in super::super) fn descendant_parent_attribute(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_suffix(']')
            .and_then(|s| s.split_once('['))
            .is_some_and(|(path, predicate)| {
                path.split_once("//").is_some_and(|(child, descendant)| {
                    is_ascii_ncname(child) && is_ascii_ncname(descendant)
                }) && predicate.split_once('=').is_some_and(|(left, right)| {
                    left.trim()
                        .strip_prefix("../@")
                        .is_some_and(is_ascii_ncname)
                        && xpath_string_literal(right.trim()).is_some()
                })
            })
}

/// Fixed iteration selectors; predicates are exact spellings, not general grammar.
pub(in super::super) fn simple_axis_iteration(select: &str) -> bool {
    matches!(
        select,
        "*" | "./*"
            | "current()"
            | ".."
            | "node()"
            | "text()"
            | "comment()"
            | "processing-instruction()"
            | "//*"
            | "//*[@*]"
            | "//comment()"
            | "//processing-instruction()"
            | "/descendant::*"
            | "descendant-or-self::*"
            | "ancestor-or-self::*"
            | "ancestor::*"
            | "ancestor::node()"
            | "attribute::*"
            | "@*"
            | ".//@*"
            | "following::*"
    )
}

pub(in super::super) fn descendant_child_presence(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("//")
            .and_then(|s| s.strip_suffix(']'))
            .and_then(|s| s.split_once('['))
            .is_some_and(|(name, child)| is_ascii_ncname(name) && is_ascii_ncname(child))
}
