//! Selected key admission only; indexing, lookup and dispatch remain shared.
#[cfg(test)]
use super::*;
#[cfg(not(test))]
use super::{
    CompileFailure, Document, LocalVersion, NodeId, ensure_no_meaningful_children, is_ascii_ncname,
    refusal, required_attribute, validate_value_binding, value_expression_compiler,
    xpath_string_literal,
};
use crate::xslt::golden_semantics_experiment::Xslt10KeyLookup;

pub(super) fn validate_declaration(
    document: &Document,
    element: NodeId,
) -> Result<(), CompileFailure> {
    for attribute in document.attributes(element) {
        let name = document.name(*attribute).expect("attribute");
        if name.namespace.is_some() || !matches!(name.local.as_str(), "name" | "match" | "use") {
            return Err(refusal(document, *attribute));
        }
    }
    if !is_ascii_ncname(required_attribute(document, element, None, "name")?)
        || !is_ascii_ncname(required_attribute(document, element, None, "match")?)
        || !is_ascii_ncname(
            required_attribute(document, element, None, "use")?
                .strip_prefix('@')
                .unwrap_or(required_attribute(document, element, None, "use")?),
        )
    {
        return Err(refusal(document, element));
    }
    ensure_no_meaningful_children(document, element, "xsl:key")
}

pub(super) fn lookup(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    bindings: &[String],
) -> Result<Option<Xslt10KeyLookup>, CompileFailure> {
    if matches!(version, LocalVersion::ModernWitness(_)) {
        return Ok(None);
    }
    let Some((key, value)) = expression
        .trim()
        .strip_prefix("key(")
        .and_then(|value| value.strip_suffix(')'))
        .and_then(|args| args.split_once(','))
    else {
        return Ok(None);
    };
    if !xpath_string_literal(key.trim()).is_some_and(is_ascii_ncname) {
        return Ok(None);
    }
    let value = value.trim();
    if let Some(name) = value.strip_prefix('$').filter(|name| is_ascii_ncname(name)) {
        validate_value_binding(document, element, name, bindings)?;
    } else if !value.strip_prefix('@').is_some_and(is_ascii_ncname) {
        return Ok(None);
    }
    value_expression_compiler::compile_xslt10_literal_key_lookup(
        document,
        element,
        expression,
        document.location(element),
    )
    .map(Some)
}

pub(super) fn literal_value(expression: &str, version: LocalVersion) -> bool {
    if matches!(version, LocalVersion::ModernWitness(_)) || expression.len() > 4096 {
        return false;
    }
    if let Some(arguments) = expression
        .trim()
        .strip_prefix("count(key(")
        .and_then(|s| s.strip_suffix("))"))
    {
        return literal_arguments(arguments);
    }
    if let Some(arguments) = expression.trim().strip_prefix("key(").and_then(|s| {
        s.strip_suffix(")[last()]")
            .or_else(|| s.strip_suffix(")[last()=position()]"))
    }) {
        return literal_arguments(arguments);
    }
    literal_child(expression, false)
}

pub(super) fn dispatch_lookup(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    bindings: &[String],
) -> Result<Option<Xslt10KeyLookup>, CompileFailure> {
    if !matches!(version, LocalVersion::ModernWitness(_))
        && expression.len() <= 4096
        && literal_child(expression, true)
    {
        // Sorts and parameters are legal apply-templates children, but
        // outside this select-only dispatch shape.
        if !document.children(element).is_empty() {
            return Err(refusal(document, element));
        }
        return value_expression_compiler::compile_xslt10_literal_key_lookup(
            document,
            element,
            expression,
            document.location(element),
        )
        .map(Some);
    }
    lookup(document, element, expression, version, bindings)
}

// Dispatch admits only a numeric position. Value-of also allows an
// unfiltered child step and the explicit position() equality spelling.
fn literal_child(expression: &str, dispatch: bool) -> bool {
    let Some((arguments, child)) = expression
        .trim()
        .strip_prefix("key(")
        .and_then(|s| s.rsplit_once('/'))
    else {
        return false;
    };
    if !is_ascii_ncname(child) || (dispatch && !child.is_ascii()) {
        return false;
    }
    let arguments = if let Some((call, index)) = arguments.rsplit_once(")[") {
        let Some(index) = index.strip_suffix(']') else {
            return false;
        };
        let index = if dispatch {
            index
        } else {
            index.strip_prefix("position()=").unwrap_or(index)
        };
        if !index.bytes().all(|b| b.is_ascii_digit())
            || !index.parse::<u16>().is_ok_and(|n| (1..=1024).contains(&n))
        {
            return false;
        }
        call
    } else {
        if dispatch {
            return false;
        }
        let Some(call) = arguments.strip_suffix(')') else {
            return false;
        };
        call
    };
    literal_key_name(arguments).is_some_and(|name| !dispatch || name.is_ascii())
}

fn literal_arguments(arguments: &str) -> bool {
    literal_key_name(arguments).is_some()
}

fn literal_key_name(arguments: &str) -> Option<&str> {
    let arguments = crate::xpath::static_string_experiment::split_arguments(arguments, 2)?;
    let [key, value] = arguments.as_slice() else {
        return None;
    };
    xpath_string_literal(value.trim())?;
    xpath_string_literal(key.trim()).filter(|name| is_ascii_ncname(name))
}

pub(super) fn literal_iteration(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
) -> Result<Option<Xslt10KeyLookup>, CompileFailure> {
    if matches!(version, LocalVersion::ModernWitness(_))
        || expression.len() > 4096
        || !expression
            .trim()
            .strip_prefix("key(")
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(literal_arguments)
    {
        return Ok(None);
    }
    value_expression_compiler::compile_xslt10_literal_key_lookup(
        document,
        element,
        expression,
        document.location(element),
    )
    .map(Some)
}
