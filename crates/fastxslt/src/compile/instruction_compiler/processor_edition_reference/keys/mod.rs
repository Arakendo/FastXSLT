//! Selected key admission only; indexing, lookup and dispatch remain shared.
#[cfg(test)]
use super::*;
#[cfg(not(test))]
use super::{
    CompileFailure, Document, LocalVersion, NodeId, ensure_no_meaningful_children, is_ascii_ncname,
    named_child_pair, refusal, required_attribute, validate_value_binding,
    value_expression_compiler, xpath_string_literal,
};
use crate::xslt::golden_semantics_experiment::Xslt10KeyLookup;

pub(super) fn validate_declaration(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    standalone: bool,
) -> Result<(), CompileFailure> {
    for attribute in document.attributes(element) {
        let name = document.name(*attribute).expect("attribute");
        if name.namespace.is_some() || !matches!(name.local.as_str(), "name" | "match" | "use") {
            return Err(refusal(document, *attribute));
        }
    }
    let name = required_attribute(document, element, None, "name")?;
    let qualified = super::bound_prefixed_qname(document, element, name);
    if !is_ascii_ncname(name) && !qualified {
        return Err(refusal(document, element));
    }
    let pattern = required_attribute(document, element, None, "match")?;
    if standalone
        && matches!(version, LocalVersion::LegacyNormal)
        && !qualified
        && name.is_ascii()
        && name.len() <= 4096
        && pattern.len() <= 4096
        && pattern.is_ascii()
        && pattern.split('/').count() == 3
        && pattern.split('/').all(is_ascii_ncname)
        && super::optional_attribute(document, element, None, "use").is_some_and(|usage| {
            usage.len() <= 4096
                && usage.is_ascii()
                && usage.strip_prefix("../").is_some_and(is_ascii_ncname)
        })
    {
        return ensure_no_meaningful_children(document, element, "xsl:key");
    }
    let filtered = matches!(version, LocalVersion::LegacyNormal)
        && !qualified
        && pattern.len() <= 4096
        && pattern.is_ascii()
        && super::value_admission::child_attribute_equality(pattern);
    if !filtered && !is_ascii_ncname(pattern) && !named_child_union(pattern) {
        return Err(refusal(document, element));
    }
    let usage = required_attribute(document, element, None, "use")?;
    if qualified
        && !(pattern.is_ascii()
            && is_ascii_ncname(pattern)
            && usage.is_ascii()
            && is_ascii_ncname(usage))
    {
        return Err(refusal(document, element));
    }
    let direct_text = usage == "text()" && is_ascii_ncname(pattern);
    let simple_key = !qualified
        && name.is_ascii()
        && pattern.is_ascii()
        && (filtered || is_ascii_ncname(pattern))
        && usage.len() <= 4096
        && usage.is_ascii();
    let child_pair =
        simple_key && matches!(version, LocalVersion::LegacyNormal) && named_child_pair(usage);
    if filtered && !child_pair {
        return Err(refusal(document, element));
    }
    let standalone_path = standalone
        && simple_key
        && !filtered
        && matches!(version, LocalVersion::LegacyNormal)
        && (named_child_union(usage) || usage.strip_prefix(".//").is_some_and(is_ascii_ncname));
    let scalar = simple_key
        && (xpath_string_literal(usage).is_some()
            || crate::xpath::constant_numeric_experiment::number_function_call(usage)
                .is_some_and(is_ascii_ncname));
    if !direct_text
        && !standalone_path
        && !child_pair
        && !scalar
        && !is_ascii_ncname(usage.strip_prefix('@').unwrap_or(usage))
    {
        return Err(refusal(document, element));
    }
    ensure_no_meaningful_children(document, element, "xsl:key")
}

fn named_child_union(value: &str) -> bool {
    value.len() <= 4096
        && value.is_ascii()
        && (2..=3).contains(&value.split('|').count())
        && value.split('|').all(|arm| is_ascii_ncname(arm.trim()))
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

pub(super) fn literal_value(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
) -> bool {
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
    if matches!(version, LocalVersion::LegacyNormal)
        && let Some((arguments, tail)) = expression
            .trim()
            .strip_prefix("key(")
            .and_then(|s| s.rsplit_once(")/"))
        && named_child_pair(tail)
        && literal_key_name(arguments).is_some_and(str::is_ascii)
    {
        return true;
    }
    literal_child(expression, Some((document, element)))
        || literal_key_with_named_tail(expression.trim(), "/@")
}

pub(super) fn dispatch_union(expression: &str, version: LocalVersion) -> Option<[&str; 2]> {
    if matches!(version, LocalVersion::ModernWitness(_))
        || expression.len() > 4096
        || !expression.contains('|')
    {
        return None;
    }
    let arms = super::super::super::split_top_level_union(expression)?;
    let [left, right] = arms.as_slice() else {
        return None;
    };
    let named_child = |arm: &str| {
        arm.trim()
            .strip_prefix("child::")
            .is_some_and(|name| name.is_ascii() && is_ascii_ncname(name))
    };
    let admitted = match (literal_key(left), literal_key(right)) {
        (true, true) => true,
        (true, false) => named_child(right),
        (false, true) => named_child(left),
        (false, false) => false,
    };
    admitted.then_some([left, right])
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
        && (literal_child(expression, None)
            || (document.children(element).is_empty()
                && (literal_key(expression)
                    || literal_key_with_named_tail(expression.trim(), "/"))))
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

// This positioned dispatch route requires a numeric position. Value-of also allows an
// unfiltered child step and the explicit position() equality spelling.
fn literal_child(expression: &str, value_site: Option<(&Document, NodeId)>) -> bool {
    let dispatch = value_site.is_none();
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
        let Some((document, element)) = value_site else {
            return false;
        };
        let Some((name, value)) = arguments.strip_suffix(')').and_then(static_name_arguments)
        else {
            return false;
        };
        if value.is_ascii() && static_numeric_argument(value) {
            return child.is_ascii() && name.is_ascii() && is_ascii_ncname(name);
        }
        return xpath_string_literal(value).is_some()
            && (is_ascii_ncname(name)
                || (child.is_ascii() && super::bound_prefixed_qname(document, element, name)));
    };
    literal_key_name(arguments).is_some_and(|name| !dispatch || name.is_ascii())
}

// Only classify spelling. The shared expression compiler folds the argument.
fn static_numeric_argument(value: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if value.bytes().filter(u8::is_ascii_digit).count() > 15 {
        return false;
    }
    if let Some((left, right)) = value.split_once('+') {
        return digits(left.trim_end()) && digits(right.trim_start());
    }
    if let Some((whole, fraction)) = value.split_once('.') {
        return digits(whole) && digits(fraction);
    }
    digits(value)
}

fn literal_arguments(arguments: &str) -> bool {
    literal_key_name(arguments).is_some()
}

fn literal_key_name(arguments: &str) -> Option<&str> {
    let (name, value) = named_arguments(arguments)?;
    xpath_string_literal(value)?;
    Some(name)
}

pub(super) fn child_sort_lookup(select: &str) -> bool {
    select.len() <= 4096
        && select.is_ascii()
        && select
            .strip_prefix("key(")
            .and_then(|s| s.strip_suffix(')'))
            .and_then(named_arguments)
            .is_some_and(|(_, child)| is_ascii_ncname(child))
}

fn named_arguments(arguments: &str) -> Option<(&str, &str)> {
    static_name_arguments(arguments).filter(|(name, _)| is_ascii_ncname(name))
}

fn static_name_arguments(arguments: &str) -> Option<(&str, &str)> {
    let arguments = crate::xpath::static_string_experiment::split_arguments(arguments, 2)?;
    let [key, value] = arguments.as_slice() else {
        return None;
    };
    let name = xpath_string_literal(key.trim())?;
    Some((name, value.trim()))
}

fn literal_key(expression: &str) -> bool {
    expression
        .trim()
        .strip_prefix("key(")
        .and_then(|call| call.strip_suffix(')'))
        .is_some_and(literal_arguments)
}

pub(super) fn literal_lookup(expression: &str, version: LocalVersion) -> bool {
    !matches!(version, LocalVersion::ModernWitness(_))
        && expression.len() <= 4096
        && literal_key(expression)
}

// Split only the final tail so a quoted lookup value can contain slashes.
fn literal_key_with_named_tail(expression: &str, separator: &str) -> bool {
    expression
        .rsplit_once(separator)
        .is_some_and(|(call, name)| {
            name.is_ascii() && is_ascii_ncname(name) && call.ends_with(')') && literal_key(call)
        })
}

pub(super) fn descendant_match_pattern(
    expression: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xslt::golden_semantics_experiment::MatchPattern;
    let MatchPattern::Xslt10KeyLookup(lookup) = pattern else {
        return false;
    };
    expression.len() <= 4096
        && expression.is_ascii()
        && lookup.predicate.is_none()
        && lookup.tail.as_ref().is_some_and(|path| {
            expression.rsplit_once("//").is_some_and(|(call, tail)| {
                literal_key(call)
                    && (path.is_named_descendant_with_child_attribute_prefix()
                        || path.is_descendant_pair_with_child_attribute_then_child_value()
                        || (path.has_no_predicates() && named_child_pair(tail)))
            })
        })
}

pub(super) fn static_pattern(
    expression: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xslt::golden_semantics_experiment::MatchPattern;
    let MatchPattern::Xslt10KeyLookup(lookup) = pattern else {
        return false;
    };
    expression.len() <= 4096
        && lookup.predicate.is_none()
        && if lookup.tail.is_some() {
            literal_key_with_named_tail(expression, "//")
                || literal_key_with_named_tail(expression, "/")
        } else {
            literal_key(expression)
        }
}

pub(super) fn iteration(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    scope: super::StaticBindings<'_>,
) -> Result<Option<Xslt10KeyLookup>, CompileFailure> {
    if matches!(version, LocalVersion::ModernWitness(_)) || expression.len() > 4096 {
        return Ok(None);
    }
    let descendant_tail = literal_key_with_named_tail(expression.trim(), "//");
    let admitted_call = expression
        .trim()
        .strip_prefix("key(")
        .and_then(|call| call.strip_suffix(')'))
        .and_then(named_arguments)
        .is_some_and(|(name, value)| {
            xpath_string_literal(value).is_some()
                || (matches!(version, LocalVersion::LegacyNormal)
                    && name.is_ascii()
                    && (1..=15).contains(&value.len())
                    && value.bytes().all(|b| b.is_ascii_digit()))
                || (expression.is_ascii()
                    && matches!(scope.iteration_variable(value, version), Some((_, 1)))
                    && !document
                        .children(element)
                        .iter()
                        .any(|&child| super::is_xslt_element(document, child, "sort")))
                || literal_key_with_named_tail(value, "/")
                || value
                    .strip_prefix("*//")
                    .is_some_and(|name| name.is_ascii() && is_ascii_ncname(name))
        });
    if !descendant_tail && !admitted_call {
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
