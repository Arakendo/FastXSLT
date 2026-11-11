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
        if is_if
            && !matches!(version, LocalVersion::ModernWitness(_))
            && expression.len() <= 4096
            && expression
                .strip_prefix("following-sibling::")
                .is_some_and(super::super::is_ascii_ncname)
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
                    .or_else(|| focus_equality(document, element, expression, version, location))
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
    if !operand(left, right) && !operand(right, left) {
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
    if !unsigned && !comparison {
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
    if !literal_equality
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
