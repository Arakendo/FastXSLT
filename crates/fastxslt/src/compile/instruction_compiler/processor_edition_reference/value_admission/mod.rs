//! Private bounded value eligibility; shared `XPath` owners retain evaluation.
use super::{is_ascii_ncname, template_arguments, xpath_string_literal};

pub(super) fn context_string(expression: &str) -> bool {
    expression.len() <= 4096
        && (matches!(
            expression.trim(),
            "normalize-space()" | "normalize-space(.)" | "string-length(.)"
        ) || super::super::value_expression_compiler::is_zero_argument_function(
            expression,
            "string-length",
        ))
}

fn static_string_atom(argument: &str) -> bool {
    let argument = argument.trim();
    let integer = argument.strip_prefix('-').unwrap_or(argument);
    xpath_string_literal(argument).is_some()
        || matches!(argument, "true()" | "false()")
        || !integer.is_empty() && integer.bytes().all(|byte| byte.is_ascii_digit())
}

pub(super) fn source_string(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("string(")
            .and_then(|body| body.strip_suffix(')'))
            .is_some_and(|argument| {
                let argument = argument.trim();
                argument.split('/').all(is_ascii_ncname)
                    || xpath_string_literal(argument).is_some()
                    || matches!(argument, "true()" | "false()")
                    || {
                        let integer = argument.strip_prefix('-').unwrap_or(argument);
                        !integer.is_empty() && integer.bytes().all(|byte| byte.is_ascii_digit())
                    }
            })
}

pub(super) fn source_literal_string_function(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some(body) = [
        "contains(",
        "starts-with(",
        "substring-before(",
        "substring-after(",
    ]
    .iter()
    .find_map(|prefix| {
        expression
            .trim()
            .strip_prefix(prefix)
            .and_then(|body| body.strip_suffix(')'))
    }) else {
        return false;
    };
    let Some(arguments) = crate::xpath::static_string_experiment::split_arguments(body, 2) else {
        return false;
    };
    let [path, operand] = arguments.as_slice() else {
        return false;
    };
    ((source_string_operand(path)
        || path.trim() == "." && expression.trim().starts_with("contains("))
        && xpath_string_literal(operand).is_some())
        || expression.trim().starts_with("contains(")
            && path.trim().split('/').all(is_ascii_ncname)
            && operand.trim().split('/').all(is_ascii_ncname)
}

fn source_string_operand(path: &str) -> bool {
    let path = path.trim();
    path.split('/').all(is_ascii_ncname)
        || path.rsplit_once("/@").is_some_and(|(parent, attribute)| {
            parent.split('/').all(is_ascii_ncname) && is_ascii_ncname(attribute)
        })
}

pub(super) fn substring(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some(body) = expression
        .trim()
        .strip_prefix("substring(")
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    let Some(arguments) = crate::xpath::static_string_experiment::split_arguments(body, 3) else {
        return false;
    };
    (2..=3).contains(&arguments.len())
        && (xpath_string_literal(arguments[0]).is_some() || source_string_operand(arguments[0]))
        && arguments[1..].iter().all(|argument| {
            crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(argument)
                .is_some_and(f64::is_finite)
        })
}

pub(super) fn normalize_space(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    if quoted_arguments(expression, "normalize-space", 1, 1).is_some() {
        return true;
    }
    expression
        .trim()
        .strip_prefix("normalize-space(")
        .and_then(|body| body.strip_suffix(')'))
        .is_some_and(|argument| {
            let argument = argument.trim();
            argument.split('/').all(is_ascii_ncname)
                || argument == "text()"
                || argument
                    .strip_suffix("/text()")
                    .is_some_and(|parent| parent.split('/').all(is_ascii_ncname))
        })
}

pub(super) fn concatenation(expression: &str) -> bool {
    quoted_arguments(expression, "concat", 2, 4096).is_some()
        || expression.len() <= 4096
            && expression
                .trim()
                .strip_prefix("concat(")
                .and_then(|body| body.strip_suffix(')'))
                .and_then(|body| {
                    crate::xpath::static_string_experiment::split_arguments(body, 4096)
                })
                .is_some_and(|arguments| {
                    arguments.len() >= 2
                        && arguments.iter().all(|argument| {
                            static_string_atom(argument)
                                || argument
                                    .trim()
                                    .strip_prefix("string(")
                                    .and_then(|body| body.strip_suffix(')'))
                                    .is_some_and(static_string_atom)
                        })
                })
        || expression.len() <= 4096
            && expression
                .trim()
                .strip_prefix("concat(")
                .and_then(|body| body.strip_suffix(')'))
                .and_then(|body| crate::xpath::static_string_experiment::split_arguments(body, 64))
                .is_some_and(|arguments| {
                    arguments.len() >= 2
                        && arguments.iter().all(|argument| {
                            xpath_string_literal(argument).is_some()
                                || argument.trim().split('/').all(is_ascii_ncname)
                        })
                })
}

pub(super) fn string_length(expression: &str) -> bool {
    quoted_arguments(expression, "string-length", 1, 1).is_some()
        || expression.len() <= 4096
            && expression
                .trim()
                .strip_prefix("string-length(")
                .and_then(|body| body.strip_suffix(')'))
                .is_some_and(|argument| argument.trim().split('/').all(is_ascii_ncname))
}

pub(super) fn translate(expression: &str) -> bool {
    if quoted_arguments(expression, "translate", 3, 3).is_some() {
        return true;
    }
    if expression.len() > 4096 {
        return false;
    }
    let Some(body) = expression
        .trim()
        .strip_prefix("translate(")
        .and_then(|body| body.strip_suffix(')'))
    else {
        return false;
    };
    let Some(arguments) = crate::xpath::static_string_experiment::split_arguments(body, 3) else {
        return false;
    };
    let [path, search, replacement] = arguments.as_slice() else {
        return false;
    };
    (path.trim() == "." || source_string_operand(path))
        && xpath_string_literal(search).is_some()
        && xpath_string_literal(replacement).is_some()
}

fn quoted_arguments<'a>(
    expression: &'a str,
    name: &str,
    minimum: usize,
    maximum: usize,
) -> Option<Vec<&'a str>> {
    if expression.len() > 4096 {
        return None;
    }
    let body = expression
        .trim()
        .strip_prefix(name)?
        .strip_prefix('(')?
        .strip_suffix(')')?;
    let arguments = crate::xpath::static_string_experiment::split_arguments(body, maximum)?;
    (arguments.len() >= minimum
        && arguments
            .iter()
            .all(|argument| xpath_string_literal(argument).is_some()))
    .then_some(arguments)
}

pub(super) fn literal_comparison_value(expression: &str) -> bool {
    let finite_literal = |value: &str| {
        crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(value)
            .is_some_and(f64::is_finite)
    };
    expression.len() <= 4096
        && ["<=", ">=", "!=", "=", "<", ">"].iter().any(|operator| {
            expression
                .split_once(operator)
                .is_some_and(|(left, right)| {
                    let (left, right) = (left.trim(), right.trim());
                    (finite_literal(left) && finite_literal(right))
                        || (plain_comparison_string(left) && plain_comparison_string(right))
                        || matches!(*operator, "=" | "!=")
                            && ((plain_comparison_string(left)
                                && template_arguments::selected_integer_argument(right))
                                || (template_arguments::selected_integer_argument(left)
                                    && plain_comparison_string(right)))
                })
        })
}

pub(super) fn boolean_comparison_value(expression: &str) -> bool {
    let expression = expression.trim();
    let comparison = expression
        .strip_prefix("not(")
        .and_then(|inner| inner.strip_suffix(')'))
        .unwrap_or(expression);
    expression.len() <= 4096
        && ["!=", "="].iter().any(|operator| {
            comparison
                .split_once(operator)
                .is_some_and(|(left, right)| {
                    matches!(left.trim(), "true()" | "false()")
                        && matches!(right.trim(), "true()" | "false()")
                })
        })
}

fn plain_comparison_string(expression: &str) -> bool {
    xpath_string_literal(expression)
        .is_some_and(|value| !value.contains(['=', '!', '<', '>', '(', ')']))
}

pub(super) fn literal_delimiter_value(expression: &str) -> bool {
    expression.len() <= 4096
        && ["substring-before(", "substring-after("]
            .iter()
            .any(|name| expression.trim().starts_with(name))
        && matches!(
            crate::xpath::static_string_experiment::fold_binary_literal_function(expression),
            Some(crate::xpath::static_string_experiment::StaticStringFunctionValue::String(_))
        )
}

pub(super) fn literal_string_boolean_value(expression: &str) -> bool {
    expression.len() <= 4096
        && ["starts-with(", "contains("]
            .iter()
            .any(|name| expression.trim().starts_with(name))
        && matches!(
            crate::xpath::static_string_experiment::fold_binary_literal_function(expression),
            Some(crate::xpath::static_string_experiment::StaticStringFunctionValue::Boolean(_))
        )
}

pub(super) fn literal_number_value(expression: &str) -> bool {
    expression.len() <= 4096
        && crate::xpath::constant_numeric_experiment::number_function_call(expression).is_some_and(
            |argument| {
                xpath_string_literal(argument).is_some()
                    || template_arguments::selected_integer_argument(argument)
            },
        )
}

pub(super) fn literal_boolean_pair_value(expression: &str) -> bool {
    let literal = |value: &str| {
        let value = value.trim();
        template_arguments::selected_integer_argument(value)
            || (plain_comparison_string(value)
                && !value.contains(" and ")
                && !value.contains(" or "))
    };
    expression.len() <= 4096
        && [" and ", " or "].iter().any(|operator| {
            expression
                .split_once(operator)
                .is_some_and(|(left, right)| literal(left) && literal(right))
        })
}

pub(super) fn mixed_boolean_equality_value(expression: &str) -> bool {
    expression.len() <= 4096
        && ["!=", "="].iter().any(|operator| {
            expression
                .split_once(operator)
                .is_some_and(|(left, right)| {
                    let (left, right) = (left.trim(), right.trim());
                    let boolean = |value| matches!(value, "true()" | "false()");
                    let scalar = |value| {
                        plain_comparison_string(value)
                            || template_arguments::selected_integer_argument(value)
                    };
                    (boolean(left) && scalar(right)) || (scalar(left) && boolean(right))
                })
        })
}

pub(super) fn finite_numeric_value(expression: &str) -> bool {
    expression.len() <= 4096
        && crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(expression)
            .is_some_and(f64::is_finite)
        && crate::xpath::constant_numeric_experiment::fold_xslt10_numeric_literal(expression)
            .is_some()
}

pub(super) fn literal_boolean_value(expression: &str) -> bool {
    let expression = expression.trim();
    expression
        .strip_prefix("boolean(")
        .or_else(|| expression.strip_prefix("not("))
        .and_then(|tail| tail.strip_suffix(')'))
        .is_some_and(|argument| {
            let argument = argument.trim();
            xpath_string_literal(argument).is_some()
                || template_arguments::selected_integer_argument(argument)
        })
}

pub(super) fn focus_equality(expression: &str) -> bool {
    let Some((left, right)) = expression.trim().split_once('=') else {
        return false;
    };
    let focus = |s: &str| matches!(s.trim(), "position()" | "last()");
    let number = |s: &str| {
        let s = s.trim();
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && s.parse::<u32>().is_ok()
    };
    focus(left) && (focus(right) || number(right)) || number(left) && focus(right)
}

pub(super) fn child_position(expression: &str) -> bool {
    if matches!(
        expression.trim(),
        "*[last()]" | "*[last()=position()]" | "*[position()=last()]"
    ) {
        return true;
    }
    let Some((name, rest)) = expression.trim().split_once('[') else {
        return false;
    };
    let Some(predicate) = rest.strip_suffix(']') else {
        return false;
    };
    let number = predicate
        .trim()
        .strip_prefix("position()=")
        .unwrap_or(predicate.trim())
        .trim();
    (is_ascii_ncname(name.trim()) || matches!(name.trim(), "text()" | "*"))
        && !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
        && number.parse::<u32>().is_ok()
}

pub(super) fn language(expression: &str) -> bool {
    quoted_arguments(expression, "lang", 1, 1).is_some()
}

pub(super) fn qualified_attribute(expression: &str) -> bool {
    expression
        .trim()
        .strip_prefix('@')
        .and_then(|name| name.split_once(':'))
        .is_some_and(|(prefix, local)| is_ascii_ncname(prefix) && is_ascii_ncname(local))
}

pub(super) fn source_number(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("number(")
            .and_then(|body| body.strip_suffix(')'))
            .is_some_and(|path| {
                matches!(path.trim(), "" | ".") || path.trim().split('/').all(is_ascii_ncname)
            })
}

pub(super) fn literal_integral(expression: &str) -> bool {
    expression.len() <= 4096
        && crate::xpath::constant_numeric_experiment::integral_function_call(expression)
            .is_some_and(|(_, argument)| {
                crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(argument)
                    .is_some_and(f64::is_finite)
            })
}

pub(super) fn source_integral(expression: &str) -> bool {
    expression.len() <= 4096
        && crate::xpath::constant_numeric_experiment::integral_function_call(expression)
            .is_some_and(|(_, argument)| argument.trim().split('/').all(is_ascii_ncname))
}

pub(super) fn nonfinite_division(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let expression = expression.trim();
    let quotient = expression
        .strip_prefix("boolean(")
        .and_then(|body| body.strip_suffix(')'))
        .unwrap_or(expression);
    let mut parts = quotient.split_ascii_whitespace();
    let Some(numerator) = parts.next() else {
        return false;
    };
    !numerator.starts_with('+')
        && numerator.parse::<i32>().is_ok()
        && parts.next() == Some("div")
        && matches!(parts.next(), Some("0" | "-0"))
        && parts.next().is_none()
        && crate::xpath::constant_numeric_experiment::fold_xslt10_non_finite_division(expression)
            .is_some()
}

pub(super) fn finite_integer_arithmetic(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let expression = expression.trim();
    let pair = ["+", "*", " div ", " mod "]
        .into_iter()
        .find_map(|operator| expression.split_once(operator))
        .or_else(|| {
            expression
                .char_indices()
                .skip(1)
                .find_map(|(index, character)| {
                    (character == '-').then(|| (&expression[..index], &expression[index + 1..]))
                })
        });
    let Some((left, right)) = pair else {
        return false;
    };
    let integer = |value: &str| {
        let value = value.trim();
        !value.starts_with('+') && value.parse::<i32>().is_ok()
    };
    integer(left)
        && integer(right)
        && crate::xpath::constant_numeric_experiment::fold_xslt10_finite_arithmetic(expression)
            .is_some()
}

pub(super) fn literal_integral_equality(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((left, right)) = expression.split_once('=') else {
        return false;
    };
    literal_integral(left.trim())
        && crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(right.trim())
            .is_some_and(f64::is_finite)
        && crate::xpath::constant_numeric_experiment::fold_xslt10_finite_comparison(expression)
            .is_some()
}

pub(super) fn boolean_number_equality(expression: &str) -> bool {
    expression.len() <= 4096
        && crate::xpath::constant_numeric_experiment::fold_boolean_number_equality(expression)
            .is_some()
}

pub(super) fn nonfinite_comparison(expression: &str) -> bool {
    if expression.len() > 4096 || !expression.is_ascii() {
        return false;
    }
    let operand = |value: &str| {
        let value = value.trim_matches([' ', '\t', '\r', '\n']);
        (!value.starts_with('+') && value.parse::<i32>().is_ok())
            || (!value.contains('(') && nonfinite_division(value))
    };
    [">=", "<=", "!=", "=", ">", "<"]
        .into_iter()
        .any(|operator| {
            expression
                .split_once(operator)
                .is_some_and(|(left, right)| operand(left) && operand(right))
        })
        && crate::xpath::constant_numeric_experiment::fold_xslt10_non_finite_comparison(expression)
            .is_some()
}

/// Only the shared source-free short-circuit forms; prefix resolution is not
/// implied by this admission guard.
pub(super) fn short_circuit(expression: &str) -> bool {
    expression.len() <= 4096
        && !expression.contains(':')
        && crate::xpath::constant_boolean_experiment::fold_exact_short_circuit(expression).is_some()
}

pub(super) fn source_sum(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("sum(")
            .and_then(|body| body.strip_suffix(')'))
            .is_some_and(source_string_operand)
}

pub(super) fn child_attribute_name(expression: &str) -> bool {
    expression.len() <= 4096
        && ["name(", "local-name(", "namespace-uri("]
            .iter()
            .any(|prefix| {
                expression
                    .trim()
                    .strip_prefix(prefix)
                    .and_then(|body| body.strip_suffix(')'))
                    .is_some_and(|path| path.trim().contains("/@") && source_string_operand(path))
            })
}

pub(super) fn child_attribute_count(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("count(")
            .and_then(|body| body.strip_suffix(')'))
            .and_then(|path| {
                path.trim()
                    .strip_suffix("/@*")
                    .or_else(|| path.trim().strip_suffix("/attribute::*"))
            })
            .is_some_and(|path| path.split('/').all(is_ascii_ncname))
}

pub(super) fn context_leaf(expression: &str) -> bool {
    matches!(
        expression.trim(),
        "name()"
            | "name(.)"
            | "self::node()"
            | "."
            | "position()"
            | "last()"
            | "count(*)"
            | "count(.//comment())"
    )
}

pub(super) fn nan_number_equality(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((left, right)) = expression.split_once('=') else {
        return false;
    };
    let operand = |value: &str| {
        let value = value.trim();
        (!value.starts_with('+') && value.parse::<i32>().is_ok())
            || value
                .strip_prefix("number(")
                .and_then(|body| body.strip_suffix(')'))
                .and_then(xpath_string_literal)
                .is_some_and(|literal| {
                    !literal.is_empty() && literal.bytes().all(|b| b.is_ascii_alphabetic())
                })
    };
    operand(left)
        && operand(right)
        && matches!(
            crate::xpath::constant_numeric_experiment::fold_xslt10_nan_composition(expression),
            Some(crate::xpath::constant_numeric_experiment::Xslt10NonFiniteValue::Boolean(_))
        )
}

pub(super) fn nan_arithmetic(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let expression = expression.trim();
    let body = expression
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(expression)
        .trim();
    let operand = |value: &str| {
        let value = value.trim();
        (!value.starts_with('+') && value.parse::<i32>().is_ok())
            || value
                .strip_prefix('-')
                .unwrap_or(value)
                .strip_prefix("number(")
                .and_then(|s| s.strip_suffix(')'))
                .and_then(xpath_string_literal)
                .is_some_and(|literal| {
                    !literal.is_empty() && literal.bytes().all(|b| b.is_ascii_alphabetic())
                })
    };
    [" + ", " - ", " * ", " div ", " mod "]
        .iter()
        .any(|operator| {
            body.split_once(operator)
                .is_some_and(|(left, right)| operand(left) && operand(right))
        })
        && matches!(
            crate::xpath::constant_numeric_experiment::fold_xslt10_nan_composition(expression),
            Some(crate::xpath::constant_numeric_experiment::Xslt10NonFiniteValue::Lexical("NaN"))
        )
}

pub(super) fn nan_integral(expression: &str) -> bool {
    expression.len() <= 4096
        && crate::xpath::constant_numeric_experiment::integral_function_call(expression)
            .and_then(|(_, argument)| {
                argument
                    .trim()
                    .strip_prefix("number(")
                    .and_then(|s| s.strip_suffix(')'))
            })
            .and_then(xpath_string_literal)
            .is_some_and(|literal| {
                !literal.is_empty() && literal.bytes().all(|b| b.is_ascii_alphabetic())
            })
        && matches!(
            crate::xpath::constant_numeric_experiment::fold_xslt10_nan_composition(expression),
            Some(crate::xpath::constant_numeric_experiment::Xslt10NonFiniteValue::Lexical("NaN"))
        )
}

pub(super) fn first_preceding_attribute(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((step, attribute)) = expression.trim().split_once("[1]/@") else {
        return false;
    };
    let step = step
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(step);
    is_ascii_ncname(attribute)
        && ["preceding::", "preceding-sibling::"]
            .iter()
            .any(|axis| step.strip_prefix(axis).is_some_and(is_ascii_ncname))
}

pub(super) fn child_arithmetic(expression: &str) -> bool {
    expression.len() <= 4096
        && ["+", "*", " - "].iter().any(|operator| {
            expression
                .split_once(operator)
                .is_some_and(|(left, right)| {
                    is_ascii_ncname(left.trim()) && is_ascii_ncname(right.trim())
                })
        })
}

pub(super) fn bounded_arithmetic(expression: &str) -> bool {
    child_multiplication_chain(expression)
        || negative_attribute_subtraction(expression)
        || negative_child_arithmetic(expression)
        || nested_numeric_equality(expression)
        || attribute_arithmetic(expression)
        || finite_integer_arithmetic(expression)
        || child_arithmetic(expression)
        || nan_arithmetic(expression)
        || nan_integral(expression)
}

fn attribute_arithmetic(expression: &str) -> bool {
    fn operand(value: &str) -> bool {
        let value = value.trim();
        let value = value
            .strip_prefix('(')
            .and_then(|v| v.strip_suffix(')'))
            .unwrap_or(value)
            .trim();
        value
            .split_once("/@")
            .is_some_and(|(child, attribute)| is_ascii_ncname(child) && is_ascii_ncname(attribute))
    }
    expression.len() <= 4096
        && ['+', '*'].iter().any(|operator| {
            expression
                .split_once(*operator)
                .is_some_and(|(left, right)| operand(left) && operand(right))
        })
}

fn nested_numeric_equality(expression: &str) -> bool {
    fn literal(value: &str) -> bool {
        crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(value.trim())
            .is_some_and(f64::is_finite)
    }
    fn nested(value: &str) -> bool {
        value
            .trim()
            .strip_prefix("number(string(")
            .and_then(|v| v.strip_suffix("))"))
            .is_some_and(literal)
    }
    expression.len() <= 4096
        && expression.split_once('=').is_some_and(|(left, right)| {
            ((nested(left) && literal(right)) || (literal(left) && nested(right)))
            && crate::xpath::constant_numeric_experiment::fold_xslt10_nested_string_number_equality(
                expression,
            )
            .is_some()
        })
}

fn negative_child_arithmetic(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator, split_paths};
    if expression.len() > 4096 || expression.contains(['(', ')']) {
        return false;
    }
    let Some((left, operator, right)) = split_paths(expression) else {
        return false;
    };
    matches!(
        operator,
        BinaryNumericOperator::Add
            | BinaryNumericOperator::Subtract
            | BinaryNumericOperator::Multiply
    ) && (left.starts_with('-') || right.starts_with('-'))
        && [left, right]
            .iter()
            .all(|value| is_ascii_ncname(value.strip_prefix('-').unwrap_or(value).trim()))
}

fn negative_attribute_subtraction(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator, split_paths};
    fn operand(value: &str) -> bool {
        let Some(value) = value.strip_prefix('-') else {
            return false;
        };
        let value = value.trim();
        let value = value
            .strip_prefix('(')
            .and_then(|v| v.strip_suffix(')'))
            .unwrap_or(value)
            .trim();
        value
            .split_once("/@")
            .is_some_and(|(child, attribute)| is_ascii_ncname(child) && is_ascii_ncname(attribute))
    }
    expression.len() <= 4096
        && !expression.trim().starts_with('(')
        && split_paths(expression).is_some_and(|(left, operator, right)| {
            operator == BinaryNumericOperator::Subtract && operand(left) && operand(right)
        })
}

fn child_multiplication_chain(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let mut count = 0;
    for operand in expression.split('*') {
        count += 1;
        if count > 16 || !is_ascii_ncname(operand.trim()) {
            return false;
        }
    }
    count >= 3
}

// Ordered filters: attribute existence first, then position, then child selection.
pub(super) fn filtered_child_position(expression: &str) -> bool {
    let Some((attribute, rest)) = expression
        .trim()
        .strip_prefix("*[@")
        .and_then(|s| s.split_once("]["))
    else {
        return false;
    };
    let Some((position, child)) = rest.split_once("]/") else {
        return false;
    };
    let position = position.strip_prefix("position()=").unwrap_or(position);
    is_ascii_ncname(attribute)
        && is_ascii_ncname(child)
        && !position.is_empty()
        && position.bytes().all(|b| b.is_ascii_digit())
        && position.parse::<u32>().is_ok()
}

pub(super) fn child_attribute_and_position(expression: &str) -> bool {
    let Some((attribute, position)) = expression
        .trim()
        .strip_prefix("*[@")
        .and_then(|s| s.strip_suffix(']'))
        .and_then(|s| s.split_once(" and position()="))
    else {
        return false;
    };
    is_ascii_ncname(attribute)
        && !position.is_empty()
        && position.bytes().all(|b| b.is_ascii_digit())
        && position.parse::<u32>().is_ok()
}

// Admission only; shared XPath retains filter and existential comparison semantics.
fn filtered_node_set_comparison(expression: &str) -> bool {
    fn operand(path: &str) -> bool {
        let Some((name, predicate)) = path.strip_suffix(']').and_then(|p| p.split_once("[@"))
        else {
            return false;
        };
        let Some((attribute, literal)) = predicate.split_once('=') else {
            return false;
        };
        is_ascii_ncname(name)
            && is_ascii_ncname(attribute)
            && xpath_string_literal(literal).is_some()
            && literal.len() >= 2
            && !literal[1..literal.len() - 1].contains(char::from(literal.as_bytes()[0]))
    }
    expression.len() <= 4096
        && super::boolean_expression_compiler::parse_xslt10_source_path_comparison(expression)
            .is_some_and(|(left, right, _)| operand(left) && operand(right))
}

pub(super) fn comparison_value(expression: &str) -> bool {
    filtered_node_set_comparison(expression)
        || literal_comparison_value(expression)
        || boolean_comparison_value(expression)
        || mixed_boolean_equality_value(expression)
}

fn child_attribute_language(expression: &str) -> bool {
    let Some((child, predicate)) = expression
        .strip_suffix(']')
        .and_then(|p| p.split_once("[@"))
    else {
        return false;
    };
    let Some((attribute_filter, language_call)) = predicate.split_once(" and ") else {
        return false;
    };
    let Some((attribute, literal)) = attribute_filter.split_once('=') else {
        return false;
    };
    expression.len() <= 4096
        && is_ascii_ncname(child)
        && is_ascii_ncname(attribute)
        && xpath_string_literal(literal).is_some()
        && literal.len() >= 2
        && !literal[1..literal.len() - 1].contains(char::from(literal.as_bytes()[0]))
        && language(language_call)
}

pub(super) fn child_selection_value(expression: &str) -> bool {
    child_position(expression)
        || filtered_child_position(expression)
        || child_attribute_and_position(expression)
        || child_attribute_language(expression)
        || two_child_language(expression)
}

fn two_child_language(expression: &str) -> bool {
    let Some((path, predicate)) = expression.strip_suffix(']').and_then(|p| p.split_once('['))
    else {
        return false;
    };
    let Some((parent, child)) = path.split_once('/') else {
        return false;
    };
    expression.len() <= 4096
        && is_ascii_ncname(parent)
        && is_ascii_ncname(child)
        && language(predicate)
}
