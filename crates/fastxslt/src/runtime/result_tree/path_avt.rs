//! Source paths contribute only their first selected node to an AVT.
use super::{
    AttributeContext, ExecutionFailure, FailureCategory, InvocationControl, LocationPath,
    WorkDomain, Xslt10AvtExpression, Xslt10AvtPart, control_failure, evaluate_binary_numeric_value,
    evaluate_location_path_controlled, evaluate_location_path_union_controlled, failure_at,
};
use crate::xdm::owned_tree_experiment::{SourceLocation, StringValueVisitFailure};

pub(super) fn materialize_source_path_avt(
    prefix: &[&str],
    path: &LocationPath,
    suffix: &str,
    location: &SourceLocation,
    context: &AttributeContext<'_>,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let mut value = String::new();
    for part in prefix {
        append(&mut value, part, context, control)?;
    }
    append_first(
        &mut value,
        Selection::Path(path),
        location,
        context,
        control,
    )?;
    append(&mut value, suffix, context, control)?;
    Ok(value)
}

pub(super) fn multi_path_avt(
    expression: &Xslt10AvtExpression,
    location: &crate::xdm::owned_tree_experiment::SourceLocation,
    context: &AttributeContext<'_>,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let mut value = String::new();
    for part in &expression.parts {
        match part {
            Xslt10AvtPart::Text(text) => append(&mut value, text, context, control)?,
            Xslt10AvtPart::Path(path) => append_first(
                &mut value,
                Selection::Path(path),
                location,
                context,
                control,
            )?,
            Xslt10AvtPart::PathUnion(paths) => append_first(
                &mut value,
                Selection::Union(paths),
                location,
                context,
                control,
            )?,
            Xslt10AvtPart::Numeric(expression) => {
                let node = context.source_focus.map(|(_, node)| node);
                let number = evaluate_binary_numeric_value(
                    context.inputs,
                    node,
                    Some(super::super::SequenceFocus {
                        position: context.focus_position,
                        size: context.focus_size,
                    }),
                    expression,
                    context.variables,
                    control,
                )?;
                append(&mut value, &number, context, control)?;
            }
        }
    }
    Ok(value)
}

#[derive(Clone, Copy)]
enum Selection<'a> {
    Path(&'a LocationPath),
    Union(&'a [LocationPath]),
}

fn append_first(
    value: &mut String,
    selection: Selection<'_>,
    location: &SourceLocation,
    context: &AttributeContext<'_>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let Some((source, node)) = context.source_focus else {
        return Err(failure_at(
            "XPDY0002",
            FailureCategory::Invalid,
            Some(context.request_id),
            location.clone(),
            match selection {
                Selection::Path(_) => {
                    "the source-path attribute expression requires a source-node context"
                }
                Selection::Union(_) => {
                    "the source-path union attribute expression requires a source-node context"
                }
            },
        ));
    };
    let selected = match selection {
        Selection::Path(path) => evaluate_location_path_controlled(source, node, path, control),
        Selection::Union(paths) => {
            evaluate_location_path_union_controlled(source, node, paths, control)
        }
    }
    .map_err(|failure| control_failure(failure, context.request_id))?;
    if let Some(&first) = selected.first() {
        append_node(value, source, first, context, control)?;
    }
    Ok(())
}

pub(super) fn append_node(
    value: &mut String,
    source: &super::Document,
    node: super::NodeId,
    context: &AttributeContext<'_>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    visit(source, node, context, control, &mut |part, control| {
        append(value, part, context, control)
    })
}

pub(super) fn node_equals(
    source: &super::Document,
    node: super::NodeId,
    expected: &str,
    context: &AttributeContext<'_>,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let mut remaining = Some(expected);
    visit(source, node, context, control, &mut |part, _| {
        remaining = remaining.and_then(|tail| tail.strip_prefix(part));
        Ok(())
    })?;
    Ok(remaining == Some(""))
}

fn visit(
    source: &super::Document,
    node: super::NodeId,
    context: &AttributeContext<'_>,
    control: &mut InvocationControl,
    sink: &mut impl FnMut(&str, &mut InvocationControl) -> Result<(), ExecutionFailure>,
) -> Result<(), ExecutionFailure> {
    source
        .visit_string_value_controlled(node, control, sink)
        .map_err(|error| match error {
            StringValueVisitFailure::Control(failure) => {
                control_failure(failure, context.request_id)
            }
            StringValueVisitFailure::Sink(failure) => failure,
        })
}

fn append(
    value: &mut String,
    part: &str,
    context: &AttributeContext<'_>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    // PI targets are charged by their result constructor.
    if context.retains_attribute && !part.is_empty() {
        control
            .charge(WorkDomain::ResultTextByte, part.len())
            .map_err(|failure| control_failure(failure, context.request_id))?;
    }
    value.push_str(part);
    Ok(())
}
