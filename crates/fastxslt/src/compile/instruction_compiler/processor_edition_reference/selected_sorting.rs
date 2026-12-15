//! Bounded selected-profile eligibility; shared sort compilation owns semantics.
use super::{
    CompileFailure, Document, NodeId, is_ascii_ncname, is_xslt_element, meaningful_children,
    optional_attribute, refusal,
};
use crate::xslt::golden_semantics_experiment::SortKey;

pub(super) fn compile(
    document: &Document,
    parent: NodeId,
    union_iteration: bool,
) -> Result<(Vec<SortKey>, Vec<NodeId>), CompileFailure> {
    let mut count = 0;
    let mut requires_sole_key = false;
    let children = meaningful_children(document, parent);
    let ancestor_pair = !union_iteration
        && matches!(children.as_slice(), [first, second, ..]
        if ancestor_attribute_pair(document, *first, *second));
    for child in children {
        if !is_xslt_element(document, child, "sort") {
            continue;
        }
        count += 1;
        if count > 4 || requires_sole_key || (ancestor_pair && count > 2) {
            return Err(refusal(document, child));
        }
        let select = optional_attribute(document, child, None, "select").unwrap_or(".");
        let kind = optional_attribute(document, child, None, "data-type");
        let iteration = !union_iteration && is_xslt_element(document, parent, "for-each");
        let localized = iteration
            && count == 1
            && select == "."
            && matches!(kind, None | Some("text"))
            && localized_case_order(document, child);
        requires_sole_key |= localized;
        for attribute in document.attributes(child) {
            let name = document.name(*attribute).expect("attribute name");
            let static_text_control = matches!(
                (name.local.as_str(), document.value(*attribute)),
                ("lang", Some("en" | "en-US"))
                    | ("case-order", Some("upper-first" | "lower-first"))
            ) && iteration
                && !ancestor_pair
                && matches!(kind, None | Some("text"));
            let ignored_numeric_language = name.local == "lang"
                && iteration
                && kind == Some("number")
                && document
                    .value(*attribute)
                    .is_some_and(|v| v.len() <= 4096 && !v.contains(['{', '}']));
            let ignored_numeric_case = name.local == "case-order"
                && matches!(
                    document.value(*attribute),
                    Some("upper-first" | "lower-first")
                )
                && iteration
                && count == 1
                && kind == Some("number")
                && select == ".";
            requires_sole_key |= ignored_numeric_case;
            if name.namespace.is_some()
                || !(matches!(name.local.as_str(), "select" | "data-type" | "order")
                    || (localized && name.local == "lang")
                    || static_text_control
                    || ignored_numeric_case
                    || ignored_numeric_language)
            {
                return Err(refusal(document, *attribute));
            }
        }
        let dispatch = is_xslt_element(document, parent, "apply-templates");
        let dispatch_attribute = dispatch && child_attribute_key(select);
        let admitted = if union_iteration {
            requires_sole_key = true;
            child_sort_union(select) && matches!(kind, None | Some("text" | "number"))
        } else {
            match kind {
                Some("number") => {
                    let sole_numeric_attribute = count == 1
                        && iteration
                        && child_attribute_key(select)
                        && optional_attribute(document, child, None, "lang").is_none();
                    requires_sole_key |= sole_numeric_attribute;
                    dispatch_attribute
                        || sole_numeric_attribute
                        || numeric_key(select)
                        || (dispatch && qualified_attribute_key(select))
                }
                None | Some("text") => {
                    ancestor_pair || dispatch_attribute || text_key(select, iteration, dispatch)
                }
                _ => false,
            }
        };
        if !admitted
            || !matches!(
                optional_attribute(document, child, None, "order"),
                None | Some("ascending" | "descending")
            )
        {
            return Err(refusal(document, child));
        }
    }
    if union_iteration && count == 0 {
        return Err(refusal(document, parent));
    }
    if count == 0 {
        return Ok((Vec::new(), Vec::new()));
    }
    super::super::super::sort_compiler::compile_sort_keys_with_compatibility(document, parent, true)
}

fn localized_case_order(document: &Document, key: NodeId) -> bool {
    matches!(
        optional_attribute(document, key, None, "lang"),
        Some("es" | "fr" | "sv" | "tr")
    ) && matches!(
        optional_attribute(document, key, None, "case-order"),
        Some("upper-first" | "lower-first")
    )
}

fn text_key(select: &str, iteration: bool, dispatch: bool) -> bool {
    matches!(select, "." | "name(.)")
        || super::value_admission::qualified_child_step(select)
        || (iteration && iteration_text_key(select))
        || (dispatch && (named_child_sort_path(select) || child_sort_union(select)))
        || attribute_substring(select)
        || (select.len() <= 4096 && is_ascii_ncname(select))
        || (select.len() <= 4096 && select.strip_prefix('@').is_some_and(is_ascii_ncname))
}

fn ancestor_attribute_pair(document: &Document, first: NodeId, second: NodeId) -> bool {
    if ![first, second].into_iter().all(|key| {
        is_xslt_element(document, key, "sort")
            && matches!(
                optional_attribute(document, key, None, "data-type"),
                None | Some("text")
            )
    }) {
        return false;
    }
    let primary = optional_attribute(document, first, None, "select").unwrap_or("");
    let secondary = optional_attribute(document, second, None, "select").unwrap_or("");
    primary.len() <= 4096
        && secondary.len() <= 4096
        && primary.is_ascii()
        && secondary.is_ascii()
        && primary
            .strip_prefix("ancestor::*[")
            .and_then(|path| path.strip_suffix(']'))
            .and_then(|path| path.split_once("/@"))
            .is_some_and(|(child, attr)| is_ascii_ncname(child) && is_ascii_ncname(attr))
        && secondary.strip_prefix('@').is_some_and(is_ascii_ncname)
}

fn iteration_text_key(select: &str) -> bool {
    select.len() <= 4096
        && (select == "*"
            || select.split_once("/@").is_some_and(|(child, attribute)| {
                is_ascii_ncname(child) && is_ascii_ncname(attribute)
            })
            || select.strip_prefix("//").is_some_and(is_ascii_ncname)
            || select.strip_prefix("ancestor::").is_some_and(|path| {
                path.split_once("/@").is_some_and(|(ancestor, attribute)| {
                    is_ascii_ncname(ancestor) && is_ascii_ncname(attribute)
                })
            })
            || super::xpath_string_literal(select).is_some())
}

fn numeric_key(select: &str) -> bool {
    matches!(
        select,
        "." | "position()" | "string-length(.)" | "count(following-sibling::*)"
    ) || (select.len() <= 4096
        && (is_ascii_ncname(select)
            || select.strip_prefix('@').is_some_and(is_ascii_ncname)
            || select.strip_suffix("[1]").is_some_and(is_ascii_ncname)
            || select.split_once('*').is_some_and(|(left, right)| {
                [left, right].into_iter().all(|operand| {
                    operand
                        .trim()
                        .strip_prefix('@')
                        .is_some_and(is_ascii_ncname)
                })
            })))
}

pub(super) fn compile_literal_key_dispatch(
    document: &Document,
    element: NodeId,
) -> Result<crate::xslt::golden_semantics_experiment::Instruction, CompileFailure> {
    use crate::xslt::golden_semantics_experiment::ApplySelection;
    let children = meaningful_children(document, element);
    let [sort] = children.as_slice() else {
        return Err(refusal(document, element));
    };
    if !is_xslt_element(document, *sort, "sort")
        || !matches!(
            optional_attribute(document, *sort, None, "data-type"),
            None | Some("text")
        )
        || !optional_attribute(document, *sort, None, "select").is_some_and(|key| {
            key.len() <= 4096
                && key.is_ascii()
                && key.strip_prefix('@').is_some_and(is_ascii_ncname)
        })
    {
        return Err(refusal(document, element));
    }
    // Forward-compatible declarations still use the selected legacy lookup and sort rules.
    super::template_invocation_compiler::compile_apply_templates_with_lowerers(
        document,
        element,
        &mut |doc, node, path, location| {
            super::value_expression_compiler::compile_xslt10_literal_key_lookup(
                doc, node, path, &location,
            )
            .map(|lookup| ApplySelection::Xslt10KeyLookup(Box::new(lookup)))
        },
        &mut |doc, node| compile(doc, node, false),
    )
}

pub(super) fn compile_apply(
    document: &Document,
    element: NodeId,
) -> Result<Option<crate::xslt::golden_semantics_experiment::Instruction>, CompileFailure> {
    let children = meaningful_children(document, element);
    if !children
        .iter()
        .any(|child| is_xslt_element(document, *child, "sort"))
    {
        return Ok(None);
    }
    match children.as_slice() {
        [sort] => {
            let key = optional_attribute(document, *sort, None, "select").unwrap_or(".");
            let kind = optional_attribute(document, *sort, None, "data-type");
            let child_name = (key.len() <= 4096 && crate::xml::names::is_ncname(key))
                || (key.is_ascii() && super::value_admission::qualified_child_step(key));
            let admitted = if key == "." {
                matches!(kind, None | Some("text" | "number"))
            } else if child_name || child_sort_union(key) {
                matches!(kind, None | Some("text"))
            } else if qualified_attribute_key(key) {
                kind == Some("number")
            } else {
                (key.strip_prefix('@').is_some_and(is_ascii_ncname) || child_attribute_key(key))
                    && matches!(kind, None | Some("text" | "number"))
            };
            if !admitted {
                return Err(refusal(document, *sort));
            }
        }
        [first, second]
            if children.iter().all(|&child| {
                is_xslt_element(document, child, "sort")
                    && matches!(
                        optional_attribute(document, child, None, "data-type"),
                        None | Some("text")
                    )
            }) =>
        {
            let primary = optional_attribute(document, *first, None, "select").unwrap_or(".");
            let secondary = optional_attribute(document, *second, None, "select").unwrap_or(".");
            let child_paths = named_child_sort_path(primary) && named_child_sort_path(secondary);
            let attribute_then_child = primary.len() <= 4096
                && primary.strip_prefix('@').is_some_and(is_ascii_ncname)
                && secondary.len() <= 4096
                && is_ascii_ncname(secondary);
            if !(child_paths
                || attribute_then_child
                || ancestor_attribute_pair(document, *first, *second))
            {
                return Err(refusal(document, element));
            }
        }
        _ => return Err(refusal(document, element)),
    }
    super::template_invocation_compiler::compile_apply_templates_with_sorts(
        document,
        element,
        &mut |document, element| compile(document, element, false),
    )
    .map(Some)
}

fn qualified_attribute_key(select: &str) -> bool {
    select.len() <= 4096
        && select.is_ascii()
        && select
            .strip_prefix('@')
            .is_some_and(super::value_admission::qualified_child_step)
}

fn child_attribute_key(select: &str) -> bool {
    select.len() <= 4096
        && select.is_ascii()
        && select.split_once("/@").is_some_and(|(child, attribute)| {
            is_ascii_ncname(child.strip_prefix("child::").unwrap_or(child))
                && is_ascii_ncname(attribute)
        })
}

fn named_child_sort_path(select: &str) -> bool {
    select.len() <= 4096 && select.split('/').count() <= 3 && select.split('/').all(is_ascii_ncname)
}

pub(super) fn child_sort_union(select: &str) -> bool {
    const SPACE: [char; 4] = [' ', '\t', '\r', '\n'];
    select.len() <= 4096
        && select.is_ascii()
        && select.split_once('|').is_some_and(|(left, right)| {
            named_child_sort_path(left.trim_end_matches(SPACE))
                && named_child_sort_path(right.trim_start_matches(SPACE))
        })
}

fn attribute_substring(select: &str) -> bool {
    if select.len() > 4096 {
        return false;
    }
    let Some(arguments) = select
        .strip_prefix("substring(")
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    let mut parts = arguments.split(',').map(str::trim);
    let (Some(attribute), Some(start), Some(length), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    attribute.strip_prefix('@').is_some_and(is_ascii_ncname)
        && !start.is_empty()
        && start.bytes().all(|b| b.is_ascii_digit())
        && start.parse::<u32>().is_ok_and(|n| n > 0)
        && !length.is_empty()
        && length.bytes().all(|b| b.is_ascii_digit())
        && length.parse::<u32>().is_ok()
}
