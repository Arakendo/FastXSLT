//! Bounded constant folding for static string concatenation.

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum StaticStringFunctionValue {
    String(String),
    Boolean(bool),
}

pub(crate) fn fold(expression: &str) -> Option<String> {
    let mut value = String::new();
    for term in expression.split("||") {
        let term = term.trim();
        if let Some(literal) = single_quoted_literal(term) {
            value.push_str(literal);
        } else {
            value.push(parse_single_codepoint(term)?);
        }
    }
    Some(value)
}

#[cfg(test)]
pub(crate) fn fold_concat_literals(expression: &str) -> Option<String> {
    fold_concat_with_compatibility(expression, false)
}

pub(crate) fn fold_concat_with_compatibility(expression: &str, xslt10: bool) -> Option<String> {
    const MAX_ARGUMENTS: usize = 4_096;
    let expression = expression.trim();
    let arguments = ["concat", "fn:concat"].iter().find_map(|name| {
        expression
            .strip_prefix(name)
            .and_then(|tail| tail.strip_prefix('('))
            .and_then(|tail| tail.strip_suffix(')'))
    })?;
    let arguments = split_arguments(arguments, MAX_ARGUMENTS)?;
    if arguments.len() < 2 {
        return None;
    }
    let mut result = String::new();
    for argument in arguments {
        result.push_str(&static_atom_string(argument, xslt10)?);
    }
    Some(result)
}

#[cfg(test)]
pub(crate) fn fold_string_function(expression: &str) -> Option<String> {
    fold_string_with_compatibility(expression, false)
}

pub(crate) fn fold_string_with_compatibility(expression: &str, xslt10: bool) -> Option<String> {
    let expression = expression.trim();
    let argument = ["string", "fn:string"].iter().find_map(|name| {
        expression
            .strip_prefix(name)
            .and_then(|tail| tail.strip_prefix('('))
            .and_then(|tail| tail.strip_suffix(')'))
    })?;
    static_atom_string(argument, xslt10)
}

pub(crate) fn fold_binary_literal_function(expression: &str) -> Option<StaticStringFunctionValue> {
    let expression = expression.trim();
    let (function, arguments) = [
        "substring-before",
        "fn:substring-before",
        "substring-after",
        "fn:substring-after",
        "starts-with",
        "fn:starts-with",
        "contains",
        "fn:contains",
    ]
    .iter()
    .find_map(|name| {
        expression
            .strip_prefix(name)
            .and_then(|tail| tail.strip_prefix('('))
            .and_then(|tail| tail.strip_suffix(')'))
            .map(|arguments| (*name, arguments))
    })?;
    let arguments = split_arguments(arguments, 2)?;
    let [value, search] = arguments.as_slice() else {
        return None;
    };
    let value = quoted_literal(value)?;
    let search = quoted_literal(search)?;
    match function.strip_prefix("fn:").unwrap_or(function) {
        "contains" => Some(StaticStringFunctionValue::Boolean(value.contains(search))),
        "starts-with" => Some(StaticStringFunctionValue::Boolean(
            value.starts_with(search),
        )),
        "substring-before" => Some(StaticStringFunctionValue::String(
            value
                .find(search)
                .map_or_else(String::new, |index| value[..index].to_owned()),
        )),
        "substring-after" => Some(StaticStringFunctionValue::String(
            value.find(search).map_or_else(String::new, |index| {
                value[index + search.len()..].to_owned()
            }),
        )),
        _ => unreachable!("function list and folding dispatch must agree"),
    }
}

pub(crate) fn fold_translate_literals(expression: &str) -> Option<String> {
    let expression = expression.trim();
    let arguments = ["translate", "fn:translate"].iter().find_map(|name| {
        expression
            .strip_prefix(name)
            .and_then(|tail| tail.strip_prefix('('))
            .and_then(|tail| tail.strip_suffix(')'))
    })?;
    let arguments = split_arguments(arguments, 3)?;
    let [value, search, replacement] = arguments.as_slice() else {
        return None;
    };
    let value = quoted_literal(value)?;
    let search = quoted_literal(search)?;
    let replacement = quoted_literal(replacement)?;
    Some(evaluate_translate(value, search, replacement))
}

pub(crate) fn evaluate_translate(value: &str, search: &str, replacement: &str) -> String {
    let translate = character_translation(search, replacement);
    let mut translated = String::with_capacity(value.len());
    translated.extend(value.chars().filter_map(translate));
    translated
}

pub(crate) fn character_translation(
    search: &str,
    replacement: &str,
) -> impl Fn(char) -> Option<char> {
    let search = search.chars().collect::<Vec<_>>();
    let replacement = replacement.chars().collect::<Vec<_>>();
    move |character| match search.iter().position(|candidate| *candidate == character) {
        None => Some(character),
        Some(index) => replacement.get(index).copied(),
    }
}

pub(crate) fn fold_substring_literals(expression: &str) -> Option<String> {
    fold_substring_with(expression, parse_finite_number)
}

pub(crate) fn fold_xslt10_substring_literals(expression: &str) -> Option<String> {
    fold_substring_with(expression, parse_xpath10_static_number)
}

fn fold_substring_with(expression: &str, parse_number: fn(&str) -> Option<f64>) -> Option<String> {
    let expression = expression.trim();
    let arguments = ["substring", "fn:substring"].iter().find_map(|name| {
        expression
            .strip_prefix(name)
            .and_then(|tail| tail.strip_prefix('('))
            .and_then(|tail| tail.strip_suffix(')'))
    })?;
    let arguments = split_arguments(arguments, 3)?;
    let [value, start, remainder @ ..] = arguments.as_slice() else {
        return None;
    };
    if remainder.len() > 1 {
        return None;
    }
    let value = quoted_literal(value)?;
    let start = parse_number(start)?;
    let length = match remainder.first() {
        Some(length) => Some(parse_number(length)?),
        None => None,
    };
    Some(evaluate_substring(value, start, length))
}

fn parse_xpath10_static_number(source: &str) -> Option<f64> {
    let source = source.trim();
    if let Some((left, right)) = source.split_once(" div ") {
        if right.contains(" div ") {
            return None;
        }
        return Some(left.trim().parse::<f64>().ok()? / right.trim().parse::<f64>().ok()?);
    }
    source.parse::<f64>().ok()
}

pub(crate) fn evaluate_substring(value: &str, start: f64, length: Option<f64>) -> String {
    let start = xpath_round(start);
    let end = length.map(|length| start + xpath_round(length));
    let mut position = 1.0;
    value
        .chars()
        .filter(|_| {
            let selected = position >= start && end.is_none_or(|end| position < end);
            position += 1.0;
            selected
        })
        .collect()
}

pub(crate) fn parse_finite_number(source: &str) -> Option<f64> {
    source
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

fn xpath_round(value: f64) -> f64 {
    // round() already handles non-finite values, signed zero and midpoint
    // neighbours without a separately rounded addition. Only exact negative
    // half-integers need the XPath tie direction (toward positive infinity).
    if value.fract().total_cmp(&-0.5).is_eq() {
        value.ceil()
    } else {
        value.round()
    }
}

pub(crate) fn split_arguments(source: &str, max_arguments: usize) -> Option<Vec<&str>> {
    let mut arguments = Vec::new();
    let mut start = 0usize;
    let mut depth = 0usize;
    let mut quote = None;
    for (index, character) in source.char_indices() {
        if let Some(active) = quote {
            if character == active {
                quote = None;
            }
            continue;
        }
        match character {
            '\'' | '"' => quote = Some(character),
            '(' => depth += 1,
            ')' => depth = depth.checked_sub(1)?,
            ',' if depth == 0 => {
                arguments.push(source[start..index].trim());
                if arguments.len() >= max_arguments {
                    return None;
                }
                start = index + character.len_utf8();
            }
            _ => {}
        }
    }
    if quote.is_some() || depth != 0 {
        return None;
    }
    arguments.push(source[start..].trim());
    (arguments.len() <= max_arguments && arguments.iter().all(|value| !value.is_empty()))
        .then_some(arguments)
}

fn static_atom_string(source: &str, xslt10: bool) -> Option<String> {
    let source = source.trim();
    if let Some(value) = quoted_literal(source) {
        return Some(value.to_owned());
    }
    match source {
        "true()" | "fn:true()" => return Some("true".to_owned()),
        "false()" | "fn:false()" => return Some("false".to_owned()),
        _ => {}
    }
    if let Some(argument) = ["string", "fn:string"].iter().find_map(|name| {
        source
            .strip_prefix(name)
            .and_then(|tail| tail.strip_prefix('('))
            .and_then(|tail| tail.strip_suffix(')'))
    }) {
        return static_atom_string(argument, xslt10);
    }
    let integer = parse_integer_literal(source)?;
    if xslt10 {
        Some(super::constant_numeric_experiment::xslt10_double_lexical(
            integer.parse().ok()?,
        ))
    } else {
        super::constant_numeric_experiment::canonical_finite_decimal(integer)
    }
}

pub(crate) fn quoted_literal(source: &str) -> Option<&str> {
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

fn parse_integer_literal(source: &str) -> Option<&str> {
    let unsigned = source.strip_prefix('-').unwrap_or(source);
    (!unsigned.is_empty() && unsigned.chars().all(|character| character.is_ascii_digit()))
        .then_some(source)
}

fn single_quoted_literal(term: &str) -> Option<&str> {
    let literal = term.strip_prefix('\'')?.strip_suffix('\'')?;
    (!literal.contains('\'')).then_some(literal)
}

fn parse_single_codepoint(term: &str) -> Option<char> {
    let lexical = term
        .strip_prefix("codepoints-to-string(")?
        .strip_suffix(')')?
        .trim();
    let character = char::from_u32(lexical.parse().ok()?)?;
    is_xml_10_character(character).then_some(character)
}

fn is_xml_10_character(character: char) -> bool {
    matches!(character, '\u{9}' | '\u{a}' | '\u{d}')
        || ('\u{20}'..='\u{d7ff}').contains(&character)
        || ('\u{e000}'..='\u{fffd}').contains(&character)
        || ('\u{10000}'..='\u{10ffff}').contains(&character)
}

#[cfg(test)]
mod tests {
    use super::{
        StaticStringFunctionValue, fold, fold_binary_literal_function, fold_concat_literals,
        fold_string_function, fold_substring_literals, fold_translate_literals,
        fold_xslt10_substring_literals,
    };

    #[test]
    fn substring_rounding_preserves_midpoint_neighbours_and_special_values() {
        for (value, expected) in [
            (0.5_f64.next_down(), 0.0),
            (0.5, 1.0),
            (0.5_f64.next_up(), 1.0),
            ((-0.5_f64).next_down(), -1.0),
            (-0.5, -0.0),
            ((-0.5_f64).next_up(), -0.0),
            (1.5_f64.next_down(), 1.0),
            (1.5, 2.0),
            ((-1.5_f64).next_down(), -2.0),
            (-1.5, -1.0),
            ((-1.5_f64).next_up(), -1.0),
            (0.0, 0.0),
            (-0.0, -0.0),
            (f64::from_bits(1), 0.0),
            (-f64::from_bits(1), -0.0),
            (4_503_599_627_370_497.0, 4_503_599_627_370_497.0),
            (f64::INFINITY, f64::INFINITY),
            (f64::NEG_INFINITY, f64::NEG_INFINITY),
        ] {
            assert_eq!(
                super::xpath_round(value).to_bits(),
                expected.to_bits(),
                "{value}"
            );
        }
        assert!(super::xpath_round(f64::NAN).is_nan());
    }

    #[test]
    fn substring_rounds_start_and_length_independently() {
        for (start, length, expected) in [
            (0.5_f64.next_down(), Some(1.0), ""),
            (0.5, Some(1.0), "雪"),
            (1.0, Some(0.5_f64.next_down()), ""),
            (1.0, Some(0.5), "雪"),
            (-0.5, Some(2.0), "雪"),
            (2.0, Some(1.0), "😀"),
            (f64::NAN, None, ""),
            (1.0, Some(f64::NAN), ""),
            (f64::INFINITY, None, ""),
            (f64::NEG_INFINITY, None, "雪😀x"),
            (f64::NEG_INFINITY, Some(f64::INFINITY), ""),
            (2.0, Some(f64::INFINITY), "😀x"),
        ] {
            assert_eq!(super::evaluate_substring("雪😀x", start, length), expected);
        }
    }

    #[test]
    fn folds_literal_concatenation_with_one_xml_codepoint() {
        assert_eq!(
            fold("'[' || codepoints-to-string(13) || ']'").as_deref(),
            Some("[\r]")
        );
        assert_eq!(fold("codepoints-to-string(0)"), None);
        assert_eq!(fold("$dynamic"), None);
    }

    #[test]
    fn folds_bounded_xpath_concat_over_static_atomic_arguments() {
        assert_eq!(
            fold_concat_literals("concat('a,b', false(), string(34), \"c\")").as_deref(),
            Some("a,bfalse34c")
        );
        assert_eq!(fold_concat_literals("concat('one')"), None);
        assert_eq!(fold_concat_literals("concat('a', $dynamic)"), None);
        assert_eq!(fold_concat_literals("concat('a', path)"), None);
        let excessive = format!("concat({})", vec!["'x'"; 4_097].join(","));
        assert_eq!(fold_concat_literals(&excessive), None);
    }

    #[test]
    fn folds_string_over_static_atomic_values() {
        assert_eq!(fold_string_function("string(0)"), Some("0".to_owned()));
        assert_eq!(fold_string_function("string(-2)"), Some("-2".to_owned()));
        assert_eq!(
            fold_string_function("fn:string('test')"),
            Some("test".to_owned())
        );
        assert_eq!(
            fold_string_function("string(false())"),
            Some("false".to_owned())
        );
        assert_eq!(fold_string_function("string(path)"), None);
        assert_eq!(fold_string_function("string(1.0)"), None);
    }

    #[test]
    fn folds_binary_literal_string_functions_with_empty_string_rules() {
        for (source, expected) in [
            (
                "contains('ENCYCLOPEDIA', 'CYCL')",
                StaticStringFunctionValue::Boolean(true),
            ),
            (
                "starts-with('abc', '')",
                StaticStringFunctionValue::Boolean(true),
            ),
            (
                "substring-before('1999/04/01', '/')",
                StaticStringFunctionValue::String("1999".to_owned()),
            ),
            (
                "substring-after('1999/04/01', '/')",
                StaticStringFunctionValue::String("04/01".to_owned()),
            ),
            (
                "substring-after('abc', 'z')",
                StaticStringFunctionValue::String(String::new()),
            ),
            (
                "substring-after('é😀', 'é')",
                StaticStringFunctionValue::String("😀".to_owned()),
            ),
        ] {
            assert_eq!(
                fold_binary_literal_function(source),
                Some(expected),
                "{source}"
            );
        }
        assert_eq!(fold_binary_literal_function("contains(path, 'x')"), None);
        assert_eq!(fold_binary_literal_function("contains('x')"), None);
    }

    #[test]
    fn folds_literal_translate_by_unicode_codepoint_without_retranslating() {
        for (source, expected) in [
            ("translate('bar', 'abc', 'ABC')", "BAr"),
            ("translate('abe', 'abe', 'bao')", "bao"),
            ("translate('zzaaazzz', 'abcz', 'ABC')", "AAA"),
            ("translate('é😀x', '😀é', 'AB')", "BAx"),
            ("fn:translate('abracadabra', 'aba', 'XYZ')", "XYrXcXdXYrX"),
        ] {
            assert_eq!(fold_translate_literals(source).as_deref(), Some(expected));
        }
        assert_eq!(fold_translate_literals("translate(path, 'a', 'A')"), None);
        assert_eq!(fold_translate_literals("translate('a', 'A')"), None);
    }

    #[test]
    fn folds_literal_substring_with_xpath_position_and_rounding_rules() {
        for (source, expected) in [
            ("substring('ENCYCLOPEDIA', 8)", "PEDIA"),
            ("substring('abcdefghijk', 4, 6)", "defghi"),
            ("substring('12345', 1.5, 2.6)", "234"),
            ("substring('12345', 0, 3)", "12"),
            ("substring('12345', -1.5, 3)", "1"),
            ("substring('é😀x', 2, 1)", "😀"),
        ] {
            assert_eq!(fold_substring_literals(source).as_deref(), Some(expected));
        }
        assert_eq!(fold_substring_literals("substring(path, 1, 2)"), None);
        assert_eq!(
            fold_substring_literals("substring('abc', 0 div 0, 2)"),
            None
        );
        assert_eq!(fold_substring_literals("substring('abc', 1, 2, 3)"), None);
    }

    #[test]
    fn folds_xpath10_substring_with_non_finite_division() {
        for (source, expected) in [
            ("substring('12345', 0 div 0, 3)", ""),
            ("substring('12345', 1, 0 div 0)", ""),
            ("substring('12345', -42, 1 div 0)", "12345"),
            ("substring('12345', -1 div 0, 1 div 0)", ""),
        ] {
            assert_eq!(
                fold_xslt10_substring_literals(source).as_deref(),
                Some(expected),
                "{source}"
            );
        }
        assert_eq!(
            fold_xslt10_substring_literals("substring(path, 0 div 0, 3)"),
            None
        );
    }
}

#[cfg(test)]
mod consolidation_c3_tests {
    use super::quoted_literal;
    fn reference_0(expression: &str) -> Option<&str> {
        if expression.len() < 2 {
            return None;
        }
        let quote = expression.as_bytes()[0];
        if !matches!(quote, b'\'' | b'"') || expression.as_bytes().last() != Some(&quote) {
            return None;
        }
        let value = &expression[1..expression.len() - 1];
        (!value.as_bytes().contains(&quote)).then_some(value)
    }

    fn reference_1(expression: &str) -> Option<&str> {
        for quote in ['\'', '"'] {
            if let Some(value) = expression
                .strip_prefix(quote)
                .and_then(|value| value.strip_suffix(quote))
            {
                return (!value.contains(quote)).then_some(value);
            }
        }
        None
    }

    #[test]
    fn c3_preserves_both_previous_literal_recognizers() {
        fn check(source: &str) {
            let result = quoted_literal(source);
            assert_eq!(result, reference_0(source), "compiler: {source:?}");
            assert_eq!(result, reference_1(source), "numeric: {source:?}");
            if let Some(value) = result {
                assert_eq!(value.as_ptr(), source[1..].as_ptr());
            }
        }
        fn visit(source: &mut String, depth: usize) {
            check(source);
            if depth == 0 {
                return;
            }
            for ch in ['\'', '"', 'a', ' ', 'é', '\n'] {
                let len = source.len();
                source.push(ch);
                visit(source, depth - 1);
                source.truncate(len);
            }
        }
        visit(&mut String::new(), 6);
        for size in [4095, 4096, 4097] {
            for quote in ['\'', '"'] {
                check(&format!("{quote}{}{quote}", "a".repeat(size)));
                check(&format!(" {quote}{}{quote}", "a".repeat(size)));
            }
        }
    }
}
