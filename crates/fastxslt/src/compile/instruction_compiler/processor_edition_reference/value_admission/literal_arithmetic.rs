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

    let operand = |s: &str| integer(s) || is_ascii_ncname(s) || bound_variable(s, bindings);
    let term = |s: &str| match split_paths(s) {
        Some((lhs, Op::Multiply, rhs)) => operand(lhs) && operand(rhs),
        None => operand(s),
        _ => false,
    };

    additive_terms(expression, 3..=8, term)
}

fn integer(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit()) && s.parse::<i32>().is_ok()
}

fn bound_variable(s: &str, bindings: &[String]) -> bool {
    s.strip_prefix('$')
        .is_some_and(|name| is_ascii_ncname(name) && bindings.iter().any(|binding| binding == name))
}

pub(in super::super) fn quotient_chain(expression: &str, bindings: &[String]) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator as Op, split_paths};
    if !expression.is_ascii() || expression.contains(['(', ')']) {
        return false;
    }
    let mut has_child = false;
    let mut operand = |s: &str| {
        if integer(s) || bound_variable(s, bindings) {
            return true;
        }
        has_child = true;
        is_ascii_ncname(s)
    };
    additive_terms(expression, 3..=3, |term| {
        term.contains(" div ")
            && matches!(split_paths(term),
            Some((left, Op::Divide, right)) if operand(left) && operand(right))
    }) && has_child
}

fn additive_terms(
    expression: &str,
    allowed: std::ops::RangeInclusive<usize>,
    mut term: impl FnMut(&str) -> bool,
) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator as Op, split_paths};
    // Follow the shared splitter down the left spine without constructing IR.
    let mut rest = expression.trim();
    let mut terms = 1;
    while let Some((left, op @ (Op::Add | Op::Subtract), right)) = split_paths(rest) {
        if terms == *allowed.end() || !term(right) {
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
    allowed.contains(&terms) && term(rest)
}

pub(in super::super) fn grouped_quotient(expression: &str) -> bool {
    let Some((left, right)) = expression
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .and_then(|s| s.split_once(") div ("))
    else {
        return false;
    };
    let group = |text: &str| {
        let Some((ratio, offset)) = text.split_once(['+', '-']) else {
            return false;
        };
        let Some((num, den)) = ratio.split_once(" div ") else {
            return false;
        };
        [num, den, offset].into_iter().all(|s| {
            let digits = s.trim_matches([' ', '\t', '\n', '\r']);
            digits.bytes().all(|b| b.is_ascii_digit()) && digits.parse::<i32>().is_ok()
        })
    };
    group(left)
        && group(right)
        && crate::xpath::constant_numeric_experiment::fold_xslt10_finite_arithmetic_number(
            expression,
        )
        .is_some()
}

pub(in super::super) fn literal_remainders(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator as Op, split_paths};
    expression.is_ascii()
        && !expression.contains(['(', ')'])
        && additive_terms(expression, 3..=3, |term| {
            term.contains(" mod ")
                && matches!(split_paths(term),
                Some((left, Op::Modulo, right)) if integer(left) && integer(right))
        })
        && crate::xpath::constant_numeric_experiment::fold_xslt10_finite_arithmetic_number(
            expression,
        )
        .is_some()
}

pub(in super::super) fn rounded_remainders(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator as Op, split_paths};
    let Some((first, tail)) = expression.split_once(" mod round(") else {
        return false;
    };
    if !expression.is_ascii()
        || !integer(first)
        || tail.contains('(')
        || tail.matches(')').count() != 1
    {
        return false;
    }
    additive_terms(expression, 3..=3, |term| {
        let Some((left, Op::Modulo, right)) = split_paths(term) else {
            return false;
        };
        if !term.contains(" mod ") {
            return false;
        }
        if let Some(inner) = right
            .strip_prefix("round(")
            .and_then(|s| s.strip_suffix(')'))
        {
            return integer(left) && rounded_child_sum(inner);
        }
        integer(left) && is_ascii_ncname(right) || is_ascii_ncname(left) && integer(right)
    })
}

fn rounded_child_sum(inner: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator as Op, split_paths};
    let Some((product, Op::Add, offset)) = split_paths(inner) else {
        return false;
    };
    let Some((child, Op::Multiply, factor)) = split_paths(product) else {
        return false;
    };
    is_ascii_ncname(child)
        && integer(factor)
        && offset.len() <= 15
        && offset.split_once('.').is_some_and(|(whole, fraction)| {
            integer(whole) && !fraction.is_empty() && fraction.bytes().all(|b| b.is_ascii_digit())
        })
}

pub(in super::super) fn grouped_remainders(expression: &str, bindings: &[String]) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator as Op, split_paths};
    if !expression.is_ascii()
        || !expression.starts_with('(')
        || expression.matches('(').count() != 1
        || expression.matches(')').count() != 1
        || expression.matches(" mod ").count() != 3
    {
        return false;
    }
    let Some((sum, Op::Modulo, divisor)) = split_paths(expression) else {
        return false;
    };
    let Some((left, Op::Add, right)) = split_paths(sum) else {
        return false;
    };
    let (Some((literal, Op::Modulo, variable)), Some((child, Op::Modulo, modulus))) =
        (split_paths(left), split_paths(right))
    else {
        return false;
    };
    variable == divisor
        && bound_variable(variable, bindings)
        && integer(literal)
        && is_ascii_ncname(child)
        && integer(modulus)
}
