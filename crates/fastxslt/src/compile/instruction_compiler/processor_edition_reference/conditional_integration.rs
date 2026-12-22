//! Selected-profile routing only; conditional assembly and execution stay shared.
#[cfg(test)]
use super::*;
#[cfg(not(test))]
use super::{
    BooleanExpression, CompileFailure, DeclaredVersion, Document, Edition, Instruction,
    LocalVersion, NodeId, SourceLocation, StaticBindings, body, boolean_call_timing,
    compile_if_with_lowerers, conditional_instruction_compiler, invalid, is_xslt_element, refusal,
    require_probe_attribute_set, selected_introspection, selected_keys,
};

pub(super) fn compile(
    document: &Document,
    element: NodeId,
    edition: Edition,
    version: LocalVersion,
    depth: usize,
    bindings: StaticBindings<'_>,
    preceding: &[Instruction],
) -> Result<Instruction, CompileFailure> {
    if matches!(version, LocalVersion::ModernWitness(DeclaredVersion::Four)) {
        return Err(refusal(document, element));
    }
    let is_if = is_xslt_element(document, element, "if");
    let mut attributes =
        |document: &Document, element| validate_attributes(document, element, version);
    let mut condition = |document: &Document,
                         element: NodeId,
                         expression: &str,
                         location: &SourceLocation| {
        if let Some(lookup) =
            selected_keys::lookup(document, element, expression, version, &bindings.visible())?
        {
            return Ok(BooleanExpression::Xslt10KeyLookupEffectiveBooleanValue(
                Box::new(lookup),
            ));
        }
        if is_if && let Some(test) = translated_prefix(expression, version) {
            return Ok(test);
        }
        if direct_condition(expression, version, is_if, bindings.locals)
            || (!is_if
                && matches!(version, LocalVersion::LegacyNormal)
                && global_literal_comparison(expression, bindings))
            || (is_if
                && matches!(version, LocalVersion::LegacyNormal)
                && (local_integer_condition(document, element, expression, bindings)?
                    || prior_name_condition(document, element, expression, bindings, preceding)?))
        {
            return super::boolean_expression_compiler::compile(
                document,
                element,
                expression,
                location,
                crate::xslt::golden_semantics_experiment::StringComparison::Codepoint,
                true,
            );
        }
        boolean_call_timing::condition(
            expression,
            version,
            location,
            &bindings.visible(),
            &|expression| {
                selected_introspection::boolean_leaf(document, element, expression, version)
                    .or_else(|| {
                        self_axis_condition(document, element, expression, version, location)
                    })
                    .or_else(|| {
                        context_name_condition(document, element, expression, version, location)
                    })
                    .or_else(|| {
                        context_string_inequality(document, element, expression, version, location)
                    })
                    .or_else(|| focus_equality(document, element, expression, version, location))
                    .or_else(|| position_ordered(document, element, expression, version, location))
                    .or_else(|| {
                        child_numeric_less(document, element, expression, version, location)
                    })
                    .or_else(|| {
                        child_count_equality(document, element, expression, version, location)
                    })
                    .or_else(|| {
                        literal_numeric_condition(document, element, expression, version, location)
                    })
                    .or_else(|| {
                        literal_string_condition(document, element, expression, version, location)
                    })
                    .or_else(|| {
                        source_string_condition(document, element, expression, version, location)
                    })
                    .or_else(|| {
                        source_predicate_condition(document, element, expression, version, location)
                    })
            },
        )?
        .ok_or_else(|| refusal(document, element))
    };
    if is_if {
        compile_if_with_lowerers(
            document,
            element,
            &mut attributes,
            &mut condition,
            &mut |document, parent| body(document, parent, edition, version, depth + 1, bindings),
        )
    } else {
        conditional_instruction_compiler::compile_choose_with_lowerers(
            document,
            element,
            &mut attributes,
            &mut condition,
            &mut |document, parent, _| {
                // Compile every branch under the selected policy. A false test
                // does not erase static lexical errors from its body.
                body(document, parent, edition, version, depth + 1, bindings)
            },
        )
    }
}

fn translated_prefix(expression: &str, version: LocalVersion) -> Option<BooleanExpression> {
    if !matches!(version, LocalVersion::LegacyNormal)
        || expression.len() > 4096
        || !expression.starts_with("starts-with(")
    {
        return None;
    }
    super::boolean_expression_compiler::compile_xslt10_context_translate_starts_with(
        expression,
        true,
        |s| s.len() <= 128 && !s.contains(['\'', '"']),
    )
}

fn prior_name_condition(
    document: &Document,
    element: NodeId,
    expression: &str,
    bindings: StaticBindings<'_>,
    preceding: &[Instruction],
) -> Result<bool, CompileFailure> {
    if expression.len() > 4096 {
        return Ok(false);
    }
    let Some(inner) = expression
        .strip_prefix("not(")
        .and_then(|s| s.strip_suffix(')'))
    else {
        return Ok(false);
    };
    let (position, operand) = if let Some(pair) = inner
        .strip_prefix("/descendant::*[")
        .and_then(|s| s.strip_suffix(']'))
        .and_then(super::boolean_expression_compiler::prior_name_operands)
    {
        pair
    } else if let Some((parent, position)) =
        super::boolean_expression_compiler::prior_child_operands(inner)
    {
        if !inner.starts_with("//*[name()=$")
            || inner
                .rsplit_once("/*[")
                .is_none_or(|(path, _)| path.chars().any(char::is_whitespace))
        {
            return Ok(false);
        }
        if !bindings.captures_name(parent) {
            super::validate_value_binding(document, element, parent, &bindings.visible())?;
            return Err(refusal(document, element));
        }
        (position, "name(current())")
    } else {
        return Ok(false);
    };
    // A name variable must be the immediately following name() binding.
    // Peel it off both prefixes before checking the numeric position slot.
    let (preceding, locals) = if operand == "name(current())" {
        (preceding, bindings.locals)
    } else if let Some(variable) = operand
        .strip_prefix('$')
        .filter(|s| super::super::is_ascii_ncname(s))
    {
        let visible = bindings.visible();
        super::validate_value_binding(document, element, position, &visible)?;
        super::validate_value_binding(document, element, variable, &visible)?;
        let (
            Some((Instruction::ContextNodeNameVariable { name, .. }, prior)),
            Some((local, locals)),
        ) = (preceding.split_last(), bindings.locals.split_last())
        else {
            return Err(refusal(document, element));
        };
        if name != variable || name != local {
            return Err(refusal(document, element));
        }
        (prior, locals)
    } else {
        return Ok(false);
    };
    // The runtime reads a scalar bound. A node set would require an
    // existential comparison, even if its binding happened to be called pos.
    if let Some(Instruction::ContextPositionVariable {
        name, offset: 0, ..
    }) = preceding.last()
        && name == position
        && locals.last() == Some(name)
    {
        return Ok(true);
    }
    super::validate_value_binding(document, element, position, &bindings.visible())?;
    Err(refusal(document, element))
}

fn negated_same_name_union(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some((descendant, following)) = expression
        .strip_prefix("not(")
        .and_then(|s| s.strip_suffix(')'))
        .and_then(|s| s.split_once('|'))
    else {
        return false;
    };
    let space = [' ', '\t', '\r', '\n'];
    super::boolean_expression_compiler::SAME_NAME_UNION.split_once('|')
        == Some((
            descendant.trim_end_matches(space),
            following.trim_start_matches(space),
        ))
}

fn ancestor_root_identity(expression: &str) -> bool {
    const OUTERMOST: &str = "ancestor-or-self::node()[last()]";
    expression.len() <= 4096
        && expression.is_ascii()
        && matches!(
            super::boolean_expression_compiler::generated_node_identity_test(expression),
            Some((OUTERMOST, "/") | ("/", OUTERMOST))
        )
}

fn global_literal_comparison(expression: &str, bindings: StaticBindings<'_>) -> bool {
    expression.len() <= 4096
        && expression.is_ascii()
        && expression.trim_start().starts_with('$')
        && super::boolean_expression_compiler::parse_variable_literal_equality(expression)
            .is_some_and(|(name, literal, equal)| {
                (literal.is_empty() || (equal && literal.bytes().all(|b| b.is_ascii_alphabetic())))
                    && bindings.globals.iter().any(|global| global == name)
                    && !bindings.locals.iter().any(|local| local == name)
            })
}

fn local_empty_comparison(expression: &str, locals: &[String]) -> bool {
    if expression.len() > 4096 || !expression.is_ascii() {
        return false;
    }
    let Some((left, right)) = expression
        .split_once("!=")
        .or_else(|| expression.split_once('='))
    else {
        return false;
    };
    matches!(right.trim(), "''" | "\"\"")
        && left.trim().strip_prefix('$').is_some_and(|name| {
            super::super::is_ascii_ncname(name) && locals.iter().any(|local| local == name)
        })
}

fn direct_condition(
    expression: &str,
    version: LocalVersion,
    is_if: bool,
    locals: &[String],
) -> bool {
    (matches!(version, LocalVersion::LegacyNormal)
        && ((is_if && (negated_same_name_union(expression) || ancestor_root_identity(expression)))
            || (!is_if
                && (local_empty_comparison(expression, locals)
                    || integer_test_variable(expression, false)
                        .is_some_and(|name| locals.iter().any(|local| local == name))))
            || (expression.len() <= 4096
                && expression.is_ascii()
                && super::boolean_expression_compiler::is_xslt10_context_number_nan_test(
                    expression,
                ))))
        || (is_if
            && !matches!(version, LocalVersion::ModernWitness(_))
            && expression.len() <= 4096
            && (expression
                .strip_prefix("following-sibling::")
                .is_some_and(super::super::is_ascii_ncname)
                || expression
                    .strip_suffix("[not(.='')]")
                    .or_else(|| expression.strip_suffix(r#"[not(.="")]"#))
                    .is_some_and(super::super::is_ascii_ncname)
                || descendant_child_path_equality(expression)))
}

fn local_integer_condition(
    document: &Document,
    element: NodeId,
    expression: &str,
    bindings: StaticBindings<'_>,
) -> Result<bool, CompileFailure> {
    let Some(name) = integer_test_variable(expression, true) else {
        return Ok(false);
    };
    if bindings.locals.iter().any(|local| local == name) {
        return Ok(true);
    }
    super::validate_value_binding(document, element, name, &bindings.visible())?;
    Err(refusal(document, element))
}

fn integer_test_variable(expression: &str, is_if: bool) -> Option<&str> {
    if expression.len() > 4096 || !expression.is_ascii() {
        return None;
    }
    let space = [' ', '\t', '\r', '\n'];
    // Keep the compact when equality distinct from the two if shapes.
    let (test, operator) = if !is_if {
        (expression, '=')
    } else if let Some(inner) = expression.strip_prefix("not(") {
        (inner.strip_suffix(')')?.trim_matches(space), '=')
    } else {
        (expression, '<')
    };
    let (name, integer) = test.strip_prefix('$')?.split_once(operator)?;
    let (name, integer) = if is_if {
        (
            name.trim_end_matches(space),
            integer.trim_start_matches(space),
        )
    } else {
        (name, integer)
    };
    (super::super::is_ascii_ncname(name)
        && integer.bytes().all(|byte| byte.is_ascii_digit())
        && integer.parse::<i32>().is_ok())
    .then_some(name)
}

fn descendant_child_path_equality(expression: &str) -> bool {
    let Some((element, comparison)) = expression
        .strip_prefix("//")
        .and_then(|path| path.strip_suffix(']'))
        .and_then(|path| path.split_once('['))
    else {
        return false;
    };
    let Some((left, right)) = comparison.split_once('=') else {
        return false;
    };
    let right = right.trim_matches([' ', '\t', '\r', '\n']);
    let named = super::super::is_ascii_ncname;
    named(element)
        && named(left.trim_matches([' ', '\t', '\r', '\n']))
        && right.split_once('/').map_or_else(
            || named(right),
            |(parent, child)| named(parent) && named(child),
        )
}

fn self_axis_condition(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    if matches!(version, LocalVersion::ModernWitness(_))
        || expression.len() > 4096
        || !expression.strip_prefix("self::").is_some_and(|test| {
            matches!(test, "node()" | "text()" | "*") || super::super::is_ascii_ncname(test)
        })
    {
        return None;
    }
    super::boolean_expression_compiler::compile(
        document,
        element,
        expression,
        location,
        crate::xslt::golden_semantics_experiment::StringComparison::Codepoint,
        true,
    )
    .ok()
}

// Admission only: preserve shared Boolean compilation and runtime semantics.
fn source_predicate_condition(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    if matches!(version, LocalVersion::ModernWitness(_)) {
        return None;
    }
    let (path, _) =
        super::boolean_expression_compiler::parse_path_context_string_predicate(expression)?;
    if !path.split('/').all(super::super::is_ascii_ncname) {
        return None;
    }
    super::boolean_expression_compiler::compile(
        document,
        element,
        expression,
        location,
        crate::xslt::golden_semantics_experiment::StringComparison::Codepoint,
        true,
    )
    .ok()
}

fn source_string_condition(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    if matches!(version, LocalVersion::ModernWitness(_)) {
        return None;
    }
    let (left, right) =
        super::boolean_expression_compiler::split_top_level_symbol(expression, b'=')?;
    let operand = |path: &str, literal: &str| {
        (matches!(path.trim(), "." | "name()" | "name(.)")
            || path.trim().split('/').all(super::super::is_ascii_ncname)
            || path
                .trim()
                .rsplit_once("/@")
                .is_some_and(|(parents, attribute)| {
                    parents.split('/').all(super::super::is_ascii_ncname)
                        && super::super::is_ascii_ncname(attribute)
                })
            || path
                .trim()
                .strip_prefix('@')
                .is_some_and(super::super::is_ascii_ncname))
            && super::super::xpath_string_literal(literal.trim()).is_some()
    };
    let path_name = matches!(
        left.trim(),
        "name(..)"
            | "name(following-sibling::*[1])"
            | "name(../following-sibling::*[1])"
            | "name(../../following-sibling::*[1])"
    ) && super::super::xpath_string_literal(right.trim())
        .is_some_and(super::super::is_ascii_ncname);
    if !path_name && !operand(left, right) && !operand(right, left) {
        return None;
    }
    super::boolean_expression_compiler::compile(
        document,
        element,
        expression,
        location,
        crate::xslt::golden_semantics_experiment::StringComparison::Codepoint,
        true,
    )
    .ok()
}

fn literal_string_condition(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    if matches!(version, LocalVersion::ModernWitness(_)) {
        return None;
    }
    let plain = |operand: &str| {
        super::super::xpath_string_literal(operand.trim())
            .is_some_and(|value| !value.contains(['=', '!', '<', '>', '(', ')']))
    };
    if super::super::xpath_string_literal(expression).is_none()
        && !expression
            .split_once('=')
            .is_some_and(|(left, right)| plain(left) && plain(right))
    {
        return None;
    }
    super::boolean_expression_compiler::compile(
        document,
        element,
        expression,
        location,
        crate::xslt::golden_semantics_experiment::StringComparison::Codepoint,
        true,
    )
    .ok()
}

fn literal_numeric_condition(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    if matches!(version, LocalVersion::ModernWitness(_)) {
        return None;
    }
    let unsigned = !expression.is_empty()
        && expression.bytes().all(|byte| byte.is_ascii_digit())
        && expression.parse::<u32>().is_ok();
    let comparison = expression
        .split_once('=')
        .or_else(|| expression.split_once('>'))
        .is_some_and(|(left, right)| {
            [left, right].into_iter().all(|operand| {
                crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(operand)
                    .is_some_and(f64::is_finite)
            })
        });
    let unsigned_literal = |s: &str| {
        !s.trim().is_empty()
            && s.trim().bytes().all(|b| b.is_ascii_digit())
            && s.trim().parse::<u32>().is_ok()
    };
    let literal_arithmetic_equality = expression.len() <= 4096
        && expression.split_once('=').is_some_and(|(sum, result)| {
            unsigned_literal(result)
                && sum
                    .split_once('+')
                    .or_else(|| {
                        sum.split_once(" mod ").filter(|(_, divisor)| {
                            divisor.trim().parse::<u32>().is_ok_and(|value| value > 0)
                        })
                    })
                    .is_some_and(|(left, right)| unsigned_literal(left) && unsigned_literal(right))
        });
    let literal_round_greater = expression.split_once('>').is_some_and(|(left, right)| {
        unsigned_literal(right)
            && left
                .trim()
                .strip_prefix("round(")
                .and_then(|s| s.strip_suffix(')'))
                .is_some_and(|argument| {
                    let argument = argument.trim();
                    unsigned_literal(argument)
                        || argument.split_once('.').is_some_and(|(whole, fraction)| {
                            unsigned_literal(whole)
                                && !fraction.is_empty()
                                && fraction.len() <= 6
                                && fraction.bytes().all(|b| b.is_ascii_digit())
                        })
                })
    });
    if !unsigned && !comparison && !literal_arithmetic_equality && !literal_round_greater {
        return None;
    }
    super::boolean_expression_compiler::compile(
        document,
        element,
        expression,
        location,
        crate::xslt::golden_semantics_experiment::StringComparison::Codepoint,
        true,
    )
    .ok()
}

fn focus_equality(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    if matches!(version, LocalVersion::ModernWitness(_)) {
        return None;
    }
    let (left, right) = expression
        .split_once("!=")
        .or_else(|| expression.split_once('='))?;
    let unsigned = |value: &str| {
        !value.is_empty()
            && value.bytes().all(|byte| byte.is_ascii_digit())
            && value.parse::<u32>().is_ok()
    };
    let literal_equality = !expression.contains('!')
        && ((matches!(left.trim(), "position()" | "last()") && unsigned(right.trim()))
            || (unsigned(left.trim()) && matches!(right.trim(), "position()" | "last()")));
    let middle_position = matches!(version, LocalVersion::LegacyNormal)
        && !expression.contains('!')
        && left.trim() == "position()"
        && right.trim() == "ceiling(last() div 2)";
    if !middle_position
        && !literal_equality
        && !matches!(
            (left.trim(), right.trim()),
            ("position()", "last()") | ("last()", "position()")
        )
    {
        return None;
    }
    super::boolean_expression_compiler::compile(
        document,
        element,
        expression,
        location,
        crate::xslt::golden_semantics_experiment::StringComparison::Codepoint,
        true,
    )
    .ok()
}

fn validate_attributes(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
) -> Result<(), CompileFailure> {
    let has_test =
        is_xslt_element(document, element, "if") || is_xslt_element(document, element, "when");
    if matches!(version, LocalVersion::ModernWitness(_)) {
        return require_probe_attribute_set(document, element, if has_test { "test" } else { "" });
    }
    for attribute in document.attributes(element) {
        let name = document.name(*attribute).expect("attribute name");
        if name.namespace.is_some()
            || matches!(
                name.local.as_str(),
                "version"
                    | "default-mode"
                    | "default-collation"
                    | "xpath-default-namespace"
                    | "exclude-result-prefixes"
            )
        {
            return Err(refusal(document, *attribute));
        }
        if has_test && name.local == "test" {
            continue;
        }
        if matches!(version, LocalVersion::LegacyNormal) {
            return Err(invalid(
                "XTSE0090",
                "unknown conditional attribute outside forward compatibility",
                document.location(*attribute),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "conditional_integration_tests.rs"]
mod tests;

// Admission only; count navigation and conditional execution remain shared.
fn child_count_equality(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    if matches!(version, LocalVersion::ModernWitness(_)) {
        return None;
    }
    let (left, right) = expression.split_once('=')?;
    let right = right.trim();
    if left.trim() != "count(./*)"
        || right.is_empty()
        || !right.bytes().all(|b| b.is_ascii_digit())
        || right.parse::<u32>().is_err()
    {
        return None;
    }
    super::boolean_expression_compiler::compile(
        document,
        element,
        expression,
        location,
        crate::xslt::golden_semantics_experiment::StringComparison::Codepoint,
        true,
    )
    .ok()
}

fn position_ordered(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    if expression.len() > 4096 || matches!(version, LocalVersion::ModernWitness(_)) {
        return None;
    }
    let (left, right) = ["<=", ">=", "<", ">"]
        .into_iter()
        .find_map(|operator| expression.split_once(operator))?;
    let unsigned = |value: &str| {
        !value.is_empty()
            && value.bytes().all(|byte| byte.is_ascii_digit())
            && value.parse::<u32>().is_ok()
    };
    if !((left.trim() == "position()" && unsigned(right.trim()))
        || (unsigned(left.trim()) && right.trim() == "position()"))
    {
        return None;
    }
    super::boolean_expression_compiler::compile(
        document,
        element,
        expression,
        location,
        crate::xslt::golden_semantics_experiment::StringComparison::Codepoint,
        true,
    )
    .ok()
}

fn child_numeric_less(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    if expression.len() > 4096 || matches!(version, LocalVersion::ModernWitness(_)) {
        return None;
    }
    let (child, literal) = expression.split_once('<')?;
    let literal = literal.trim();
    if !super::super::is_ascii_ncname(child.trim())
        || literal.is_empty()
        || !literal.bytes().all(|byte| byte.is_ascii_digit())
        || literal.parse::<u32>().is_err()
    {
        return None;
    }
    super::boolean_expression_compiler::compile(
        document,
        element,
        expression,
        location,
        crate::xslt::golden_semantics_experiment::StringComparison::Codepoint,
        true,
    )
    .ok()
}

fn context_name_condition(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    if matches!(version, LocalVersion::ModernWitness(_)) || expression.len() > 4096 {
        return None;
    }
    super::boolean_expression_compiler::parse_context_name_comparison(expression)?;
    super::boolean_expression_compiler::compile(
        document,
        element,
        expression,
        location,
        crate::xslt::golden_semantics_experiment::StringComparison::Codepoint,
        true,
    )
    .ok()
}

fn context_string_inequality(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    if matches!(version, LocalVersion::ModernWitness(_)) || expression.len() > 4096 {
        return None;
    }
    let (_, equal) =
        super::boolean_expression_compiler::parse_context_string_comparison(expression)?;
    if equal {
        return None;
    }
    super::boolean_expression_compiler::compile(
        document,
        element,
        expression,
        location,
        crate::xslt::golden_semantics_experiment::StringComparison::Codepoint,
        true,
    )
    .ok()
}
