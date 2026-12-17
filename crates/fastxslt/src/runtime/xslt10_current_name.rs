//! Private charged execution for the bounded XSLT 1.0 `name(current())` slice.

use crate::execution_control_experiment::{InvocationControl, WorkDomain};
use crate::xdm::owned_tree_experiment::{Document, NodeId, NodeKind};

use super::{ExecutionFailure, control_failure};

pub(super) fn has_descendant_or_following(
    source: &Document,
    context: NodeId,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let mut descendants = Vec::new();
    collect_descendant_elements(source, context, request_id, control, &mut descendants)?;
    if descendants
        .iter()
        .copied()
        .any(|candidate| same_lexical_name(source, context, candidate))
    {
        return Ok(true);
    }
    let subtree_end = descendants
        .iter()
        .copied()
        .map(|node| source.document_order(node))
        .max()
        .unwrap_or_else(|| source.document_order(context));
    let mut all_elements = Vec::new();
    collect_descendant_elements(
        source,
        source.document_node(),
        request_id,
        control,
        &mut all_elements,
    )?;
    Ok(all_elements.into_iter().any(|candidate| {
        source.document_order(candidate) > subtree_end
            && same_lexical_name(source, context, candidate)
    }))
}

pub(super) fn count_descendants_same_name(
    source: &Document,
    context: NodeId,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<usize, ExecutionFailure> {
    let mut all_elements = Vec::new();
    collect_descendant_elements(
        source,
        source.document_node(),
        request_id,
        control,
        &mut all_elements,
    )?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    Ok(all_elements
        .into_iter()
        .filter(|candidate| same_lexical_name(source, context, *candidate))
        .count())
}

pub(super) fn first_descendant_same_name_with_attribute(
    source: &Document,
    context: NodeId,
    attribute_local: &str,
    expected_value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Option<NodeId>, ExecutionFailure> {
    let mut all_elements = Vec::new();
    collect_descendant_elements(
        source,
        source.document_node(),
        request_id,
        control,
        &mut all_elements,
    )?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    for candidate in all_elements {
        if !same_lexical_name(source, context, candidate) {
            continue;
        }
        for attribute in source.attributes(candidate).iter().copied() {
            control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            if source
                .name(attribute)
                .is_some_and(|name| name.namespace.is_none() && name.local == attribute_local)
                && source.value(attribute) == Some(expected_value)
            {
                return Ok(Some(candidate));
            }
        }
    }
    Ok(None)
}

pub(super) fn retain_attribute_equal_to_current_name(
    source: &Document,
    current: NodeId,
    candidates: Vec<NodeId>,
    attribute_local: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let expected_value = lexical_name(source, current);
    let mut selected = Vec::new();
    for candidate in candidates {
        for attribute in source.attributes(candidate).iter().copied() {
            control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            if source
                .name(attribute)
                .is_some_and(|name| name.namespace.is_none() && name.local == attribute_local)
                && source.value(attribute) == Some(expected_value.as_str())
            {
                selected.push(candidate);
                break;
            }
        }
    }
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    Ok(selected)
}

pub(super) fn has_prior_descendant_same_name(
    source: &Document,
    context: NodeId,
    position: f64,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let expected_name = lexical_name(source, context);
    has_prior_descendant_named(source, position, &expected_name, request_id, control)
}

pub(super) fn has_prior_descendant_named(
    source: &Document,
    position: f64,
    expected_name: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let mut all_elements = Vec::new();
    collect_descendant_elements(
        source,
        source.document_node(),
        request_id,
        control,
        &mut all_elements,
    )?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    let mut candidate_position = 1.0;
    for candidate in all_elements {
        if candidate_position >= position {
            break;
        }
        if lexical_name(source, candidate) == expected_name {
            return Ok(true);
        }
        candidate_position += 1.0;
    }
    Ok(false)
}

pub(super) fn select_children_of_same_name_elements(
    source: &Document,
    context: NodeId,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let expected_name = lexical_name(source, context);
    select_children_of_named_elements(source, &expected_name, request_id, control)
}

pub(super) fn select_children_of_named_elements(
    source: &Document,
    expected_name: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let mut selected = Vec::new();
    collect_elements_in_order(
        source,
        source.document_node(),
        Some(expected_name),
        request_id,
        control,
        &mut selected,
    )?;
    Ok(selected)
}

pub(super) fn has_prior_child_of_named_elements_same_name(
    source: &Document,
    context: NodeId,
    parent_name: &str,
    position: f64,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let mut all_elements = Vec::new();
    collect_descendant_elements(
        source,
        source.document_node(),
        request_id,
        control,
        &mut all_elements,
    )?;
    let mut selected = Vec::new();
    for matching in all_elements
        .into_iter()
        .filter(|candidate| lexical_name(source, *candidate) == parent_name)
    {
        let mut child_position = 0.0_f64;
        for child in source.children(matching).iter().copied() {
            control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            if source.kind(child) == NodeKind::Element {
                child_position += 1.0;
                selected.push((child_position, child));
            }
        }
    }
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    for (candidate_position, candidate) in selected {
        if candidate_position < position && same_lexical_name(source, context, candidate) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn collect_descendant_elements(
    source: &Document,
    parent: NodeId,
    request_id: &str,
    control: &mut InvocationControl,
    selected: &mut Vec<NodeId>,
) -> Result<(), ExecutionFailure> {
    collect_elements_in_order(source, parent, None, request_id, control, selected)
}

// Emit at the child visit. Appending each matching parent's complete child list
// would put later siblings before descendants of a nested matching parent.
fn collect_elements_in_order(
    source: &Document,
    parent: NodeId,
    parent_filter: Option<&str>,
    request_id: &str,
    control: &mut InvocationControl,
    selected: &mut Vec<NodeId>,
) -> Result<(), ExecutionFailure> {
    let matches_parent = parent_filter.is_none_or(|expected| {
        source.kind(parent) == NodeKind::Element && lexical_name(source, parent) == expected
    });
    for child in source.children(parent).iter().copied() {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if matches_parent && parent_filter.is_some() {
            // Preserve the separate child-axis visit, including non-elements.
            control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
        }
        if matches_parent && source.kind(child) == NodeKind::Element {
            selected.push(child);
        }
        collect_elements_in_order(source, child, parent_filter, request_id, control, selected)?;
    }
    Ok(())
}

fn same_lexical_name(source: &Document, left: NodeId, right: NodeId) -> bool {
    source.prefix(left) == source.prefix(right)
        && source.name(left).map(|name| &name.local) == source.name(right).map(|name| &name.local)
}

fn lexical_name(source: &Document, node: NodeId) -> String {
    source.name(node).map_or_else(String::new, |name| {
        source.prefix(node).map_or_else(
            || name.local.clone(),
            |prefix| format!("{prefix}:{}", name.local),
        )
    })
}
