//! Selected-processor argument eligibility and shared named-call lowering.
//! No runtime, module linking, or host policy belongs here.
#[cfg(test)]
use super::*;
#[cfg(not(test))]
use super::{
    CompileFailure, Document, Instruction, LocalVersion, NodeId, NodeKind, compile_apply_imports,
    compile_apply_templates, compiler, ensure_no_meaningful_children, invalid, is_ascii_ncname,
    is_xslt_element, lower_selected_value_of, meaningful_children, optional_attribute, refusal,
    require_probe_attribute_set, required_attribute, selected_keys, template_invocation_compiler,
    value_of, xpath_string_literal,
};

#[cfg(test)]
mod tests;

mod selection_admission;
mod source_parameter;
pub(super) use source_parameter::source_parameter_rule;

pub(super) fn compile(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    scope: super::StaticBindings<'_>,
) -> Result<Instruction, CompileFailure> {
    let (bindings, globals) = (scope.locals, scope.globals);
    if is_xslt_element(document, element, "apply-imports") {
        // Legacy apply-imports has no parameters or body. Modern with-param
        // semantics must not enter through the shared invocation compiler.
        require_probe_attribute_set(document, element, "")?;
        ensure_no_meaningful_children(document, element, "xsl:apply-imports")?;
        return compile_apply_imports(document, element);
    }
    let named = is_xslt_element(document, element, "call-template");
    if !named
        && let Some(expression) = optional_attribute(document, element, None, "select")
        && let Some(lookup) =
            selected_keys::dispatch_lookup(document, element, expression, version, bindings)?
    {
        require_probe_attribute_set(document, element, "select")?;
        ensure_no_meaningful_children(document, element, "xsl:apply-templates")?;
        return template_invocation_compiler::compile_apply_templates_with_selection(
            document,
            element,
            &mut |_, _, _, _| {
                Ok(
                    crate::xslt::golden_semantics_experiment::ApplySelection::Xslt10KeyLookup(
                        Box::new(lookup.clone()),
                    ),
                )
            },
        );
    }
    if named {
        require_probe_attribute_set(document, element, "name")?;
    } else {
        validate_dispatch_attributes(document, element, version)?;
        if let Some(select) = optional_attribute(document, element, None, "select")
            && let Some(instruction) =
                compile_dispatch_selection(document, element, select, version, scope)?
        {
            return Ok(instruction);
        }
    }
    if !named
        && let Some(instruction) = super::selected_sorting::compile_apply(
            document,
            element,
            matches!(version, LocalVersion::LegacyNormal).then_some(super::StaticBindings {
                proven_slots: &[],
                locals: bindings,
                globals,
            }),
        )?
    {
        return Ok(instruction);
    }
    validate_arguments(document, element, named, version, bindings, globals)?;
    if named {
        template_invocation_compiler::compile_call_template_with_content(
            document,
            element,
            &mut |document, argument| {
                compile_content(document, argument, version, bindings, globals)
            },
        )
    } else {
        compile_apply_templates(document, element)
    }
}

fn literal_id_child_dispatch(select: &str, max_steps: usize) -> bool {
    if select.len() > 4096 {
        return false;
    }
    let Some((argument, path)) = select.strip_prefix("id(").and_then(|s| s.rsplit_once(")/"))
    else {
        return false;
    };
    xpath_string_literal(argument).is_some()
        && (1..=max_steps).contains(&path.split('/').count())
        && path.split('/').all(is_ascii_ncname)
}

fn literal_id_dispatch_union(select: &str, version: LocalVersion) -> Option<Vec<&str>> {
    if matches!(version, LocalVersion::ModernWitness(_))
        || select.len() > 4096
        || !select.starts_with("id(")
        || !select.contains('|')
    {
        return None;
    }
    let arms = super::super::super::split_top_level_union(select)?;
    (arms.len() == 3
        && arms.iter().all(|arm| {
            let arm = arm.trim();
            arm.strip_prefix("id(")
                .and_then(|s| s.strip_suffix(')'))
                .is_some_and(|argument| xpath_string_literal(argument).is_some())
                || literal_id_child_dispatch(arm, 1)
        }))
    .then_some(arms)
}

// A handled selector supplies its own lowering. Ordinary selectors continue
// through the common sort and argument checks in the caller.
fn compile_dispatch_selection(
    document: &Document,
    element: NodeId,
    select: &str,
    version: LocalVersion,
    scope: super::StaticBindings<'_>,
) -> Result<Option<Instruction>, CompileFailure> {
    if document.attributes(element).len() == 1 && selected_keys::literal_lookup(select, version) {
        return super::selected_sorting::compile_literal_key_dispatch(document, element).map(Some);
    }
    if document.attributes(element).len() == 1 && document.children(element).is_empty() {
        let compile_union = |arms: &[&str]| {
            template_invocation_compiler::compile_apply_templates_with_selection(
                document,
                element,
                &mut |doc, node, _, location| {
                    template_invocation_compiler::compile_xslt10_apply_union(
                        doc, node, arms, &location,
                    )
                },
            )
            .map(Some)
        };
        if matches!(version, LocalVersion::LegacyNormal)
            && let Some(arms) = selection_admission::local_dispatch_union(select, scope)
                .or_else(|| selection_admission::two_arm_dispatch_union(select))
        {
            return compile_union(&arms);
        }
        if matches!(version, LocalVersion::LegacyNormal)
            && let Some(arms) = selection_admission::mixed_path_union(select)
        {
            return compile_union(&arms);
        }
        if let Some(arms) = selected_keys::dispatch_union(select, version) {
            return compile_union(&arms);
        }
        if let Some(arms) = literal_id_dispatch_union(select, version) {
            return compile_union(&arms);
        }
    }
    if (super::selected_id_lookup(select) || literal_id_child_dispatch(select, 3))
        && matches!(
            version,
            LocalVersion::LegacyNormal | LocalVersion::LegacyForward
        )
        && document.attributes(element).len() == 1
        && document.children(element).is_empty()
    {
        // The graph policy selects ID compatibility, even in forward mode.
        return template_invocation_compiler::compile_apply_templates_with_selection(
            document,
            element,
            &mut |doc, node, path, location| {
                template_invocation_compiler::parse_apply_selection_with_id_compatibility(
                    doc, node, path, location, true,
                )
            },
        )
        .map(Some);
    }
    let legacy_selection = matches!(version, LocalVersion::LegacyNormal)
        && (select == "preceding::text()"
            || (select.len() <= 4096
                && select
                    .strip_prefix(".//")
                    .is_some_and(|name| super::bound_prefixed_qname(document, element, name)))
            || (select.len() <= 4096
                && select
                    .strip_prefix(".//*[@")
                    .and_then(|s| s.strip_suffix(']'))
                    .is_some_and(is_ascii_ncname))
            || selection_admission::ancestor_depth_grandparents(select)
            || super::indexed_last_child_position(select).is_some_and(|position| {
                position.parse::<u32>().is_ok_and(|n| n > 0)
                    && position.bytes().all(|b| b.is_ascii_digit())
            })
            || selection_admission::branching_ancestor_children(select)
            || selection_admission::grouped_sibling_outermost_last_child(select)
            || selection_admission::indexed_preceding_descendant_sibling(select)
            || selection_admission::child_pair_context_equals(select)
            || selection_admission::wildcard_axis_named_child(select)
            || super::value_admission::named_child_descendants(select)
            || (select.len() <= 4096
                && select
                    .strip_suffix("/*")
                    .is_some_and(super::value_admission::descendant_child_presence)))
        && document.attributes(element).len() == 1;
    let indexed_children = matches!(version, LocalVersion::LegacyNormal)
        && selection_admission::rooted_first_children(select)
        && optional_attribute(document, element, None, "mode").is_none_or(is_ascii_ncname);
    let upward_node = matches!(select, "parent::node()" | "ancestor::node()");
    let named_root = select == "/" && optional_attribute(document, element, None, "mode").is_some();
    let named_mode_path = matches!(version, LocalVersion::LegacyNormal)
        && (select == "../node()"
            || super::value_admission::named_child_descendants(select)
            || selection_admission::mode_descendant_pair(document, element, select))
        && document.attributes(element).len() == 2
        && optional_attribute(document, element, None, "mode")
            .is_some_and(|mode| mode.len() <= 4096 && mode.is_ascii() && is_ascii_ncname(mode));
    if (named_mode_path
        || upward_node
        || legacy_selection
        || indexed_children
        || named_root
        || (selection_admission::select_only(document, element, select)
            && document.attributes(element).len() == 1))
        && matches!(
            version,
            LocalVersion::LegacyNormal | LocalVersion::LegacyForward
        )
        && document.children(element).is_empty()
    {
        return compile_apply_templates(document, element).map(Some);
    }
    if !super::rooted_element_children(select, version) && selection_admission::refuses(select) {
        return Err(refusal(document, element));
    }
    Ok(None)
}

fn qualified_mode_dispatch(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    mode: &str,
) -> bool {
    !matches!(version, LocalVersion::ModernWitness(_))
        && super::bound_prefixed_qname(document, element, mode)
        && document.children(element).is_empty()
        && optional_attribute(document, element, None, "select").is_none_or(|select| {
            select == "."
                || (select.len() <= 4096
                    && select.is_ascii()
                    && select
                        .split('/')
                        .enumerate()
                        .all(|(i, step)| i < 2 && is_ascii_ncname(step)))
        })
}

fn validate_dispatch_attributes(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
) -> Result<(), CompileFailure> {
    for attribute in document.attributes(element) {
        let name = document.name(*attribute).expect("attribute");
        if name.namespace.is_some()
            || !(name.local == "select"
                || name.local == "mode"
                    && document.value(*attribute).is_some_and(|value| {
                        is_ascii_ncname(value)
                            || qualified_mode_dispatch(document, element, version, value)
                    }))
        {
            return Err(refusal(document, *attribute));
        }
    }
    Ok(())
}

// Admission only. The shared argument compiler owns numeric IR and conversion.
fn local_increment<'a>(
    document: &Document,
    element: NodeId,
    select: &'a str,
    version: LocalVersion,
) -> Option<&'a str> {
    if !matches!(version, LocalVersion::LegacyNormal) || select.len() > 4096 {
        return None;
    }
    let (left, right) = select.split_once('+')?;
    let space = [' ', '\t', '\r', '\n'];
    let name = left.trim_matches(space).strip_prefix('$')?;
    (right.trim_matches(space) == "1"
        && is_ascii_ncname(name)
        && super::super::super::uses_xslt10_compatibility(document, element))
    .then_some(name)
}

fn child_node_argument(document: &Document, dispatch: NodeId, select: &str) -> bool {
    if select.len() > 4096 || !select.is_ascii() || document.attributes(dispatch).len() != 1 {
        return false;
    }
    let Some((path, "text()" | "comment()")) = select.rsplit_once('/') else {
        return false;
    };
    let mut names = path.split('/');
    let first = names.next().unwrap_or_default();
    is_ascii_ncname(first)
        && optional_attribute(document, dispatch, None, "select") == Some(first)
        && names.next().is_none_or(is_ascii_ncname)
        && names.next().is_none()
}

fn focus_argument(document: &Document, dispatch: NodeId, select: &str) -> bool {
    matches!(select, "position()" | "last()")
        && document.attributes(dispatch).len() == 1
        && optional_attribute(document, dispatch, None, "select")
            .is_some_and(|s| s.len() <= 4096 && s.is_ascii() && is_ascii_ncname(s))
}

fn child_equality_argument(document: &Document, dispatch: NodeId, select: &str) -> bool {
    select.len() <= 4096
        && document.attributes(dispatch).len() == 1
        && optional_attribute(document, dispatch, None, "select").is_some_and(is_ascii_ncname)
        && select
            .split_once('=')
            .is_some_and(|(left, right)| is_ascii_ncname(left) && is_ascii_ncname(right))
}

fn rooted_attribute_argument(select: &str) -> bool {
    if select.len() > 4096 || !select.is_ascii() {
        return false;
    }
    let Some(path) = select.strip_prefix('/') else {
        return false;
    };
    let mut parts = path.split('/');
    if !parts.next().is_some_and(is_ascii_ncname) {
        return false;
    }
    let child = match parts.next() {
        Some("*") => parts.next(),
        name => name,
    };
    child.is_some_and(is_ascii_ncname)
        && parts
            .next()
            .and_then(|s| s.strip_prefix('@'))
            .is_some_and(is_ascii_ncname)
        && parts.next().is_none()
}

fn validate_arguments(
    document: &Document,
    element: NodeId,
    named: bool,
    version: LocalVersion,
    bindings: &[String],
    globals: &[String],
) -> Result<(), CompileFailure> {
    for child in meaningful_children(document, element) {
        if !is_xslt_element(document, child, "with-param") {
            return Err(refusal(document, child));
        }
        for attr in document.attributes(child) {
            let name = document.name(*attr).expect("attribute");
            if name.namespace.is_some() || !matches!(name.local.as_str(), "name" | "select") {
                return Err(refusal(document, *attr));
            }
        }
        let name = required_attribute(document, child, None, "name")?;
        // NCNames have identical argument normalization in both existing
        // shared branches. QName arguments and general constructors stay guarded.
        if !is_ascii_ncname(name) {
            return Err(refusal(document, child));
        }
        let Some(select) = optional_attribute(document, child, None, "select") else {
            let content =
                compiler::stylesheet_preprocessing::constructor_children(document, child)?;
            if content
                .iter()
                .any(|node| document.kind(*node) != NodeKind::Text)
                && !selected_argument_string_iteration(document, &content)?
                && !(named && selected_argument_value_node(document, &content, version).is_some())
            {
                return Err(refusal(document, child));
            }
            continue;
        };
        let direct = select.strip_prefix('$').filter(|v| is_ascii_ncname(v));
        let variable = if named {
            direct.or_else(|| local_increment(document, child, select, version))
        } else {
            direct
        };
        if let Some(variable) = variable {
            if !bindings.iter().any(|binding| binding == variable) {
                if globals.iter().any(|binding| binding == variable) {
                    return Err(refusal(document, child));
                }
                return Err(invalid(
                    "XPST0008",
                    "unbound template argument variable",
                    document.location(child),
                ));
            }
        } else if xpath_string_literal(select).is_none()
            && !matches!(select.trim(), "name()" | "name(.)")
            && !select.split('/').all(is_ascii_ncname)
            && !selected_integer_argument(select)
            && !(named
                && matches!(version, LocalVersion::LegacyNormal)
                && document.children(child).is_empty()
                && (rooted_attribute_argument(select)
                    || (super::rooted_named_child_path(select)
                        && select.is_ascii()
                        && matches!(select.matches('/').count(), 2 | 4))))
            && !(!named
                && matches!(version, LocalVersion::LegacyNormal)
                && document.children(child).is_empty()
                && (child_node_argument(document, element, select)
                    || child_equality_argument(document, element, select)
                    || focus_argument(document, element, select)))
        {
            return Err(refusal(document, child));
        }
        ensure_no_meaningful_children(document, child, "xsl:with-param")?;
    }
    Ok(())
}

fn compile_content(
    document: &Document,
    argument: NodeId,
    version: LocalVersion,
    bindings: &[String],
    globals: &[String],
) -> Result<crate::xslt::golden_semantics_experiment::TemplateArgumentValue, CompileFailure> {
    let content = compiler::stylesheet_preprocessing::constructor_children(document, argument)?;
    if let Some(node) = selected_argument_value_node(document, &content, version) {
        require_probe_attribute_set(document, node, "select")?;
        ensure_no_meaningful_children(document, node, "xsl:value-of")?;
        let expression = required_attribute(document, node, None, "select")?;
        let lowered = if let Some(name) = local_decrement(expression, version) {
            if !bindings.iter().any(|binding| binding == name) {
                if globals.iter().any(|binding| binding == name) {
                    return Err(refusal(document, node));
                }
                return Err(invalid(
                    "XPST0008",
                    format!("unbound argument variable: ${name}"),
                    document.location(node),
                ));
            }
            lower_selected_value_of(document, node, version, false)?
        } else if let Some((left, right)) = variable_sum(expression) {
            for name in [left, right] {
                if !bindings.iter().any(|binding| binding == name) {
                    return Err(invalid(
                        "XPST0008",
                        format!("unbound argument variable: ${name}"),
                        document.location(node),
                    ));
                }
            }
            lower_selected_value_of(document, node, version, false)?
        } else {
            value_of(document, node, version, bindings)?
        };
        let Instruction::ValueOf { select: value, .. } = lowered else {
            return Err(refusal(document, node));
        };
        return Ok(
            crate::xslt::golden_semantics_experiment::TemplateArgumentValue::Xslt10Content(
                Box::new(
                    crate::xslt::golden_semantics_experiment::Xslt10ContentArgument {
                        bindings: Vec::new(),
                        value: Box::new(value),
                    },
                ),
            ),
        );
    }
    template_invocation_compiler::compile_content_argument_value(document, argument)
}

// Whitespace distinguishes subtraction from a hyphen in a variable name.
fn local_decrement(select: &str, version: LocalVersion) -> Option<&str> {
    if !matches!(version, LocalVersion::LegacyNormal) || select.len() > 4096 {
        return None;
    }
    let mut tokens = select
        .split([' ', '\t', '\r', '\n'])
        .filter(|s| !s.is_empty());
    let name = tokens.next()?.strip_prefix('$')?;
    (is_ascii_ncname(name) && tokens.eq(["-", "1"])).then_some(name)
}

fn selected_argument_value_node(
    document: &Document,
    content: &[NodeId],
    version: LocalVersion,
) -> Option<NodeId> {
    let [node] = content else {
        return None;
    };
    if !is_xslt_element(document, *node, "value-of") {
        return None;
    }
    let select = optional_attribute(document, *node, None, "select")?;
    (select
        .strip_prefix('@')
        .or_else(|| select.strip_prefix('$'))
        .is_some_and(is_ascii_ncname)
        || variable_sum(select).is_some()
        || local_decrement(select, version).is_some())
    .then_some(*node)
}

fn variable_sum(expression: &str) -> Option<(&str, &str)> {
    let (left, operator, right) = crate::xpath::binary_numeric_experiment::split_paths(expression)?;
    if operator != crate::xpath::binary_numeric_experiment::BinaryNumericOperator::Add {
        return None;
    }
    let left = left
        .trim()
        .strip_prefix('$')
        .filter(|name| is_ascii_ncname(name))?;
    let right = right
        .trim()
        .strip_prefix('$')
        .filter(|name| is_ascii_ncname(name))?;
    Some((left, right))
}

pub(super) fn selected_integer_argument(expression: &str) -> bool {
    // This bounded exact domain shares the existing argument representation.
    // Do not inherit Rust's optional '+' lexical extension into XPath 1.0.
    let digits = expression.strip_prefix('-').unwrap_or(expression);
    !digits.is_empty()
        && digits.bytes().all(|byte| byte.is_ascii_digit())
        && expression.parse::<i32>().is_ok()
}

// This shared leaf has no version-sensitive expression compilation: a plain
// child path is evaluated, then each selected node's string value is appended.
// Keep arbitrary constructors, local version changes and escaping outside it.
fn selected_argument_string_iteration(
    document: &Document,
    content: &[NodeId],
) -> Result<bool, CompileFailure> {
    let [for_each] = content else {
        return Ok(false);
    };
    if !is_xslt_element(document, *for_each, "for-each") {
        return Ok(false);
    }
    require_probe_attribute_set(document, *for_each, "select")?;
    let path = required_attribute(document, *for_each, None, "select")?;
    if !path.split('/').all(is_ascii_ncname) {
        return Ok(false);
    }
    let children = compiler::stylesheet_preprocessing::constructor_children(document, *for_each)?;
    let [value_of] = children.as_slice() else {
        return Ok(false);
    };
    if !is_xslt_element(document, *value_of, "value-of") {
        return Ok(false);
    }
    require_probe_attribute_set(document, *value_of, "select")?;
    ensure_no_meaningful_children(document, *value_of, "xsl:value-of")?;
    Ok(required_attribute(document, *value_of, None, "select")? == ".")
}
