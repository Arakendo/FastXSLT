//! Checked exact-rational constants for the admitted conditional-expression slice.
use crate::xpath::static_string_experiment::quoted_literal as xpath_string_literal;

use std::cmp::Ordering;

mod arithmetic_value;
use arithmetic_value::ArithmeticValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConstantNumericFailure {
    Invalid,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IntegralFunction {
    Floor,
    Ceiling,
    Round,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Xslt10NonFiniteValue {
    Boolean(bool),
    Lexical(&'static str),
}

pub(crate) fn compare(left: &str, right: &str) -> Result<Ordering, ConstantNumericFailure> {
    let left = evaluate(left)?;
    let right = evaluate(right)?;
    left.numerator
        .checked_mul(right.denominator)
        .and_then(|left_scaled| {
            right
                .numerator
                .checked_mul(left.denominator)
                .map(|right_scaled| left_scaled.cmp(&right_scaled))
        })
        .ok_or(ConstantNumericFailure::Invalid)
}

pub(crate) fn fold_integral_function(expression: &str) -> Option<String> {
    let expression = expression.trim();
    integral_function_call(expression)?;
    let value = evaluate(expression).ok()?;
    (value.denominator == 1).then(|| value.numerator.to_string())
}

/// `XPath` 1.0 converts a numeric literal to binary64 before applying the function.
/// Compound expressions retain their existing separately bounded lowering.
pub(crate) fn fold_xslt10_literal_integral(expression: &str) -> Option<String> {
    let (function, argument) = integral_function_call(expression)?;
    let value = super::constant_boolean_experiment::parse_xpath_number_literal(argument)?;
    if !value.is_finite() {
        return None;
    }
    Some(xslt10_double_lexical(evaluate_xslt10_integral(
        function, value,
    )))
}

pub(crate) fn evaluate_xslt10_integral(function: IntegralFunction, value: f64) -> f64 {
    if !value.is_finite() || value == 0.0 {
        return value;
    }
    match function {
        IntegralFunction::Floor => value.floor(),
        IntegralFunction::Ceiling => value.ceil(),
        IntegralFunction::Round => {
            // Adding 0.5 first rounds twice near a half boundary. Subtracting
            // floor instead preserves the binary64 argument's side of the tie.
            let floor = value.floor();
            let rounded = if value - floor < 0.5 {
                floor
            } else {
                floor + 1.0
            };
            if rounded == 0.0 && value.is_sign_negative() {
                -0.0
            } else {
                rounded
            }
        }
    }
}

pub(crate) fn fold_xslt10_integral_function(expression: &str) -> Option<String> {
    integral_function_call(expression)?;
    let value = evaluate_arithmetic(expression.trim(), false).ok()?;
    if value.exact.denominator != 1 {
        return None;
    }
    value
        .double
        .filter(|value| value.is_finite())
        .map(xslt10_double_lexical)
}

pub(crate) fn fold_exact_integral_arithmetic(expression: &str) -> Option<String> {
    let expression = expression.trim();
    contains_binary_arithmetic_operator(expression)?;
    let value = evaluate(expression).ok()?;
    (value.numerator.rem_euclid(value.denominator) == 0)
        .then(|| value.numerator.div_euclid(value.denominator).to_string())
}

pub(crate) fn fold_xslt10_finite_arithmetic(expression: &str) -> Option<String> {
    fold_xslt10_finite_arithmetic_number(expression).map(xslt10_double_lexical)
}

pub(crate) fn fold_xslt10_finite_arithmetic_number(expression: &str) -> Option<f64> {
    let expression = expression.trim();
    contains_binary_arithmetic_operator(expression)?;
    let value = evaluate_arithmetic(expression, true).ok()?;
    // Preserve the existing terminating-result and checked-exact admission gates.
    rational_to_decimal(value.exact)?;
    value.double.filter(|value| value.is_finite())
}

/// Fold only finite `XPath` numeric-literal syntax, retaining the canonical result.
/// Broader numeric conversion callers continue to use their existing entry points.
pub(crate) fn fold_finite_xpath_literal(expression: &str) -> Option<String> {
    super::constant_boolean_experiment::parse_xpath_number_literal(expression)
        .filter(|value| value.is_finite())?;
    fold_xslt10_numeric_literal(expression)
}

pub(crate) fn fold_xslt10_numeric_literal(expression: &str) -> Option<String> {
    let expression = expression.trim();
    let normalized = expression
        .strip_prefix("-.")
        .map(|fraction| format!("-0.{fraction}"))
        .or_else(|| {
            expression
                .strip_prefix('.')
                .map(|fraction| format!("0.{fraction}"))
        });
    canonical_finite_double(normalized.as_deref().unwrap_or(expression))
}

pub(crate) fn fold_number_conversion(expression: &str) -> Option<String> {
    fold_number_conversion_with_string_rules(expression, false)
}

/// The caller supplies processor policy, not the stylesheet's local version.
pub(crate) fn fold_number_conversion_with_string_rules(
    expression: &str,
    legacy_string_rules: bool,
) -> Option<String> {
    let argument = number_function_call(expression)?;
    if argument.is_empty() {
        return None;
    }
    if let Some(lexical) = xpath_string_literal(argument) {
        if legacy_string_rules
            && super::constant_boolean_experiment::parse_xpath10_numeric_string(lexical).is_none()
        {
            return Some("NaN".to_owned());
        }
        return evaluate_number_lexical(lexical).ok();
    }
    canonical_finite_double(argument.trim())
}

pub(crate) fn fold_xslt10_non_finite_division(expression: &str) -> Option<Xslt10NonFiniteValue> {
    let expression = expression.trim();
    let (division, as_boolean) = expression
        .strip_prefix("boolean")
        .map(str::trim_start)
        .and_then(|argument| argument.strip_prefix('('))
        .and_then(|argument| argument.strip_suffix(')'))
        .map_or((expression, false), |argument| (argument.trim(), true));
    let mut operands = division.split_ascii_whitespace();
    let left = operands.next()?;
    if operands.next()? != "div" {
        return None;
    }
    let right = operands.next()?;
    if operands.next().is_some()
        || !is_admitted_decimal_lexical(left)
        || !is_admitted_decimal_lexical(right)
    {
        return None;
    }
    let divisor_is_negative = right.trim_start().starts_with('-');
    let left = evaluate(left).ok()?;
    let right = evaluate(right).ok()?;
    if right.numerator != 0 {
        return None;
    }
    if as_boolean {
        return Some(Xslt10NonFiniteValue::Boolean(left.numerator != 0));
    }
    if left.numerator == 0 {
        return Some(Xslt10NonFiniteValue::Lexical("NaN"));
    }
    let negative = (left.numerator < 0) ^ divisor_is_negative;
    Some(Xslt10NonFiniteValue::Lexical(if negative {
        "-Infinity"
    } else {
        "Infinity"
    }))
}

pub(crate) fn fold_xslt10_non_finite_comparison(expression: &str) -> Option<bool> {
    let expression = strip_outer_parentheses(expression.trim());
    for (token, comparison) in [
        (">=", NumericComparison::GreaterThanOrEqual),
        ("<=", NumericComparison::LessThanOrEqual),
        ("!=", NumericComparison::NotEqual),
        ("=", NumericComparison::Equal),
        (">", NumericComparison::GreaterThan),
        ("<", NumericComparison::LessThan),
    ] {
        let Some((left, right)) = expression.split_once(token) else {
            continue;
        };
        if right.contains(token) {
            return None;
        }
        let left = xslt10_constant_number(left)?;
        let right = xslt10_constant_number(right)?;
        if !left.is_non_finite() && !right.is_non_finite() {
            return None;
        }
        return Some(comparison.evaluate(left, right));
    }
    None
}

pub(crate) fn fold_xslt10_finite_comparison(expression: &str) -> Option<bool> {
    let expression = strip_outer_parentheses(expression.trim());
    for (token, comparison) in [
        (">=", NumericComparison::GreaterThanOrEqual),
        ("<=", NumericComparison::LessThanOrEqual),
        ("!=", NumericComparison::NotEqual),
        ("=", NumericComparison::Equal),
        (">", NumericComparison::GreaterThan),
        ("<", NumericComparison::LessThan),
    ] {
        let Some((left, right)) = expression.split_once(token) else {
            continue;
        };
        // Equality preserves two string operands. Numeric-looking lexical
        // contents do not authorize the arithmetic parser's number coercion.
        if matches!(
            comparison,
            NumericComparison::Equal | NumericComparison::NotEqual
        ) && let (Some(left), Some(right)) = (
            xpath_string_literal(strip_outer_parentheses(left.trim())),
            xpath_string_literal(strip_outer_parentheses(right.trim())),
        ) {
            return Some((left == right) == matches!(comparison, NumericComparison::Equal));
        }
        // XPath 1.0 numeric literals denote doubles. Convert the original
        // lexical operands directly, before exact-rational parsing can retain
        // precision the selected language does not have. Composite arithmetic
        // and string conversion remain owned by their existing paths.
        if let (Some(left), Some(right)) = (
            super::constant_boolean_experiment::parse_xpath_number_literal(left)
                .filter(|value| value.is_finite()),
            super::constant_boolean_experiment::parse_xpath_number_literal(right)
                .filter(|value| value.is_finite()),
        ) {
            return Some(comparison.evaluate_ordering(left.partial_cmp(&right)));
        }
        let left = evaluate_arithmetic(left.trim(), true).ok()?;
        let right = evaluate_arithmetic(right.trim(), true).ok()?;
        // Retain the previous checked comparison eligibility, but do not use
        // its exact ordering as the legacy numeric result.
        compare_xslt10_numbers(
            Xslt10ConstantNumber::Finite(left.exact),
            Xslt10ConstantNumber::Finite(right.exact),
        )?;
        let left = left.double.filter(|value| value.is_finite())?;
        let right = right.double.filter(|value| value.is_finite())?;
        return Some(comparison.evaluate_ordering(left.partial_cmp(&right)));
    }
    None
}

#[derive(Clone, Copy)]
enum Xslt10ConstantNumber {
    Finite(Rational),
    PositiveInfinity,
    NegativeInfinity,
    NaN,
}

impl Xslt10ConstantNumber {
    const fn is_non_finite(self) -> bool {
        !matches!(self, Self::Finite(_))
    }
}

#[derive(Clone, Copy)]
enum NumericComparison {
    Equal,
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
}

impl NumericComparison {
    fn evaluate(self, left: Xslt10ConstantNumber, right: Xslt10ConstantNumber) -> bool {
        self.evaluate_ordering(compare_xslt10_numbers(left, right))
    }

    fn evaluate_ordering(self, ordering: Option<Ordering>) -> bool {
        match self {
            Self::Equal => ordering.is_some_and(Ordering::is_eq),
            Self::NotEqual => ordering.is_none_or(|ordering| !ordering.is_eq()),
            Self::LessThan => ordering.is_some_and(Ordering::is_lt),
            Self::LessThanOrEqual => ordering.is_some_and(|ordering| !ordering.is_gt()),
            Self::GreaterThan => ordering.is_some_and(Ordering::is_gt),
            Self::GreaterThanOrEqual => ordering.is_some_and(|ordering| !ordering.is_lt()),
        }
    }
}

fn xslt10_constant_number(expression: &str) -> Option<Xslt10ConstantNumber> {
    let expression = strip_outer_parentheses(expression.trim());
    if let Some(value) = fold_xslt10_non_finite_division(expression) {
        return match value {
            Xslt10NonFiniteValue::Lexical("Infinity") => {
                Some(Xslt10ConstantNumber::PositiveInfinity)
            }
            Xslt10NonFiniteValue::Lexical("-Infinity") => {
                Some(Xslt10ConstantNumber::NegativeInfinity)
            }
            Xslt10NonFiniteValue::Lexical("NaN") => Some(Xslt10ConstantNumber::NaN),
            Xslt10NonFiniteValue::Boolean(_) | Xslt10NonFiniteValue::Lexical(_) => None,
        };
    }
    evaluate(expression).ok().map(Xslt10ConstantNumber::Finite)
}

fn compare_xslt10_numbers(
    left: Xslt10ConstantNumber,
    right: Xslt10ConstantNumber,
) -> Option<Ordering> {
    use Xslt10ConstantNumber::{Finite, NaN, NegativeInfinity, PositiveInfinity};
    match (left, right) {
        (NaN, _) | (_, NaN) => None,
        (PositiveInfinity, PositiveInfinity) | (NegativeInfinity, NegativeInfinity) => {
            Some(Ordering::Equal)
        }
        (PositiveInfinity, _) | (_, NegativeInfinity) => Some(Ordering::Greater),
        (NegativeInfinity, _) | (_, PositiveInfinity) => Some(Ordering::Less),
        (Finite(left), Finite(right)) => {
            left.numerator
                .checked_mul(right.denominator)
                .and_then(|left_scaled| {
                    right
                        .numerator
                        .checked_mul(left.denominator)
                        .map(|right_scaled| left_scaled.cmp(&right_scaled))
                })
        }
    }
}

fn strip_outer_parentheses(mut expression: &str) -> &str {
    while expression.starts_with('(') && expression.ends_with(')') {
        let mut depth = 0_usize;
        let mut encloses_all = true;
        for (index, byte) in expression.bytes().enumerate() {
            match byte {
                b'(' => depth += 1,
                b')' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 && index + 1 != expression.len() {
                        encloses_all = false;
                        break;
                    }
                }
                _ => {}
            }
        }
        if !encloses_all || depth != 0 {
            break;
        }
        expression = expression[1..expression.len() - 1].trim();
    }
    expression
}

pub(crate) fn fold_xslt10_nan_composition(expression: &str) -> Option<Xslt10NonFiniteValue> {
    let expression = expression.trim();
    let expression = expression
        .strip_prefix('(')
        .and_then(|value| value.strip_suffix(')'))
        .map_or(expression, str::trim);

    if let Some((_, argument)) = integral_function_call(expression)
        && is_nan_number_call(argument)
    {
        return Some(Xslt10NonFiniteValue::Lexical("NaN"));
    }

    if let Some((left, right)) = expression.split_once('=')
        && !right.contains('=')
        && (is_nan_number_call(left) || is_nan_number_call(right))
        && is_xslt10_numeric_operand(left)
        && is_xslt10_numeric_operand(right)
    {
        return Some(Xslt10NonFiniteValue::Boolean(false));
    }

    for operator in [" + ", " - ", " * ", " div ", " mod "] {
        let Some((left, right)) = expression.split_once(operator) else {
            continue;
        };
        if !right.contains(operator)
            && (is_nan_number_call(left) || is_nan_number_call(right))
            && is_xslt10_numeric_operand(left)
            && is_xslt10_numeric_operand(right)
        {
            return Some(Xslt10NonFiniteValue::Lexical("NaN"));
        }
    }
    None
}

pub(crate) fn fold_xslt10_nested_string_number_equality(expression: &str) -> Option<bool> {
    let (left, right) = expression.split_once('=')?;
    if right.contains('=') || left.trim_end().ends_with('!') {
        return None;
    }
    // Plain numeric literals also reach this older nested-conversion folder.
    // Preserve its lexical admission, but compare finite literals as doubles
    // before canonical decimal strings can accidentally retain extra precision.
    if let (Some(left), Some(right)) = (
        canonical_finite_decimal(left.trim()),
        canonical_finite_decimal(right.trim()),
    ) && let (Some(left), Some(right)) = (
        super::constant_boolean_experiment::parse_xpath_number_literal(&left)
            .filter(|value| value.is_finite()),
        super::constant_boolean_experiment::parse_xpath_number_literal(&right)
            .filter(|value| value.is_finite()),
    ) {
        return Some(NumericComparison::Equal.evaluate_ordering(left.partial_cmp(&right)));
    }
    let left = evaluate_xslt10_nested_string_number(left.trim())?;
    let right = evaluate_xslt10_nested_string_number(right.trim())?;
    Some(left == right)
}

pub(crate) fn fold_xslt10_static_string_number(expression: &str) -> Option<String> {
    let expression = expression.trim();
    expression
        .strip_prefix("string")
        .map(str::trim_start)
        .and_then(|tail| tail.strip_prefix('('))
        .and_then(|tail| tail.strip_suffix(')'))
        .map(str::trim)
        .and_then(number_function_call)
        .and_then(canonical_finite_double)
}

fn evaluate_xslt10_nested_string_number(expression: &str) -> Option<String> {
    if let Some(value) = fold_xslt10_static_string_number(expression) {
        return Some(value);
    }
    if let Some(argument) = number_function_call(expression) {
        let string_argument = argument
            .strip_prefix("string")?
            .trim_start_matches([' ', '\t', '\r', '\n'])
            .strip_prefix('(')?
            .strip_suffix(')')?
            .trim();
        return canonical_finite_double(string_argument);
    }
    canonical_finite_double(expression)
}

pub(crate) fn xslt10_double_lexical(value: f64) -> String {
    if value.is_nan() {
        "NaN".to_owned()
    } else if value == f64::INFINITY {
        "Infinity".to_owned()
    } else if value == f64::NEG_INFINITY {
        "-Infinity".to_owned()
    } else if value == 0.0 {
        "0".to_owned()
    } else {
        value.to_string()
    }
}

fn canonical_finite_double(expression: &str) -> Option<String> {
    let value = canonical_finite_decimal(expression)?.parse::<f64>().ok()?;
    if !value.is_finite() {
        return None;
    }
    if value == 0.0 {
        return Some("0".to_owned());
    }
    let lexical = value.to_string();
    (!lexical.contains(['e', 'E'])).then_some(lexical)
}

fn is_xslt10_numeric_operand(expression: &str) -> bool {
    let expression = expression.trim();
    is_nan_number_call(expression)
        || canonical_finite_decimal(expression).is_some()
        || expression.strip_prefix('-').is_some_and(is_nan_number_call)
}

fn is_nan_number_call(expression: &str) -> bool {
    let expression = expression.trim();
    let expression = expression.strip_prefix('-').map_or(expression, str::trim);
    let Some(argument) = number_function_call(expression) else {
        return false;
    };
    xpath_string_literal(argument)
        .and_then(|literal| evaluate_number_lexical(literal).ok())
        .is_some_and(|value| value == "NaN")
}

pub(crate) fn fold_boolean_number_equality(expression: &str) -> Option<bool> {
    let (left, right) = expression.split_once('=')?;
    let bit = |value: &str| match value.trim_matches([' ', '\t', '\r', '\n']) {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    };
    if let (Some(value), Some(expected)) = (boolean_number_operand(left), bit(right)) {
        return Some(value == expected);
    }
    Some(bit(left)? == boolean_number_operand(right)?)
}

fn boolean_number_operand(expression: &str) -> Option<bool> {
    for (keyword, value) in [("true", true), ("false", false)] {
        let mut remaining = expression;
        let matched = ["number", "(", keyword, "(", ")", ")"]
            .into_iter()
            .all(|token| {
                let Some(tail) = remaining
                    .trim_start_matches([' ', '\t', '\r', '\n'])
                    .strip_prefix(token)
                else {
                    return false;
                };
                remaining = tail;
                true
            });
        if matched && remaining.trim_matches([' ', '\t', '\r', '\n']).is_empty() {
            return Some(value);
        }
    }
    None
}

pub(crate) fn number_function_call(expression: &str) -> Option<&str> {
    let argument = expression
        .trim()
        .strip_prefix("number")?
        .trim_start_matches([' ', '\t', '\r', '\n'])
        .strip_prefix('(')?
        .strip_suffix(')')?
        .trim();
    Some(argument)
}

pub(crate) fn evaluate_number_lexical(lexical: &str) -> Result<String, ConstantNumericFailure> {
    // Numeric conversion consumes XML S, not Unicode whitespace. Keep token
    // parsing and the existing edition/capability decisions unchanged.
    let lexical = lexical.trim_matches([' ', '\t', '\r', '\n']);
    if is_admitted_decimal_lexical(lexical) {
        // A valid decimal spelling still denotes a double after number().
        // Preserve the existing finite capability boundary: overflow is
        // unsupported, never an invalid-string NaN or unrounded decimal.
        return canonical_finite_double(lexical).ok_or(ConstantNumericFailure::Unsupported);
    }
    let numeric_extension = lexical
        .bytes()
        .all(|byte| byte.is_ascii_digit() || matches!(byte, b'+' | b'-' | b'.' | b'e' | b'E'))
        && (lexical.contains(['e', 'E']) || lexical.starts_with('.') || lexical.ends_with('.'));
    if numeric_extension
        || matches!(
            lexical,
            "NaN" | "INF" | "+INF" | "-INF" | "Infinity" | "+Infinity" | "-Infinity"
        )
    {
        Err(ConstantNumericFailure::Unsupported)
    } else {
        Ok("NaN".to_owned())
    }
}

pub(super) fn canonical_finite_decimal(lexical: &str) -> Option<String> {
    if !is_admitted_decimal_lexical(lexical) {
        return None;
    }
    let (negative, unsigned) = lexical
        .strip_prefix('-')
        .map_or((false, lexical), |value| (true, value));
    let unsigned = unsigned.strip_prefix('+').unwrap_or(unsigned);
    let (integer, fraction) = unsigned
        .split_once('.')
        .map_or((unsigned, ""), |parts| parts);
    let integer = integer.trim_start_matches('0');
    let integer = if integer.is_empty() { "0" } else { integer };
    let fraction = fraction.trim_end_matches('0');
    let is_zero = integer == "0" && fraction.is_empty();
    let sign = if negative && !is_zero { "-" } else { "" };
    if fraction.is_empty() {
        Some(format!("{sign}{integer}"))
    } else {
        Some(format!("{sign}{integer}.{fraction}"))
    }
}

fn contains_binary_arithmetic_operator(expression: &str) -> Option<()> {
    let first = expression
        .char_indices()
        .find_map(|(index, character)| (!character.is_ascii_whitespace()).then_some(index))?;
    expression
        .char_indices()
        .any(|(index, character)| {
            matches!(character, '+' | '*') || (character == '-' && index > first)
        })
        .then_some(())
        .or_else(|| {
            expression
                .split_ascii_whitespace()
                .any(|token| matches!(token, "div" | "mod"))
                .then_some(())
        })
}

pub(crate) fn integral_function_call(expression: &str) -> Option<(IntegralFunction, &str)> {
    let expression = expression.trim();
    for (name, function) in [
        ("floor", IntegralFunction::Floor),
        ("ceiling", IntegralFunction::Ceiling),
        ("round", IntegralFunction::Round),
    ] {
        let Some(remainder) = expression.strip_prefix(name) else {
            continue;
        };
        let remainder = remainder.trim_start_matches([' ', '\t', '\r', '\n']);
        let argument = remainder.strip_prefix('(')?.strip_suffix(')')?.trim();
        if !argument.is_empty() {
            return Some((function, argument));
        }
    }
    None
}

pub(crate) fn evaluate_integral_lexical(
    function: IntegralFunction,
    lexical: &str,
) -> Result<String, ConstantNumericFailure> {
    let lexical = lexical.trim();
    if !is_admitted_decimal_lexical(lexical) {
        return Err(
            if lexical.contains(['e', 'E'])
                || matches!(lexical, "NaN" | "INF" | "+INF" | "-INF")
                || lexical.starts_with('.')
                || lexical.ends_with('.')
            {
                ConstantNumericFailure::Unsupported
            } else {
                ConstantNumericFailure::Invalid
            },
        );
    }
    let value = evaluate(lexical)?;
    let value = match function {
        IntegralFunction::Floor => value.floor(),
        IntegralFunction::Ceiling => value.ceiling()?,
        IntegralFunction::Round => value.round()?,
    };
    Ok(value.numerator.to_string())
}

fn is_admitted_decimal_lexical(lexical: &str) -> bool {
    let unsigned = lexical.strip_prefix(['+', '-']).unwrap_or(lexical);
    let mut parts = unsigned.split('.');
    let Some(integer) = parts.next() else {
        return false;
    };
    let fraction = parts.next();
    parts.next().is_none()
        && !integer.is_empty()
        && integer.bytes().all(|byte| byte.is_ascii_digit())
        && fraction.is_none_or(|fraction| {
            !fraction.is_empty() && fraction.bytes().all(|byte| byte.is_ascii_digit())
        })
}

pub(crate) fn fold_integral_equality(expression: &str) -> Option<bool> {
    let (left, right) = expression.split_once('=')?;
    if right.contains('=')
        || left.trim_end().ends_with('!')
        || !contains_integral_function(expression)
    {
        return None;
    }
    compare(left.trim(), right.trim())
        .ok()
        .map(std::cmp::Ordering::is_eq)
}

fn contains_integral_function(expression: &str) -> bool {
    ["floor", "ceiling", "round"].iter().any(|name| {
        expression.match_indices(name).any(|(index, _)| {
            let before_is_name =
                index > 0 && expression.as_bytes()[index - 1].is_ascii_alphanumeric();
            let remainder = &expression[index + name.len()..];
            !before_is_name
                && remainder
                    .trim_start_matches([' ', '\t', '\r', '\n'])
                    .starts_with('(')
        })
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rational {
    numerator: i128,
    denominator: i128,
}

impl Rational {
    const fn integer(value: i128) -> Self {
        Self {
            numerator: value,
            denominator: 1,
        }
    }

    fn add(self, right: Self) -> Result<Self, ConstantNumericFailure> {
        let numerator = self
            .numerator
            .checked_mul(right.denominator)
            .and_then(|left| {
                right
                    .numerator
                    .checked_mul(self.denominator)
                    .and_then(|right| left.checked_add(right))
            })
            .ok_or(ConstantNumericFailure::Invalid)?;
        let denominator = self
            .denominator
            .checked_mul(right.denominator)
            .ok_or(ConstantNumericFailure::Invalid)?;
        Ok(Self {
            numerator,
            denominator,
        })
    }

    fn subtract(self, right: Self) -> Result<Self, ConstantNumericFailure> {
        self.add(Self {
            numerator: right
                .numerator
                .checked_neg()
                .ok_or(ConstantNumericFailure::Invalid)?,
            denominator: right.denominator,
        })
    }

    fn multiply(self, right: Self) -> Result<Self, ConstantNumericFailure> {
        Ok(Self {
            numerator: self
                .numerator
                .checked_mul(right.numerator)
                .ok_or(ConstantNumericFailure::Invalid)?,
            denominator: self
                .denominator
                .checked_mul(right.denominator)
                .ok_or(ConstantNumericFailure::Invalid)?,
        })
    }

    fn divide(self, right: Self) -> Result<Self, ConstantNumericFailure> {
        if right.numerator == 0 {
            return Err(ConstantNumericFailure::Invalid);
        }
        let mut numerator = self
            .numerator
            .checked_mul(right.denominator)
            .ok_or(ConstantNumericFailure::Invalid)?;
        let mut denominator = self
            .denominator
            .checked_mul(right.numerator)
            .ok_or(ConstantNumericFailure::Invalid)?;
        if denominator < 0 {
            numerator = numerator
                .checked_neg()
                .ok_or(ConstantNumericFailure::Invalid)?;
            denominator = denominator
                .checked_neg()
                .ok_or(ConstantNumericFailure::Invalid)?;
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    fn modulo(self, right: Self) -> Result<Self, ConstantNumericFailure> {
        if self.denominator != 1 || right.denominator != 1 || right.numerator == 0 {
            return Err(ConstantNumericFailure::Unsupported);
        }
        Ok(Self::integer(self.numerator % right.numerator))
    }

    fn round(self) -> Result<Self, ConstantNumericFailure> {
        let doubled = self
            .numerator
            .checked_mul(2)
            .and_then(|value| value.checked_add(self.denominator))
            .ok_or(ConstantNumericFailure::Invalid)?;
        let divisor = self
            .denominator
            .checked_mul(2)
            .ok_or(ConstantNumericFailure::Invalid)?;
        Ok(Self::integer(doubled.div_euclid(divisor)))
    }

    fn floor(self) -> Self {
        Self::integer(self.numerator.div_euclid(self.denominator))
    }

    fn ceiling(self) -> Result<Self, ConstantNumericFailure> {
        let floor = self.numerator.div_euclid(self.denominator);
        let value = if self.numerator.rem_euclid(self.denominator) == 0 {
            floor
        } else {
            floor
                .checked_add(1)
                .ok_or(ConstantNumericFailure::Invalid)?
        };
        Ok(Self::integer(value))
    }
}

fn evaluate(expression: &str) -> Result<Rational, ConstantNumericFailure> {
    evaluate_arithmetic(expression, false).map(|value| value.exact)
}

fn evaluate_arithmetic(
    expression: &str,
    xslt10_string_numbers: bool,
) -> Result<ArithmeticValue, ConstantNumericFailure> {
    let mut parser = Parser {
        input: expression.as_bytes(),
        offset: 0,
        xslt10_string_numbers,
    };
    let value = parser.additive()?;
    parser.whitespace();
    if parser.offset == parser.input.len() {
        Ok(value)
    } else {
        Err(ConstantNumericFailure::Unsupported)
    }
}

struct Parser<'a> {
    input: &'a [u8],
    offset: usize,
    xslt10_string_numbers: bool,
}

impl Parser<'_> {
    fn additive(&mut self) -> Result<ArithmeticValue, ConstantNumericFailure> {
        let mut value = self.multiplicative()?;
        loop {
            self.whitespace();
            if self.consume(b'+') {
                value = value.add(self.multiplicative()?)?;
            } else if self.consume(b'-') {
                value = value.subtract(self.multiplicative()?)?;
            } else {
                return Ok(value);
            }
        }
    }

    fn multiplicative(&mut self) -> Result<ArithmeticValue, ConstantNumericFailure> {
        let mut value = self.primary()?;
        loop {
            self.whitespace();
            if self.consume(b'*') {
                value = value.multiply(self.primary()?)?;
            } else if self.consume_keyword(b"div") {
                value = value.divide(self.primary()?)?;
            } else if self.consume_keyword(b"mod") {
                value = value.modulo(self.primary()?)?;
            } else {
                return Ok(value);
            }
        }
    }

    fn primary(&mut self) -> Result<ArithmeticValue, ConstantNumericFailure> {
        self.whitespace();
        if self.consume(b'+') {
            return self.primary();
        }
        if self.consume(b'-') {
            let value = self.primary()?;
            return value.negate();
        }
        if self.consume_keyword(b"floor") {
            self.whitespace();
            if !self.consume(b'(') {
                return Err(ConstantNumericFailure::Invalid);
            }
            let value = self.additive()?;
            self.whitespace();
            if !self.consume(b')') {
                return Err(ConstantNumericFailure::Invalid);
            }
            return Ok(value.floor());
        }
        if self.consume_keyword(b"ceiling") {
            self.whitespace();
            if !self.consume(b'(') {
                return Err(ConstantNumericFailure::Invalid);
            }
            let value = self.additive()?;
            self.whitespace();
            if !self.consume(b')') {
                return Err(ConstantNumericFailure::Invalid);
            }
            return value.ceiling();
        }
        if self.consume_keyword(b"round") {
            self.whitespace();
            if !self.consume(b'(') {
                return Err(ConstantNumericFailure::Invalid);
            }
            let value = self.additive()?;
            self.whitespace();
            if !self.consume(b')') {
                return Err(ConstantNumericFailure::Invalid);
            }
            return value.round();
        }
        if let Some(value) = self.xslt10_number_function() {
            return value;
        }
        if let Some(value) = self.parenthesized() {
            return value;
        }
        if let Some(value) = self.xslt10_string_number() {
            return value;
        }
        self.numeric_literal()
    }

    fn numeric_literal(&mut self) -> Result<ArithmeticValue, ConstantNumericFailure> {
        let integer_start = self.offset;
        while self.input.get(self.offset).is_some_and(u8::is_ascii_digit) {
            self.offset += 1;
        }
        if self.offset == integer_start {
            return Err(ConstantNumericFailure::Unsupported);
        }
        let integer = std::str::from_utf8(&self.input[integer_start..self.offset])
            .expect("ASCII digits are valid UTF-8")
            .parse()
            .map_err(|_| ConstantNumericFailure::Invalid)?;
        if !self.consume(b'.') {
            let lexical = std::str::from_utf8(&self.input[integer_start..self.offset])
                .expect("ASCII numeric literal");
            return Ok(ArithmeticValue::literal(
                lexical,
                Rational::integer(integer),
            ));
        }
        let fraction_start = self.offset;
        while self.input.get(self.offset).is_some_and(u8::is_ascii_digit) {
            self.offset += 1;
        }
        if self.offset == fraction_start {
            return Err(ConstantNumericFailure::Invalid);
        }
        let fraction: i128 = std::str::from_utf8(&self.input[fraction_start..self.offset])
            .expect("ASCII digits are valid UTF-8")
            .parse()
            .map_err(|_| ConstantNumericFailure::Invalid)?;
        let fraction_digits = u32::try_from(self.offset - fraction_start)
            .map_err(|_| ConstantNumericFailure::Invalid)?;
        let denominator = 10_i128
            .checked_pow(fraction_digits)
            .ok_or(ConstantNumericFailure::Invalid)?;
        let numerator = integer
            .checked_mul(denominator)
            .and_then(|value| value.checked_add(fraction))
            .ok_or(ConstantNumericFailure::Invalid)?;
        let lexical = std::str::from_utf8(&self.input[integer_start..self.offset])
            .expect("ASCII numeric literal");
        Ok(ArithmeticValue::literal(
            lexical,
            Rational {
                numerator,
                denominator,
            },
        ))
    }

    fn xslt10_number_function(
        &mut self,
    ) -> Option<Result<ArithmeticValue, ConstantNumericFailure>> {
        if !self.xslt10_string_numbers || !self.consume_keyword(b"number") {
            return None;
        }
        Some((|| {
            self.whitespace();
            if !self.consume(b'(') {
                return Err(ConstantNumericFailure::Invalid);
            }
            let value = self.additive()?;
            self.whitespace();
            if !self.consume(b')') {
                return Err(ConstantNumericFailure::Invalid);
            }
            Ok(value)
        })())
    }

    fn parenthesized(&mut self) -> Option<Result<ArithmeticValue, ConstantNumericFailure>> {
        if !self.consume(b'(') {
            return None;
        }
        Some((|| {
            let value = self.additive()?;
            self.whitespace();
            if !self.consume(b')') {
                return Err(ConstantNumericFailure::Invalid);
            }
            Ok(value)
        })())
    }

    fn xslt10_string_number(&mut self) -> Option<Result<ArithmeticValue, ConstantNumericFailure>> {
        if !self.xslt10_string_numbers
            || !self
                .input
                .get(self.offset)
                .is_some_and(|byte| matches!(byte, b'\'' | b'"'))
        {
            return None;
        }
        Some((|| {
            let quote = self.input[self.offset];
            self.offset += 1;
            let start = self.offset;
            while self
                .input
                .get(self.offset)
                .is_some_and(|byte| *byte != quote)
            {
                self.offset += 1;
            }
            if !self.consume(quote) {
                return Err(ConstantNumericFailure::Invalid);
            }
            let lexical = std::str::from_utf8(&self.input[start..self.offset - 1])
                .expect("an XPath numeric string literal is valid UTF-8");
            evaluate(lexical.trim()).map(|exact| ArithmeticValue::string(lexical, exact))
        })())
    }

    fn whitespace(&mut self) {
        while self
            .input
            .get(self.offset)
            .is_some_and(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
        {
            self.offset += 1;
        }
    }

    fn consume(&mut self, expected: u8) -> bool {
        if self.input.get(self.offset) == Some(&expected) {
            self.offset += 1;
            true
        } else {
            false
        }
    }

    fn consume_keyword(&mut self, expected: &[u8]) -> bool {
        if self.input[self.offset..].starts_with(expected) {
            self.offset += expected.len();
            true
        } else {
            false
        }
    }
}

fn rational_to_decimal(value: Rational) -> Option<String> {
    let divisor = greatest_common_divisor(
        value.numerator.unsigned_abs(),
        u128::try_from(value.denominator).ok()?,
    );
    let numerator = value.numerator / i128::try_from(divisor).ok()?;
    let mut denominator = value.denominator / i128::try_from(divisor).ok()?;
    let mut twos = 0_u32;
    let mut fives = 0_u32;
    while denominator % 2 == 0 {
        denominator /= 2;
        twos += 1;
    }
    while denominator % 5 == 0 {
        denominator /= 5;
        fives += 1;
    }
    if denominator != 1 {
        return None;
    }
    let scale = twos.max(fives);
    let numerator = numerator
        .checked_mul(2_i128.checked_pow(scale - twos)?)?
        .checked_mul(5_i128.checked_pow(scale - fives)?)?;
    if scale == 0 {
        return Some(numerator.to_string());
    }
    let negative = numerator < 0;
    let digits = numerator.unsigned_abs().to_string();
    let scale = usize::try_from(scale).ok()?;
    let padded = if digits.len() <= scale {
        format!("{}{}", "0".repeat(scale + 1 - digits.len()), digits)
    } else {
        digits
    };
    let split = padded.len() - scale;
    let fraction = padded[split..].trim_end_matches('0');
    let sign = if negative { "-" } else { "" };
    if fraction.is_empty() {
        Some(format!("{sign}{}", &padded[..split]))
    } else {
        Some(format!("{sign}{}.{fraction}", &padded[..split]))
    }
}

const fn greatest_common_divisor(mut left: u128, mut right: u128) -> u128 {
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use super::{
        ConstantNumericFailure, IntegralFunction, Xslt10NonFiniteValue, compare,
        evaluate_integral_lexical, evaluate_number_lexical, fold_boolean_number_equality,
        fold_exact_integral_arithmetic, fold_integral_equality, fold_integral_function,
        fold_number_conversion, fold_xslt10_finite_arithmetic, fold_xslt10_finite_comparison,
        fold_xslt10_nan_composition, fold_xslt10_nested_string_number_equality,
        fold_xslt10_non_finite_comparison, fold_xslt10_non_finite_division,
        fold_xslt10_numeric_literal, fold_xslt10_static_string_number, integral_function_call,
        number_function_call,
    };

    #[test]
    fn number_conversion_legacy_string_rules_are_explicit() {
        for input in ["+1", "1e0", "INF", "NaN", "Infinity", "1x", "", "\u{a0}1"] {
            assert_eq!(
                super::fold_number_conversion_with_string_rules(
                    &format!("number('{input}')"),
                    true
                ),
                Some("NaN".to_owned())
            );
        }
        assert_eq!(
            super::fold_number_conversion_with_string_rules("number('+1')", false),
            Some("1".to_owned())
        );
        for input in ["1", "-1", " 1 ", "9007199254740993", "0.100000000000000005"] {
            let expression = format!("number('{input}')");
            assert_eq!(
                super::fold_number_conversion_with_string_rules(&expression, true),
                fold_number_conversion(&expression)
            );
        }
        // Valid but not yet admitted lexical extensions stay unsupported.
        for input in [".1", "1."] {
            assert_eq!(
                super::fold_number_conversion_with_string_rules(
                    &format!("number('{input}')"),
                    true
                ),
                None
            );
        }
    }

    #[test]
    fn number_conversion_rounds_double_precision_and_preserves_range_boundary() {
        for (input, expected) in [
            ("9007199254740991", "9007199254740991"),
            ("9007199254740992", "9007199254740992"),
            ("9007199254740993", "9007199254740992"),
            ("9007199254740995", "9007199254740996"),
            ("-9007199254740993", "-9007199254740992"),
            ("0.100000000000000005", "0.1"),
            ("-0.000", "0"),
            ("+1", "1"),
        ] {
            assert_eq!(evaluate_number_lexical(input), Ok(expected.to_owned()));
            for expression in [format!("number('{input}')"), format!("number({input})")] {
                assert_eq!(
                    fold_number_conversion(&expression),
                    Some(expected.to_owned())
                );
            }
        }
        let overflow = "9".repeat(400);
        assert_eq!(
            evaluate_number_lexical(&overflow),
            Err(ConstantNumericFailure::Unsupported)
        );
        assert_eq!(
            fold_number_conversion(&format!("number('{overflow}')")),
            None
        );
        let underflow = format!("-0.{}1", "0".repeat(400));
        assert_eq!(evaluate_number_lexical(&underflow), Ok("0".to_owned()));
        assert_eq!(evaluate_number_lexical("1x"), Ok("NaN".to_owned()));
    }

    #[test]
    fn compares_checked_exact_rational_constants() {
        assert_eq!(
            compare("(((((2*10)-4)+9) div 5) div 2)", "2"),
            Ok(Ordering::Greater)
        );
        assert_eq!(compare("9 mod 3", "0"), Ok(Ordering::Equal));
        assert_eq!(compare("5 mod -2", "1"), Ok(Ordering::Equal));
        assert_eq!(compare("-5 mod 2", "-1"), Ok(Ordering::Equal));
        assert_eq!(compare("-5 mod -2", "-1"), Ok(Ordering::Equal));
    }

    #[test]
    fn rounds_admitted_nonnegative_exact_decimals() {
        assert_eq!(compare("round(3.7)", "4"), Ok(Ordering::Equal));
        assert_eq!(compare("round(3.5)", "4"), Ok(Ordering::Equal));
        assert_eq!(compare("round(3.4)", "3"), Ok(Ordering::Equal));
    }

    #[test]
    fn folds_exact_integral_functions_with_xpath_rounding_direction() {
        assert_eq!(fold_integral_function("floor(3.7)"), Some("3".to_owned()));
        assert_eq!(fold_integral_function("floor(-1.5)"), Some("-2".to_owned()));
        assert_eq!(fold_integral_function("ceiling(3.1)"), Some("4".to_owned()));
        assert_eq!(
            fold_integral_function("ceiling(-1.5)"),
            Some("-1".to_owned())
        );
        assert_eq!(fold_integral_function("round(2.5)"), Some("3".to_owned()));
        assert_eq!(fold_integral_function("round(-2.5)"), Some("-2".to_owned()));
        assert_eq!(fold_integral_function("floor(source)"), None);
        assert_eq!(fold_integral_function("not-floor(1.5)"), None);
        assert_eq!(fold_integral_equality("floor(1.9) = 1"), Some(true));
        assert_eq!(fold_integral_equality("round(-1.5) = -1"), Some(true));
        assert_eq!(fold_integral_equality("ceiling(1.1) = 1"), Some(false));
        assert_eq!(fold_integral_equality("floor(1.9) != 1"), None);
        assert_eq!(
            integral_function_call("floor(source)"),
            Some((IntegralFunction::Floor, "source"))
        );
        assert_eq!(
            evaluate_integral_lexical(IntegralFunction::Round, " -2.5 "),
            Ok("-2".to_owned())
        );
        assert_eq!(
            evaluate_integral_lexical(IntegralFunction::Floor, "1+2"),
            Err(ConstantNumericFailure::Invalid)
        );
        assert_eq!(
            evaluate_integral_lexical(IntegralFunction::Floor, "1e2"),
            Err(ConstantNumericFailure::Unsupported)
        );
    }

    #[test]
    fn compares_integral_functions_and_rejects_invalid_division() {
        assert_eq!(compare("ceiling(3.7)", "3"), Ok(Ordering::Greater));
        assert_eq!(compare("floor(-1.5)", "-2"), Ok(Ordering::Equal));
        assert_eq!(compare("round(-1.5)", "-1"), Ok(Ordering::Equal));
        assert_eq!(
            compare("1 div 0", "0"),
            Err(ConstantNumericFailure::Invalid)
        );
    }

    #[test]
    fn folds_only_exact_integral_binary_arithmetic() {
        assert_eq!(fold_exact_integral_arithmetic("2*3"), Some("6".to_owned()));
        assert_eq!(
            fold_exact_integral_arithmetic("3 + 6"),
            Some("9".to_owned())
        );
        assert_eq!(
            fold_exact_integral_arithmetic("6 div 2"),
            Some("3".to_owned())
        );
        assert_eq!(
            fold_exact_integral_arithmetic("5 mod 2"),
            Some("1".to_owned())
        );
        assert_eq!(fold_exact_integral_arithmetic("1 div 2"), None);
        assert_eq!(fold_exact_integral_arithmetic("7"), None);
        assert_eq!(fold_exact_integral_arithmetic("1 div 0"), None);
    }

    #[test]
    fn folds_admitted_number_conversions_and_nan_results() {
        assert_eq!(fold_number_conversion("number(2)"), Some("2".to_owned()));
        assert_eq!(
            fold_number_conversion("number( '003.500' )"),
            Some("3.5".to_owned())
        );
        assert_eq!(fold_number_conversion("number(-0)"), Some("0".to_owned()));
        assert_eq!(
            fold_number_conversion("number('abc')"),
            Some("NaN".to_owned())
        );
        assert_eq!(fold_number_conversion("number('NaN')"), None);
        assert_eq!(fold_number_conversion("number(source)"), None);
        assert_eq!(fold_number_conversion("number(1 div 2)"), None);
        assert_eq!(fold_number_conversion("not-number(2)"), None);
        assert_eq!(number_function_call("number(source)"), Some("source"));
        assert_eq!(number_function_call("number()"), Some(""));
        assert_eq!(evaluate_number_lexical(" 001.2500 "), Ok("1.25".to_owned()));
        assert_eq!(evaluate_number_lexical("abc"), Ok("NaN".to_owned()));
    }

    #[test]
    fn number_conversion_preserves_non_xml_whitespace_as_invalid_numeric_content() {
        for lexical in [
            "\u{a0}1\u{a0}",
            "\u{2003}1",
            "1\u{85}",
            "\u{1680}1",
            "1\u{202f}",
        ] {
            assert_eq!(
                evaluate_number_lexical(lexical),
                Ok("NaN".to_owned()),
                "{lexical:?}"
            );
            assert_eq!(
                fold_number_conversion(&format!("number('{lexical}')")),
                Some("NaN".to_owned())
            );
        }
        for (lexical, expected) in [
            ("\t\n001.25\r ", "1.25"),
            ("", "NaN"),
            (" \t\r\n", "NaN"),
            ("abc", "NaN"),
            ("-0", "0"),
        ] {
            assert_eq!(evaluate_number_lexical(lexical), Ok(expected.to_owned()));
        }
        // This whitespace repair does not broaden the existing numeric profile.
        assert_eq!(fold_number_conversion("number('1e0')"), None);
        assert_eq!(fold_number_conversion("number(2)"), Some("2".to_owned()));
    }

    #[test]
    fn folds_xpath10_number_over_static_string_conversion_equality() {
        assert_eq!(
            fold_xslt10_nested_string_number_equality("number(string(1.0)) = 1"),
            Some(true)
        );
        assert_eq!(
            fold_xslt10_nested_string_number_equality("2 = number(string(1.0))"),
            Some(false)
        );
        assert_eq!(
            fold_xslt10_nested_string_number_equality("number(string(path)) = 1"),
            None
        );
        assert_eq!(
            fold_xslt10_nested_string_number_equality(
                "string(number(0.047025229999999994)) = string(number(0.04702523))"
            ),
            Some(false)
        );
        assert_eq!(
            fold_xslt10_nested_string_number_equality(
                "string(number(1.00000000000000001)) = string(number(1))"
            ),
            Some(true)
        );
        assert_eq!(
            fold_xslt10_static_string_number("string(number(0.047025229999999994))"),
            Some("0.047025229999999994".to_owned())
        );
    }

    #[test]
    fn folds_xpath10_literal_division_by_zero_without_changing_exact_arithmetic() {
        for (expression, expected) in [
            ("1 div 0", Xslt10NonFiniteValue::Lexical("Infinity")),
            ("1 div -0", Xslt10NonFiniteValue::Lexical("-Infinity")),
            ("-1 div +0", Xslt10NonFiniteValue::Lexical("-Infinity")),
            ("-1 div -0", Xslt10NonFiniteValue::Lexical("Infinity")),
            ("-0 div 0", Xslt10NonFiniteValue::Lexical("NaN")),
            ("boolean(1 div 0)", Xslt10NonFiniteValue::Boolean(true)),
            ("boolean(0 div 0)", Xslt10NonFiniteValue::Boolean(false)),
        ] {
            assert_eq!(fold_xslt10_non_finite_division(expression), Some(expected));
        }
        for expression in [
            "1 div 2",
            "1div0",
            "value div 0",
            "1 div 0 div 0",
            "boolean()",
        ] {
            assert_eq!(fold_xslt10_non_finite_division(expression), None);
        }
        assert_eq!(fold_exact_integral_arithmetic("1 div 0"), None);
    }

    #[test]
    fn folds_xpath10_non_finite_constant_comparisons() {
        for (expression, expected) in [
            ("1 div -0 = 2 div -0", true),
            ("1 div -0 = 1 div 0", false),
            ("0 div 0 >= 0", false),
            ("0 div 0 < 0", false),
            ("0 div 0 != 0", true),
            ("1 div 0 > 999", true),
            ("-1 div 0 <= -999", true),
        ] {
            assert_eq!(
                fold_xslt10_non_finite_comparison(expression),
                Some(expected)
            );
        }
        for expression in ["1 = 1", "source = 1 div 0", "1 div 0"] {
            assert_eq!(fold_xslt10_non_finite_comparison(expression), None);
        }
    }

    #[test]
    fn folds_xpath10_finite_constant_arithmetic_to_decimal_lexicals() {
        for (expression, expected) in [
            ("7 div 4", "1.75"),
            ("4 div 10000", "0.0004"),
            ("0.109375 * 16", "1.75"),
            ("' 6 ' div 2", "3"),
            ("number(7 div 4)", "1.75"),
        ] {
            assert_eq!(
                fold_xslt10_finite_arithmetic(expression).as_deref(),
                Some(expected)
            );
        }
        for expression in ["1 div 3", "7", "source div 2", "'bad' div 2"] {
            assert_eq!(fold_xslt10_finite_arithmetic(expression), None);
        }
    }

    #[test]
    fn folds_xpath10_numeric_literals_through_double_string_conversion() {
        for (expression, expected) in [
            ("-1", "-1"),
            ("-.1", "-0.1"),
            ("-123456789012345678", "-123456789012345680"),
        ] {
            assert_eq!(
                fold_xslt10_numeric_literal(expression).as_deref(),
                Some(expected)
            );
        }
        assert_eq!(fold_xslt10_numeric_literal("name"), None);
    }

    #[test]
    fn folds_xpath10_finite_constant_comparisons() {
        for (expression, expected) in [
            ("number(1.75) = (7 div 4)", true),
            ("number(1.75) = (0.109375 * 16)", true),
            ("number(0.0004) = (4 div 10000)", true),
            ("' 6 ' div 2 > 2", true),
            ("7 div 4 != 1.75", false),
        ] {
            assert_eq!(fold_xslt10_finite_comparison(expression), Some(expected));
        }
        assert_eq!(fold_xslt10_finite_comparison("source = 1"), None);
    }

    #[test]
    fn legacy_literal_comparisons_use_double_precision_for_all_operators() {
        for (left, right, ordering) in [
            (
                "9007199254740993",
                "9007199254740992",
                std::cmp::Ordering::Equal,
            ),
            ("1.00000000000000001", "1", std::cmp::Ordering::Equal),
            ("1.0000000000000002", "1", std::cmp::Ordering::Greater),
            ("0.9999999999999999", "1", std::cmp::Ordering::Less),
            ("-0", "0", std::cmp::Ordering::Equal),
            (
                "-9007199254740993",
                "-9007199254740992",
                std::cmp::Ordering::Equal,
            ),
        ] {
            for (operator, expected) in [
                ("=", ordering.is_eq()),
                ("!=", !ordering.is_eq()),
                ("<", ordering.is_lt()),
                ("<=", !ordering.is_gt()),
                (">", ordering.is_gt()),
                (">=", !ordering.is_lt()),
            ] {
                let expression = format!("{left} {operator} {right}");
                assert_eq!(
                    fold_xslt10_finite_comparison(&expression),
                    Some(expected),
                    "{expression}"
                );
            }
        }
        // The modern exact-rational owner is not changed by the legacy repair.
        assert_eq!(
            compare("9007199254740993", "9007199254740992"),
            Ok(std::cmp::Ordering::Greater)
        );
        assert_eq!(
            compare("1.00000000000000001", "1"),
            Ok(std::cmp::Ordering::Greater)
        );
    }

    #[test]
    fn equality_preserves_string_types_without_changing_numeric_conversion() {
        for (expression, expected) in [
            ("'0'='00'", false),
            ("'0'!='00'", true),
            ("'1'=' 1 '", false),
            ("'x'='x'", true),
            ("('0') = ('00')", false),
            ("'0'='0'", true),
            ("'01'=1", true),
            ("'01'<=1", true),
            ("'02'>'01'", true),
            ("('01' + 0)=1", true),
        ] {
            assert_eq!(
                fold_xslt10_finite_comparison(expression),
                Some(expected),
                "{expression}"
            );
        }
    }

    #[test]
    fn folds_xpath10_nan_composition_without_general_expression_admission() {
        for expression in [
            "2 + number('xxx')",
            "2 - number('xxx')",
            "2 * -number('xxx')",
            "2 div number('xxx')",
            "2 mod number('xxx')",
            "(2 + number('xxx'))",
            "floor(number('xxx'))",
            "ceiling(number('xxx'))",
            "round(number('xxx'))",
        ] {
            assert_eq!(
                fold_xslt10_nan_composition(expression),
                Some(Xslt10NonFiniteValue::Lexical("NaN"))
            );
        }
        for expression in ["number('xxx')=number('xxx')", "number('xxx')=0"] {
            assert_eq!(
                fold_xslt10_nan_composition(expression),
                Some(Xslt10NonFiniteValue::Boolean(false))
            );
        }
        for expression in [
            "2 + 3",
            "number('2')=2",
            "floor(2.5)",
            "number(source)=0",
            "2 * -source",
        ] {
            assert_eq!(fold_xslt10_nan_composition(expression), None);
        }
    }

    #[test]
    fn folds_exact_boolean_number_equalities() {
        assert_eq!(
            fold_boolean_number_equality("number(true()) = 1"),
            Some(true)
        );
        assert_eq!(
            fold_boolean_number_equality("0=number(false())"),
            Some(true)
        );
        assert_eq!(
            fold_boolean_number_equality("number(true())=0"),
            Some(false)
        );
        assert_eq!(fold_boolean_number_equality("number(source)=1"), None);
        assert_eq!(fold_boolean_number_equality("number(true())!=1"), None);
    }
}

#[cfg(test)]
mod finite_literal_consolidation_tests {
    use super::*;

    #[test]
    fn c2_preserves_finite_literal_admission_and_canonical_text() {
        let mut expressions: Vec<String> = [
            "",
            ".",
            "-",
            "-.",
            "+1",
            "1e0",
            "NaN",
            "INF",
            "0",
            "-0",
            ".5",
            "-.5",
            "1.",
            "1.25",
            " 2.5 ",
            "1+2",
            "number(2)",
            "9007199254740993",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        for size in [1, 32, 309, 4096, 4097] {
            expressions.push("9".repeat(size));
            expressions.push("0".repeat(size));
            expressions.push(format!("0.{}1", "0".repeat(size)));
        }
        for expression in expressions {
            let old = expression.len() <= 4096
                && crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(
                    &expression,
                )
                .is_some_and(f64::is_finite)
                && fold_xslt10_numeric_literal(&expression).is_some();
            let retained = (expression.len() <= 4096)
                .then(|| fold_finite_xpath_literal(&expression))
                .flatten();
            assert_eq!(retained.is_some(), old, "length {}", expression.len());
            if old {
                assert_eq!(retained, fold_xslt10_numeric_literal(&expression));
            }
        }
    }
}
