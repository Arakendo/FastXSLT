use std::collections::BTreeMap;

use crate::execution_control_experiment::{InvocationControl, WorkDomain};
use crate::xml::quick_xml_experiment::ExpandedName;
use crate::xslt::golden_semantics_experiment::{
    ChildPresenceTest, ComputedAttribute, Instruction, MatchNodeTest, MatchPattern,
    MatchStringPredicate, MatchedTemplate, NamedSiblingBoundary, OnNoMatchPolicy,
};

use super::match_sequence_predicate::{
    evaluate as evaluate_sequence_predicate, required_attribute,
};
use super::result_tree::{
    ResultAttribute, ResultNode, computed_attributes_require_context_string,
    materialize_computed_attributes, retain_dynamic_attribute_namespace_bindings,
};
use super::runtime_context::{
    InvocationParameter, RuntimeVariables, SequenceInputs, TemporaryNodeKind, TemporaryTree,
    bind_template_parameters,
};
use super::runtime_failure::{
    ExecutionFailure, FailureCategory, control_failure, failure, failure_at,
};
use super::template_selector::accepts_mode as template_accepts_mode;
use super::{
    LiteralAttributeFocus, SequenceContext, SequenceFocus, TemporaryFocus, charge_xslt_instruction,
    execute_sequence,
};

pub(super) fn apply_temporary_template(
    inputs: &SequenceInputs<'_>,
    tree: &TemporaryTree,
    node: usize,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    sequence_focus: SequenceFocus,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    charge_xslt_instruction(control, inputs.request_id)?;
    let template = select_temporary_template(inputs, tree, node, mode, control)?;
    if let Some((template_index, template)) = template {
        return execute_selected_temporary_template(
            inputs,
            tree,
            node,
            mode,
            parameters,
            sequence_focus,
            template_index,
            template,
            control,
        );
    }
    apply_temporary_builtin(
        inputs,
        TemporaryFocus::Node(tree, node),
        mode,
        parameters,
        control,
    )
}

#[allow(clippy::too_many_arguments)]
fn execute_selected_temporary_template(
    inputs: &SequenceInputs<'_>,
    tree: &TemporaryTree,
    node: usize,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    sequence_focus: SequenceFocus,
    template_index: usize,
    template: &MatchedTemplate,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let variables =
        bind_template_parameters(&template.template, parameters, inputs, None, control)?;
    execute_sequence(
        inputs,
        &template.template.body,
        SequenceContext::for_temporary_template(
            TemporaryFocus::Node(tree, node),
            mode,
            template_index,
            sequence_focus,
        ),
        &variables,
        control,
    )
}

fn select_temporary_template<'a>(
    inputs: &'a SequenceInputs<'_>,
    tree: &TemporaryTree,
    node: usize,
    mode: Option<&str>,
    control: &mut InvocationControl,
) -> Result<Option<(usize, &'a MatchedTemplate)>, ExecutionFailure> {
    let mut selected = None;
    let mut selected_rank = None;
    let mut ambiguous = false;
    for (index, candidate) in inputs.program.matched_templates.iter().enumerate() {
        control
            .charge_template_candidate()
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if !template_accepts_mode(&candidate.modes, mode)
            || !temporary_matches(tree, node, &candidate.pattern, inputs.request_id, control)?
        {
            continue;
        }
        let rank = (candidate.import_precedence, candidate.priority);
        if selected_rank.is_none_or(|current| rank > current) {
            selected = Some((index, candidate));
            selected_rank = Some(rank);
            ambiguous = false;
        } else if selected_rank == Some(rank) {
            selected = Some((index, candidate));
            ambiguous = true;
        }
    }
    if super::effective_multiple_match_policy(inputs, mode) == super::MultipleMatchPolicy::Error
        && ambiguous
    {
        let (_, selected) = selected.expect("an ambiguous temporary rank has a template");
        return Err(failure_at(
            "XTDE0540",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            selected.template.location.clone(),
            "more than one temporary-tree template rule matches at the highest import precedence and priority",
        ));
    }
    Ok(selected)
}

pub(super) fn apply_temporary_roots(
    inputs: &SequenceInputs<'_>,
    tree: &TemporaryTree,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    charge_xslt_instruction(control, inputs.request_id)?;
    let mut document_template = None;
    for (template_index, template) in inputs.program.matched_templates.iter().enumerate().rev() {
        control
            .charge_template_candidate()
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if template_accepts_mode(&template.modes, mode)
            && template.pattern == MatchPattern::Document
        {
            document_template = Some((template_index, template));
            break;
        }
    }
    if let Some((template_index, template)) = document_template {
        let variables =
            bind_template_parameters(&template.template, parameters, inputs, None, control)?;
        return execute_sequence(
            inputs,
            &template.template.body,
            SequenceContext::for_temporary_template(
                TemporaryFocus::Document(tree),
                mode,
                template_index,
                SequenceFocus {
                    position: 1,
                    size: 1,
                },
            ),
            &variables,
            control,
        );
    }
    apply_temporary_builtin(
        inputs,
        TemporaryFocus::Document(tree),
        mode,
        parameters,
        control,
    )
}

pub(super) fn apply_temporary_path(
    inputs: &SequenceInputs<'_>,
    tree: &TemporaryTree,
    steps: &[ExpandedName],
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let selected = select_temporary_path(tree, steps, inputs.request_id, control)?;
    let mut result = Vec::new();
    let focus_size = selected.len();
    for (offset, node) in selected.into_iter().enumerate() {
        result.extend(apply_temporary_template(
            inputs,
            tree,
            node,
            mode,
            parameters,
            SequenceFocus {
                position: offset + 1,
                size: focus_size,
            },
            control,
        )?);
    }
    Ok(result)
}

pub(super) fn select_temporary_path(
    tree: &TemporaryTree,
    steps: &[ExpandedName],
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Vec<usize>, ExecutionFailure> {
    let (first, remaining) = steps
        .split_first()
        .expect("compiled temporary paths contain at least one step");
    let mut selected = Vec::new();
    for root in &tree.roots {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if matches!(
            &tree.nodes[*root].kind,
            TemporaryNodeKind::Element { name, .. } if name == first
        ) {
            selected.push(*root);
        }
    }
    for step in remaining {
        let mut next = Vec::new();
        for parent in selected {
            for child in &tree.nodes[parent].children {
                control
                    .charge(WorkDomain::XPathNodeVisit, 1)
                    .map_err(|failure| control_failure(failure, request_id))?;
                if matches!(
                    &tree.nodes[*child].kind,
                    TemporaryNodeKind::Element { name, .. } if name == step
                ) {
                    next.push(*child);
                }
            }
        }
        selected = next;
    }
    Ok(selected)
}

pub(super) fn apply_temporary_next(
    inputs: &SequenceInputs<'_>,
    focus: TemporaryFocus<'_>,
    mode: Option<&str>,
    current_index: usize,
    parameters: &BTreeMap<String, InvocationParameter>,
    sequence_focus: SequenceFocus,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    if let Some((next_index, template)) =
        select_next_temporary_template(inputs, focus, mode, current_index, control)?
    {
        let variables =
            bind_template_parameters(&template.template, parameters, inputs, None, control)?;
        return execute_sequence(
            inputs,
            &template.template.body,
            SequenceContext::for_temporary_template(focus, mode, next_index, sequence_focus),
            &variables,
            control,
        );
    }
    apply_temporary_builtin(inputs, focus, mode, parameters, control)
}

fn select_next_temporary_template<'a>(
    inputs: &'a SequenceInputs<'_>,
    focus: TemporaryFocus<'_>,
    mode: Option<&str>,
    current_index: usize,
    control: &mut InvocationControl,
) -> Result<Option<(usize, &'a MatchedTemplate)>, ExecutionFailure> {
    let current = &inputs.program.matched_templates[current_index];
    let current_rank = (current.import_precedence, current.priority, current_index);
    let mut selected = None;
    let mut selected_rank = None;
    let mut ambiguous = false;
    for (index, candidate) in inputs.program.matched_templates.iter().enumerate() {
        control
            .charge_template_candidate()
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        let rank = (candidate.import_precedence, candidate.priority, index);
        if rank >= current_rank
            || !template_accepts_mode(&candidate.modes, mode)
            || !temporary_focus_matches(focus, &candidate.pattern, inputs.request_id, control)?
        {
            continue;
        }
        let semantic_rank = (candidate.import_precedence, candidate.priority);
        if selected_rank.is_none_or(|current| semantic_rank > current) {
            selected = Some((index, candidate));
            selected_rank = Some(semantic_rank);
            ambiguous = false;
        } else if selected_rank == Some(semantic_rank) {
            selected = Some((index, candidate));
            ambiguous = true;
        }
    }
    if super::effective_multiple_match_policy(inputs, mode) == super::MultipleMatchPolicy::Error
        && ambiguous
    {
        let (_, selected) = selected.expect("an ambiguous temporary next rank has a template");
        return Err(failure_at(
            "XTDE0540",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            selected.template.location.clone(),
            "more than one temporary-tree next-match rule has the highest eligible rank",
        ));
    }
    Ok(selected)
}

fn temporary_focus_matches(
    focus: TemporaryFocus<'_>,
    pattern: &MatchPattern,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    match focus {
        TemporaryFocus::Document(_) => Ok(pattern == &MatchPattern::Document),
        TemporaryFocus::Node(tree, node) => {
            temporary_matches(tree, node, pattern, request_id, control)
        }
    }
}

pub(super) fn apply_temporary_builtin(
    inputs: &SequenceInputs<'_>,
    focus: TemporaryFocus<'_>,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let mode_policy = inputs
        .program
        .mode_policies
        .iter()
        .find(|policy| policy.name.as_deref() == mode && policy.on_no_match.is_some());
    if let Some(on_no_match) = mode_policy.and_then(|policy| policy.on_no_match) {
        match on_no_match {
            OnNoMatchPolicy::DeepSkip => {
                return match focus {
                    TemporaryFocus::Document(_) => {
                        apply_temporary_children(inputs, focus, mode, parameters, control)
                    }
                    TemporaryFocus::Node(_, _) => Ok(Vec::new()),
                };
            }
            OnNoMatchPolicy::Fail => {
                return Err(failure_at(
                    "XTDE0555",
                    FailureCategory::Invalid,
                    Some(inputs.request_id),
                    mode_policy
                        .expect("on-no-match policy has a containing mode policy")
                        .location
                        .clone(),
                    "the active mode's on-no-match='fail' policy rejected an unmatched temporary node",
                ));
            }
            OnNoMatchPolicy::ShallowCopy => {
                return copy_temporary_focus(inputs, focus, mode, parameters, control);
            }
            OnNoMatchPolicy::ShallowSkip => {
                return apply_temporary_descendants(inputs, focus, mode, parameters, true, control);
            }
            OnNoMatchPolicy::TextOnlyCopy => {}
        }
    }
    match focus {
        TemporaryFocus::Node(tree, node) => match &tree.nodes[node].kind {
            TemporaryNodeKind::Text(value) | TemporaryNodeKind::Attribute { value, .. } => {
                copy_temporary_text(value, inputs.request_id, control)
            }
            TemporaryNodeKind::Element { .. } => {
                apply_temporary_children(inputs, focus, mode, parameters, control)
            }
            TemporaryNodeKind::Comment(_) | TemporaryNodeKind::ProcessingInstruction { .. } => {
                Ok(Vec::new())
            }
        },
        TemporaryFocus::Document(_) => {
            apply_temporary_children(inputs, focus, mode, parameters, control)
        }
    }
}

fn apply_temporary_descendants(
    inputs: &SequenceInputs<'_>,
    focus: TemporaryFocus<'_>,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    include_attributes: bool,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let (tree, attributes, children) = match focus {
        TemporaryFocus::Document(tree) => (tree, &[][..], tree.roots.as_slice()),
        TemporaryFocus::Node(tree, node) => match &tree.nodes[node].kind {
            TemporaryNodeKind::Element { attributes, .. } => (
                tree,
                attributes.as_slice(),
                tree.nodes[node].children.as_slice(),
            ),
            _ => return Ok(Vec::new()),
        },
    };
    let attributes = if include_attributes { attributes } else { &[] };
    let focus_size = attributes.len() + children.len();
    let mut result = Vec::new();
    for (offset, selected) in attributes.iter().chain(children).copied().enumerate() {
        result.extend(apply_temporary_template(
            inputs,
            tree,
            selected,
            mode,
            parameters,
            SequenceFocus {
                position: offset + 1,
                size: focus_size,
            },
            control,
        )?);
    }
    Ok(result)
}

pub(super) fn apply_temporary_children(
    inputs: &SequenceInputs<'_>,
    focus: TemporaryFocus<'_>,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let child_count = match focus {
        TemporaryFocus::Document(tree) => tree.roots.len(),
        TemporaryFocus::Node(tree, node) => tree.nodes[node].children.len(),
    };
    apply_temporary_children_with_focus(inputs, focus, mode, parameters, 0, child_count, control)
}

#[allow(clippy::too_many_arguments)]
fn apply_temporary_children_with_focus(
    inputs: &SequenceInputs<'_>,
    focus: TemporaryFocus<'_>,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    position_offset: usize,
    focus_size: usize,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let (tree, children) = match focus {
        TemporaryFocus::Document(tree) => (tree, tree.roots.as_slice()),
        TemporaryFocus::Node(tree, node) => (tree, tree.nodes[node].children.as_slice()),
    };
    let mut result = Vec::new();
    for (offset, child) in children.iter().copied().enumerate() {
        result.extend(apply_temporary_template(
            inputs,
            tree,
            child,
            mode,
            parameters,
            SequenceFocus {
                position: position_offset + offset + 1,
                size: focus_size,
            },
            control,
        )?);
    }
    Ok(result)
}

fn copy_temporary_focus(
    inputs: &SequenceInputs<'_>,
    focus: TemporaryFocus<'_>,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let TemporaryFocus::Node(tree, node) = focus else {
        return apply_temporary_children(inputs, focus, mode, parameters, control);
    };
    match &tree.nodes[node].kind {
        TemporaryNodeKind::Text(value) => {
            copy_temporary_text_node(tree, node, value, inputs.request_id, control)
        }
        TemporaryNodeKind::Comment(value) => {
            copy_temporary_comment(value, inputs.request_id, control)
        }
        TemporaryNodeKind::ProcessingInstruction { target, value } => {
            copy_temporary_processing_instruction(target, value, inputs.request_id, control)
        }
        TemporaryNodeKind::Element {
            name,
            namespaces,
            attributes,
        } => {
            control
                .charge(WorkDomain::ResultNode, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            let (result_attributes, attribute_results) = shallow_copy_temporary_attributes(
                inputs,
                tree,
                attributes,
                mode,
                parameters,
                tree.nodes[node].children.len(),
                control,
            )?;
            let mut children = attribute_results;
            let focus_size = attributes.len() + tree.nodes[node].children.len();
            children.extend(apply_temporary_children_with_focus(
                inputs,
                focus,
                mode,
                parameters,
                attributes.len(),
                focus_size,
                control,
            )?);
            Ok(vec![ResultNode::Element {
                name: name.clone(),
                namespaces: namespaces.clone().into(),
                attributes: result_attributes,
                children,
            }])
        }
        TemporaryNodeKind::Attribute { name, value } => {
            control
                .charge(WorkDomain::ResultNode, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            Ok(vec![ResultNode::PendingAttribute(
                super::result_tree::ResultAttribute {
                    name: name.clone(),
                    value: value.clone(),
                },
            )])
        }
    }
}

pub(super) fn copy_temporary_tree(
    inputs: &SequenceInputs<'_>,
    tree: &TemporaryTree,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let mut copied = Vec::new();
    for root in tree.roots.iter().copied() {
        copied.extend(copy_temporary_node(inputs, tree, root, control)?);
    }
    Ok(copied)
}

fn copy_temporary_node(
    inputs: &SequenceInputs<'_>,
    tree: &TemporaryTree,
    node: usize,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    match &tree.nodes[node].kind {
        TemporaryNodeKind::Text(value) => {
            copy_temporary_text_node(tree, node, value, inputs.request_id, control)
        }
        TemporaryNodeKind::Comment(value) => {
            copy_temporary_comment(value, inputs.request_id, control)
        }
        TemporaryNodeKind::ProcessingInstruction { target, value } => {
            copy_temporary_processing_instruction(target, value, inputs.request_id, control)
        }
        TemporaryNodeKind::Attribute { name, value } => {
            control
                .charge(WorkDomain::ResultNode, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            Ok(vec![ResultNode::PendingAttribute(
                super::result_tree::ResultAttribute {
                    name: name.clone(),
                    value: value.clone(),
                },
            )])
        }
        TemporaryNodeKind::Element {
            name,
            namespaces,
            attributes,
        } => {
            control
                .charge(WorkDomain::ResultNode, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            let result_attributes = attributes
                .iter()
                .map(|attribute| {
                    let TemporaryNodeKind::Attribute { name, value } = &tree.nodes[*attribute].kind
                    else {
                        unreachable!("temporary element attribute index identifies an attribute")
                    };
                    control
                        .charge(WorkDomain::ResultNode, 1)
                        .map_err(|failure| control_failure(failure, inputs.request_id))?;
                    Ok(super::result_tree::ResultAttribute {
                        name: name.clone(),
                        value: value.clone(),
                    })
                })
                .collect::<Result<Vec<_>, ExecutionFailure>>()?;
            let mut children = Vec::new();
            for child in tree.nodes[node].children.iter().copied() {
                children.extend(copy_temporary_node(inputs, tree, child, control)?);
            }
            Ok(vec![ResultNode::Element {
                name: name.clone(),
                namespaces: namespaces.clone().into(),
                attributes: result_attributes,
                children,
            }])
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn shallow_copy_temporary_attributes(
    inputs: &SequenceInputs<'_>,
    tree: &TemporaryTree,
    attributes: &[usize],
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    child_count: usize,
    control: &mut InvocationControl,
) -> Result<(Vec<super::result_tree::ResultAttribute>, Vec<ResultNode>), ExecutionFailure> {
    let mut copied = Vec::new();
    let mut generated = Vec::new();
    let focus_size = attributes.len() + child_count;
    for (offset, node) in attributes.iter().copied().enumerate() {
        charge_xslt_instruction(control, inputs.request_id)?;
        if let Some((template_index, template)) =
            select_temporary_template(inputs, tree, node, mode, control)?
        {
            generated.extend(execute_selected_temporary_template(
                inputs,
                tree,
                node,
                mode,
                parameters,
                SequenceFocus {
                    position: offset + 1,
                    size: focus_size,
                },
                template_index,
                template,
                control,
            )?);
            continue;
        }
        let TemporaryNodeKind::Attribute { name, value } = &tree.nodes[node].kind else {
            unreachable!("temporary element attribute indexes identify attributes")
        };
        control
            .charge(WorkDomain::ResultNode, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        copied.push(super::result_tree::ResultAttribute {
            name: name.clone(),
            value: value.clone(),
        });
    }
    Ok((copied, generated))
}

pub(super) fn execute_temporary_copy(
    inputs: &SequenceInputs<'_>,
    attributes: &[ComputedAttribute],
    body: &[Instruction],
    recover_unattached_attributes: bool,
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let focus = execution
        .temporary_focus
        .expect("temporary xsl:copy has a temporary focus");
    let TemporaryFocus::Node(tree, node) = focus else {
        return execute_sequence(inputs, body, execution, variables, control);
    };
    let temporary = &tree.nodes[node];
    match &temporary.kind {
        TemporaryNodeKind::Text(value) => {
            copy_temporary_text_node(tree, node, value, inputs.request_id, control)
        }
        TemporaryNodeKind::Comment(value) => {
            copy_temporary_comment(value, inputs.request_id, control)
        }
        TemporaryNodeKind::ProcessingInstruction { target, value } => {
            copy_temporary_processing_instruction(target, value, inputs.request_id, control)
        }
        TemporaryNodeKind::Element {
            name, namespaces, ..
        } => {
            let context_string = computed_attributes_require_context_string(attributes)
                .then(|| {
                    super::runtime_context::temporary_node_string_value(
                        tree,
                        node,
                        inputs.request_id,
                        control,
                    )
                })
                .transpose()?;
            control
                .charge(WorkDomain::ResultNode, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            let materialized_attributes = materialize_computed_attributes(
                inputs,
                attributes,
                variables,
                execution,
                LiteralAttributeFocus {
                    position: execution.focus_position,
                    size: execution.focus_size,
                    name: Some(name),
                    value: context_string.as_deref(),
                    source: None,
                },
                inputs.request_id,
                control,
            )?;
            let mut result_attributes = Vec::with_capacity(materialized_attributes.len());
            for (definition, attribute) in attributes.iter().zip(materialized_attributes) {
                if definition.recover_duplicate {
                    result_attributes
                        .retain(|existing: &ResultAttribute| existing.name != attribute.name);
                }
                result_attributes.push(attribute);
            }
            let body = execute_sequence(inputs, body, execution, variables, control)?;
            let mut result_namespaces = namespaces.clone().into();
            let children = super::result_tree::assemble_element_content(
                name,
                &mut result_namespaces,
                &mut result_attributes,
                body,
                inputs.request_id,
                control,
            )?;
            let namespaces =
                retain_dynamic_attribute_namespace_bindings(result_namespaces, &result_attributes);
            Ok(vec![ResultNode::Element {
                name: name.clone(),
                namespaces,
                attributes: result_attributes,
                children,
            }])
        }
        TemporaryNodeKind::Attribute { name, value } if recover_unattached_attributes => {
            control
                .charge(WorkDomain::ResultNode, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            Ok(vec![super::result_tree::pending_attribute(
                super::result_tree::ResultAttribute {
                    name: name.clone(),
                    value: value.clone(),
                },
                true,
            )])
        }
        TemporaryNodeKind::Attribute { .. } => Err(failure(
            "FXRT1012",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            "xsl:copy of a temporary attribute is outside the private result-tree slice",
        )),
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "the exhaustive private temporary-pattern dispatch remains one semantic ownership point"
)]
fn temporary_matches(
    tree: &TemporaryTree,
    node: usize,
    pattern: &MatchPattern,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if let MatchPattern::Path(path) = pattern {
        return Err(failure_at(
            "FXRT1007",
            FailureCategory::Unsupported,
            Some(request_id),
            path.location.clone(),
            "location-path match patterns on temporary nodes are outside the private evaluator slice",
        ));
    }
    let kind = &tree.nodes[node].kind;
    let matched = match (kind, pattern) {
        (TemporaryNodeKind::Element { name, .. }, MatchPattern::Element(expected))
        | (TemporaryNodeKind::Attribute { name, .. }, MatchPattern::Attribute(expected)) => {
            name == expected
        }
        (
            TemporaryNodeKind::Attribute { name, .. },
            MatchPattern::AttributeNamespace(namespace),
        ) => name.namespace.as_deref() == Some(namespace.as_str()),
        (
            TemporaryNodeKind::Attribute { name, .. },
            MatchPattern::AttributeNameEquals(expected),
        ) => {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            name.namespace.is_none() && name.local == *expected
        }
        (
            TemporaryNodeKind::Element { .. },
            MatchPattern::ElementAtNamedSiblingWithAttributeValue {
                element,
                position,
                attribute,
                value,
                attribute_filters_position,
            },
        ) => temporary_matches_named_sibling_attribute_value(
            tree,
            node,
            element,
            *position,
            attribute,
            value,
            *attribute_filters_position,
            request_id,
            control,
        )?,
        (
            TemporaryNodeKind::Element { .. },
            MatchPattern::ElementWithSequentialPredicates {
                element,
                predicates,
            },
        ) => temporary_matches_sequential_predicates(
            tree, node, element, predicates, request_id, control,
        )?,
        (
            TemporaryNodeKind::Element { .. },
            MatchPattern::DescendantElementPathAtPosition {
                ancestor,
                positioned,
                position,
                leaf,
            },
        ) => temporary_matches_descendant_positioned_path(
            tree, node, ancestor, positioned, *position, leaf, request_id, control,
        )?,
        (TemporaryNodeKind::Element { name, .. }, MatchPattern::ElementLocal(local)) => {
            name.local == *local
        }
        (TemporaryNodeKind::Attribute { .. }, MatchPattern::AnyAttribute)
        | (TemporaryNodeKind::Element { .. }, MatchPattern::AnyElement | MatchPattern::AnyNode)
        | (TemporaryNodeKind::Text(_), MatchPattern::Text | MatchPattern::AnyNode)
        | (TemporaryNodeKind::Comment(_), MatchPattern::Comment | MatchPattern::AnyNode)
        | (
            TemporaryNodeKind::ProcessingInstruction { .. },
            MatchPattern::ProcessingInstruction | MatchPattern::AnyNode,
        ) => true,
        (
            TemporaryNodeKind::ProcessingInstruction { target, .. },
            MatchPattern::ProcessingInstructionNamed(required),
        ) => target == required,
        (_, MatchPattern::QualifiedElementPathAlternatives(alternatives)) => {
            return matches_temporary_path_alternatives(
                tree,
                node,
                alternatives,
                request_id,
                control,
            );
        }
        (_, MatchPattern::UnionAlternatives(alternatives)) => {
            for alternative in alternatives {
                if temporary_matches(tree, node, alternative, request_id, control)? {
                    return Ok(true);
                }
            }
            false
        }
        (
            TemporaryNodeKind::Element { name, .. },
            MatchPattern::ElementWithChild {
                element,
                child: required,
            },
        ) if name == element => {
            for child in &tree.nodes[node].children {
                control
                    .charge(WorkDomain::XPathNodeVisit, 1)
                    .map_err(|failure| control_failure(failure, request_id))?;
                let child_matches = match (required, &tree.nodes[*child].kind) {
                    (
                        ChildPresenceTest::Element(expected),
                        TemporaryNodeKind::Element { name, .. },
                    ) => expected == name,
                    (ChildPresenceTest::Text, TemporaryNodeKind::Text(_)) => true,
                    _ => false,
                };
                if child_matches {
                    return Ok(true);
                }
            }
            false
        }
        (
            TemporaryNodeKind::Element { attributes, .. },
            MatchPattern::AnyElementWithAttribute(required),
        ) => {
            for attribute in attributes {
                control
                    .charge(WorkDomain::XPathNodeVisit, 1)
                    .map_err(|failure| control_failure(failure, request_id))?;
                if matches!(
                    &tree.nodes[*attribute].kind,
                    TemporaryNodeKind::Attribute { name, .. } if name == required
                ) {
                    return Ok(true);
                }
            }
            false
        }
        (
            TemporaryNodeKind::Element { attributes, .. },
            MatchPattern::AnyElementWithAttributeValue { attribute, value },
        ) => {
            temporary_has_attribute_value(tree, attributes, attribute, value, request_id, control)?
        }
        (
            TemporaryNodeKind::Element {
                name, attributes, ..
            },
            MatchPattern::ElementWithAttributeValue {
                element,
                attribute,
                value,
            },
        ) if name == element => {
            temporary_has_attribute_value(tree, attributes, attribute, value, request_id, control)?
        }
        (
            TemporaryNodeKind::Element {
                name, attributes, ..
            },
            MatchPattern::ElementWithTwoAttributeValues {
                element,
                first_attribute,
                first_value,
                second_attribute,
                second_value,
            },
        ) if name == element => temporary_has_two_attribute_values(
            tree,
            attributes,
            first_attribute,
            first_value,
            second_attribute,
            second_value,
            request_id,
            control,
        )?,
        (
            TemporaryNodeKind::Element { .. },
            MatchPattern::DescendantElementAtNamedSiblingBoundary {
                ancestor,
                element,
                boundary,
            },
        ) => temporary_matches_descendant_sibling_boundary(
            tree, node, ancestor, element, *boundary, request_id, control,
        )?,
        (TemporaryNodeKind::Element { .. }, MatchPattern::AnyElementNumberEquals(expected)) => {
            let value = super::runtime_context::temporary_node_string_value(
                tree, node, request_id, control,
            )?;
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(&value)
                == Some(f64::from(*expected))
        }
        (
            TemporaryNodeKind::Element { attributes, .. },
            MatchPattern::AnyElementWithAttributeNumberEquals { attribute, value },
        ) => temporary_has_attribute_number(
            tree, attributes, attribute, *value, request_id, control,
        )?,
        (
            TemporaryNodeKind::Element { .. },
            MatchPattern::AnyElementBooleanPredicate(predicate),
        ) => temporary_matches_boolean_predicate(tree, node, predicate, request_id, control)?,
        (
            TemporaryNodeKind::Element { name, .. },
            MatchPattern::ElementBooleanPredicate { element, predicate },
        ) if name == element => {
            temporary_matches_boolean_predicate(tree, node, predicate, request_id, control)?
        }
        (
            TemporaryNodeKind::Element { name, .. },
            MatchPattern::ElementNodeSetStringEquals {
                element,
                children,
                attributes,
                value,
            },
        ) if name == element => temporary_node_set_string_equals(
            tree, node, children, attributes, value, request_id, control,
        )?,
        (
            _,
            MatchPattern::NodeStringPredicate {
                node_test,
                predicate,
            },
        ) => temporary_string_predicate_matches(
            tree, node, node_test, predicate, request_id, control,
        )?,
        _ => false,
    };
    Ok(matched)
}

#[allow(clippy::too_many_arguments)]
fn temporary_node_set_string_equals(
    tree: &TemporaryTree,
    node: usize,
    children: &[ExpandedName],
    attributes: &[ExpandedName],
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    for child in &tree.nodes[node].children {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if matches!(
            &tree.nodes[*child].kind,
            TemporaryNodeKind::Element { name, .. } if children.contains(name)
        ) && super::runtime_context::temporary_node_string_value(
            tree, *child, request_id, control,
        )? == value
        {
            return Ok(true);
        }
    }
    let TemporaryNodeKind::Element {
        attributes: node_attributes,
        ..
    } = &tree.nodes[node].kind
    else {
        return Ok(false);
    };
    for attribute in node_attributes {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if matches!(
            &tree.nodes[*attribute].kind,
            TemporaryNodeKind::Attribute { name, value: lexical }
                if attributes.contains(name) && lexical == value
        ) {
            return Ok(true);
        }
    }
    Ok(false)
}

struct TemporaryBooleanContext<'a> {
    tree: &'a TemporaryTree,
    node: usize,
    position: usize,
    request_id: &'a str,
    control: &'a mut InvocationControl,
}

impl super::match_boolean_predicate::Context for TemporaryBooleanContext<'_> {
    type Error = ExecutionFailure;

    fn charge_operation(&mut self) -> Result<(), Self::Error> {
        self.control
            .charge(WorkDomain::XPathOperation, 1)
            .map_err(|failure| control_failure(failure, self.request_id))
    }

    fn context_number_equals(&mut self, value: i32) -> Result<bool, Self::Error> {
        let lexical = super::runtime_context::temporary_node_string_value(
            self.tree,
            self.node,
            self.request_id,
            self.control,
        )?;
        Ok(
            crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(&lexical)
                == Some(f64::from(value)),
        )
    }

    fn position(&self) -> usize {
        self.position
    }

    fn attribute_equals(
        &mut self,
        required: &ExpandedName,
        expected: &str,
    ) -> Result<bool, Self::Error> {
        let TemporaryNodeKind::Element { attributes, .. } = &self.tree.nodes[self.node].kind else {
            return Ok(false);
        };
        for attribute in attributes {
            self.control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, self.request_id))?;
            if matches!(
                &self.tree.nodes[*attribute].kind,
                TemporaryNodeKind::Attribute { name, value }
                    if name == required && value == expected
            ) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn attribute_number(
        &mut self,
        required: &ExpandedName,
        relation: crate::xslt::golden_semantics_experiment::MatchNumericRelation,
        expected: i32,
    ) -> Result<bool, Self::Error> {
        let TemporaryNodeKind::Element { attributes, .. } = &self.tree.nodes[self.node].kind else {
            return Ok(false);
        };
        for attribute in attributes {
            self.control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, self.request_id))?;
            if let TemporaryNodeKind::Attribute { name, value } = &self.tree.nodes[*attribute].kind
                && name == required
            {
                return Ok(
                    crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(value)
                        .is_some_and(|actual| {
                            super::match_boolean_predicate::compare_number(
                                actual, expected, relation,
                            )
                        }),
                );
            }
        }
        Ok(false)
    }
}

fn temporary_matches_boolean_predicate(
    tree: &TemporaryTree,
    node: usize,
    predicate: &crate::xslt::golden_semantics_experiment::MatchBooleanPredicate,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let siblings = tree.nodes[node]
        .parent
        .map_or(tree.roots.as_slice(), |parent| {
            tree.nodes[parent].children.as_slice()
        });
    let mut position = 0usize;
    for sibling in siblings {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if matches!(tree.nodes[*sibling].kind, TemporaryNodeKind::Element { .. }) {
            position += 1;
            if *sibling == node {
                break;
            }
        }
    }
    let mut context = TemporaryBooleanContext {
        tree,
        node,
        position,
        request_id,
        control,
    };
    super::match_boolean_predicate::evaluate(predicate, &mut context)
}

#[allow(clippy::too_many_arguments)]
fn temporary_matches_descendant_positioned_path(
    tree: &TemporaryTree,
    node: usize,
    ancestor: &ExpandedName,
    positioned: &ExpandedName,
    position: usize,
    leaf: &ExpandedName,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if !matches!(
        &tree.nodes[node].kind,
        TemporaryNodeKind::Element { name, .. } if name == leaf
    ) {
        return Ok(false);
    }
    let Some(parent) = tree.nodes[node].parent else {
        return Ok(false);
    };
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    if !matches!(
        &tree.nodes[parent].kind,
        TemporaryNodeKind::Element { name, .. } if name == positioned
    ) {
        return Ok(false);
    }
    let Some(grandparent) = tree.nodes[parent].parent else {
        return Ok(false);
    };
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    if !matches!(
        &tree.nodes[grandparent].kind,
        TemporaryNodeKind::Element { name, .. } if name == ancestor
    ) {
        return Ok(false);
    }
    let mut filtered_position = 0usize;
    for sibling in &tree.nodes[grandparent].children {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if matches!(
            &tree.nodes[*sibling].kind,
            TemporaryNodeKind::Element { name, .. } if name == positioned
        ) {
            filtered_position += 1;
        }
        if *sibling == parent {
            return Ok(filtered_position == position);
        }
    }
    Ok(false)
}

#[allow(clippy::too_many_arguments)]
fn temporary_matches_descendant_sibling_boundary(
    tree: &TemporaryTree,
    node: usize,
    ancestor: &ExpandedName,
    element: &ExpandedName,
    boundary: NamedSiblingBoundary,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if !matches!(
        &tree.nodes[node].kind,
        TemporaryNodeKind::Element { name, .. } if name == element
    ) {
        return Ok(false);
    }
    let Some(parent) = tree.nodes[node].parent else {
        return Ok(false);
    };
    let mut named_position = 0usize;
    let mut candidate_position = None;
    let mut later_match = false;
    for sibling in &tree.nodes[parent].children {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if matches!(
            &tree.nodes[*sibling].kind,
            TemporaryNodeKind::Element { name, .. } if name == element
        ) {
            named_position += 1;
            if candidate_position.is_some() {
                later_match = true;
            }
        }
        if *sibling == node {
            candidate_position = Some(named_position);
        }
    }
    if !super::template_selector::sibling_boundary_accepts(
        candidate_position,
        later_match,
        boundary,
    ) {
        return Ok(false);
    }
    let mut current = Some(parent);
    while let Some(candidate_ancestor) = current {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if matches!(
            &tree.nodes[candidate_ancestor].kind,
            TemporaryNodeKind::Element { name, .. } if name == ancestor
        ) {
            return Ok(true);
        }
        current = tree.nodes[candidate_ancestor].parent;
    }
    Ok(false)
}

fn temporary_matches_sequential_predicates(
    tree: &TemporaryTree,
    node: usize,
    element: &ExpandedName,
    predicates: &[crate::xslt::golden_semantics_experiment::MatchSequencePredicate],
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if !matches!(
        &tree.nodes[node].kind,
        TemporaryNodeKind::Element { name, .. } if name == element
    ) {
        return Ok(false);
    }
    let Some(parent) = tree.nodes[node].parent else {
        return Ok(false);
    };
    let mut candidates = Vec::new();
    for sibling in &tree.nodes[parent].children {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if matches!(
            &tree.nodes[*sibling].kind,
            TemporaryNodeKind::Element { name, .. } if name == element
        ) {
            candidates.push(*sibling);
        }
    }
    for predicate in predicates {
        let size = candidates.len();
        let mut filtered = Vec::with_capacity(size);
        for (offset, candidate) in candidates.into_iter().enumerate() {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            let attribute_value = if let Some(required) = required_attribute(predicate) {
                let TemporaryNodeKind::Element { attributes, .. } = &tree.nodes[candidate].kind
                else {
                    unreachable!("candidate list contains only elements");
                };
                let mut value = None;
                for attribute in attributes {
                    control
                        .charge(WorkDomain::XPathNodeVisit, 1)
                        .map_err(|failure| control_failure(failure, request_id))?;
                    if let TemporaryNodeKind::Attribute {
                        name,
                        value: lexical,
                    } = &tree.nodes[*attribute].kind
                        && name == required
                    {
                        value = Some(lexical.as_str());
                        break;
                    }
                }
                value
            } else {
                None
            };
            if evaluate_sequence_predicate(predicate, offset + 1, size, attribute_value) {
                filtered.push(candidate);
            }
        }
        candidates = filtered;
    }
    Ok(candidates.contains(&node))
}

fn temporary_has_attribute_number(
    tree: &TemporaryTree,
    attributes: &[usize],
    required_name: &ExpandedName,
    required_value: i32,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    for attribute in attributes {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if let TemporaryNodeKind::Attribute { name, value } = &tree.nodes[*attribute].kind
            && name == required_name
        {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            if crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(value)
                == Some(f64::from(required_value))
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

#[allow(clippy::too_many_arguments)]
fn temporary_matches_named_sibling_attribute_value(
    tree: &TemporaryTree,
    node: usize,
    element: &ExpandedName,
    position: usize,
    attribute: &ExpandedName,
    value: &str,
    attribute_filters_position: bool,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let TemporaryNodeKind::Element {
        name, attributes, ..
    } = &tree.nodes[node].kind
    else {
        return Ok(false);
    };
    if name != element
        || !temporary_has_attribute_value(tree, attributes, attribute, value, request_id, control)?
    {
        return Ok(false);
    }
    let Some(parent) = tree.nodes[node].parent else {
        return Ok(false);
    };
    let mut filtered_position = 0usize;
    for sibling in &tree.nodes[parent].children {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        let TemporaryNodeKind::Element {
            name, attributes, ..
        } = &tree.nodes[*sibling].kind
        else {
            continue;
        };
        if name != element {
            continue;
        }
        if !attribute_filters_position
            || temporary_has_attribute_value(
                tree, attributes, attribute, value, request_id, control,
            )?
        {
            filtered_position += 1;
        }
        if *sibling == node {
            return Ok(filtered_position == position);
        }
    }
    Ok(false)
}

fn temporary_has_attribute_value(
    tree: &TemporaryTree,
    attributes: &[usize],
    required_name: &ExpandedName,
    required_value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    for attribute in attributes {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if matches!(
            &tree.nodes[*attribute].kind,
            TemporaryNodeKind::Attribute { name, value }
                if name == required_name && value == required_value
        ) {
            return Ok(true);
        }
    }
    Ok(false)
}

#[allow(clippy::too_many_arguments)]
fn temporary_has_two_attribute_values(
    tree: &TemporaryTree,
    attributes: &[usize],
    first_attribute: &ExpandedName,
    first_value: &str,
    second_attribute: &ExpandedName,
    second_value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let mut first_matches = false;
    let mut second_matches = false;
    for attribute in attributes {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if let TemporaryNodeKind::Attribute { name, value } = &tree.nodes[*attribute].kind {
            first_matches |= name == first_attribute && value == first_value;
            second_matches |= name == second_attribute && value == second_value;
        }
    }
    Ok(first_matches && second_matches)
}

fn temporary_string_predicate_matches(
    tree: &TemporaryTree,
    node: usize,
    node_test: &MatchNodeTest,
    predicate: &MatchStringPredicate,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if temporary_node_test_matches(&tree.nodes[node].kind, node_test) {
        let value =
            super::runtime_context::temporary_node_string_value(tree, node, request_id, control)?;
        Ok(match predicate {
            MatchStringPredicate::Equals(expected) => value == *expected,
            MatchStringPredicate::NotEquals(expected) => value != *expected,
            MatchStringPredicate::EqualsEither(left, right) => value == *left || value == *right,
            MatchStringPredicate::Contains(expected) => value.contains(expected),
        })
    } else {
        Ok(false)
    }
}

fn temporary_node_test_matches(kind: &TemporaryNodeKind, node_test: &MatchNodeTest) -> bool {
    match (kind, node_test) {
        (TemporaryNodeKind::Element { name, .. }, MatchNodeTest::Element(expected)) => {
            name == expected
        }
        (TemporaryNodeKind::Text(_), MatchNodeTest::Text)
        | (TemporaryNodeKind::Comment(_), MatchNodeTest::Comment) => true,
        (
            TemporaryNodeKind::ProcessingInstruction { target, .. },
            MatchNodeTest::ProcessingInstruction(required),
        ) => required.as_ref().is_none_or(|required| target == required),
        _ => false,
    }
}

fn matches_temporary_path_alternatives(
    tree: &TemporaryTree,
    node: usize,
    alternatives: &[Vec<ExpandedName>],
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    for path in alternatives {
        let mut current = Some(node);
        let mut matches = true;
        for expected in path.iter().rev() {
            let Some(candidate) = current else {
                matches = false;
                break;
            };
            control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            if !matches!(
                &tree.nodes[candidate].kind,
                TemporaryNodeKind::Element { name, .. } if name == expected
            ) {
                matches = false;
                break;
            }
            current = tree.nodes[candidate].parent;
        }
        if matches {
            return Ok(true);
        }
    }
    Ok(false)
}

fn copy_temporary_text(
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    control
        .charge(WorkDomain::ResultNode, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    control
        .charge(WorkDomain::ResultTextByte, value.len())
        .map_err(|failure| control_failure(failure, request_id))?;
    Ok(vec![ResultNode::Text(value.to_owned())])
}

fn copy_temporary_text_node(
    tree: &TemporaryTree,
    node: usize,
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    if !tree.xslt10_disable_output_escaping_text.contains(&node) {
        return copy_temporary_text(value, request_id, control);
    }
    control
        .charge(WorkDomain::ResultNode, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    control
        .charge(WorkDomain::ResultTextByte, value.len())
        .map_err(|failure| control_failure(failure, request_id))?;
    Ok(vec![ResultNode::Xslt10DisableOutputEscapingText(
        value.to_owned(),
    )])
}

fn copy_temporary_comment(
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    control
        .charge(WorkDomain::ResultNode, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    control
        .charge(WorkDomain::ResultTextByte, value.len())
        .map_err(|failure| control_failure(failure, request_id))?;
    Ok(vec![ResultNode::Comment(value.to_owned())])
}

fn copy_temporary_processing_instruction(
    target: &str,
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    control
        .charge(WorkDomain::ResultNode, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    control
        .charge(WorkDomain::ResultTextByte, target.len() + value.len())
        .map_err(|failure| control_failure(failure, request_id))?;
    Ok(vec![ResultNode::ProcessingInstruction {
        target: target.to_owned(),
        value: value.to_owned(),
    }])
}

#[cfg(test)]
mod chained_match_tests {
    use super::*;
    use crate::xdm::owned_tree_experiment::SourceLocation;
    use crate::xpath::path_experiment::parse_location_path;

    #[test]
    fn unsupported_temporary_chained_match_does_not_silently_return_false() {
        let location = SourceLocation {
            resource: "memory:chained-match.xsl".to_owned(),
            span: 20..45,
        };
        let path = parse_location_path("a/b[position() < last()]", location.clone())
            .expect("bounded path");
        let tree = TemporaryTree {
            identity: 1,
            roots: Vec::new(),
            nodes: Vec::new(),
            xslt10_disable_output_escaping_text: std::collections::HashSet::default(),
        };
        let failure = temporary_matches(
            &tree,
            0,
            &MatchPattern::Path(path),
            "chained-match",
            &mut InvocationControl::unbounded(),
        )
        .expect_err("reject before reading a temporary node or applying fallback");
        assert_eq!(failure.category, FailureCategory::Unsupported);
        assert_eq!(failure.code, "FXRT1007");
        assert_eq!(failure.location, Some(location));
    }
}

#[cfg(test)]
mod b17_pattern_preflight {
    use super::*;

    #[test]
    fn b17_node_pattern_positive_kinds() {
        for kind in [
            TemporaryNodeKind::Element {
                name: ExpandedName {
                    namespace: None,
                    local: "r".into(),
                },
                namespaces: vec![],
                attributes: vec![],
            },
            TemporaryNodeKind::Text("text".into()),
            TemporaryNodeKind::Comment("comment".into()),
            TemporaryNodeKind::ProcessingInstruction {
                target: "pi".into(),
                value: "value".into(),
            },
        ] {
            let mut control = InvocationControl::unbounded();
            let tree = super::super::runtime_context::materialize_parentless_temporary_node(
                kind,
                "b17-kind",
                &mut control,
            )
            .unwrap();
            assert!(
                temporary_matches(
                    &tree,
                    tree.roots[0],
                    &MatchPattern::AnyNode,
                    "b17-kind",
                    &mut control
                )
                .unwrap()
            );
            assert!(
                !temporary_matches(
                    &tree,
                    tree.roots[0],
                    &MatchPattern::AnyAttribute,
                    "b17-kind",
                    &mut control
                )
                .unwrap()
            );
        }
    }

    #[test]
    fn b17_node_pattern_excludes_temporary_attributes() {
        let mut control = InvocationControl::unbounded();
        let tree = super::super::runtime_context::materialize_parentless_temporary_node(
            TemporaryNodeKind::Attribute {
                name: ExpandedName {
                    namespace: None,
                    local: "a".to_owned(),
                },
                value: "v".to_owned(),
            },
            "b17-kind",
            &mut control,
        )
        .unwrap();
        let attribute = temporary_matches(
            &tree,
            tree.roots[0],
            &MatchPattern::AnyAttribute,
            "b17-kind",
            &mut control,
        )
        .unwrap();
        let node = temporary_matches(
            &tree,
            tree.roots[0],
            &MatchPattern::AnyNode,
            "b17-kind",
            &mut control,
        )
        .unwrap();
        eprintln!("B17 temporary attribute: @*={attribute}, node()={node}");
        assert!(attribute);
        assert!(!node, "node() must not match an attribute");
    }
}
