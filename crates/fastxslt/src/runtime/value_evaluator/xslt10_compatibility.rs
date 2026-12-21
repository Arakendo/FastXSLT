//! Private `XPath` 1.0 value-conversion compatibility operations.

#[path = "xslt10_compatibility/position_equality.rs"]
mod position_equality;

#[path = "xslt10_compatibility/numeric_pairs.rs"]
mod numeric_pairs;
pub(super) use numeric_pairs::compare as variable_numeric_pair_relation;
pub(in crate::runtime) use numeric_pairs::{
    Operand as NumericPairOperand, completed_operand as completed_numeric_pair_operand,
};

#[path = "xslt10_compatibility/variable_equality.rs"]
mod variable_equality;
pub(super) use variable_equality::compare as variable_scalar_equality;
pub(in crate::runtime) use variable_equality::{
    Operand as EqualityOperand, child_name_operand, completed_operand as completed_equality_operand,
};

use std::borrow::Cow;
use std::collections::HashMap;

use crate::execution_control_experiment::{InvocationControl, WorkDomain};
use crate::xdm::atomic_value_experiment::{AtomicValue, BuiltinAtomicType};
use crate::xdm::owned_tree_experiment::{Document, NodeId};
use crate::xpath::path_experiment::{LocationPath, evaluate_location_path_controlled};
use crate::xslt::golden_semantics_experiment::{
    Xslt10ComposedPathTranslate, Xslt10ConcatExpression, Xslt10ConcatPart,
    Xslt10NormalizedVariableTranslate, Xslt10PathStringFunction, Xslt10PathStringFunctionKind,
    Xslt10PathSubstring, Xslt10PathTranslate, Xslt10PositionOperand, Xslt10StringOperand,
    Xslt10TranslateOperand, Xslt10VariableStringFunction, Xslt10VariableSubstring,
};

use super::super::{
    ExecutionFailure, FailureCategory, ResultNode, RuntimeVariables, SequenceInputs,
    control_failure, failure, required_source_context, runtime_context,
};
use super::{append_boolean, append_source_string_value, append_text, normalized_node_string};

#[cfg(test)]
#[path = "xslt10_compatibility/temporary_string_tests.rs"]
mod temporary_string_tests;

fn temporary_string<'a>(
    tree: &'a runtime_context::TemporaryTree,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Cow<'a, str>, ExecutionFailure> {
    // A single text root already owns the complete string value. Charge
    // the same visit as the full traversal before lending it to the caller.
    if let [root] = tree.roots.as_slice()
        && let runtime_context::TemporaryNodeKind::Text(text) = &tree.nodes[*root].kind
    {
        control
            .charge(WorkDomain::XdmStringValueNode, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        return Ok(Cow::Borrowed(text));
    }
    runtime_context::temporary_tree_string_value(tree, request_id, control).map(Cow::Owned)
}

pub(super) fn variable_string_value(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    variable_string_value_at(
        inputs,
        name,
        variables,
        control,
        #[cfg(test)]
        None,
    )
    .map(Cow::into_owned)
}

pub(in crate::runtime) fn variable_string_value_at<'a>(
    inputs: &'a SequenceInputs<'_>,
    name: &str,
    variables: &'a RuntimeVariables,
    control: &mut InvocationControl,
    #[cfg(test)] location: Option<&crate::xdm::owned_tree_experiment::SourceLocation>,
) -> Result<Cow<'a, str>, ExecutionFailure> {
    variable_string_value_for(
        inputs,
        name,
        variables,
        control,
        #[cfg(test)]
        location,
        #[cfg(test)]
        false,
    )
}

fn variable_string_value_for<'a>(
    inputs: &'a SequenceInputs<'_>,
    name: &str,
    variables: &'a RuntimeVariables,
    control: &mut InvocationControl,
    #[cfg(test)] location: Option<&crate::xdm::owned_tree_experiment::SourceLocation>,
    #[cfg(test)] comparison: bool,
) -> Result<Cow<'a, str>, ExecutionFailure> {
    if let Some(value) = variables.atomics.get(name) {
        return Ok(atomic_string_lexical(value));
    }
    if variables.allows_global_fallback(name)
        && let Some(owner) = inputs.initializing_globals
    {
        return owner.read_legacy_string(name, control).map(Cow::Owned);
    }
    if variables.allows_global_fallback(name)
        && let Some(value) = inputs.globals.atomics.get(name)
    {
        return Ok(atomic_string_lexical(value));
    }
    if let Some(values) = variables.atomic_sequences.get(name) {
        return Ok(values
            .first()
            .map_or(Cow::Borrowed(""), atomic_string_lexical));
    }
    if let Some(values) = variables.detached_source_node_strings(name) {
        return Ok(Cow::Borrowed(values.first().map_or("", String::as_str)));
    }
    if let Some((owner, nodes)) = variables.retained_source(inputs.globals, name) {
        return nodes.first().map_or_else(
            || Ok(Cow::Borrowed("")),
            |node| {
                owner
                    .string_value_controlled(*node, control)
                    .map(Cow::Owned)
                    .map_err(|failure| control_failure(failure, inputs.request_id))
            },
        );
    }
    if let Some(nodes) = variables.source_nodes_in_context(inputs, name)? {
        let Some(node) = nodes.first() else {
            return Ok(Cow::Borrowed(""));
        };
        let source = inputs.source.ok_or_else(|| {
            failure(
                "FXRT1004",
                FailureCategory::Unsupported,
                Some(inputs.request_id),
                "an XSLT 1.0 source-node conversion requires a principal source",
            )
        })?;
        return source
            .string_value_controlled(*node, control)
            .map(Cow::Owned)
            .map_err(|failure| control_failure(failure, inputs.request_id));
    }
    if let Some(document) = variables.literal_document(inputs.globals, name) {
        return super::literal_document_value_evaluator::document_string_value(
            inputs, document, control,
        )
        .map(Cow::Owned);
    }
    if let Some(tree) = variables.temporary_tree(inputs.globals, name) {
        return temporary_string(tree, inputs.request_id, control);
    }
    if variables.allows_global_fallback(name) && inputs.globals.empty_sequences.contains(name) {
        return Ok(Cow::Borrowed(""));
    }
    #[cfg(test)]
    if variables.allows_global_fallback(name)
        && let Some(reader) = &inputs.globals.demand_string_reference
        && let Some(value) = reader.read(name, location, comparison, control)?
    {
        return Ok(Cow::Owned(value));
    }
    Err(failure(
        "FXRT0002",
        FailureCategory::Invalid,
        Some(inputs.request_id),
        format!("unbound variable: ${name}"),
    ))
}

/// `XPath` 1.0 display conversion must not erase the stored numeric sign.
pub(in crate::runtime) fn atomic_string_value(value: &AtomicValue) -> String {
    atomic_string_lexical(value).into_owned()
}

fn atomic_string_lexical(value: &AtomicValue) -> Cow<'_, str> {
    if value.atomic_type() == BuiltinAtomicType::Double
        && let Ok(number) = value.lexical().parse::<f64>()
    {
        return Cow::Owned(
            crate::xpath::constant_numeric_experiment::xslt10_double_lexical(number),
        );
    }
    Cow::Borrowed(value.lexical())
}

// Preserve typed numbers (including infinities) and booleans. Only strings
// and first-node string values need the XPath 1.0 numeric lexical grammar.
pub(in crate::runtime) fn xslt10_number_operand(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<f64, ExecutionFailure> {
    if let Some(value) = typed_numeric_operand(inputs, name, variables) {
        return Ok(value.number());
    }
    let text = variable_string_value(inputs, name, variables, control)?;
    Ok(
        crate::xpath::constant_boolean_experiment::parse_xpath10_numeric_string(&text)
            .unwrap_or(f64::NAN),
    )
}

fn typed_numeric_operand(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
) -> Option<variable_equality::Operand> {
    let atomic = variables
        .atomics
        .get(name)
        .or_else(|| {
            variables
                .atomic_sequences
                .get(name)
                .and_then(|values| values.first())
        })
        .or_else(|| {
            variables
                .allows_global_fallback(name)
                .then(|| inputs.globals.atomics.get(name))
                .flatten()
        });
    atomic.and_then(variable_equality::boolean_or_number)
}

pub(super) fn variable_numeric_lexical_value(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let atomic = variables.atomics.get(name).or_else(|| {
        variables
            .allows_global_fallback(name)
            .then(|| inputs.globals.atomics.get(name))
            .flatten()
    });
    if let Some(value) = atomic {
        return Ok(xslt10_atomic_number_lexical(value));
    }
    if let Some(value) = variables
        .atomic_sequences
        .get(name)
        .and_then(|values| values.first())
    {
        return Ok(xslt10_atomic_number_lexical(value));
    }
    variable_string_value(inputs, name, variables, control)
}

fn xslt10_atomic_number_lexical(value: &AtomicValue) -> String {
    if value.atomic_type() == BuiltinAtomicType::Boolean {
        if value.lexical() == "true" {
            "1".to_owned()
        } else {
            "0".to_owned()
        }
    } else {
        value.lexical().to_owned()
    }
}

pub(super) fn variable_string_length(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<usize, ExecutionFailure> {
    variable_string_length_at(
        inputs,
        name,
        variables,
        control,
        #[cfg(test)]
        None,
    )
}

pub(super) fn variable_string_length_at(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
    #[cfg(test)] location: Option<&crate::xdm::owned_tree_experiment::SourceLocation>,
) -> Result<usize, ExecutionFailure> {
    let value = variable_string_value_at(
        inputs,
        name,
        variables,
        control,
        #[cfg(test)]
        location,
    )?;
    let mut length = 0_usize;
    for _ in value.chars() {
        control
            .charge(WorkDomain::XPathOperation, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        length = length.checked_add(1).ok_or_else(|| {
            failure(
                "FOAR0002",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                "variable string length exceeds the supported integer range",
            )
        })?;
    }
    Ok(length)
}

pub(super) fn append_variable_path(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    path: &LocationPath,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    if variables
        .retained_source(inputs.globals, variable)
        .is_some()
        && let Some((owner, selected)) = super::super::bound_variable_path::select(
            inputs,
            variable,
            &crate::xslt::golden_semantics_experiment::BoundVariablePath::Path(path.clone()),
            variables,
            control,
        )?
    {
        if let Some(node) = selected.first() {
            let value = owner
                .string_value_controlled(*node, control)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            append_text(result, &value, inputs.request_id, control)?;
        }
        return Ok(());
    }
    if let Some(dynamic) = variables.literal_document(inputs.globals, variable) {
        let effective = super::super::derive_effective_source(
            &inputs.program.source_whitespace,
            dynamic.document.as_ref(),
            super::super::WhitespaceRepresentation::VisibilityView,
            inputs.request_id,
            control,
        )?;
        let document = effective.as_ref().unwrap_or(dynamic.document.as_ref());
        let selected =
            evaluate_location_path_controlled(document, document.document_node(), path, control)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if let Some(node) = selected.first() {
            let value = document
                .string_value_controlled(*node, control)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            append_text(result, &value, inputs.request_id, control)?;
        }
        return Ok(());
    }
    let source = required_comparison_source(inputs)?;
    let roots = variables
        .source_nodes_in_context(inputs, variable)?
        .ok_or_else(|| {
            failure(
                "XPTY0019",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("variable path requires a source-node sequence: ${variable}"),
            )
        })?;
    let mut selected = Vec::new();
    for root in roots {
        selected.extend(
            evaluate_location_path_controlled(source, *root, path, control)
                .map_err(|failure| control_failure(failure, inputs.request_id))?,
        );
    }
    selected.sort_unstable_by_key(|node| source.document_order(*node));
    selected.dedup();
    if let Some(node) = selected.first() {
        append_source_string_value(inputs, *node, result, control)?;
    }
    Ok(())
}

pub(super) fn variable_string_comparison(
    inputs: &SequenceInputs<'_>,
    name: &str,
    expected: &str,
    equal: bool,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    variable_string_comparison_at(
        inputs,
        name,
        expected,
        equal,
        variables,
        control,
        #[cfg(test)]
        None,
    )
}

pub(super) fn variable_string_comparison_at(
    inputs: &SequenceInputs<'_>,
    name: &str,
    expected: &str,
    equal: bool,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
    #[cfg(test)] location: Option<&crate::xdm::owned_tree_experiment::SourceLocation>,
) -> Result<bool, ExecutionFailure> {
    if inputs.initializing_globals.is_some()
        && let Some(value) = variables.atomics.get(name)
        && !matches!(
            value.atomic_type(),
            BuiltinAtomicType::String | BuiltinAtomicType::UntypedAtomic
        )
    {
        return Err(failure(
            "FXRT1004",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            "typed scalar comparisons during global construction are not yet admitted",
        ));
    }
    #[cfg(test)]
    if variables.allows_global_fallback(name)
        && let Some(reader) = &inputs.globals.demand_source_reference
        && let Some((owner, nodes)) = reader.read_at(name, location, control)?
    {
        let mut frame = variables.clone();
        frame.bind_retained_source_nodes(name.to_owned(), owner, nodes);
        return variable_string_comparison_at(
            inputs, name, expected, equal, &frame, control, location,
        );
    }
    if let Some(values) = variables.detached_source_node_strings(name) {
        return Ok(values.iter().any(|actual| (actual == expected) == equal));
    }
    if variables.allows_global_fallback(name)
        && let Some(owner) = inputs.initializing_globals
    {
        return owner.read_string_comparison(name, expected, equal, control);
    }
    if let Some(nodes) = variables.source_nodes_in_context(inputs, name)? {
        let source = required_comparison_source(inputs)?;
        return source_string_comparison(
            source,
            nodes,
            expected,
            equal,
            inputs.request_id,
            control,
        );
    }
    // XPath 1.0 section 3.4 converts the literal to the scalar's type.
    // Global construction keeps its separate admission and timing rules.
    if inputs.initializing_globals.is_none()
        && let Some(actual) = typed_numeric_operand(inputs, name, variables)
    {
        let matches = match actual {
            variable_equality::Operand::Boolean(value) => value != expected.is_empty(),
            _ => number_equals(expected, actual.number()),
        };
        return Ok(matches == equal);
    }
    let actual = variable_string_value_for(
        inputs,
        name,
        variables,
        control,
        #[cfg(test)]
        location,
        #[cfg(test)]
        true,
    )?;
    Ok((actual == expected) == equal)
}

/// Equality and inequality are independently existential for `XPath` 1.0 node sets.
/// Keep initialization and ordinary execution on the same charged traversal.
pub(in crate::runtime) fn source_string_comparison(
    source: &Document,
    nodes: &[NodeId],
    expected: &str,
    equal: bool,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    source_value_predicate(source, nodes, request_id, control, &|actual| {
        (actual == expected) == equal
    })
}

/// Shared charged traversal; the caller supplies only the scalar comparison.
pub(in crate::runtime) fn source_value_predicate(
    source: &Document,
    nodes: &[NodeId],
    request_id: &str,
    control: &mut InvocationControl,
    matches: &impl Fn(&str) -> bool,
) -> Result<bool, ExecutionFailure> {
    for node in nodes {
        let actual = source
            .string_value_controlled(*node, control)
            .map_err(|failure| control_failure(failure, request_id))?;
        if matches(&actual) {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn variable_number_comparison(
    inputs: &SequenceInputs<'_>,
    name: &str,
    expected: f64,
    equal: bool,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    // XPath 1.0 §3.4 gives Boolean scalars precedence for equality.
    // Initializer reads retain the demand resolver's narrower type checks.
    if inputs.initializing_globals.is_none()
        && let Some(actual) = typed_numeric_operand(inputs, name, variables)
    {
        let matches = match actual {
            variable_equality::Operand::Boolean(value) => {
                value == variable_equality::Operand::Number(expected).boolean()
            }
            _ => actual.number().partial_cmp(&expected) == Some(std::cmp::Ordering::Equal),
        };
        return Ok(matches == equal);
    }
    variable_numeric_predicate(inputs, name, variables, control, &|actual| {
        number_equals(actual, expected) == equal
    })
}

pub(super) fn variable_number_relation(
    inputs: &SequenceInputs<'_>,
    name: &str,
    expected: f64,
    operator: crate::xslt::golden_semantics_experiment::FocusComparison,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if inputs.initializing_globals.is_none()
        && let Some(actual) = typed_numeric_operand(inputs, name, variables)
    {
        return Ok(super::super::compare_xpath_numbers(
            actual.number(),
            operator,
            expected,
        ));
    }
    variable_numeric_predicate(inputs, name, variables, control, &|actual| {
        let actual =
            crate::xpath::constant_boolean_experiment::parse_xpath10_numeric_string(actual)
                .unwrap_or(f64::NAN);
        super::super::compare_xpath_numbers(actual, operator, expected)
    })
}

fn variable_numeric_predicate(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
    matches: &impl Fn(&str) -> bool,
) -> Result<bool, ExecutionFailure> {
    if inputs.initializing_globals.is_some()
        && let Some(value) = variables.atomics.get(name)
        && !numeric_initializer_scalar(value)
    {
        return Err(failure(
            "FXRT1004",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            "this typed scalar numeric comparison during global construction is not yet admitted",
        ));
    }
    #[cfg(test)]
    if variables.allows_global_fallback(name)
        && let Some(reader) = &inputs.globals.demand_source_reference
        && let Some((owner, nodes)) = reader.read(name, control)?
    {
        let mut frame = variables.clone();
        frame.bind_retained_source_nodes(name.to_owned(), owner, nodes);
        return variable_numeric_predicate(inputs, name, &frame, control, matches);
    }
    if let Some(values) = variables.detached_source_node_strings(name) {
        return Ok(values.iter().any(|actual| matches(actual)));
    }
    if variables.allows_global_fallback(name)
        && let Some(owner) = inputs.initializing_globals
    {
        return owner.read_numeric_predicate(name, control, matches);
    }
    if let Some(nodes) = variables.source_nodes_in_context(inputs, name)? {
        let source = required_comparison_source(inputs)?;
        return source_value_predicate(source, nodes, inputs.request_id, control, matches);
    }
    let actual = variable_string_value_for(
        inputs,
        name,
        variables,
        control,
        #[cfg(test)]
        None,
        #[cfg(test)]
        true,
    )?;
    Ok(matches(&actual))
}

pub(in crate::runtime) fn numeric_initializer_scalar(value: &AtomicValue) -> bool {
    matches!(
        value.atomic_type(),
        BuiltinAtomicType::String
            | BuiltinAtomicType::UntypedAtomic
            | BuiltinAtomicType::Integer
            | BuiltinAtomicType::Decimal
    )
}

fn required_comparison_source<'a>(
    inputs: &SequenceInputs<'a>,
) -> Result<&'a Document, ExecutionFailure> {
    inputs.source.ok_or_else(|| {
        failure(
            "FXRT1004",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            "an XSLT 1.0 source-node comparison requires a principal source",
        )
    })
}

fn number_equals(actual: &str, expected: f64) -> bool {
    crate::xpath::constant_boolean_experiment::parse_xpath10_numeric_string(actual)
        .and_then(|actual| actual.partial_cmp(&expected))
        == Some(std::cmp::Ordering::Equal)
}

pub(super) fn number_lexical(value: &str) -> String {
    crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(value)
        .map_or_else(|| "NaN".to_owned(), f64_lexical)
}

pub(super) fn append_variable_division_string(
    inputs: &SequenceInputs<'_>,
    numerator: &str,
    denominator: &str,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let numerator = variable_numeric_lexical_value(inputs, numerator, variables, control)?;
    let denominator = variable_numeric_lexical_value(inputs, denominator, variables, control)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let numerator =
        crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(&numerator)
            .unwrap_or(f64::NAN);
    let denominator =
        crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(&denominator)
            .unwrap_or(f64::NAN);
    append_text(
        result,
        &f64_lexical(numerator / denominator),
        inputs.request_id,
        control,
    )
}

pub(super) fn append_variable_position_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    selection: (&LocationPath, &str, bool),
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (path, variable, explicit_position_comparison) = selection;
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let node = variable_predicate_node(
        inputs,
        (variable, explicit_position_comparison),
        variables,
        &selected,
        path.single_step_predicate_axis_is_reverse(),
        control,
    )?;
    let Some(node) = node else {
        return Ok(());
    };
    let value = source
        .string_value_controlled(node, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    append_text(result, &value, inputs.request_id, control)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn append_descendant_child_variable_position_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    path: &LocationPath,
    variable: &str,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let predicate = grouped_variable_predicate(inputs, variable, variables, control)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let position = match predicate {
        GroupedPredicate::Number(position) => position,
        GroupedPredicate::Boolean(keep) => {
            if keep && let Some(node) = selected.first().copied() {
                let value = source
                    .string_value_controlled(node, control)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
                append_text(result, &value, inputs.request_id, control)?;
            }
            return Ok(());
        }
    };
    if !position.is_finite() || position < 1.0 || position.fract() != 0.0 {
        return Ok(());
    }
    let Ok(position) = position.to_string().parse::<usize>() else {
        return Ok(());
    };
    let mut parent_positions = HashMap::<NodeId, usize>::new();
    for node in selected {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        let Some(parent) = source.parent(node) else {
            continue;
        };
        let current = parent_positions.entry(parent).or_default();
        *current += 1;
        if *current == position {
            let value = source
                .string_value_controlled(node, control)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            return append_text(result, &value, inputs.request_id, control);
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn append_grouped_position_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    selection: &LocationPath,
    position: &Xslt10PositionOperand,
    suffix: &LocationPath,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, selection, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let predicate = match position {
        Xslt10PositionOperand::Variable(variable) => {
            grouped_variable_predicate(inputs, variable, variables, control)?
        }
        Xslt10PositionOperand::Literal(value) => GroupedPredicate::Number(
            crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(value)
                .unwrap_or(f64::NAN),
        ),
    };
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    // The value consumer needs only the first node in document order, but every
    // surviving context must execute its suffix (including its control charges).
    let contexts = match predicate {
        GroupedPredicate::Number(position) => position
            .to_string()
            .parse::<usize>()
            .ok()
            .and_then(|position| position.checked_sub(1))
            .and_then(|index| selected.get(index..=index))
            .unwrap_or_default(),
        GroupedPredicate::Boolean(true) => selected.as_slice(),
        GroupedPredicate::Boolean(false) => &[],
    };
    let mut first = None;
    for node in contexts {
        let nodes = evaluate_location_path_controlled(source, *node, suffix, control)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if let Some(node) = nodes.first().copied()
            && first.is_none_or(|previous| {
                source.document_order(node) < source.document_order(previous)
            })
        {
            first = Some(node);
        }
    }
    let Some(node) = first else {
        return Ok(());
    };
    let value = source
        .string_value_controlled(node, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    append_text(result, &value, inputs.request_id, control)
}

/// Bare predicates preserve the operand type; only numeric values denote positions.
pub(in crate::runtime) fn variable_predicate_node(
    inputs: &SequenceInputs<'_>,
    (name, explicit): (&str, bool),
    variables: &RuntimeVariables,
    nodes: &[NodeId],
    reverse: bool,
    control: &mut InvocationControl,
) -> Result<Option<NodeId>, ExecutionFailure> {
    if explicit {
        return position_equality::first(inputs, name, variables, nodes, reverse, control);
    }
    let predicate = grouped_variable_predicate(inputs, name, variables, control)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    Ok(match predicate {
        GroupedPredicate::Boolean(true) => nodes.first().copied(),
        GroupedPredicate::Boolean(false) => None,
        GroupedPredicate::Number(position) => position
            .to_string()
            .parse::<usize>()
            .ok()
            .and_then(|position| position.checked_sub(1))
            .and_then(|index| {
                if reverse {
                    nodes.iter().rev().nth(index).copied()
                } else {
                    nodes.get(index).copied()
                }
            }),
    })
}

enum GroupedPredicate {
    Number(f64),
    Boolean(bool),
}

fn grouped_variable_predicate(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<GroupedPredicate, ExecutionFailure> {
    if variables.allows_global_fallback(name)
        && let Some(owner) = inputs.initializing_globals
    {
        let operand = owner.read_equality_operand(name, control)?;
        return Ok(match operand {
            EqualityOperand::Number(value) => GroupedPredicate::Number(value),
            other => GroupedPredicate::Boolean(other.boolean()),
        });
    }
    let atomic = variables
        .atomics
        .get(name)
        .or_else(|| {
            variables
                .allows_global_fallback(name)
                .then(|| inputs.globals.atomics.get(name))
                .flatten()
        })
        .or_else(|| {
            variables
                .atomic_sequences
                .get(name)
                .and_then(|values| match values.as_slice() {
                    [value] => Some(value),
                    _ => None,
                })
        });
    if let Some(value) = atomic
        && matches!(
            value.atomic_type(),
            BuiltinAtomicType::Integer
                | BuiltinAtomicType::Decimal
                | BuiltinAtomicType::Float
                | BuiltinAtomicType::Double
        )
    {
        return Ok(GroupedPredicate::Number(
            value.lexical().parse().unwrap_or(f64::NAN),
        ));
    }
    super::super::evaluate_variable_effective_boolean_value(inputs, name, variables, control)
        .map(GroupedPredicate::Boolean)
}

use crate::xpath::constant_numeric_experiment::xslt10_double_lexical as f64_lexical;

pub(super) fn first_path_string(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    path: &LocationPath,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    first_source_path_string(source, context, path, inputs.request_id, control)
}

fn first_source_path_string(
    source: &Document,
    context: NodeId,
    path: &LocationPath,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, request_id))?;
    let Some(node) = selected.first().copied() else {
        return Ok(String::new());
    };
    source
        .string_value_controlled(node, control)
        .map_err(|failure| control_failure(failure, request_id))
}

pub(super) fn append_path_string_function(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &Xslt10PathStringFunction,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    if matches!(
        expression.kind,
        Xslt10PathStringFunctionKind::Contains | Xslt10PathStringFunctionKind::StartsWith
    ) {
        let value = path_string_predicate(inputs, context, expression, control)?;
        return append_boolean(inputs, value, result, control);
    }
    let value = first_path_string(inputs, context, &expression.path, control)?;
    let path_operand;
    let operand = match &expression.operand {
        Xslt10StringOperand::Literal(value) => value.as_str(),
        Xslt10StringOperand::Path(path) => {
            path_operand = first_path_string(inputs, context, path, control)?;
            &path_operand
        }
    };
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    match expression.kind {
        Xslt10PathStringFunctionKind::Contains => {
            append_boolean(inputs, value.contains(operand), result, control)
        }
        Xslt10PathStringFunctionKind::StartsWith => {
            append_boolean(inputs, value.starts_with(operand), result, control)
        }
        Xslt10PathStringFunctionKind::SubstringBefore => append_text(
            result,
            value.split_once(operand).map_or("", |pair| pair.0),
            inputs.request_id,
            control,
        ),
        Xslt10PathStringFunctionKind::SubstringAfter => append_text(
            result,
            value.split_once(operand).map_or("", |pair| pair.1),
            inputs.request_id,
            control,
        ),
    }
}

pub(super) fn path_string_predicate(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &Xslt10PathStringFunction,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let value = first_path_string(inputs, context, &expression.path, control)?;
    let operand = match &expression.operand {
        Xslt10StringOperand::Literal(value) => Cow::Borrowed(value.as_str()),
        Xslt10StringOperand::Path(path) => {
            Cow::Owned(first_path_string(inputs, context, path, control)?)
        }
    };
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    Ok(match expression.kind {
        Xslt10PathStringFunctionKind::Contains => value.contains(operand.as_ref()),
        Xslt10PathStringFunctionKind::StartsWith => value.starts_with(operand.as_ref()),
        _ => unreachable!("boolean compilation admits contains and starts-with only"),
    })
}

pub(super) fn append_variable_string_function(
    inputs: &SequenceInputs<'_>,
    expression: &Xslt10VariableStringFunction,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = variable_string_value(inputs, &expression.variable, variables, control)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    match expression.kind {
        Xslt10PathStringFunctionKind::Contains => {
            append_boolean(inputs, value.contains(&expression.operand), result, control)
        }
        Xslt10PathStringFunctionKind::StartsWith => append_boolean(
            inputs,
            value.starts_with(&expression.operand),
            result,
            control,
        ),
        Xslt10PathStringFunctionKind::SubstringBefore => append_text(
            result,
            value
                .split_once(&expression.operand)
                .map_or("", |pair| pair.0),
            inputs.request_id,
            control,
        ),
        Xslt10PathStringFunctionKind::SubstringAfter => append_text(
            result,
            value
                .split_once(&expression.operand)
                .map_or("", |pair| pair.1),
            inputs.request_id,
            control,
        ),
    }
}

pub(super) fn append_sum_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    path: &LocationPath,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = sum_path_lexical(inputs, context, path, control)?;
    append_text(result, &value, inputs.request_id, control)
}

pub(super) fn sum_path_lexical(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    path: &LocationPath,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    sum_nodes_lexical(inputs, source, &selected, control)
}

pub(super) fn append_variable_sum(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let source = inputs.source.ok_or_else(|| {
        failure(
            "FXRT1004",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            "an XSLT 1.0 source-node sum requires a principal source",
        )
    })?;
    let selected = variables
        .source_nodes_in_context(inputs, variable)?
        .ok_or_else(|| {
            failure(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("sum requires a source-node sequence: ${variable}"),
            )
        })?;
    let value = sum_nodes_lexical(inputs, source, selected, control)?;
    append_text(result, &value, inputs.request_id, control)
}

pub(super) fn sum_nodes_lexical(
    inputs: &SequenceInputs<'_>,
    source: &Document,
    selected: &[NodeId],
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let mut sum = 0.0;
    for &node in selected {
        let value = source
            .string_value_controlled(node, control)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        control
            .charge(WorkDomain::XPathOperation, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        let Some(value) =
            crate::xpath::constant_boolean_experiment::parse_xpath10_numeric_string(&value)
        else {
            return Ok("NaN".to_owned());
        };
        sum += value;
    }
    Ok(f64_lexical(sum))
}

pub(super) fn append_path_substring(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &Xslt10PathSubstring,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = path_substring_value(inputs, context, expression, control)?;
    append_text(result, &value, inputs.request_id, control)
}

fn path_substring_value(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &Xslt10PathSubstring,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    path_substring_from_source(source, context, expression, inputs.request_id, control)
}

pub(super) fn path_substring_from_source(
    source: &Document,
    context: NodeId,
    expression: &Xslt10PathSubstring,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let value = first_source_path_string(source, context, &expression.path, request_id, control)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    Ok(crate::xpath::static_string_experiment::evaluate_substring(
        &value,
        f64::from_bits(expression.start_bits),
        expression.length_bits.map(f64::from_bits),
    ))
}

pub(super) fn append_variable_substring(
    inputs: &SequenceInputs<'_>,
    expression: &Xslt10VariableSubstring,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = variable_string_value(inputs, &expression.variable, variables, control)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let value = crate::xpath::static_string_experiment::evaluate_substring(
        &value,
        f64::from_bits(expression.start_bits),
        expression.length_bits.map(f64::from_bits),
    );
    append_text(result, &value, inputs.request_id, control)
}

pub(super) fn append_path_translate(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &Xslt10PathTranslate,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = first_path_string(inputs, context, &expression.path, control)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let value = crate::xpath::static_string_experiment::evaluate_translate(
        &value,
        &expression.search,
        &expression.replacement,
    );
    append_text(result, &value, inputs.request_id, control)
}

pub(super) fn append_normalized_variable_translate(
    inputs: &SequenceInputs<'_>,
    expression: &Xslt10NormalizedVariableTranslate,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
    #[cfg(test)] location: Option<&crate::xdm::owned_tree_experiment::SourceLocation>,
) -> Result<(), ExecutionFailure> {
    let name = &expression.variable;
    // A demand read must still go through the initializing global owner.
    let resolving = variables.allows_global_fallback(name) && inputs.initializing_globals.is_some();
    let value = if !resolving
        && let Some((owner, nodes)) = variables.retained_source(inputs.globals, name)
    {
        match nodes.first() {
            Some(node) => normalized_node_string(owner, *node, inputs.request_id, control)?,
            None => String::new(),
        }
    } else if !resolving && let Some(nodes) = variables.source_nodes_in_context(inputs, name)? {
        match nodes.first() {
            Some(node) => {
                let source = inputs.source.ok_or_else(|| {
                    failure(
                        "XPDY0002",
                        FailureCategory::Invalid,
                        Some(inputs.request_id),
                        "source-node variable translation requires a source document",
                    )
                })?;
                normalized_node_string(source, *node, inputs.request_id, control)?
            }
            None => String::new(),
        }
    } else {
        let lexical = variable_string_value_at(
            inputs,
            name,
            variables,
            control,
            #[cfg(test)]
            location,
        )?;
        super::normalized_lexical_string(&lexical, inputs.request_id, control)?
    };
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let translate = crate::xpath::static_string_experiment::character_translation(
        &expression.search,
        &expression.replacement,
    );
    // Measure before retaining expanded output. Poll deleted characters too.
    let mut bytes = 0usize;
    for ch in value.chars() {
        control
            .poll_cancellation(WorkDomain::XPathOperation)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if let Some(mapped) = translate(ch) {
            bytes = bytes.checked_add(mapped.len_utf8()).ok_or_else(|| {
                failure(
                    "FOAR0002",
                    FailureCategory::Invalid,
                    Some(inputs.request_id),
                    "translated string length exceeds the supported integer range",
                )
            })?;
        }
    }
    if bytes != 0 {
        let destination =
            super::super::charged_text_destination(result, bytes, inputs.request_id, control)?;
        for ch in value.chars() {
            control
                .poll_cancellation(WorkDomain::XPathOperation)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            if let Some(mapped) = translate(ch) {
                destination.push(mapped);
            }
        }
    }
    Ok(())
}

pub(super) fn append_composed_path_translate(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &Xslt10ComposedPathTranslate,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = first_path_string(inputs, context, &expression.path, control)?;
    let search = translate_operand_value(inputs, context, &expression.search, variables, control)?;
    let replacement =
        translate_operand_value(inputs, context, &expression.replacement, variables, control)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let value =
        crate::xpath::static_string_experiment::evaluate_translate(&value, &search, &replacement);
    append_text(result, &value, inputs.request_id, control)
}

fn translate_operand_value<'a>(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    operand: &'a Xslt10TranslateOperand,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Cow<'a, str>, ExecutionFailure> {
    match operand {
        Xslt10TranslateOperand::Literal(value) => Ok(Cow::Borrowed(value)),
        Xslt10TranslateOperand::Concat(expression) => {
            concat_value(inputs, context, expression, variables, control).map(Cow::Owned)
        }
    }
}

pub(super) fn append_concat(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &Xslt10ConcatExpression,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = concat_value(inputs, context, expression, variables, control)?;
    append_text(result, &value, inputs.request_id, control)
}

pub(super) fn concat_value(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &Xslt10ConcatExpression,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    concat_value_at(
        inputs,
        context,
        expression,
        variables,
        control,
        #[cfg(test)]
        None,
    )
}

pub(super) fn concat_value_at(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &Xslt10ConcatExpression,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
    #[cfg(test)] location: Option<&crate::xdm::owned_tree_experiment::SourceLocation>,
) -> Result<String, ExecutionFailure> {
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let mut result = String::new();
    for part in &expression.parts {
        match part {
            Xslt10ConcatPart::CurrentVariableLookup(lookup) => {
                result.push_str(&super::super::bound_variable_path::current_lookup_value(
                    inputs, context, lookup, variables, control,
                )?);
            }
            Xslt10ConcatPart::Literal(value) => result.push_str(value),
            Xslt10ConcatPart::Variable(name) => {
                let value = variable_string_value_at(
                    inputs,
                    name,
                    variables,
                    control,
                    #[cfg(test)]
                    location,
                )?;
                result.push_str(&value);
            }
            Xslt10ConcatPart::VariablePosition {
                variable,
                position_variable,
            } => {
                let Some(node) = variable_position_source_node(
                    inputs,
                    variable,
                    position_variable,
                    variables,
                    control,
                )?
                else {
                    continue;
                };
                let source = inputs
                    .source
                    .expect("source-node variable requires a source");
                let value = source
                    .string_value_controlled(node, control)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
                result.push_str(&value);
            }
            Xslt10ConcatPart::Path(path) => {
                let value = first_path_string(inputs, context, path, control)?;
                result.push_str(&value);
            }
            Xslt10ConcatPart::PathSubstring(expression) => {
                let value = path_substring_value(inputs, context, expression, control)?;
                result.push_str(&value);
            }
            Xslt10ConcatPart::ComposedString(expression) => {
                let value = super::composed_string_evaluator::evaluate(
                    inputs, context, expression, variables, control,
                )?;
                result.push_str(&value);
            }
            Xslt10ConcatPart::SumPath(path) => {
                let value = sum_path_lexical(inputs, context, path, control)?;
                result.push_str(&value);
            }
            Xslt10ConcatPart::GeneratedNodeIdentity(path) => {
                let (source, context) = required_source_context(inputs, context)?;
                control
                    .charge(WorkDomain::XPathOperation, 1)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
                let nodes = evaluate_location_path_controlled(source, context, path, control)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
                // XPath 1.0 node-set conversion selects the first node in document order.
                if let Some(node) = nodes.first() {
                    result.push_str(&runtime_context::source_node_identity_in_context(
                        inputs, source, *node, control,
                    )?);
                }
            }
            Xslt10ConcatPart::QualifiedGeneratedIdentity(path) => {
                let value = super::super::namespace_focus::generated_identity(
                    inputs,
                    path,
                    true,
                    super::super::SequenceContext::new(context, None),
                    control,
                )?;
                result.push_str(&value);
            }
        }
    }
    Ok(result)
}

pub(super) fn variable_position_source_node(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    position_variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Option<NodeId>, ExecutionFailure> {
    let nodes = variables
        .source_nodes_in_context(inputs, variable)?
        .ok_or_else(|| {
            failure(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("positional variable selection requires source nodes: ${variable}"),
            )
        })?;
    let position = variable_string_value(inputs, position_variable, variables, control)?;
    control
        .charge(WorkDomain::XPathOperation, nodes.len().saturating_add(1))
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    Ok(
        crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(&position)
            .filter(|position| position.is_finite() && *position >= 1.0 && position.fract() == 0.0)
            .and_then(|position| position.to_string().parse::<usize>().ok())
            .and_then(|position| nodes.get(position.saturating_sub(1)).copied()),
    )
}

pub(super) fn variable_node_position_source_node(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    position: crate::xslt::golden_semantics_experiment::Xslt10NodePosition,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Option<NodeId>, ExecutionFailure> {
    let nodes = variables
        .source_nodes_in_context(inputs, variable)?
        .ok_or_else(|| {
            failure(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("positional variable selection requires source nodes: ${variable}"),
            )
        })?;
    control
        .charge(WorkDomain::XPathOperation, nodes.len().saturating_add(1))
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let index = match position {
        crate::xslt::golden_semantics_experiment::Xslt10NodePosition::Index(position) => {
            position.saturating_sub(1)
        }
        crate::xslt::golden_semantics_experiment::Xslt10NodePosition::Last => {
            return Ok(nodes.last().copied());
        }
        crate::xslt::golden_semantics_experiment::Xslt10NodePosition::LastMinus(offset) => {
            let Some(index) = nodes.len().checked_sub(offset.saturating_add(1)) else {
                return Ok(None);
            };
            index
        }
    };
    Ok(nodes.get(index).copied())
}

pub(super) fn append_variable_node_position(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    position: crate::xslt::golden_semantics_experiment::Xslt10NodePosition,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let Some(node) =
        variable_node_position_source_node(inputs, variable, position, variables, control)?
    else {
        return Ok(());
    };
    let source = inputs
        .source
        .expect("source-node variable requires a source");
    let value = source
        .string_value_controlled(node, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    append_text(result, &value, inputs.request_id, control)
}
