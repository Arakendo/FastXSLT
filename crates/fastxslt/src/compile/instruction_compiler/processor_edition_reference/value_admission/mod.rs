//! Private bounded value eligibility; shared `XPath` owners retain evaluation.
use super::{is_ascii_ncname, template_arguments, xpath_string_literal};
mod attribute_predicates;
pub(super) use attribute_predicates::{
    child_attribute_conjunction, child_attribute_disjunction, child_attribute_existence_boolean,
    child_attribute_grouped, child_attribute_mixed,
};
mod selection_predicates;
pub(super) use selection_predicates::{
    child_descendant_indexed_iteration, child_descendant_or_attribute, child_name_prefix,
    descendant_child_count_filter, descendant_child_presence, descendant_name_length,
    descendant_parent_attribute, direct_node_string, grandparent_child_first,
    grouped_ancestor_last, grouped_descendant_child, named_child_attribute_path,
    named_descendant_union, qualified_child_step, simple_axis_iteration,
};
use selection_predicates::{
    child_kind_count, child_negated_descendant_or_attribute, following_text_count,
    last_child_name_count, named_ancestor_attribute, named_ancestor_union_count,
    qualified_preceding_text_count, root_descendant_indexed_value,
};
mod string_composition;
use string_composition::root_filtered_concat;
pub(super) use string_composition::source_literal_string_function;
mod custom_decimal;
mod literal_arithmetic;
pub(super) use custom_decimal::{custom_decimal_picture, paired_symbols};
pub(super) use literal_arithmetic::{
    additive_chain, grouped_quotient, grouped_remainders, literal_remainders, quotient_chain,
    rounded_remainders,
};
use literal_arithmetic::{
    attribute_integer_subtraction, child_integer_addition, child_product_integer_difference,
    decimal_integer_context_product, decimal_integer_wildcard_addition, integer_child_division,
    integer_child_subtraction, string_child_product, string_integer_division,
    wildcard_difference_division, wildcard_difference_product,
};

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
                    || argument.strip_suffix("//*").is_some_and(is_ascii_ncname)
                    || matches!(argument, "number(.)" | "number()")
                    || context_number_product(argument)
                    || xpath_string_literal(argument).is_some()
                    || matches!(argument, "true()" | "false()")
                    || {
                        let integer = argument.strip_prefix('-').unwrap_or(argument);
                        !integer.is_empty() && integer.bytes().all(|byte| byte.is_ascii_digit())
                    }
            })
}

fn source_string_operand(path: &str) -> bool {
    let path = path.trim();
    path.split('/').all(is_ascii_ncname)
        || path.rsplit_once("/@").is_some_and(|(parent, attribute)| {
            parent.split('/').all(is_ascii_ncname) && is_ascii_ncname(attribute)
        })
}

pub(super) fn substring(expression: &str, allow_context: bool) -> bool {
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
    if let [".", start, length] = arguments.as_slice() {
        return allow_context
            && [start, length].iter().all(|digits| {
                (1..=15).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
            });
    }
    if (2..=3).contains(&arguments.len())
        && xpath_string_literal(arguments[0]).is_some()
        && arguments[1..].iter().all(|argument| {
            crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(argument)
                .is_some_and(f64::is_finite)
                || argument.split_once(" div ").is_some_and(|(left, right)| {
                    let left = left.trim();
                    !left.starts_with('+')
                        && left.parse::<i32>().is_ok()
                        && matches!(right.trim(), "0" | "-0")
                })
        })
    {
        return true;
    }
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

pub(super) fn numeric_or_boolean_value(path: &str) -> bool {
    numeric_operation(path)
        || named_child_identity_equality(path)
        || boolean_number_equality(path)
        || nonfinite_comparison(path)
        || short_circuit(path)
        || source_sum(path)
}

pub(super) fn literal_wrapped_variable(expression: &str) -> Option<&str> {
    use crate::xpath::static_string_experiment::{quoted_literal, split_arguments};

    if expression.len() > 4096 {
        return None;
    }
    let arguments = split_arguments(expression.strip_prefix("concat(")?.strip_suffix(')')?, 3)?;
    let [prefix, variable, suffix] = arguments.as_slice() else {
        return None;
    };
    quoted_literal(prefix)?;
    quoted_literal(suffix)?;
    let name = variable.strip_prefix('$')?;
    is_ascii_ncname(name).then_some(name)
}

/// Allow extra syntax space for long lists of small literals. No dynamic
/// operands or larger folded payloads enter through this admission path.
pub(super) fn long_literal_concat(expression: &str) -> bool {
    use crate::xpath::static_string_experiment::{quoted_literal, split_arguments};
    if !(4097..=8192).contains(&expression.len()) {
        return false;
    }
    let Some(arguments) = expression
        .trim()
        .strip_prefix("concat(")
        .and_then(|body| body.strip_suffix(')'))
        .and_then(|body| split_arguments(body, 4096))
    else {
        return false;
    };
    arguments.len() >= 2
        && arguments
            .iter()
            .try_fold(4096usize, |remaining, argument| {
                remaining.checked_sub(quoted_literal(argument)?.len())
            })
            .is_some()
}

pub(super) fn concatenation(expression: &str) -> bool {
    root_filtered_concat(expression)
        || quoted_arguments(expression, "concat", 2, 4096).is_some()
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
                                || template_arguments::selected_integer_argument(argument.trim())
                                || argument.trim().split('/').all(is_ascii_ncname)
                        })
                })
}

pub(super) fn string_length(expression: &str) -> bool {
    expression.trim() == "string-length(string(text()))"
        || quoted_arguments(expression, "string-length", 1, 1).is_some()
        || expression.len() <= 4096
            && expression
                .trim()
                .strip_prefix("string-length(")
                .and_then(|body| body.strip_suffix(')'))
                .is_some_and(|argument| argument.trim().split('/').all(is_ascii_ncname))
}

// The caller validates both names with the ordinary selected concat guard.
pub(super) fn translate_mapping_concat(expression: &str) -> Option<&str> {
    if expression.len() > 4096 {
        return None;
    }
    let body = expression
        .trim()
        .strip_prefix("translate(")?
        .strip_suffix(')')?;
    let parts = crate::xpath::static_string_experiment::split_arguments(body, 3)?;
    let [child, search, replacement] = parts.as_slice() else {
        return None;
    };
    if !is_ascii_ncname(child) {
        return None;
    }
    let mapping = if xpath_string_literal(search).is_some() {
        *replacement
    } else {
        xpath_string_literal(replacement)?;
        *search
    };
    let args = mapping.strip_prefix("concat(")?.strip_suffix(')')?;
    (args.split(',').count() == 2).then_some(mapping)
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
                    || literal_number_product_or_quotient(argument)
                    || template_arguments::selected_integer_argument(argument)
                    || (argument
                        .trim()
                        .strip_prefix('-')
                        .unwrap_or(argument.trim())
                        .split_once('.')
                        .is_some_and(|(integer, fraction)| {
                            !integer.is_empty()
                                && !fraction.is_empty()
                                && integer
                                    .bytes()
                                    .chain(fraction.bytes())
                                    .all(|b| b.is_ascii_digit())
                        })
                        && crate::xpath::constant_numeric_experiment::fold_finite_xpath_literal(
                            argument,
                        )
                        .is_some())
            },
        )
}

pub(super) fn literal_boolean_pair_value(expression: &str) -> bool {
    if bounded_modulo_conjunction(expression) {
        return true;
    }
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

pub(super) fn attribute_read(expression: &str) -> bool {
    if expression.len() <= 4096
        && expression.is_ascii()
        && expression.strip_prefix("../@").is_some_and(is_ascii_ncname)
    {
        return true;
    }
    if expression.len() <= 4096
        && expression.split_once("::").is_some_and(|(axis, test)| {
            let axis = axis.trim_matches([' ', '\t', '\r', '\n']);
            let test = test.trim_matches([' ', '\t', '\r', '\n']);
            axis == "attribute" && (test == "*" || is_ascii_ncname(test))
        })
    {
        return true;
    }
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
    if number_arithmetic_equality(expression) {
        return true;
    }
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
    if expression.trim() == "name(@*)" {
        return true;
    }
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

pub(super) fn source_count(expression: &str) -> bool {
    expression == "count(ancestor-or-self::node())"
        || named_child_count(expression)
        || expression.len() <= 4096
            && expression
                .strip_prefix("count(")
                .and_then(|arg| arg.strip_suffix(')'))
                .is_some_and(|path| path.is_ascii() && super::rooted_named_child_path(path))
        || following_sibling_text_count(expression)
        || following_text_count(expression)
        || qualified_preceding_text_count(expression)
        || named_ancestor_union_count(expression)
        || expression
            .strip_prefix("count(")
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(descendant_child_count_filter)
        || named_attribute_presence_count(expression)
        || named_attribute_equality_count(expression)
        || named_attribute_inequality_count(expression)
        || named_attribute_length_count(expression)
        || named_attribute_negation_count(expression)
        || root_descendant_count(expression)
        || child_kind_count(expression)
        || last_child_name_count(expression)
        || child_attribute_count(expression)
        || indexed_child_count(expression)
        || rooted_middle_last_count(expression)
        || axis_attribute_count(expression)
        || literal_id_count(expression)
}

fn indexed_child_count(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("count(*/")
            .and_then(|body| body.strip_suffix("])"))
            .and_then(|body| body.split_once('['))
            .is_some_and(|(name, index)| {
                is_ascii_ncname(name)
                    && !index.is_empty()
                    && index.bytes().all(|b| b.is_ascii_digit())
                    && index.parse::<u32>().is_ok()
            })
}

fn child_attribute_count(expression: &str) -> bool {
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
            | "namespace-uri(.)"
            | "namespace-uri()"
            | "local-name()"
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
    attribute_quotient_remainder(expression)
        || child_quotient_remainder(expression)
        || child_multiplication_chain(expression)
        || child_division_chain(expression)
        || child_product_divisions(expression)
        || negative_attribute_subtraction(expression)
        || negative_child_arithmetic(expression)
        || nested_numeric_equality(expression)
        || attribute_arithmetic(expression)
        || finite_integer_arithmetic(expression)
        || child_arithmetic(expression)
        || child_integer_addition(expression)
        || attribute_integer_subtraction(expression)
        || integer_child_subtraction(expression)
        || integer_child_division(expression)
        || child_product_integer_difference(expression)
        || wildcard_difference_product(expression)
        || wildcard_difference_division(expression)
        || string_integer_division(expression)
        || string_child_product(expression)
        || decimal_integer_context_product(expression)
        || decimal_integer_wildcard_addition(expression)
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
    if literal_id_attribute(expression) {
        return true;
    }
    child_boolean_literal_equality(expression)
        || child_following_boolean(expression)
        || child_descendant_string_comparison(expression)
        || child_negated_descendant_or_attribute(expression)
        || root_descendant_indexed_value(expression)
        || (expression.len() <= 4096
            && expression.strip_prefix("//").is_some_and(|path| {
                path.split_once('/').map_or_else(
                    || is_ascii_ncname(path),
                    |(parent, child)| {
                        is_ascii_ncname(parent) && (is_ascii_ncname(child) || child == "text()")
                    },
                )
            }))
        || descendant_child_presence(expression)
        || child_following_numeric_comparison(expression)
        || child_sibling_descendant_equality(expression)
        || child_numeric_string_equality(expression)
        || child_integer_predicate(expression, false)
        || literal_number_position(expression)
        || literal_floor_position(expression)
        || bounded_constant_position(expression)
        || descendant_axis_exists(expression)
        || explicit_child_exists(expression)
        || ancestor_self_union_attribute_last(expression)
        || axis_attribute_last(expression)
        || ancestor_attribute_first(expression)
        || named_ancestor_attribute(expression)
        || ancestor_position_text(expression)
        || missing_attribute_last(expression)
        || child_position(expression)
        || named_child_terminal_last(expression)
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

// Selection admission only; predicate semantics remain in shared XPath.
pub(super) fn child_position_comparison(expression: &str) -> bool {
    let Some((name, predicate)) = expression.strip_suffix(']').and_then(|s| s.split_once('['))
    else {
        return false;
    };
    let Some(rest) = predicate.trim().strip_prefix("position()") else {
        return false;
    };
    let rest = rest.trim_start();
    let Some(number) = ["!=", "<=", ">=", "=", "<", ">"]
        .iter()
        .find_map(|op| rest.strip_prefix(op))
    else {
        return false;
    };
    let number = number.trim();
    is_ascii_ncname(name)
        && !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
        && number.parse::<u32>().is_ok()
}

pub(super) fn named_child_position(expression: &str) -> bool {
    expression
        .split_once('[')
        .is_some_and(|(name, _)| is_ascii_ncname(name))
        && child_position(expression)
}

// Shared lexical eligibility for selection; no predicate evaluation lives here.
pub(super) fn child_attribute_equality(expression: &str) -> bool {
    child_attribute_literal_test(expression, false, false)
}

pub(super) fn dispatch_child_attribute_equality(expression: &str) -> bool {
    child_attribute_literal_test(expression, true, false)
}

pub(super) fn nested_child_attribute_iteration(expression: &str) -> bool {
    expression.len() <= 4096
        && expression.split_once('/').is_some_and(|(parent, step)| {
            is_ascii_ncname(parent) && child_attribute_literal_test(step, false, true)
        })
}

fn child_attribute_literal_test(expression: &str, allow_wildcard: bool, spaced: bool) -> bool {
    let Some((name, predicate)) = expression
        .strip_suffix(']')
        .and_then(|s| s.split_once("[@"))
    else {
        return false;
    };
    let Some((attribute, literal)) = predicate.split_once('=') else {
        return false;
    };
    let (attribute, literal) = if spaced {
        let space = [' ', '\t', '\r', '\n'];
        (
            attribute.trim_end_matches(space),
            literal.trim_start_matches(space),
        )
    } else {
        (attribute, literal)
    };
    (is_ascii_ncname(name) || allow_wildcard && name == "*" && expression.len() <= 4096)
        && is_ascii_ncname(attribute)
        && xpath_string_literal(literal).is_some()
        && literal.len() >= 2
        && !literal[1..literal.len() - 1].contains(char::from(literal.as_bytes()[0]))
}

fn child_quotient_remainder(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator, split_paths};
    expression.len() <= 4096
        && !expression.contains(['(', ')'])
        && split_paths(expression).is_some_and(|(left, operator, right)| {
            matches!(
                operator,
                BinaryNumericOperator::Divide | BinaryNumericOperator::Modulo
            ) && is_ascii_ncname(left.trim())
                && is_ascii_ncname(right.trim())
        })
}

fn attribute_quotient_remainder(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator, split_paths};
    let operand = |value: &str| {
        value
            .trim()
            .split_once("/@")
            .is_some_and(|(child, attribute)| is_ascii_ncname(child) && is_ascii_ncname(attribute))
    };
    expression.len() <= 4096
        && !expression.contains(['(', ')'])
        && split_paths(expression).is_some_and(|(left, operator, right)| {
            matches!(
                operator,
                BinaryNumericOperator::Divide | BinaryNumericOperator::Modulo
            ) && operand(left)
                && operand(right)
        })
}

fn named_child_terminal_last(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_suffix("[last()]")
            .and_then(|path| path.split_once('/'))
            .is_some_and(|(parent, terminal)| {
                is_ascii_ncname(parent)
                    && matches!(
                        terminal,
                        "*" | "child::*"
                            | "descendant::*"
                            | "child::node()"
                            | "child::text()"
                            | "child::comment()"
                    )
            })
}

fn rooted_middle_last_count(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some(path) = expression
        .strip_prefix("count(/")
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    let mut parts = path.split('/');
    matches!((parts.next(), parts.next(), parts.next(), parts.next()),
        (Some(root), Some(middle), Some(child), None)
        if is_ascii_ncname(root) && middle.strip_suffix("[last()]").is_some_and(is_ascii_ncname) && is_ascii_ncname(child))
}

fn child_division_chain(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let mut operand = true;
    let mut count = 0;
    for token in expression
        .split([' ', '\t', '\r', '\n'])
        .filter(|s| !s.is_empty())
    {
        if operand {
            count += 1;
            if count > 16 || !is_ascii_ncname(token) {
                return false;
            }
        } else if token != "div" {
            return false;
        }
        operand = !operand;
    }
    !operand && count >= 3
}

fn child_product_divisions(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((product, tail)) = expression
        .trim()
        .strip_prefix('(')
        .and_then(|s| s.split_once(')'))
    else {
        return false;
    };
    if !child_multiplication_chain(product) {
        return false;
    }
    let mut count = product.split('*').count();
    let initial = count;
    let mut operand = false;
    for token in tail
        .split([' ', '\t', '\r', '\n'])
        .filter(|s| !s.is_empty())
    {
        if operand {
            count += 1;
            if count > 16 || !is_ascii_ncname(token) {
                return false;
            }
        } else if token != "div" {
            return false;
        }
        operand = !operand;
    }
    !operand && count > initial
}

pub(super) fn bounded_path_name(expression: &str) -> bool {
    if matches!(
        expression,
        "name(preceding::*[last()])"
            | "name(..)"
            | "name(preceding-sibling::*[last()])"
            | "name(following-sibling::*[last()])"
    ) {
        return true;
    }
    if expression.len() > 4096 {
        return false;
    }
    let Some(path) = expression
        .strip_prefix("name(")
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    let mut count = 0;
    for step in path.strip_prefix('/').unwrap_or(path).split('/') {
        count += 1;
        let Some((axis, test)) = step.split_once("::") else {
            return false;
        };
        if count > 3
            || !matches!(axis, "self" | "child" | "descendant" | "descendant-or-self")
            || !(test == "node()" || is_ascii_ncname(test))
        {
            return false;
        }
    }
    count > 0
}

fn ancestor_attribute_first(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("ancestor-or-self::*[@")
            .or_else(|| expression.strip_prefix("(ancestor-or-self::*)[@"))
            .and_then(|tail| tail.split_once("][1]/@"))
            .is_some_and(|(filter, selected)| is_ascii_ncname(filter) && filter == selected)
}

fn axis_attribute_count(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("count(")
            .and_then(|body| body.strip_suffix(')'))
            .and_then(|path| path.split_once("/@"))
            .is_some_and(|(axis, attribute)| {
                matches!(axis, "descendant-or-self::*" | "ancestor-or-self::*")
                    && is_ascii_ncname(attribute)
            })
}

fn axis_attribute_last(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((left, right)) = expression.split_once("/@") else {
        return false;
    };
    let axis = |s: &str| matches!(s, "descendant-or-self::*" | "ancestor-or-self::*");
    (axis(left) && right.strip_suffix("[last()]").is_some_and(is_ascii_ncname))
        || (left.strip_suffix("[last()]").is_some_and(axis) && is_ascii_ncname(right))
        || (left.strip_prefix('(').is_some_and(axis)
            && right.strip_suffix(")[last()]").is_some_and(is_ascii_ncname))
        || (left
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(axis)
            && right.strip_suffix("[last()]").is_some_and(is_ascii_ncname))
}

fn ancestor_self_union_attribute_last(expression: &str) -> bool {
    expression.len() <= 4096
        && (expression
            .strip_prefix("(ancestor::*|self::*)/@")
            .and_then(|s| s.strip_suffix("[last()]"))
            .is_some_and(is_ascii_ncname)
            || expression
                .strip_prefix("((ancestor::*|self::*)/@")
                .and_then(|s| s.strip_suffix(")[last()]"))
                .is_some_and(is_ascii_ncname))
}

fn context_number_product(expression: &str) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator, split_paths};
    split_paths(expression).is_some_and(|(left, operator, right)| {
        let number = |value: &str| {
            crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(value.trim())
                .is_some_and(f64::is_finite)
        };
        let context = |value: &str| value.trim() == "number(.)";
        operator == BinaryNumericOperator::Multiply
            && (number(left) && context(right) || context(left) && number(right))
    })
}

fn literal_number_product_or_quotient(expression: &str) -> bool {
    expression
        .split_once('*')
        .or_else(|| expression.split_once(" div "))
        .is_some_and(|(left, right)| {
            let number = |value: &str| {
                crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(value.trim())
                    .is_some_and(f64::is_finite)
            };
            number(left)
                && number(right)
                && crate::xpath::constant_numeric_experiment::fold_xslt10_finite_arithmetic(
                    expression,
                )
                .is_some()
        })
}

fn number_arithmetic_equality(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    expression
        .strip_prefix("(number(")
        .and_then(|body| body.strip_suffix("))"))
        .and_then(|body| body.split_once(") = ("))
        .is_some_and(|(left, right)| {
            (is_ascii_ncname(left)
                || crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(left)
                    .is_some_and(f64::is_finite))
                && literal_number_product_or_quotient(right)
                && (is_ascii_ncname(left)
                    || crate::xpath::constant_numeric_experiment::fold_xslt10_finite_comparison(
                        expression,
                    )
                    .is_some())
        })
}

fn literal_id_count(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("count(id(")
            .and_then(|body| body.strip_suffix("))"))
            .and_then(xpath_string_literal)
            .is_some()
}

fn literal_id_attribute(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("id(")
            .and_then(|body| body.rsplit_once(")/@"))
            .is_some_and(|(ids, attribute)| {
                xpath_string_literal(ids).is_some() && is_ascii_ncname(attribute)
            })
}

pub(super) fn named_child_identity_equality(expression: &str) -> bool {
    expression.len() <= 4096
        && expression.split_once('=').is_some_and(|(left, right)| {
            let child = |value: &str| {
                value
                    .trim()
                    .strip_prefix("generate-id(")
                    .and_then(|body| body.strip_suffix(')'))
                    .is_some_and(is_ascii_ncname)
            };
            child(left) && child(right)
        })
}

pub(super) fn numeric_operation(expression: &str) -> bool {
    source_number(expression)
        || literal_integral(expression)
        || source_integral(expression)
        || nonfinite_division(expression)
        || bounded_arithmetic(expression)
        || literal_integral_equality(expression)
}

fn bounded_modulo_conjunction(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let clauses = expression.split(" and ");
    (2..=16).contains(&clauses.clone().count())
        && clauses.into_iter().all(|clause| {
            let integer = |value: &str| {
                let value = value.trim();
                (!value.starts_with('+'))
                    .then(|| value.parse::<i32>().ok())
                    .flatten()
            };
            clause
                .trim()
                .strip_prefix('(')
                .and_then(|body| body.strip_suffix(')'))
                .and_then(|body| body.split_once('='))
                .is_some_and(|(modulo, expected)| {
                    integer(expected).is_some()
                        && modulo.split_once(" mod ").is_some_and(|(left, right)| {
                            integer(left).is_some()
                                && integer(right).is_some_and(|divisor| divisor != 0)
                        })
                })
        })
}

fn explicit_child_exists(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_suffix(']')
            .and_then(|s| {
                s.split_once("[child::")
                    .or_else(|| s.split_once("[descendant-or-self::"))
            })
            .is_some_and(|(parent, child)| is_ascii_ncname(parent) && is_ascii_ncname(child))
}

fn descendant_axis_exists(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("//")
            .and_then(|s| s.strip_suffix(']'))
            .and_then(|s| s.split_once('['))
            .is_some_and(|(name, predicate)| {
                is_ascii_ncname(name)
                    && predicate
                        .strip_prefix("ancestor::")
                        .or_else(|| predicate.strip_prefix("ancestor-or-self::"))
                        .or_else(|| predicate.strip_prefix("attribute::"))
                        .or_else(|| predicate.strip_prefix("parent::"))
                        .is_some_and(is_ascii_ncname)
            })
}

fn literal_number_position(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_suffix(")]")
            .and_then(|s| s.split_once("[number("))
            .is_some_and(|(name, argument)| {
                is_ascii_ncname(name)
                    && xpath_string_literal(argument).is_some_and(|number| {
                        number.bytes().all(|b| b.is_ascii_digit())
                            && number.parse::<u16>().is_ok_and(|n| (1..=1024).contains(&n))
                    })
            })
}

fn child_boolean_literal_equality(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_suffix(']')
            .and_then(|s| s.split_once('['))
            .is_some_and(|(name, predicate)| {
                is_ascii_ncname(name) && mixed_boolean_equality_value(predicate)
            })
}

fn ancestor_position_text(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("ancestor-or-self::*[")
            .and_then(|s| s.strip_suffix("]/text()"))
            .is_some_and(|number| {
                number.bytes().all(|b| b.is_ascii_digit())
                    && number.parse::<u16>().is_ok_and(|n| (1..=1024).contains(&n))
            })
}

fn child_numeric_string_equality(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_suffix(']')
            .and_then(|s| s.split_once('['))
            .is_some_and(|(name, predicate)| {
                is_ascii_ncname(name)
                    && ["!=", "="].iter().any(|operator| {
                        predicate.split_once(operator).is_some_and(|(left, right)| {
                        let (left, right) = (left.trim(), right.trim());
                        let number = |s| {
                            crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(s)
                                .is_some_and(f64::is_finite)
                        };
                        (number(left) && plain_comparison_string(right))
                            || (plain_comparison_string(left) && number(right))
                    })
                    })
            })
}

fn missing_attribute_last(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("*[not(@")
            .and_then(|body| {
                body.strip_suffix(")][last()]")
                    .or_else(|| body.strip_suffix(")][last()=position()]"))
            })
            .is_some_and(is_ascii_ncname)
}

fn literal_floor_position(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_suffix(")]")
            .and_then(|body| body.split_once("[floor("))
            .is_some_and(|(name, number)| {
                is_ascii_ncname(name)
                    && number.bytes().all(|b| b.is_ascii_digit())
                    && number.parse::<u16>().is_ok_and(|n| (1..=1024).contains(&n))
            })
}

pub(super) fn child_following_boolean(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_suffix(']')
            .and_then(|s| s.split_once('['))
            .is_some_and(|(name, predicate)| {
                is_ascii_ncname(name)
                    && matches!(
                        predicate,
                        "true()=following-sibling::*"
                            | "following-sibling::*=true()"
                            | "false()!=following-sibling::*"
                            | "following-sibling::*!=false()"
                    )
            })
}

pub(super) fn bounded_constant_position(expression: &str) -> bool {
    if expression.len() > 256 {
        return false;
    }
    let Some((name, predicate)) = expression.strip_suffix(']').and_then(|s| s.split_once('['))
    else {
        return false;
    };
    if !is_ascii_ncname(name)
        || !predicate
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b.is_ascii_whitespace() || b"()+-*".contains(&b))
    {
        return false;
    }
    let mut depth = 0_u8;
    for byte in predicate.bytes() {
        if byte == b'(' {
            depth += 1;
            if depth > 8 {
                return false;
            }
        }
        if byte == b')' {
            let Some(next) = depth.checked_sub(1) else {
                return false;
            };
            depth = next;
        }
    }
    if depth != 0 {
        return false;
    }
    let mut numbers = 0;
    for number in predicate
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
    {
        numbers += 1;
        if numbers > 6 || !number.parse::<u16>().is_ok_and(|n| n <= 100) {
            return false;
        }
    }
    if numbers == 0
        || !predicate
            .split(|c: char| !c.is_ascii_alphabetic())
            .filter(|s| !s.is_empty())
            .all(|word| matches!(word, "floor" | "div" | "mod"))
    {
        return false;
    }
    crate::xpath::constant_integer_experiment::evaluate(predicate)
        .is_ok_and(|n| (1..=1024).contains(&n))
}

pub(super) fn child_descendant_string_comparison(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_suffix(']')
            .and_then(|s| s.split_once('['))
            .is_some_and(|(name, predicate)| {
                is_ascii_ncname(name)
                    && ["!=", "="].iter().any(|op| {
                        predicate.split_once(op).is_some_and(|(left, right)| {
                            let (left, right) = (left.trim(), right.trim());
                            (left == "descendant::*" && plain_comparison_string(right))
                                || (right == "descendant::*" && plain_comparison_string(left))
                        })
                    })
            })
}

pub(super) fn child_following_numeric_comparison(expression: &str) -> bool {
    child_following_numeric_operators(expression, &["!=", "="])
}

pub(super) fn child_following_numeric_relation(expression: &str) -> bool {
    child_following_numeric_operators(expression, &["<=", ">=", "<", ">"])
}

fn child_following_numeric_operators(expression: &str, operators: &[&str]) -> bool {
    expression.len() <= 4096
        && expression
            .strip_suffix(']')
            .and_then(|s| s.split_once('['))
            .is_some_and(|(name, predicate)| {
                is_ascii_ncname(name)
                    && operators.iter().any(|op| {
                        predicate.split_once(op).is_some_and(|(left, right)| {
                            let (left, right) = (left.trim(), right.trim());
                            (left == "following-sibling::*"
                                && template_arguments::selected_integer_argument(right))
                                || (right == "following-sibling::*"
                                    && template_arguments::selected_integer_argument(left))
                        })
                    })
            })
}

fn child_sibling_descendant_equality(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_suffix(']')
            .and_then(|s| s.split_once('['))
            .is_some_and(|(name, predicate)| {
                is_ascii_ncname(name)
                    && predicate.split_once('=').is_some_and(|(left, right)| {
                        matches!(
                            (left.trim(), right.trim()),
                            ("following-sibling::*", "descendant::*")
                                | ("descendant::*", "following-sibling::*")
                        )
                    })
            })
}

fn named_child_count(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("count(")
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(|name| is_ascii_ncname(name.trim()))
}

fn root_descendant_count(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("count(")
            .and_then(|s| s.strip_suffix(')'))
            .and_then(|path| path.trim().strip_prefix("//"))
            .is_some_and(|name| name == "*" || is_ascii_ncname(name))
}

/// One explicit named child step; the shared parser retains semantic ownership.
pub(super) fn explicit_named_child_step(expression: &str) -> bool {
    fn trim(s: &str) -> &str {
        s.trim_matches([' ', '\t', '\r', '\n'])
    }
    expression.len() <= 4096
        && expression
            .split_once("::")
            .is_some_and(|(axis, name)| trim(axis) == "child" && is_ascii_ncname(trim(name)))
}

pub(super) fn explicit_child_kind_step(expression: &str) -> bool {
    expression.len() <= 4096
        && expression.split_once("::").is_some_and(|(axis, test)| {
            axis.trim_matches([' ', '\t', '\r', '\n']) == "child"
                && matches!(
                    test.trim_matches([' ', '\t', '\r', '\n']),
                    "node()" | "text()" | "comment()" | "processing-instruction()"
                )
        })
}

pub(super) fn named_child_descendants(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .split_once("//")
            .is_some_and(|(parent, child)| is_ascii_ncname(parent) && is_ascii_ncname(child))
}

pub(super) fn child_ordered_literal_conversion(expression: &str) -> bool {
    expression.len() <= 256
        && expression.strip_suffix(']').and_then(|s| s.split_once('['))
            .is_some_and(|(name, predicate)| {
                is_ascii_ncname(name)
                    && crate::xpath::constant_boolean_experiment::fold_xpath10_ordered_literal_comparison(predicate).is_some()
            })
}

pub(super) fn child_chained_literal_comparison(expression: &str) -> bool {
    expression.len() <= 256
        && expression.strip_suffix(']').and_then(|s| s.split_once('['))
            .is_some_and(|(name, predicate)| {
                is_ascii_ncname(name)
                    && crate::xpath::constant_boolean_experiment::fold_xpath10_chained_ordered_literal_comparison(predicate).is_some()
            })
}

pub(super) fn child_without_attributes(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_suffix("[not(@*)]")
            .is_some_and(is_ascii_ncname)
}

fn named_attribute_presence_count(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("count(")
            .and_then(|s| s.strip_suffix(')'))
            .and_then(|s| s.trim_matches([' ', '\t', '\r', '\n']).strip_suffix(']'))
            .and_then(|s| s.split_once("[@"))
            .is_some_and(|(child, attribute)| is_ascii_ncname(child) && is_ascii_ncname(attribute))
}

fn named_attribute_equality_count(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("count(")
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(|s| child_attribute_equality(s.trim_matches([' ', '\t', '\r', '\n'])))
}

fn named_attribute_length_count(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some(path) = expression
        .strip_prefix("count(")
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    let Some((child, predicate)) = path
        .trim_matches([' ', '\t', '\r', '\n'])
        .strip_suffix(']')
        .and_then(|s| s.split_once('['))
    else {
        return false;
    };
    let operands = predicate
        .split_once('=')
        .map(|(l, r)| (l, r, true))
        .or_else(|| predicate.split_once('>').map(|(l, r)| (l, r, false)));
    let Some((left, right, reversible)) = operands else {
        return false;
    };
    let operand = |function: &str, integer: &str| {
        function
            .trim()
            .strip_prefix("string-length(@")
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(is_ascii_ncname)
            && !integer.trim().is_empty()
            && integer.trim().bytes().all(|b| b.is_ascii_digit())
            && integer.trim().parse::<u32>().is_ok_and(|n| n <= 1024)
    };
    is_ascii_ncname(child) && (operand(left, right) || (reversible && operand(right, left)))
}

fn named_attribute_inequality_count(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some(path) = expression
        .strip_prefix("count(")
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    let Some((child, predicate)) = path
        .trim_matches([' ', '\t', '\r', '\n'])
        .strip_suffix(']')
        .and_then(|s| s.split_once("[@"))
    else {
        return false;
    };
    let Some((attribute, literal)) = predicate.split_once("!=") else {
        return false;
    };
    is_ascii_ncname(child)
        && is_ascii_ncname(attribute)
        && xpath_string_literal(literal).is_some()
        && literal.len() >= 2
        && !literal[1..literal.len() - 1].contains(char::from(literal.as_bytes()[0]))
}

fn named_attribute_negation_count(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some(path) = expression
        .strip_prefix("count(")
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    let Some((child, predicate)) = path
        .trim_matches([' ', '\t', '\r', '\n'])
        .strip_suffix(")]")
        .and_then(|s| s.split_once("[not("))
    else {
        return false;
    };
    if !is_ascii_ncname(child) {
        return false;
    }
    // Lexical admission only; compile the original expression through shared Not.
    // Removing one not wrapper keeps this temporary bounded below the input size.
    let positive = format!("count({child}[{predicate}])");
    named_attribute_presence_count(&positive)
        || named_attribute_equality_count(&positive)
        || (!predicate.contains('>') && named_attribute_length_count(&positive))
}

pub(super) fn child_integer_predicate(expression: &str, allow_wildcard: bool) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((child, predicate)) = expression.strip_suffix(']').and_then(|s| s.split_once('['))
    else {
        return false;
    };
    let Some((left, right)) = predicate.split_once('=') else {
        return false;
    };
    let integer = |s: &str| !s.trim().starts_with('+') && s.trim().parse::<i32>().is_ok();
    let inner = |s: &str| is_ascii_ncname(s.trim()) || (allow_wildcard && s.trim() == "*");
    is_ascii_ncname(child) && ((inner(left) && integer(right)) || (integer(left) && inner(right)))
}

pub(super) fn literal_formatted_number_conversion(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("number(")
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(literal_default_format)
}

fn format_literal_product(number: &str) -> bool {
    number.split_once('*').is_some_and(|(left, right)| {
        let right = right.trim();
        format_numeric_literal(left.trim())
            && ((!right.starts_with('-') && format_numeric_literal(right))
                || right
                    .strip_prefix('(')
                    .and_then(|value| value.strip_suffix(')'))
                    .is_some_and(|value| format_numeric_literal(value.trim())))
    })
}

fn numeric_shape(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| matches!(b, b'0' | b'#' | b',' | b'.'))
}

pub(super) fn literal_default_format(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((number, picture)) = expression
        .strip_prefix("format-number(")
        .and_then(|s| s.strip_suffix(')'))
        .and_then(|s| s.split_once(','))
    else {
        return false;
    };
    let number = number.trim();
    (format_numeric_literal(number)
        || number
            .strip_prefix("round(")
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(|s| format_numeric_literal(s.trim()))
        || format_literal_product(number)
        || number.split_once(" div ").is_some_and(|(left, right)| {
            let (left, right) = (left.trim(), right.trim());
            !left.starts_with('+')
                && left.parse::<i32>().is_ok()
                && !right.starts_with(['+', '-'])
                && right.parse::<i32>().is_ok()
        })
        || xpath_string_literal(number)
            .is_some_and(|value| value.len() <= 128 && !value.contains(',')))
        && xpath_string_literal(picture.trim()).is_some_and(|picture| {
            let numeric = picture
                .strip_suffix('%')
                .or_else(|| picture.strip_suffix('\u{2030}'))
                .unwrap_or(picture);
            let affixed = picture.trim_matches(|c: char| c.is_ascii_alphabetic() || c == ' ');
            let decorated_numeric = |value: &str| {
                let inner = value
                    .strip_prefix('(')
                    .and_then(|v| v.strip_suffix(')'))
                    .unwrap_or_else(|| value.strip_prefix(['+', '-']).unwrap_or(value));
                numeric_shape(inner)
            };
            (1..=128).contains(&picture.len())
                && (numeric_shape(numeric)
                    || numeric_shape(affixed)
                    || picture.split_once(';').is_some_and(|(positive, negative)| {
                        decorated_numeric(positive)
                            && (decorated_numeric(negative)
                                || negative
                                    .strip_prefix(passive_negative_prefix)
                                    .is_some_and(numeric_shape))
                    }))
        })
}

// Paired pictures may supply their own negative prefix independently of
// decimal-format's implicit sign. Keep syntax and scaling tokens separate.
fn passive_negative_prefix(c: char) -> bool {
    c.is_ascii_punctuation()
        && !matches!(
            c,
            '#' | '.' | ',' | ';' | '%' | '\'' | '"' | '(' | ')' | '+' | '-'
        )
}

fn format_numeric_literal(number: &str) -> bool {
    (!number.starts_with('+') && number.parse::<i32>().is_ok())
        || (number.len() <= 32
            && number.contains('.')
            && crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(number)
                .is_some_and(f64::is_finite))
}

pub(super) fn literal_boolean_string_value(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("string(boolean(")
            .and_then(|s| s.strip_suffix("))"))
            .is_some_and(|number| {
                let number = number.trim();
                !number.starts_with('+') && number.parse::<i32>().is_ok()
            })
}

fn following_sibling_text_count(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .trim()
            .strip_prefix("count(")
            .and_then(|s| s.strip_suffix("/following-sibling::text())"))
            .is_some_and(|path| {
                (1..=8).contains(&path.split('/').count()) && path.split('/').all(is_ascii_ncname)
            })
}

fn sibling_equals_current(expression: &str) -> bool {
    if expression.len() > 4096 || !expression.is_ascii() {
        return false;
    }
    let Some((steps, predicate)) = expression
        .strip_prefix("//")
        .and_then(|path| path.strip_suffix(']'))
        .and_then(|path| path.split_once('['))
    else {
        return false;
    };
    if !steps
        .split_once('/')
        .is_some_and(|(parent, child)| is_ascii_ncname(parent) && is_ascii_ncname(child))
    {
        return false;
    }
    let Some((left, right)) = predicate.split_once('=') else {
        return false;
    };
    let (("current()", sibling) | (sibling, "current()")) = (left.trim(), right.trim()) else {
        return false;
    };
    sibling.strip_prefix("../").is_some_and(is_ascii_ncname)
}

pub(super) fn current_context_value(expression: &str) -> bool {
    let following_boolean = expression.len() <= 4096 && {
        let path = expression
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(")[1]"))
            .unwrap_or(expression);
        path.strip_prefix("following-sibling::")
            .and_then(|s| s.strip_suffix("[current()]"))
            .is_some_and(is_ascii_ncname)
    };

    following_boolean
        || sibling_equals_current(expression)
        || matches!(
            expression,
            "current()"
                | "string()"
                | "count(current())"
                | "following-sibling::*[count(current())]"
        )
        || expression.len() <= 4096
            && expression
                .strip_prefix("current()/@")
                .is_some_and(is_ascii_ncname)
}

pub(super) fn direct_child_node_name(expression: &str) -> bool {
    expression.len() <= 4096
        && ["name(", "local-name(", "namespace-uri("]
            .iter()
            .any(|prefix| {
                expression
                    .strip_prefix(prefix)
                    .and_then(|s| s.strip_suffix(')'))
                    .is_some_and(|name| {
                        name == "*"
                            || is_ascii_ncname(name)
                            || name.split_once(':').is_some_and(|(prefix, local)| {
                                is_ascii_ncname(prefix) && is_ascii_ncname(local)
                            })
                    })
            })
}

pub(super) fn qualified_child_attribute_name(expression: &str) -> bool {
    fn named(name: &str) -> bool {
        is_ascii_ncname(name)
            || name
                .split_once(':')
                .is_some_and(|(prefix, local)| is_ascii_ncname(prefix) && is_ascii_ncname(local))
    }
    expression.len() <= 4096
        && ["name(", "local-name(", "namespace-uri("]
            .iter()
            .any(|prefix| {
                expression
                    .strip_prefix(prefix)
                    .and_then(|s| s.strip_suffix(')'))
                    .is_some_and(|path| {
                        path.contains(':')
                            && path
                                .split_once("/@")
                                .is_some_and(|(child, attribute)| named(child) && named(attribute))
                    })
            })
}

pub(super) fn qualified_two_child_name(expression: &str) -> bool {
    let named = |name: &str| {
        is_ascii_ncname(name)
            || name
                .split_once(':')
                .is_some_and(|(prefix, local)| is_ascii_ncname(prefix) && is_ascii_ncname(local))
    };
    expression.len() <= 4096
        && ["name(", "local-name(", "namespace-uri("]
            .iter()
            .any(|prefix| {
                expression
                    .strip_prefix(prefix)
                    .and_then(|s| s.strip_suffix(')'))
                    .is_some_and(|path| {
                        path.contains(':')
                            && path
                                .split_once('/')
                                .is_some_and(|(first, second)| named(first) && named(second))
                    })
            })
}

// Admission only: all execution and diagnostics remain in shared name lowering.
pub(super) fn source_node_scalar(expression: &str) -> bool {
    child_attribute_name(expression)
        || direct_child_node_name(expression)
        || qualified_child_attribute_name(expression)
        || qualified_two_child_name(expression)
        || matches!(
            expression,
            "name(namespace::*[1])" | "local-name(namespace::*[1])"
        )
        || filtered_namespace_scalar(expression)
        || bounded_path_name(expression)
}

fn filtered_namespace_scalar(expression: &str) -> bool {
    expression.len() <= 4096
        && ["count(", "name(", "local-name(", "namespace-uri("]
            .iter()
            .any(|prefix| {
                expression
                    .strip_prefix(prefix)
                    .and_then(|s| s.strip_suffix("])"))
                    .and_then(|s| s.strip_prefix("namespace::*[name(.)!="))
                    .and_then(xpath_string_literal)
                    .is_some_and(|literal| literal.len() <= 128)
            })
}

pub(super) fn namespace_name_by_uri(expression: &str) -> bool {
    expression.len() <= 4096
        && expression
            .strip_prefix("local-name(")
            .or_else(|| expression.strip_prefix("namespace-uri("))
            .and_then(|s| s.strip_prefix("namespace::*[string()="))
            .and_then(|s| s.strip_suffix("])"))
            .and_then(crate::xpath::static_string_experiment::quoted_literal)
            // The shared axis splitter treats this sequence as a path boundary.
            .is_some_and(|uri| uri.len() <= 128 && !uri.contains("/namespace::"))
}
