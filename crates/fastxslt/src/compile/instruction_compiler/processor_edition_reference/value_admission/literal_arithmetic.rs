//! Bounded arithmetic eligibility. Shared lowering owns operator semantics.
use super::{is_ascii_ncname, xpath_string_literal};

pub(super) fn child_integer_addition(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((left, right)) = expression.split_once('+') else {
        return false;
    };
    let integer = |s: &str| !s.trim().starts_with('+') && s.trim().parse::<i32>().is_ok();
    let child = |s: &str| s.trim() == "*" || is_ascii_ncname(s.trim());
    (child(left) && integer(right)) || (integer(left) && child(right))
}

pub(super) fn attribute_integer_subtraction(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator, split_paths};
    expression.len() <= 4096
        && !expression.contains(['(', ')'])
        && split_paths(expression).is_some_and(|(left, operator, right)| {
            operator == BinaryNumericOperator::Subtract
                && left
                    .strip_prefix('@')
                    .is_some_and(|name| name == "*" || is_ascii_ncname(name))
                && !right.starts_with('+')
                && right.parse::<i32>().is_ok()
        })
}

pub(super) fn integer_child_subtraction(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator, split_paths};
    expression.len() <= 4096
        && !expression.contains(['(', ')'])
        && split_paths(expression).is_some_and(|(left, operator, right)| {
            operator == BinaryNumericOperator::Subtract
                && !left.starts_with('+')
                && left.parse::<i32>().is_ok()
                && (right == "*" || is_ascii_ncname(right))
        })
}

pub(super) fn integer_child_division(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator, split_paths};
    expression.len() <= 4096
        && !expression.contains(['(', ')'])
        && split_paths(expression).is_some_and(|(left, operator, right)| {
            operator == BinaryNumericOperator::Divide
                && !left.starts_with('+')
                && left.parse::<i32>().is_ok()
                && (right == "*" || is_ascii_ncname(right))
        })
}

pub(super) fn child_product_integer_difference(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator, split_paths};
    if expression.len() > 4096 {
        return false;
    }
    // The shared splitter removes grouping parentheses. Inspect the raw product
    // spelling first so this guard admits exactly one grouped right operand.
    let Some((left, right)) = expression.split_once('*') else {
        return false;
    };
    if !is_ascii_ncname(left.trim()) {
        return false;
    }
    let Some(inner) = right
        .trim()
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    !inner.contains(['(', ')'])
        && split_paths(inner).is_some_and(|(child, op, integer)| {
            op == BinaryNumericOperator::Subtract
                && is_ascii_ncname(child)
                && !integer.starts_with('+')
                && integer.parse::<i32>().is_ok()
        })
}

pub(super) fn wildcard_difference_product(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator, split_paths};
    if expression.len() > 4096 {
        return false;
    }
    let Some(group) = expression
        .trim()
        .strip_suffix('*')
        .and_then(|s| s.trim_end().strip_suffix('*'))
    else {
        return false;
    };
    let Some(inner) = group
        .trim()
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    !inner.contains(['(', ')'])
        && split_paths(inner).is_some_and(|(child, op, integer)| {
            child == "*"
                && op == BinaryNumericOperator::Subtract
                && !integer.starts_with('+')
                && integer.parse::<i32>().is_ok()
        })
}

pub(super) fn wildcard_difference_division(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator, split_paths};
    if expression.len() > 4096 {
        return false;
    }
    let Some((group, tail)) = expression
        .trim()
        .strip_prefix('(')
        .and_then(|s| s.split_once(')'))
    else {
        return false;
    };
    let Some(divisor) = tail.trim_start().strip_prefix("div") else {
        return false;
    };
    let integer = |s: &str| !s.trim().starts_with('+') && s.trim().parse::<i32>().is_ok();
    !group.contains(['(', ')'])
        && integer(divisor)
        && split_paths(group).is_some_and(|(child, op, value)| {
            child == "*" && op == BinaryNumericOperator::Subtract && integer(value)
        })
        && split_paths(expression).is_some_and(|(_, op, _)| op == BinaryNumericOperator::Divide)
}

pub(super) fn string_integer_division(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((left, right)) = expression.split_once(" div ") else {
        return false;
    };
    let integer = |s: &str| !s.starts_with('+') && s.parse::<i32>().is_ok();
    xpath_string_literal(left.trim())
        .is_some_and(|s| integer(s.trim_matches([' ', '\t', '\r', '\n'])))
        && integer(right.trim())
}

pub(super) fn string_child_product(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((left, right)) = expression.split_once('*') else {
        return false;
    };
    xpath_string_literal(left.trim()).is_some_and(|s| {
        let integer = s.trim_matches([' ', '\t', '\r', '\n']);
        !integer.starts_with('+') && integer.parse::<i32>().is_ok()
    }) && is_ascii_ncname(right.trim())
}

pub(super) fn decimal_integer_context_product(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((left, right)) = expression.split_once('*') else {
        return false;
    };
    right.trim() == "."
        && left
            .trim()
            .strip_suffix('.')
            .is_some_and(|s| !s.starts_with('+') && s.parse::<i32>().is_ok())
}

pub(super) fn decimal_integer_wildcard_addition(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((left, right)) = expression.split_once('+') else {
        return false;
    };
    right.trim() == "*"
        && left
            .trim()
            .strip_suffix('.')
            .is_some_and(|s| !s.starts_with('+') && s.parse::<i32>().is_ok())
}

pub(in super::super) fn additive_chain(expression: &str, bindings: &[String]) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator as Op, split_paths};
    if expression.len() > 4096 || !expression.is_ascii() || expression.contains(['(', ')']) {
        return false;
    }
    let integer = |s: &str| s.bytes().all(|b| b.is_ascii_digit()) && s.parse::<i32>().is_ok();
    let operand = |s: &str| {
        integer(s)
            || is_ascii_ncname(s)
            || s.strip_prefix('$').is_some_and(|name| {
                is_ascii_ncname(name) && bindings.iter().any(|binding| binding == name)
            })
    };
    let term = |s: &str| match split_paths(s) {
        Some((lhs, Op::Multiply, rhs)) => operand(lhs) && operand(rhs),
        None => operand(s),
        _ => false,
    };

    // Follow the shared splitter down the left spine without constructing IR.
    let mut rest = expression.trim();
    let mut terms = 1;
    while let Some((left, op @ (Op::Add | Op::Subtract), right)) = split_paths(rest) {
        if terms == 8 || !term(right) {
            return false;
        }
        // The shared splitter also sees a minus after a digit in n2-1.
        // Never take that shortcut for an unseparated name or variable.
        if op == Op::Subtract
            && rest[left.len()..].starts_with('-')
            && !left
                .rsplit(['+', '*', ' ', '\t', '\r', '\n'])
                .next()
                .is_some_and(|s| s.trim_start_matches('-').split('-').all(integer))
        {
            return false;
        }
        terms += 1;
        rest = left;
    }
    terms >= 3 && term(rest)
}
