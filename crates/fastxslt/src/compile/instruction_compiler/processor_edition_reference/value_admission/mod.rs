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
