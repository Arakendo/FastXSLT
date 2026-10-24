//! Bounded selected-profile call timing; shared Boolean IR/runtime, no evaluator.
#[cfg(test)]
use super::*;
#[cfg(not(test))]
use super::{
    BooleanExpression, CompileFailure, Instruction, LocalVersion, SourceLocation,
    boolean_expression_compiler, direct_literal_property_arity_error, invalid, is_ascii_ncname,
};

pub(super) fn text_result(
    condition: BooleanExpression,
    location: &SourceLocation,
    disable_output_escaping: bool,
) -> Instruction {
    let text = |value: &str| Instruction::Text {
        value: value.to_owned(),
        disable_output_escaping,
        location: location.clone(),
    };
    Instruction::Choose {
        branches: vec![crate::xslt::golden_semantics_experiment::ChooseBranch {
            #[cfg(test)]
            condition_reference: location.clone(),
            test: condition,
            body: vec![text("true")],
        }],
        otherwise: vec![text("false")],
        location: location.clone(),
    }
}

// Reuse the bounded parser without admitting its dynamic leaves or changing
// error timing for expressions outside this constant-only slice.
fn constant_value(
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    fn constant(value: &BooleanExpression) -> bool {
        match value {
            BooleanExpression::Constant(_) => true,
            BooleanExpression::And { left, right } | BooleanExpression::Or { left, right } => {
                constant(left) && constant(right)
            }
            BooleanExpression::Not(value) => constant(value),
            _ => false,
        }
    }
    if expression.len() > 4096 || matches!(version, LocalVersion::ModernWitness(_)) {
        return None;
    }
    let (value, _) = parse(expression, location, version, 0, &|_| None)?;
    constant(&value).then_some(value)
}

pub(super) fn value_with_leaf(
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
    bindings: &[String],
    static_leaf: &impl Fn(&str) -> Option<BooleanExpression>,
) -> Result<Option<BooleanExpression>, CompileFailure> {
    Ok(
        compile_with_leaf(expression, version, location, bindings, static_leaf)?
            .or_else(|| constant_value(expression, version, location))
            .or_else(|| source_boolean_value(expression, version, location)),
    )
}

fn source_boolean_value(
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
) -> Option<BooleanExpression> {
    if expression.len() > 4096 || matches!(version, LocalVersion::ModernWitness(_)) {
        return None;
    }
    let path = expression
        .trim()
        .strip_prefix("boolean(")?
        .strip_suffix(')')?
        .trim();
    if !path.split('/').all(is_ascii_ncname) {
        return None;
    }
    let (value, _) = parse(expression, location, version, 0, &|_| None)?;
    matches!(value, BooleanExpression::NodeExists(_)).then_some(value)
}

#[cfg(test)]
pub(super) fn compile(
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
    bindings: &[String],
) -> Result<Option<BooleanExpression>, CompileFailure> {
    compile_with_leaf(expression, version, location, bindings, &|_| None)
}

pub(super) fn compile_with_leaf(
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
    bindings: &[String],
    static_leaf: &impl Fn(&str) -> Option<BooleanExpression>,
) -> Result<Option<BooleanExpression>, CompileFailure> {
    compile_bounded(expression, version, location, bindings, true, static_leaf)
}

pub(super) fn condition(
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
    bindings: &[String],
    static_leaf: &impl Fn(&str) -> Option<BooleanExpression>,
) -> Result<Option<BooleanExpression>, CompileFailure> {
    compile_bounded(expression, version, location, bindings, false, static_leaf)
}

fn compile_bounded(
    expression: &str,
    version: LocalVersion,
    location: &SourceLocation,
    bindings: &[String],
    require_call: bool,
    static_leaf: &impl Fn(&str) -> Option<BooleanExpression>,
) -> Result<Option<BooleanExpression>, CompileFailure> {
    // Private admission bounds, not supported XPath or host-policy limits.
    if expression.len() > 4096 {
        return Ok(None);
    }
    let Some((value, contains_call)) = parse(expression, location, version, 0, static_leaf) else {
        return Ok(None);
    };
    if require_call && !contains_call {
        return Ok(None);
    }
    if let Some(name) = unbound_variable(&value, bindings) {
        return Err(invalid(
            "XPST0008",
            format!("unbound variable: ${name}"),
            location,
        ));
    }
    if contains_arity_error(&value) && !matches!(version, LocalVersion::LegacyForward) {
        return Err(invalid(
            "XPST0017",
            "system-property requires exactly one argument",
            location,
        ));
    }
    Ok(Some(value))
}

fn contains_arity_error(value: &BooleanExpression) -> bool {
    match value {
        BooleanExpression::Xslt10DeferredFailure {
            code: "XPST0017", ..
        } => true,
        BooleanExpression::And { left, right } | BooleanExpression::Or { left, right } => {
            contains_arity_error(left) || contains_arity_error(right)
        }
        BooleanExpression::Not(value) => contains_arity_error(value),
        _ => false,
    }
}

// Static lexical resolution visits both operands, independently of runtime
// short circuit. Do this only after the complete bounded grammar is admitted.
fn unbound_variable<'a>(value: &'a BooleanExpression, bindings: &[String]) -> Option<&'a str> {
    match value {
        BooleanExpression::Xslt10VariableNumericComparison { left, right, .. } => [left, right]
            .into_iter()
            .find(|name| !bindings.contains(name))
            .map(String::as_str),
        BooleanExpression::VariableEffectiveBooleanValue(name)
        | BooleanExpression::Xslt10ChildAttributeVariableEquals { variable: name, .. } => {
            (!bindings.contains(name)).then_some(name.as_str())
        }
        BooleanExpression::And { left, right } | BooleanExpression::Or { left, right } => {
            unbound_variable(left, bindings).or_else(|| unbound_variable(right, bindings))
        }
        BooleanExpression::Not(value) => unbound_variable(value, bindings),
        _ => None,
    }
}

fn parse(
    expression: &str,
    location: &SourceLocation,
    version: LocalVersion,
    depth: usize,
    static_leaf: &impl Fn(&str) -> Option<BooleanExpression>,
) -> Option<(BooleanExpression, bool)> {
    if depth >= 32 {
        return None;
    }
    let expression = boolean_expression_compiler::strip_enclosing_parentheses(expression.trim());
    for (parts, conjunction) in [
        (
            boolean_expression_compiler::split_top_level_or(expression),
            false,
        ),
        (
            boolean_expression_compiler::split_top_level_and(expression),
            true,
        ),
    ] {
        if let Some((left, right)) = parts {
            let (left, left_call) = parse(left, location, version, depth + 1, static_leaf)?;
            let (right, right_call) = parse(right, location, version, depth + 1, static_leaf)?;
            let (left, right) = (Box::new(left), Box::new(right));
            return Some((
                if conjunction {
                    BooleanExpression::And { left, right }
                } else {
                    BooleanExpression::Or { left, right }
                },
                left_call || right_call,
            ));
        }
    }
    if matches!(
        version,
        LocalVersion::LegacyNormal | LocalVersion::LegacyForward
    ) && let Some((function, code)) =
        super::super::xslt10_static_introspection_compiler::numeric_literal_qname_error(expression)
    {
        return Some((
            BooleanExpression::Xslt10DeferredFailure {
                code,
                detail: format!(
                    "{function} argument converts to a string that is not a valid QName"
                ),
                location: location.clone(),
            },
            true,
        ));
    }
    if direct_literal_property_arity_error(expression) {
        return Some((
            BooleanExpression::Xslt10DeferredFailure {
                code: "XPST0017",
                detail: "system-property requires exactly one argument".to_owned(),
                location: location.clone(),
            },
            true,
        ));
    }
    for (name, negate) in [("not(", true), ("boolean(", false)] {
        if let Some(argument) = expression
            .strip_prefix(name)
            .and_then(|s| s.strip_suffix(')'))
        {
            let (value, call) = parse(argument, location, version, depth + 1, static_leaf)?;
            return Some((
                if negate {
                    BooleanExpression::Not(Box::new(value))
                } else {
                    value
                },
                call,
            ));
        }
    }
    if let Some(value) = static_leaf(expression) {
        return Some((value, true));
    }
    dynamic_leaf(expression, location, version)
}

fn dynamic_leaf(
    expression: &str,
    location: &SourceLocation,
    version: LocalVersion,
) -> Option<(BooleanExpression, bool)> {
    if !matches!(version, LocalVersion::ModernWitness(_))
        && let Some(value @ BooleanExpression::Xslt10VariableNumericComparison { .. }) =
            boolean_expression_compiler::compile_xslt10_variable_numeric_comparison(
                expression, true,
            )
    {
        return Some((value, true));
    }
    if matches!(
        version,
        LocalVersion::LegacyNormal | LocalVersion::LegacyForward
    ) && let Some(value) =
        boolean_expression_compiler::compile_child_attribute_variable_string_path(expression, true)
    {
        return Some((value, true));
    }
    if matches!(expression, "true()" | "false()") {
        return Some((BooleanExpression::Constant(expression == "true()"), false));
    }
    if let Some(name) = expression
        .strip_prefix('$')
        .filter(|name| is_ascii_ncname(name))
    {
        return Some((
            BooleanExpression::VariableEffectiveBooleanValue(name.to_owned()),
            false,
        ));
    }
    // Dynamic source truth, not compile-time folding of a known branch. Keep
    // qualified names and other predicates/calls guarded. The selected legacy
    // document-rooted descendant leaf uses the same charged path evaluator.
    let descendant = matches!(
        version,
        LocalVersion::LegacyNormal | LocalVersion::LegacyForward
    ) && expression.strip_prefix("//").is_some_and(is_ascii_ncname);
    if !descendant && !expression.split('/').all(is_ascii_ncname) {
        return None;
    }
    let path =
        crate::xpath::path_experiment::parse_location_path(expression, location.clone()).ok()?;
    Some((BooleanExpression::NodeExists(path), false))
}
