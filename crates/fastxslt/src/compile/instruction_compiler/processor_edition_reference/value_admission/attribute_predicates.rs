//! Bounded iteration eligibility only; shared `XPath` owns Boolean semantics.
use super::{is_ascii_ncname, xpath_string_literal};

pub(in super::super) fn child_attribute_conjunction(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((child, predicate)) = expression.strip_suffix(']').and_then(|s| s.split_once('['))
    else {
        return false;
    };
    let Some((left, right)) = predicate.split_once(" and ") else {
        return false;
    };
    let equality = |value: &str| {
        value
            .trim()
            .strip_prefix('@')
            .and_then(|s| s.split_once('='))
            .is_some_and(|(attribute, literal)| {
                is_ascii_ncname(attribute.trim())
                    && xpath_string_literal(literal.trim()).is_some_and(|s| s.len() <= 128)
            })
    };
    is_ascii_ncname(child) && equality(left) && equality(right)
}

pub(in super::super) fn child_attribute_disjunction(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((child, predicate)) = expression.strip_suffix(']').and_then(|s| s.split_once('['))
    else {
        return false;
    };
    let mut terms = predicate.split(" or ");
    is_ascii_ncname(child)
        && (2..=8).contains(&terms.clone().count())
        && terms.all(|value| {
            value
                .trim()
                .strip_prefix('@')
                .and_then(|s| s.split_once('='))
                .is_some_and(|(attribute, literal)| {
                    is_ascii_ncname(attribute.trim())
                        && xpath_string_literal(literal.trim()).is_some_and(|s| {
                            s.len() <= 128 && !s.contains(" and ") && !s.contains(" or ")
                        })
                })
        })
}

pub(in super::super) fn child_attribute_mixed(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((child, predicate)) = expression.strip_suffix(']').and_then(|s| s.split_once('['))
    else {
        return false;
    };
    let mut groups = predicate.split(" or ");
    if !is_ascii_ncname(child)
        || !(2..=4).contains(&groups.clone().count())
        || !predicate.contains(" and ")
    {
        return false;
    }
    let mut total = 0;
    groups.all(|group| {
        let mut atoms = group.split(" and ");
        let count = atoms.clone().count();
        total += count;
        (1..=4).contains(&count)
            && total <= 8
            && atoms.all(|value| {
                value
                    .trim()
                    .strip_prefix('@')
                    .and_then(|s| s.split_once('='))
                    .is_some_and(|(attribute, literal)| {
                        is_ascii_ncname(attribute.trim())
                            && xpath_string_literal(literal.trim()).is_some_and(|s| {
                                s.len() <= 128 && !s.contains(" and ") && !s.contains(" or ")
                            })
                    })
            })
    })
}

pub(in super::super) fn child_attribute_grouped(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((child, predicate)) = expression.strip_suffix(']').and_then(|s| s.split_once('['))
    else {
        return false;
    };
    let opens = predicate.bytes().filter(|b| *b == b'(').count();
    let closes = predicate.bytes().filter(|b| *b == b')').count();
    if !is_ascii_ncname(child)
        || !(1..=8).contains(&opens)
        || opens != closes
        || !predicate.contains(" or ")
    {
        return false;
    }
    let mut leaves = 0;
    grouped_attribute_tree(predicate, 0, &mut leaves, false) && (2..=8).contains(&leaves)
}

fn grouped_attribute_tree(
    expression: &str,
    depth: usize,
    leaves: &mut usize,
    existence_only: bool,
) -> bool {
    use super::super::super::boolean_expression_compiler as boolean;
    if depth >= 16 || *leaves >= 8 {
        return false;
    }
    let expression = boolean::strip_enclosing_parentheses(expression.trim());
    if let Some((left, right)) =
        boolean::split_top_level_or(expression).or_else(|| boolean::split_top_level_and(expression))
    {
        return grouped_attribute_tree(left, depth + 1, leaves, existence_only)
            && grouped_attribute_tree(right, depth + 1, leaves, existence_only);
    }
    *leaves += 1;
    if existence_only {
        return expression.strip_prefix('@').is_some_and(is_ascii_ncname);
    }
    expression
        .strip_prefix('@')
        .and_then(|s| s.split_once('='))
        .is_some_and(|(attribute, literal)| {
            is_ascii_ncname(attribute.trim())
                && xpath_string_literal(literal.trim()).is_some_and(|s| {
                    s.len() <= 128
                        && !s.contains(['(', ')'])
                        && !s.contains(" and ")
                        && !s.contains(" or ")
                })
        })
}

pub(in super::super) fn child_attribute_existence_boolean(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((child, predicate)) = expression.strip_suffix(']').and_then(|s| s.split_once('['))
    else {
        return false;
    };
    let opens = predicate.bytes().filter(|b| *b == b'(').count();
    let closes = predicate.bytes().filter(|b| *b == b')').count();
    if !is_ascii_ncname(child) || opens > 8 || opens != closes || !predicate.contains(" or ") {
        return false;
    }
    let mut leaves = 0;
    grouped_attribute_tree(predicate, 0, &mut leaves, true) && (2..=8).contains(&leaves)
}
