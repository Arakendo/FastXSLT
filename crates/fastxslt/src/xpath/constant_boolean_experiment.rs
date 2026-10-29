//! Private source-free `XPath` boolean-expression slice.

use crate::execution_control_experiment::{ControlFailure, InvocationControl, WorkDomain};

use super::deep_equal_atomic::{
    EffectiveBooleanValueFailure, parse_effective_boolean_value, parse_sequence,
    split_top_level_once,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum BooleanExpression {
    Constant(bool),
    Not(Box<Self>),
    And(Box<Self>, Box<Self>),
    Or(Box<Self>, Box<Self>),
    Compare {
        left: Box<Self>,
        operator: BooleanComparison,
        right: Box<Self>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BooleanComparison {
    Equal,
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BooleanParseFailure {
    InvalidArity,
    InvalidEffectiveBooleanValue,
    Unsupported,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BooleanEvaluationFailure {
    Control(ControlFailure),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ScalarExpression {
    Boolean(BooleanExpression),
    BooleanString(BooleanExpression),
    Concat(Box<Self>, Box<Self>),
    Contains(Box<Self>, Box<Self>),
    StringLength(Box<Self>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ScalarValue {
    Boolean(bool),
    String(String),
    Integer(usize),
}

impl ScalarExpression {
    pub(crate) fn known_owned_capacity_bytes(&self) -> usize {
        match self {
            Self::Boolean(boolean) | Self::BooleanString(boolean) => {
                boolean.known_owned_capacity_bytes()
            }
            Self::Concat(left, right) | Self::Contains(left, right) => {
                std::mem::size_of_val(left.as_ref())
                    + left.known_owned_capacity_bytes()
                    + std::mem::size_of_val(right.as_ref())
                    + right.known_owned_capacity_bytes()
            }
            Self::StringLength(value) => {
                std::mem::size_of_val(value.as_ref()) + value.known_owned_capacity_bytes()
            }
        }
    }
}

impl BooleanExpression {
    fn known_owned_capacity_bytes(&self) -> usize {
        match self {
            Self::Constant(_) => 0,
            Self::Not(value) => {
                std::mem::size_of_val(value.as_ref()) + value.known_owned_capacity_bytes()
            }
            Self::And(left, right) | Self::Or(left, right) | Self::Compare { left, right, .. } => {
                std::mem::size_of_val(left.as_ref())
                    + left.known_owned_capacity_bytes()
                    + std::mem::size_of_val(right.as_ref())
                    + right.known_owned_capacity_bytes()
            }
        }
    }
}

pub(crate) fn recognizes_scalar(expression: &str) -> bool {
    ["true(", "false(", "not(", "boolean("]
        .iter()
        .any(|function| expression.contains(function))
        || split_top_level(expression.trim(), " and ").is_some()
        || split_top_level(expression.trim(), " or ").is_some()
}

pub(crate) fn parse_literal_comparison(expression: &str) -> Option<BooleanExpression> {
    let expression = strip_balanced_parentheses(expression.trim());
    for (lexical, operator) in [
        ("<=", BooleanComparison::LessThanOrEqual),
        (">=", BooleanComparison::GreaterThanOrEqual),
        ("!=", BooleanComparison::NotEqual),
        ("=", BooleanComparison::Equal),
        ("<", BooleanComparison::LessThan),
        (">", BooleanComparison::GreaterThan),
    ] {
        let Some((left, right)) = split_top_level(expression, lexical) else {
            continue;
        };
        if let Ok(ordering) = super::constant_numeric_experiment::compare(left, right) {
            let value = match operator {
                BooleanComparison::Equal => ordering.is_eq(),
                BooleanComparison::NotEqual => !ordering.is_eq(),
                BooleanComparison::LessThan => ordering.is_lt(),
                BooleanComparison::LessThanOrEqual => !ordering.is_gt(),
                BooleanComparison::GreaterThan => ordering.is_gt(),
                BooleanComparison::GreaterThanOrEqual => !ordering.is_lt(),
            };
            return Some(BooleanExpression::Constant(value));
        }
        if let (Some(left), Some(right)) = (
            parse_xpath_number_literal(left),
            parse_xpath_number_literal(right),
        ) {
            return Some(BooleanExpression::Constant(compare_numbers(
                left, operator, right,
            )));
        }
        if !matches!(
            operator,
            BooleanComparison::Equal | BooleanComparison::NotEqual
        ) {
            return None;
        }
        if let (Some(left), Some(right)) =
            (parse_boolean_literal(left), parse_boolean_literal(right))
        {
            return Some(BooleanExpression::Constant(match operator {
                BooleanComparison::Equal => left == right,
                BooleanComparison::NotEqual => left != right,
                _ => unreachable!("ordered comparisons returned above"),
            }));
        }
        if let (Some(left), Some(right)) = (parse_string_literal(left), parse_string_literal(right))
        {
            return Some(BooleanExpression::Constant(match operator {
                BooleanComparison::Equal => left == right,
                BooleanComparison::NotEqual => left != right,
                _ => unreachable!("ordered comparisons returned above"),
            }));
        }
        return None;
    }
    None
}

pub(crate) fn fold_exact_short_circuit(expression: &str) -> Option<bool> {
    // Recognize the existing bounded form without joining fragments of names
    // or operators. A skipped operand still has to have valid token boundaries.
    let space = |ch: char| matches!(ch, ' ' | '\t' | '\r' | '\n');
    let expression = expression.trim_matches(space);
    let (rest, value, operator) = if let Some(rest) = expression
        .strip_prefix("fn:false")
        .or_else(|| expression.strip_prefix("false"))
    {
        (rest, false, "and")
    } else {
        (
            expression
                .strip_prefix("fn:true")
                .or_else(|| expression.strip_prefix("true"))?,
            true,
            "or",
        )
    };
    let rest = rest.trim_start_matches(space).strip_prefix('(')?;
    let rest = rest.trim_start_matches(space).strip_prefix(')')?;
    let mut tokens = rest.split(space).filter(|token| !token.is_empty());
    (tokens.next()? == operator
        && tokens.next()? == "1"
        && tokens.next()? == "div"
        && tokens.next()? == "0"
        && tokens.next().is_none())
    .then_some(value)
}

pub(crate) fn fold_xpath10_mixed_equality(expression: &str) -> Option<bool> {
    let expression = strip_balanced_parentheses(expression.trim());
    let (left, right, equal) = if let Some((left, right)) = split_top_level(expression, "!=") {
        (left, right, false)
    } else {
        let (left, right) = split_top_level(expression, "=")?;
        (left, right, true)
    };
    match (parse_boolean_literal(left), parse_boolean_literal(right)) {
        (Some(boolean), None) => {
            let other = xpath10_literal_boolean(right)?;
            return Some((boolean == other) == equal);
        }
        (None, Some(boolean)) => {
            let other = xpath10_literal_boolean(left)?;
            return Some((boolean == other) == equal);
        }
        _ => {}
    }

    let (number, string) = match (
        parse_xpath_number_literal(left),
        parse_string_literal(right),
    ) {
        (Some(number), Some(string)) => (number, string),
        _ => match (
            parse_xpath_number_literal(right),
            parse_string_literal(left),
        ) {
            (Some(number), Some(string)) => (number, string),
            _ => return None,
        },
    };
    let string = parse_xpath10_numeric_string(string).unwrap_or(f64::NAN);
    let comparison = compare_numbers(number, BooleanComparison::Equal, string);
    Some(comparison == equal)
}

pub(crate) fn fold_xpath10_ordered_literal_comparison(expression: &str) -> Option<bool> {
    let expression = strip_balanced_parentheses(expression.trim());
    for (lexical, operator) in [
        ("<=", BooleanComparison::LessThanOrEqual),
        (">=", BooleanComparison::GreaterThanOrEqual),
        ("<", BooleanComparison::LessThan),
        (">", BooleanComparison::GreaterThan),
    ] {
        let Some((left, right)) = split_top_level(expression, lexical) else {
            continue;
        };
        let (left, left_requires_conversion) = xpath10_ordered_literal_operand(left)?;
        let (right, right_requires_conversion) = xpath10_ordered_literal_operand(right)?;
        return (left_requires_conversion || right_requires_conversion)
            .then(|| compare_numbers(left, operator, right));
    }
    None
}

pub(crate) fn fold_xpath10_chained_ordered_literal_comparison(expression: &str) -> Option<bool> {
    let expression = strip_balanced_parentheses(expression.trim());
    let (left, first_operator, remainder) = split_first_ordered_operator(expression)?;
    let (middle, second_operator, right) = split_first_ordered_operator(remainder)?;
    if split_first_ordered_operator(right).is_some() {
        return None;
    }
    let (left, _) = xpath10_ordered_literal_operand(left)?;
    let (middle, _) = xpath10_ordered_literal_operand(middle)?;
    let (right, _) = xpath10_ordered_literal_operand(right)?;
    let first = compare_numbers(left, first_operator, middle);
    Some(compare_numbers(
        if first { 1.0 } else { 0.0 },
        second_operator,
        right,
    ))
}

fn split_first_ordered_operator(expression: &str) -> Option<(&str, BooleanComparison, &str)> {
    let bytes = expression.as_bytes();
    let mut depth = 0usize;
    let mut quote = None;
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'\'' | b'"' if quote == Some(bytes[index]) => quote = None,
            b'\'' | b'"' if quote.is_none() => quote = Some(bytes[index]),
            b'(' if quote.is_none() => depth += 1,
            b')' if quote.is_none() => depth = depth.checked_sub(1)?,
            b'<' | b'>' if quote.is_none() && depth == 0 => {
                let operator_start = index;
                let (operator, width) = match (bytes[index], bytes.get(index + 1)) {
                    (b'<', Some(b'=')) => (BooleanComparison::LessThanOrEqual, 2),
                    (b'>', Some(b'=')) => (BooleanComparison::GreaterThanOrEqual, 2),
                    (b'<', _) => (BooleanComparison::LessThan, 1),
                    (b'>', _) => (BooleanComparison::GreaterThan, 1),
                    _ => unreachable!("matched an ordered comparison byte"),
                };
                let right_start = operator_start + width;
                return Some((
                    expression[..operator_start].trim(),
                    operator,
                    expression[right_start..].trim(),
                ));
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn xpath10_ordered_literal_operand(source: &str) -> Option<(f64, bool)> {
    if let Some(value) = parse_string_literal(source) {
        Some((
            parse_xpath10_numeric_string(value).unwrap_or(f64::NAN),
            true,
        ))
    } else if let Some(value) = parse_boolean_literal(source) {
        Some((if value { 1.0 } else { 0.0 }, true))
    } else {
        parse_xpath_number_literal(source).map(|value| (value, false))
    }
}

fn xpath10_literal_boolean(source: &str) -> Option<bool> {
    if let Some(value) = parse_string_literal(source) {
        Some(!value.is_empty())
    } else {
        let value = parse_xpath_number_literal(source)?;
        Some(value != 0.0 && !value.is_nan())
    }
}

fn compare_numbers(left: f64, operator: BooleanComparison, right: f64) -> bool {
    match operator {
        BooleanComparison::Equal => left.partial_cmp(&right) == Some(std::cmp::Ordering::Equal),
        BooleanComparison::NotEqual => left.partial_cmp(&right) != Some(std::cmp::Ordering::Equal),
        BooleanComparison::LessThan => left < right,
        BooleanComparison::LessThanOrEqual => left <= right,
        BooleanComparison::GreaterThan => left > right,
        BooleanComparison::GreaterThanOrEqual => left >= right,
    }
}

fn parse_boolean_literal(source: &str) -> Option<bool> {
    match source.trim() {
        "true()" | "fn:true()" => Some(true),
        "false()" | "fn:false()" => Some(false),
        _ => None,
    }
}

fn parse_string_literal(source: &str) -> Option<&str> {
    let source = source.trim();
    for quote in ['\'', '"'] {
        if let Some(value) = source
            .strip_prefix(quote)
            .and_then(|value| value.strip_suffix(quote))
            .filter(|value| !value.contains(quote))
        {
            return Some(value);
        }
    }
    None
}

pub(crate) fn parse_xpath_number_literal(source: &str) -> Option<f64> {
    parse_number_lexical(source.trim())
}

// String conversion has XML S whitespace, not Rust's Unicode whitespace.
// Keep it separate from expression-token trimming and Boolean string truth.
pub(crate) fn parse_xpath10_numeric_string(source: &str) -> Option<f64> {
    parse_number_lexical(source.trim_matches([' ', '\t', '\r', '\n']))
}

fn parse_number_lexical(source: &str) -> Option<f64> {
    let unsigned = source.strip_prefix('-').unwrap_or(source);
    if unsigned.is_empty() || unsigned.starts_with('+') {
        return None;
    }
    let mut decimal_points = 0usize;
    let mut digits = 0usize;
    for character in unsigned.chars() {
        match character {
            '0'..='9' => digits += 1,
            '.' if decimal_points == 0 => decimal_points += 1,
            _ => return None,
        }
    }
    (digits > 0).then(|| source.parse().ok()).flatten()
}

pub(crate) fn parse(expression: &str) -> Result<BooleanExpression, BooleanParseFailure> {
    parse_inner(expression.trim())
}

pub(crate) fn parse_scalar(expression: &str) -> Result<ScalarExpression, BooleanParseFailure> {
    let expression = expression.trim();
    if let Some(inner) = function_argument(expression, &["string", "fn:string", "xs:string"]) {
        return parse(inner).map(ScalarExpression::BooleanString);
    }
    if let Ok(boolean) = parse(expression) {
        return Ok(ScalarExpression::Boolean(boolean));
    }
    if let Some(inner) = function_argument(expression, &["fn:concat"]) {
        let (left, right) = split_top_level(inner, ",").ok_or(BooleanParseFailure::Unsupported)?;
        return Ok(ScalarExpression::Concat(
            Box::new(parse_scalar(left)?),
            Box::new(parse_scalar(right)?),
        ));
    }
    if let Some(inner) = function_argument(expression, &["fn:contains"]) {
        let (left, right) = split_top_level(inner, ",").ok_or(BooleanParseFailure::Unsupported)?;
        return Ok(ScalarExpression::Contains(
            Box::new(parse_scalar(left)?),
            Box::new(parse_scalar(right)?),
        ));
    }
    if let Some(inner) = function_argument(expression, &["fn:string-length"]) {
        return Ok(ScalarExpression::StringLength(Box::new(parse_scalar(
            inner,
        )?)));
    }
    parse(expression).map(ScalarExpression::Boolean)
}

fn parse_inner(expression: &str) -> Result<BooleanExpression, BooleanParseFailure> {
    let expression = strip_balanced_parentheses(expression);
    if let Some((left, right)) = split_top_level(expression, " or ") {
        return Ok(BooleanExpression::Or(
            Box::new(parse_inner(left)?),
            Box::new(parse_inner(right)?),
        ));
    }
    if let Some((left, right)) = split_top_level(expression, " and ") {
        return Ok(BooleanExpression::And(
            Box::new(parse_inner(left)?),
            Box::new(parse_inner(right)?),
        ));
    }
    if let Some(comparison) = parse_literal_comparison(expression) {
        return Ok(comparison);
    }
    for (lexical, operator) in [
        (" <= ", BooleanComparison::LessThanOrEqual),
        (" >= ", BooleanComparison::GreaterThanOrEqual),
        (" != ", BooleanComparison::NotEqual),
        (" eq ", BooleanComparison::Equal),
        (" ne ", BooleanComparison::NotEqual),
        (" lt ", BooleanComparison::LessThan),
        (" le ", BooleanComparison::LessThanOrEqual),
        (" gt ", BooleanComparison::GreaterThan),
        (" ge ", BooleanComparison::GreaterThanOrEqual),
        (" = ", BooleanComparison::Equal),
        (" < ", BooleanComparison::LessThan),
        (" > ", BooleanComparison::GreaterThan),
    ] {
        if let Some((left, right)) = split_top_level(expression, lexical) {
            return Ok(BooleanExpression::Compare {
                left: Box::new(parse_inner(left)?),
                operator,
                right: Box::new(parse_inner(right)?),
            });
        }
    }
    if matches!(expression, "true()" | "fn:true()") {
        return Ok(BooleanExpression::Constant(true));
    }
    if matches!(expression, "false()" | "fn:false()") {
        return Ok(BooleanExpression::Constant(false));
    }
    if has_nonzero_arity(expression, "true")
        || has_nonzero_arity(expression, "fn:true")
        || has_nonzero_arity(expression, "false")
        || has_nonzero_arity(expression, "fn:false")
    {
        return Err(BooleanParseFailure::InvalidArity);
    }
    if let Some(inner) = function_argument(
        expression,
        &["not", "fn:not", "boolean", "fn:boolean", "xs:boolean"],
    ) {
        if inner.trim().is_empty() || split_top_level_once(inner).is_some() {
            return Err(BooleanParseFailure::InvalidArity);
        }
        let inner = match parse_effective_boolean_value(inner) {
            Some(value) => value.map(BooleanExpression::Constant).map_err(
                |EffectiveBooleanValueFailure::InvalidTypeOrCardinality| {
                    BooleanParseFailure::InvalidEffectiveBooleanValue
                },
            )?,
            None => parse_inner(inner)?,
        };
        return if expression.trim_start().starts_with("not(")
            || expression.trim_start().starts_with("fn:not(")
        {
            Ok(BooleanExpression::Not(Box::new(inner)))
        } else {
            Ok(inner)
        };
    }
    if let Some(inner) = function_argument(expression, &["empty", "fn:empty"]) {
        if inner.trim().is_empty() || split_top_level_once(inner).is_some() {
            return Err(BooleanParseFailure::InvalidArity);
        }
        return parse_sequence(inner)
            .map(|sequence| BooleanExpression::Constant(sequence.is_empty()))
            .ok_or(BooleanParseFailure::Unsupported);
    }
    if let Some(value) = parse_effective_boolean_value(expression) {
        return value.map(BooleanExpression::Constant).map_err(
            |EffectiveBooleanValueFailure::InvalidTypeOrCardinality| {
                BooleanParseFailure::InvalidEffectiveBooleanValue
            },
        );
    }
    Err(BooleanParseFailure::Unsupported)
}

pub(crate) fn evaluate(
    expression: &BooleanExpression,
    control: &mut InvocationControl,
) -> Result<bool, BooleanEvaluationFailure> {
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(BooleanEvaluationFailure::Control)?;
    match expression {
        BooleanExpression::Constant(value) => Ok(*value),
        BooleanExpression::Not(inner) => evaluate(inner, control).map(|value| !value),
        BooleanExpression::And(left, right) => {
            let left = evaluate(left, control)?;
            if !left {
                return Ok(false);
            }
            evaluate(right, control)
        }
        BooleanExpression::Or(left, right) => {
            let left = evaluate(left, control)?;
            if left {
                return Ok(true);
            }
            evaluate(right, control)
        }
        BooleanExpression::Compare {
            left,
            operator,
            right,
        } => {
            let left = evaluate(left, control)?;
            let right = evaluate(right, control)?;
            Ok(compare(left, *operator, right))
        }
    }
}

pub(crate) fn evaluate_scalar(
    expression: &ScalarExpression,
    control: &mut InvocationControl,
) -> Result<ScalarValue, BooleanEvaluationFailure> {
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(BooleanEvaluationFailure::Control)?;
    match expression {
        ScalarExpression::Boolean(boolean) => evaluate(boolean, control).map(ScalarValue::Boolean),
        ScalarExpression::BooleanString(boolean) => evaluate(boolean, control)
            .map(|value| ScalarValue::String(if value { "true" } else { "false" }.to_owned())),
        ScalarExpression::Concat(left, right) => {
            let mut left = evaluate_string(left, control)?;
            left.push_str(&evaluate_string(right, control)?);
            Ok(ScalarValue::String(left))
        }
        ScalarExpression::Contains(value, search) => {
            let value = evaluate_string(value, control)?;
            let search = evaluate_string(search, control)?;
            Ok(ScalarValue::Boolean(value.contains(&search)))
        }
        ScalarExpression::StringLength(value) => {
            evaluate_string(value, control).map(|value| ScalarValue::Integer(value.chars().count()))
        }
    }
}

fn evaluate_string(
    expression: &ScalarExpression,
    control: &mut InvocationControl,
) -> Result<String, BooleanEvaluationFailure> {
    match evaluate_scalar(expression, control)? {
        ScalarValue::String(value) => Ok(value),
        ScalarValue::Boolean(value) => Ok(if value { "true" } else { "false" }.to_owned()),
        ScalarValue::Integer(value) => Ok(value.to_string()),
    }
}

fn compare(left: bool, operator: BooleanComparison, right: bool) -> bool {
    match operator {
        BooleanComparison::Equal => left == right,
        BooleanComparison::NotEqual => left != right,
        BooleanComparison::LessThan => !left && right,
        BooleanComparison::LessThanOrEqual => !left || right,
        BooleanComparison::GreaterThan => left && !right,
        BooleanComparison::GreaterThanOrEqual => left || !right,
    }
}

fn has_nonzero_arity(expression: &str, name: &str) -> bool {
    expression
        .strip_prefix(name)
        .and_then(|tail| tail.strip_prefix('('))
        .and_then(|tail| tail.strip_suffix(')'))
        .is_some_and(|argument| !argument.trim().is_empty())
}

fn function_argument<'a>(expression: &'a str, names: &[&str]) -> Option<&'a str> {
    names.iter().find_map(|name| {
        expression
            .strip_prefix(name)
            .and_then(|tail| tail.strip_prefix('('))
            .and_then(|tail| tail.strip_suffix(')'))
            .filter(|inner| balanced(inner))
    })
}

fn strip_balanced_parentheses(mut expression: &str) -> &str {
    loop {
        let Some(inner) = expression
            .strip_prefix('(')
            .and_then(|value| value.strip_suffix(')'))
        else {
            return expression;
        };
        if !balanced(inner) {
            return expression;
        }
        expression = inner.trim();
    }
}

fn balanced(expression: &str) -> bool {
    let mut depth = 0usize;
    for character in expression.chars() {
        match character {
            '(' => depth += 1,
            ')' => {
                let Some(next) = depth.checked_sub(1) else {
                    return false;
                };
                depth = next;
            }
            _ => {}
        }
    }
    depth == 0
}

fn split_top_level<'a>(expression: &'a str, operator: &str) -> Option<(&'a str, &'a str)> {
    let mut depth = 0usize;
    for (index, character) in expression.char_indices() {
        match character {
            '(' => depth += 1,
            ')' => depth = depth.checked_sub(1)?,
            _ if depth == 0 && expression[index..].starts_with(operator) => {
                let right = index + operator.len();
                return Some((expression[..index].trim(), expression[right..].trim()));
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{
        BooleanExpression, BooleanParseFailure, ScalarValue, evaluate, evaluate_scalar,
        fold_exact_short_circuit, fold_xpath10_chained_ordered_literal_comparison,
        fold_xpath10_mixed_equality, fold_xpath10_ordered_literal_comparison, parse,
        parse_literal_comparison, parse_scalar,
    };
    use crate::execution_control_experiment::{InvocationControl, WorkDomain};

    #[test]
    fn folds_only_exact_valid_constant_short_circuits() {
        assert_eq!(fold_exact_short_circuit("false() and 1 div 0"), Some(false));
        assert_eq!(fold_exact_short_circuit("fn:true() or 1 div 0"), Some(true));
        assert_eq!(fold_exact_short_circuit("true() and 1 div 0"), None);
        assert_eq!(fold_exact_short_circuit("false() or 1 div 0"), None);
        assert_eq!(fold_exact_short_circuit("false() and invalid("), None);
        for expression in [" false ( ) and 1 div 0 ", "false()and 1\tdiv\n0"] {
            assert_eq!(fold_exact_short_circuit(expression), Some(false));
        }
        for expression in [
            "f alse() and 1 div 0",
            "true() o r 1 div 0",
            "false() and 1 d iv 0",
            "false() and1 div 0",
            "false() and 1 div0",
            "false() and 1 div 0 trailing",
            "fn: false() and 1 div 0",
            "false() and invalid(",
        ] {
            assert_eq!(fold_exact_short_circuit(expression), None, "{expression}");
        }
    }

    #[test]
    fn folds_xpath10_mixed_literal_equalities() {
        for source in [
            "true()='0'",
            "false()=''",
            "true()=2",
            "false()=0",
            "0=false()",
            "'0'=true()",
        ] {
            assert_eq!(fold_xpath10_mixed_equality(source), Some(true), "{source}");
        }
        assert_eq!(fold_xpath10_mixed_equality("true()!=2"), Some(false));
        for (source, expected) in [
            ("1='1'", true),
            ("1='001'", true),
            ("' -1 '=-1", true),
            ("0='false'", false),
            ("0!='false'", true),
        ] {
            assert_eq!(fold_xpath10_mixed_equality(source), Some(expected));
        }
        assert_eq!(fold_xpath10_mixed_equality("true()=false()"), None);
        assert_eq!(fold_xpath10_mixed_equality("true()=value"), None);
    }

    #[test]
    fn xpath10_numeric_strings_trim_only_xml_whitespace() {
        for (value, numeric) in [
            ("1", true),
            (" 001 ", true),
            ("\t\r\n1\t\r\n", true),
            ("\u{a0}1\u{a0}", false),
            ("\u{2003}1", false),
            ("1\u{85}", false),
            ("\u{1680}1", false),
            ("1\u{202f}", false),
            ("", false),
            (" \t", false),
            ("+1", false),
            ("1e0", false),
            ("1 0", false),
            ("NaN", false),
            ("Infinity", false),
            ("1.2.3", false),
        ] {
            for expression in [format!("1='{value}'"), format!("'{value}'=1")] {
                assert_eq!(
                    fold_xpath10_mixed_equality(&expression),
                    Some(numeric),
                    "{expression:?}"
                );
            }
            assert_eq!(
                fold_xpath10_mixed_equality(&format!("1!='{value}'")),
                Some(!numeric)
            );
            assert_eq!(
                fold_xpath10_ordered_literal_comparison(&format!("0<'{value}'")),
                Some(numeric)
            );
            // Strings compared with booleans do not undergo numeric conversion.
            assert_eq!(
                fold_xpath10_mixed_equality(&format!("true()='{value}'")),
                Some(!value.is_empty())
            );
        }
        assert_eq!(
            fold_xpath10_ordered_literal_comparison("'\u{a0}1'<'2'"),
            Some(false)
        );
        assert_eq!(
            fold_xpath10_chained_ordered_literal_comparison("0<'\u{a0}1'<1"),
            Some(true)
        );
        assert_eq!(fold_xpath10_mixed_equality("-1=' \t-1\r\n'"), Some(true));
    }

    #[test]
    fn folds_xpath10_ordered_literals_by_numeric_conversion() {
        for (source, expected) in [
            ("'2' > '1'", true),
            ("'10' > '2'", true),
            ("2 < '10'", true),
            ("'not-a-number' <= 4", false),
        ] {
            assert_eq!(
                fold_xpath10_ordered_literal_comparison(source),
                Some(expected),
                "{source}"
            );
        }
        assert_eq!(fold_xpath10_ordered_literal_comparison("2 < 10"), None);
        assert_eq!(fold_xpath10_ordered_literal_comparison("left < '10'"), None);
        assert_eq!(
            fold_xpath10_ordered_literal_comparison("0 < true()"),
            Some(true)
        );
        assert_eq!(
            fold_xpath10_ordered_literal_comparison("false() >= 1"),
            Some(false)
        );
    }

    #[test]
    fn folds_xpath10_chained_ordered_literals_left_associatively() {
        for (source, expected) in [
            ("1 < 2 < 3", true),
            ("1 < 3 < 2", true),
            ("3 < 2 < 1", true),
            ("1 < 2 < 1", false),
            ("1 <= 1 > 0", true),
        ] {
            assert_eq!(
                fold_xpath10_chained_ordered_literal_comparison(source),
                Some(expected),
                "{source}"
            );
        }
        assert_eq!(
            fold_xpath10_chained_ordered_literal_comparison("1 < 2 < 3 < 4"),
            None
        );
        assert_eq!(
            fold_xpath10_chained_ordered_literal_comparison("left < 2 < 3"),
            None
        );
    }

    #[test]
    fn evaluates_boolean_constants_composition_and_comparisons() {
        for (source, expected) in [
            ("fn:true()", true),
            ("not(false())", true),
            ("true() and false()", false),
            ("false() or true()", true),
            ("false() lt true()", true),
            ("true() >= false()", true),
            ("xs:boolean(fn:false())", false),
            ("fn:not(xs:int(\"0\"))", true),
            ("not(xs:double('NaN'))", true),
            ("not(xs:anyURI(\"example.com/\"))", false),
            ("fn:not(())", true),
            ("fn:boolean(xs:float('NaN'))", false),
            ("boolean(xs:untypedAtomic(\"string\"))", true),
            ("boolean(string(false()))", true),
            ("not(empty(((), 1, 2)))", true),
        ] {
            let expression = parse(source).expect("parse admitted boolean expression");
            let mut control = InvocationControl::unbounded();
            assert_eq!(
                evaluate(&expression, &mut control),
                Ok(expected),
                "{source}"
            );
            assert!(control.consumed(WorkDomain::XPathOperation) > 0);
        }
    }

    #[test]
    fn recognizes_source_free_literal_boolean_composition() {
        for source in ["'foo' and 'fop'", "'1' and '0'", "0 or ''"] {
            assert!(super::recognizes_scalar(source), "{source}");
            assert!(parse(source).is_ok(), "{source}");
        }
        assert!(!super::recognizes_scalar("child::and"));
    }

    #[test]
    fn distinguishes_invalid_arity_from_unsupported_syntax() {
        assert_eq!(parse("true(1)"), Err(BooleanParseFailure::InvalidArity));
        assert_eq!(parse("not()"), Err(BooleanParseFailure::InvalidArity));
        assert_eq!(parse("not(1, 2)"), Err(BooleanParseFailure::InvalidArity));
        assert_eq!(
            parse("boolean((1, 2))"),
            Err(BooleanParseFailure::InvalidEffectiveBooleanValue)
        );
        assert_eq!(
            parse("boolean(xs:dateTime(\"1999-12-31T00:00:00\"))"),
            Err(BooleanParseFailure::InvalidEffectiveBooleanValue)
        );
        assert_eq!(
            parse("contains('a', 'a')"),
            Err(BooleanParseFailure::Unsupported)
        );
    }

    #[test]
    fn projects_boolean_constants_through_bounded_string_functions() {
        for (source, expected) in [
            (
                "fn:string(fn:true())",
                ScalarValue::String("true".to_owned()),
            ),
            (
                "fn:concat(xs:string(false()),xs:string(false()))",
                ScalarValue::String("falsefalse".to_owned()),
            ),
            (
                "fn:contains(xs:string(true()),xs:string(true()))",
                ScalarValue::Boolean(true),
            ),
            (
                "fn:string-length(xs:string(false()))",
                ScalarValue::Integer(5),
            ),
        ] {
            let expression = parse_scalar(source).expect("parse scalar projection");
            let mut control = InvocationControl::unbounded();
            assert_eq!(
                evaluate_scalar(&expression, &mut control),
                Ok(expected),
                "{source}"
            );
        }
    }

    #[test]
    fn parses_xpath_numeric_literal_comparisons_without_boolean_coercion() {
        for (source, expected) in [
            ("1=1", true),
            ("1 != 1.00", false),
            ("0 = -0", true),
            ("1.9999999 < 2", true),
            ("2.0000001 < 2.0", false),
            (".5 >= 0.50", true),
            ("5 mod -2 = 1", true),
            ("-5 mod 2 = -1", true),
            ("-5 mod -2 = -1", true),
        ] {
            assert_eq!(
                parse_literal_comparison(source),
                Some(BooleanExpression::Constant(expected)),
                "{source}"
            );
        }
        assert_eq!(parse_literal_comparison("item = 1"), None);
        assert_eq!(parse_literal_comparison("1 + 1"), None);
    }

    #[test]
    fn evaluates_exact_signed_modulo_comparison_conjunction() {
        let expression =
            parse("(5 mod 2 = 1) and (5 mod -2 = 1) and (-5 mod 2 = -1) and (-5 mod -2 = -1)")
                .expect("signed modulo conjunction should parse");
        let mut control = InvocationControl::unbounded();

        assert_eq!(evaluate(&expression, &mut control), Ok(true));
    }

    #[test]
    fn parses_homogeneous_string_and_boolean_literal_equality() {
        for (source, expected) in [
            ("false()!=true()", true),
            ("true()=true()", true),
            ("'ace' != 'ace'", false),
            ("'ace' != 'abc'", true),
            ("\"H\" = 'H'", true),
        ] {
            assert_eq!(
                parse_literal_comparison(source),
                Some(BooleanExpression::Constant(expected)),
                "{source}"
            );
        }
        assert_eq!(parse_literal_comparison("1 = '001'"), None);
        assert_eq!(parse_literal_comparison("'2' > '1'"), None);
    }
}
