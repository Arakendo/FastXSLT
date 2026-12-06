//! Bounded selected-profile eligibility; shared sort compilation owns semantics.
use super::{
    CompileFailure, Document, NodeId, is_ascii_ncname, is_xslt_element, meaningful_children,
    optional_attribute, refusal,
};
use crate::xslt::golden_semantics_experiment::SortKey;

pub(super) fn compile(
    document: &Document,
    parent: NodeId,
) -> Result<(Vec<SortKey>, Vec<NodeId>), CompileFailure> {
    let mut count = 0;
    for child in meaningful_children(document, parent) {
        if !is_xslt_element(document, child, "sort") {
            continue;
        }
        count += 1;
        if count > 4 {
            return Err(refusal(document, child));
        }
        for attribute in document.attributes(child) {
            let name = document.name(*attribute).expect("attribute name");
            let static_text_control = matches!(
                (name.local.as_str(), document.value(*attribute)),
                ("lang", Some("en" | "en-US"))
                    | ("case-order", Some("upper-first" | "lower-first"))
            ) && is_xslt_element(document, parent, "for-each")
                && matches!(
                    optional_attribute(document, child, None, "data-type"),
                    None | Some("text")
                );
            let ignored_numeric_language = name.local == "lang"
                && is_xslt_element(document, parent, "for-each")
                && optional_attribute(document, child, None, "data-type") == Some("number")
                && document
                    .value(*attribute)
                    .is_some_and(|v| v.len() <= 4096 && !v.contains(['{', '}']));
            if name.namespace.is_some()
                || !(matches!(name.local.as_str(), "select" | "data-type" | "order")
                    || static_text_control
                    || ignored_numeric_language)
            {
                return Err(refusal(document, *attribute));
            }
        }
        let select = optional_attribute(document, child, None, "select").unwrap_or(".");
        let admitted = match optional_attribute(document, child, None, "data-type") {
            Some("number") => numeric_key(select),
            None | Some("text") => {
                matches!(select, "." | "name(.)")
                    || (select == "*" && is_xslt_element(document, parent, "for-each"))
                    || (is_xslt_element(document, parent, "for-each")
                        && select.len() <= 4096
                        && select.split_once("/@").is_some_and(|(child, attribute)| {
                            is_ascii_ncname(child) && is_ascii_ncname(attribute)
                        }))
                    || (is_xslt_element(document, parent, "for-each")
                        && select.len() <= 4096
                        && select.split_once(':').is_some_and(|(prefix, local)| {
                            is_ascii_ncname(prefix) && is_ascii_ncname(local)
                        }))
                    || (is_xslt_element(document, parent, "for-each")
                        && select.len() <= 4096
                        && select.strip_prefix("//").is_some_and(is_ascii_ncname))
                    || (is_xslt_element(document, parent, "for-each")
                        && select.len() <= 4096
                        && select.strip_prefix("ancestor::").is_some_and(|path| {
                            path.split_once("/@").is_some_and(|(ancestor, attribute)| {
                                is_ascii_ncname(ancestor) && is_ascii_ncname(attribute)
                            })
                        }))
                    || (is_xslt_element(document, parent, "for-each")
                        && select.len() <= 4096
                        && super::xpath_string_literal(select).is_some())
                    || (is_xslt_element(document, parent, "apply-templates")
                        && named_child_sort_path(select))
                    || attribute_substring(select)
                    || (select.len() <= 4096 && is_ascii_ncname(select))
                    || (select.len() <= 4096
                        && select.strip_prefix('@').is_some_and(is_ascii_ncname))
            }
            _ => false,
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
    if count == 0 {
        return Ok((Vec::new(), Vec::new()));
    }
    super::super::super::sort_compiler::compile_sort_keys_with_compatibility(document, parent, true)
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
            let admitted = if key == "." {
                matches!(kind, None | Some("text"))
            } else {
                key.strip_prefix('@').is_some_and(is_ascii_ncname)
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
            if !(child_paths || attribute_then_child) {
                return Err(refusal(document, element));
            }
        }
        _ => return Err(refusal(document, element)),
    }
    super::template_invocation_compiler::compile_apply_templates_with_sorts(
        document,
        element,
        &mut compile,
    )
    .map(Some)
}

fn named_child_sort_path(select: &str) -> bool {
    select.len() <= 4096 && select.split('/').count() <= 3 && select.split('/').all(is_ascii_ncname)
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
