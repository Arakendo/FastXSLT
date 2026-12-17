//! Private dynamic value evaluation for admitted `xsl:value-of` expressions.

use std::cmp::Ordering;

#[path = "value_evaluator/literal_document_value_evaluator.rs"]
mod literal_document_value_evaluator;

use literal_document_value_evaluator::append_xslt10_literal_document_path;

#[path = "value_evaluator/composed_string_evaluator.rs"]
mod composed_string_evaluator;
#[path = "value_evaluator/generated_identity_evaluator.rs"]
pub(super) mod generated_identity_evaluator;

use crate::execution_control_experiment::{InvocationControl, WorkDomain};
use crate::xdm::atomic_value_experiment::{AtomicValue, BuiltinAtomicType};
use crate::xdm::owned_tree_experiment::{NodeId, SourceLocation, StringValueVisitFailure};
use crate::xpath::binary_numeric_experiment::{
    BinaryNumericEvaluationFailure, BinaryNumericExpression, NumericOperandSelection,
    evaluate_with_variables,
};
use crate::xpath::case_conversion_experiment::{
    CaseConversionExpression, CaseFailure, CaseValue, evaluate_compiled as evaluate_case_conversion,
};
use crate::xpath::castable_experiment::{
    CastableExpression, evaluate as evaluate_castable, evaluate_value as evaluate_castable_value,
    variable_name as castable_variable_name,
};
use crate::xpath::constant_boolean_experiment::{
    BooleanEvaluationFailure, ScalarExpression, ScalarValue, evaluate_scalar,
};
use crate::xpath::decimal_sum_for_experiment::{
    DecimalSumEvaluationFailure, evaluate as evaluate_decimal_sum_for,
};
use crate::xpath::deep_equal_boolean_experiment::evaluate as evaluate_deep_equal;
use crate::xpath::deep_equal_experiment::DeepEqualEvaluationFailure;
use crate::xpath::default_collation_experiment::{
    DefaultCollationValue, evaluate as evaluate_default_collation,
};
use crate::xpath::duration_component_experiment::{
    DurationComponentExpression, DurationFailure, DurationValue,
    evaluate_compiled as evaluate_duration_component,
};
use crate::xpath::effective_boolean_value_experiment::{
    DocumentBooleanExpression, EffectiveBooleanFailure,
    evaluate_compiled as evaluate_document_boolean,
};
use crate::xpath::empty_experiment::{
    EmptyFailure, SequenceCardinalityExpression,
    evaluate_compiled_source_free as evaluate_sequence_cardinality,
};
use crate::xpath::encode_for_uri_expression::{
    EncodeForUriExpression, EncodeForUriValue, evaluate as evaluate_encode_for_uri,
};
use crate::xpath::escape_html_uri_expression::{
    EscapeHtmlUriExpression, EscapeHtmlUriValue, evaluate as evaluate_escape_html_uri,
};
use crate::xpath::focus_sum_for_experiment::{
    FocusSumEvaluationFailure, evaluate as evaluate_focus_sum_for,
};
use crate::xpath::format_number_experiment::{
    FormatNumberEvaluationFailure, evaluate_with_path_values as evaluate_format_number,
};
use crate::xpath::integer_for_experiment::evaluate as evaluate_integer_for;
use crate::xpath::iri_to_uri_expression::{
    IriToUriExpression, IriToUriValue, evaluate as evaluate_iri_to_uri,
};
use crate::xpath::path_experiment::evaluate_location_path_controlled;
use crate::xpath::string_length_experiment::{
    StringLengthExpression, StringLengthFailure, StringLengthValue,
    evaluate_compiled as evaluate_string_length,
};
use crate::xslt::golden_semantics_experiment::{
    ConditionalIntegerBranch, ConditionalIntegerCondition, ConditionalIntegerExpression,
    ConditionalPathBranch, ConditionalPathExpression, FocusEqualityOperand,
    IntegerComparisonOperator, ValueExpression, Xslt10ConcatExpression, Xslt10KeyLookup,
};

#[path = "value_evaluator/xslt10_compatibility.rs"]
mod xslt10_compatibility;
pub(in crate::runtime) use xslt10_compatibility::atomic_string_value as xslt10_atomic_string_value;
pub(super) use xslt10_compatibility::variable_predicate_node;
pub(super) use xslt10_compatibility::variable_string_value_at as xslt10_variable_string_lexical;

#[path = "value_evaluator/temporary_attribute_path.rs"]
mod temporary_attribute_path;

#[path = "value_evaluator/id_value_evaluator.rs"]
mod id_value_evaluator;

use super::{
    ExecutionFailure, FailureCategory, ResultNode, RuntimeVariables, SequenceContext,
    SequenceFocus, SequenceInputs, append_text, control_failure, failure, failure_at,
    required_source_context, runtime_context,
};

pub(super) fn evaluate_xslt10_variable_string_comparison(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    literal: &str,
    equal: bool,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    xslt10_compatibility::variable_string_comparison(
        inputs, variable, literal, equal, variables, control,
    )
}

pub(super) fn xslt10_number_lexical(value: &str) -> String {
    xslt10_compatibility::number_lexical(value)
}

pub(super) use xslt10_compatibility::source_string_comparison;
pub(super) use xslt10_compatibility::{
    EqualityOperand, child_name_operand, completed_equality_operand,
};
pub(super) use xslt10_compatibility::{NumericPairOperand, completed_numeric_pair_operand};
pub(super) use xslt10_compatibility::{numeric_initializer_scalar, source_value_predicate};

pub(super) fn evaluate_xslt10_variable_string_comparison_at(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    literal: &str,
    equal: bool,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
    #[cfg(test)] location: Option<&SourceLocation>,
) -> Result<bool, ExecutionFailure> {
    xslt10_compatibility::variable_string_comparison_at(
        inputs,
        variable,
        literal,
        equal,
        variables,
        control,
        #[cfg(test)]
        location,
    )
}

pub(super) fn xslt10_path_string_predicate(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &crate::xslt::golden_semantics_experiment::Xslt10PathStringFunction,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    xslt10_compatibility::path_string_predicate(inputs, context, expression, control)
}

pub(super) fn xslt10_variable_string_length(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<usize, ExecutionFailure> {
    xslt10_compatibility::variable_string_length(inputs, variable, variables, control)
}

pub(super) fn xslt10_variable_string_length_boolean(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
    #[cfg(test)] location: Option<&SourceLocation>,
) -> Result<bool, ExecutionFailure> {
    xslt10_compatibility::variable_string_length_at(
        inputs,
        variable,
        variables,
        control,
        #[cfg(test)]
        location,
    )
    .map(|length| length != 0)
}

pub(super) use xslt10_compatibility::xslt10_number_operand;

pub(super) fn xslt10_variable_string_value(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    xslt10_compatibility::variable_string_value(inputs, variable, variables, control)
}

pub(super) fn variable_string_function_value(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    if let Some(value) = variables.atomics.get(variable).or_else(|| {
        variables
            .allows_global_fallback(variable)
            .then(|| inputs.globals.atomics.get(variable))
            .flatten()
    }) {
        control
            .charge(WorkDomain::XPathOperation, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        return Ok(value.lexical().to_owned());
    }
    if let Some(values) = variables.atomic_sequences.get(variable) {
        return match values.as_slice() {
            [] => Ok(String::new()),
            [value] => {
                control
                    .charge(WorkDomain::XPathOperation, 1)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
                Ok(value.lexical().to_owned())
            }
            _ => Err(failure(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("string(${variable}) requires zero or one item"),
            )),
        };
    }
    if let Some(nodes) = variables.source_nodes_in_context(inputs, variable)? {
        return match nodes.as_slice() {
            [] => Ok(String::new()),
            [node] => {
                let source = inputs.source.ok_or_else(|| {
                    failure(
                        "FXRT1004",
                        FailureCategory::Unsupported,
                        Some(inputs.request_id),
                        "a source-node string() call requires a principal source",
                    )
                })?;
                source
                    .string_value_controlled(*node, control)
                    .map_err(|failure| control_failure(failure, inputs.request_id))
            }
            _ => Err(failure(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("string(${variable}) requires zero or one item"),
            )),
        };
    }
    if let Some(tree) = variables.temporary_tree(inputs.globals, variable) {
        return runtime_context::temporary_tree_string_value(tree, inputs.request_id, control);
    }
    if variables.allows_global_fallback(variable)
        && inputs.globals.empty_sequences.contains(variable)
    {
        return Ok(String::new());
    }
    Err(failure(
        "FXRT0002",
        FailureCategory::Invalid,
        Some(inputs.request_id),
        format!("unbound variable: ${variable}"),
    ))
}

pub(super) fn xslt10_variable_position_source_node(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    position_variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Option<NodeId>, ExecutionFailure> {
    xslt10_compatibility::variable_position_source_node(
        inputs,
        variable,
        position_variable,
        variables,
        control,
    )
}

pub(super) fn xslt10_variable_node_position_source_node(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    position: crate::xslt::golden_semantics_experiment::Xslt10NodePosition,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Option<NodeId>, ExecutionFailure> {
    xslt10_compatibility::variable_node_position_source_node(
        inputs, variable, position, variables, control,
    )
}

pub(super) fn xslt10_variable_number(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<f64, ExecutionFailure> {
    let value = xslt10_compatibility::variable_string_value(inputs, variable, variables, control)?;
    Ok(
        crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(&value)
            .unwrap_or(f64::NAN),
    )
}

pub(super) fn xslt10_variable_integer_equality(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    expected: i64,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let expected = expected
        .to_string()
        .parse::<f64>()
        .expect("i64 lexical values are valid XPath doubles");
    xslt10_compatibility::variable_number_comparison(
        inputs, variable, expected, true, variables, control,
    )
}

pub(super) fn xslt10_variable_number_relation(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    expected: f64,
    operator: crate::xslt::golden_semantics_experiment::FocusComparison,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    xslt10_compatibility::variable_number_relation(
        inputs, variable, expected, operator, variables, control,
    )
}

pub(super) fn xslt10_variable_pair_relation(
    inputs: &SequenceInputs<'_>,
    left: &str,
    right: &str,
    operator: crate::xslt::golden_semantics_experiment::FocusComparison,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    xslt10_compatibility::variable_numeric_pair_relation(
        inputs, left, right, operator, variables, control,
    )
}

pub(super) fn xslt10_generated_union_identity(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    select: &crate::xslt::golden_semantics_experiment::Xslt10GeneratedUnionPosition,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    generated_identity_evaluator::union_position_value(
        inputs,
        context,
        &select.selection,
        &select.variable,
        &select.location,
        variables,
        control,
    )
}

pub(super) fn xslt10_concat_value(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &Xslt10ConcatExpression,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    xslt10_compatibility::concat_value(inputs, context, expression, variables, control)
}

pub(super) fn xslt10_concat_contains(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    haystack: &Xslt10ConcatExpression,
    needle: &Xslt10ConcatExpression,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let haystack = xslt10_concat_value(inputs, context, haystack, variables, control)?;
    let needle = xslt10_concat_value(inputs, context, needle, variables, control)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    Ok(haystack.contains(&needle))
}

pub(super) fn evaluate_as_temporary_text(
    inputs: &SequenceInputs<'_>,
    expression: &ValueExpression,
    context: Option<NodeId>,
    focus_position: usize,
    focus_size: usize,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let mut result = Vec::new();
    execute_value_of(
        inputs,
        expression,
        " ",
        SequenceContext {
            node: context,
            focus_position,
            focus_size,
            ..SequenceContext::new(context, None)
        },
        variables,
        &mut result,
        control,
        #[cfg(test)]
        None,
    )?;
    let mut value = String::new();
    for node in result {
        let ResultNode::Text(text) = node else {
            unreachable!("the typed xsl:value-of evaluator emits only text")
        };
        value.push_str(&text);
    }
    Ok(value)
}

pub(super) fn evaluate_xslt10_sum_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    path: &crate::xpath::path_experiment::LocationPath,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    xslt10_compatibility::sum_path_lexical(inputs, context, path, control)
}

pub(super) fn evaluate_xslt10_concat(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &crate::xslt::golden_semantics_experiment::Xslt10ConcatExpression,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let mut nodes = Vec::new();
    xslt10_compatibility::append_concat(
        inputs, context, expression, variables, &mut nodes, control,
    )?;
    let mut value = String::new();
    for node in nodes {
        let ResultNode::Text(text) = node else {
            unreachable!("the typed XSLT 1.0 concat evaluator emits only text")
        };
        value.push_str(&text);
    }
    Ok(value)
}

pub(super) fn evaluate_xslt10_concat_lexical(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &crate::xslt::golden_semantics_experiment::Xslt10ConcatExpression,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    xslt10_compatibility::concat_value(inputs, context, expression, variables, control)
}

pub(super) fn evaluate_xslt10_variable_string_variables_comparison(
    inputs: &SequenceInputs<'_>,
    operands: [(&str, bool); 2],
    equal: bool,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    xslt10_compatibility::variable_scalar_equality(inputs, operands, equal, variables, control)
}

#[expect(
    clippy::too_many_lines,
    reason = "the exhaustive typed value-expression dispatch is one cohesive responsibility"
)]
#[cfg_attr(
    test,
    allow(
        clippy::too_many_arguments,
        reason = "test-only explicit read provenance; production signature unchanged"
    )
)]
pub(super) fn execute_value_of(
    inputs: &SequenceInputs<'_>,
    select: &ValueExpression,
    separator: &str,
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
    #[cfg(test)] read_location: Option<&SourceLocation>,
) -> Result<(), ExecutionFailure> {
    let context = execution.node;
    let focus = execution.sequence_focus();
    match select {
        ValueExpression::LiteralString(value) => {
            append_text(result, value, inputs.request_id, control)?;
        }
        ValueExpression::LocationPath(path)
        | ValueExpression::Xslt10FirstNodeLocationPath(path)
            if execution.temporary_focus.is_some() =>
        {
            temporary_attribute_path::append(
                inputs,
                path,
                separator,
                matches!(select, ValueExpression::Xslt10FirstNodeLocationPath(_)),
                execution.temporary_focus.expect("guarded temporary focus"),
                result,
                control,
            )?;
        }
        ValueExpression::NamespacePathScalar { .. } => {
            super::namespace_focus::execute_scalar(
                inputs, select, execution, variables, result, control,
            )?;
        }
        ValueExpression::QualifiedGeneratedIdentityComparison {
            left,
            right,
            equal,
            first_node,
        } => {
            let identity_equal = super::namespace_focus::generated_identity_equal(
                inputs,
                left,
                right,
                *first_node,
                execution,
                control,
            )?;
            append_boolean(inputs, identity_equal == *equal, result, control)?;
        }
        ValueExpression::LocationPath(path)
        | ValueExpression::Xslt10FirstNodeLocationPath(path)
        | ValueExpression::StringPath(path)
        | ValueExpression::Xslt10FirstNodeStringPath(path)
            if execution.namespace_focus.is_some() && path.is_bare_parent() =>
        {
            let parent = super::namespace_focus::parent_context(inputs, path, execution, control)?;
            append_source_string_value(
                inputs,
                parent.node.expect("qualified parent is a tree node"),
                result,
                control,
            )?;
        }
        ValueExpression::NodeNamePath(path) | ValueExpression::Xslt10FirstNodeNamePath(path)
            if execution.namespace_focus.is_some() && path.is_bare_parent() =>
        {
            let parent = super::namespace_focus::parent_context(inputs, path, execution, control)?;
            append_context_node_name(inputs, parent, result, control)?;
        }
        ValueExpression::NodeLocalNamePath(path)
        | ValueExpression::Xslt10FirstNodeLocalNamePath(path)
            if execution.namespace_focus.is_some() && path.is_bare_parent() =>
        {
            let parent = super::namespace_focus::parent_context(inputs, path, execution, control)?;
            append_context_node_local_name(inputs, parent, result, control)?;
        }
        ValueExpression::NodeNamespaceUriPath(path)
        | ValueExpression::Xslt10FirstNodeNamespaceUriPath(path)
            if execution.namespace_focus.is_some() && path.is_bare_parent() =>
        {
            let parent = super::namespace_focus::parent_context(inputs, path, execution, control)?;
            append_context_node_namespace_uri(inputs, parent, result, control)?;
        }
        ValueExpression::Xslt10IdLookup(_)
        | ValueExpression::Xslt10CountIdLookup(_)
        | ValueExpression::Xslt10NameIdLookup(_)
        | ValueExpression::Xslt10LocalNameIdLookup(_)
        | ValueExpression::Xslt10NamespaceUriIdLookup(_) => {
            id_value_evaluator::execute(inputs, select, execution, variables, result, control)?;
        }
        ValueExpression::Xslt10KeyLookup(lookup) => {
            append_xslt10_key_lookup(inputs, lookup, context, variables, result, control)?;
        }
        ValueExpression::Xslt10CountKeyLookup(lookup) => {
            let count =
                super::key_lookup::select(inputs, lookup, context, variables, control)?.len();
            append_text(result, &count.to_string(), inputs.request_id, control)?;
        }
        ValueExpression::Xslt10SumKeyLookup(lookup) => {
            let (source, _) = required_source_context(inputs, context)?;
            let selected = super::key_lookup::select(inputs, lookup, context, variables, control)?;
            let value =
                xslt10_compatibility::sum_nodes_lexical(inputs, source, &selected, control)?;
            append_text(result, &value, inputs.request_id, control)?;
        }
        ValueExpression::Xslt10FormattedKeySum(value) => {
            let (source, _) = required_source_context(inputs, context)?;
            let selected =
                super::key_lookup::select(inputs, &value.lookup, context, variables, control)?;
            let mut number =
                xslt10_compatibility::sum_nodes_lexical(inputs, source, &selected, control)?;
            if let Some((search, replacement)) = &value.translation {
                let work = number.chars().count().saturating_mul(
                    search
                        .chars()
                        .count()
                        .saturating_add(replacement.chars().count())
                        .saturating_add(1),
                );
                control
                    .charge(WorkDomain::XPathOperation, work)
                    .and_then(|()| {
                        control.charge(WorkDomain::ResultTextByte, number.len().saturating_mul(4))
                    })
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
                number = crate::xpath::static_string_experiment::evaluate_translate(
                    &number,
                    search,
                    replacement,
                );
            }
            if value.string_coercion {
                control
                    .charge(WorkDomain::XPathOperation, 1)
                    .and_then(|()| {
                        control.charge(WorkDomain::ResultTextByte, number.len().saturating_mul(4))
                    })
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
                number = xslt10_compatibility::number_lexical(&number);
            }
            let formatted = evaluate_runtime_format_number_with_number(
                inputs,
                &value.format,
                context,
                variables,
                control,
                Some(&number),
            )?;
            append_text(result, &formatted, inputs.request_id, control)?;
        }
        ValueExpression::LocationPath(path)
        | ValueExpression::Xslt10FirstNodeLocationPath(path)
        | ValueExpression::StringPath(path)
        | ValueExpression::Xslt10FirstNodeStringPath(path)
            if execution.namespace_focus.is_some() && path.is_bare_context_item() =>
        {
            control
                .charge(WorkDomain::XdmStringValueNode, 1)
                .map_err(|error| control_failure(error, inputs.request_id))?;
            append_text(
                result,
                execution
                    .namespace_focus
                    .expect("guarded namespace focus")
                    .string_value(),
                inputs.request_id,
                control,
            )?;
        }
        ValueExpression::LocationPath(path) => {
            append_location_path_string(inputs, path, separator, context, result, control)?;
        }
        ValueExpression::Xslt10FirstNodeLocationPath(path) => {
            append_xslt10_first_node_location_path_string(inputs, path, context, result, control)?;
        }
        ValueExpression::Xslt10FirstNodePathUnion(alternatives) => {
            append_xslt10_first_node_path_union_string(
                inputs,
                alternatives,
                context,
                false,
                result,
                control,
            )?;
        }
        ValueExpression::Xslt10LastNodePathUnion(alternatives) => {
            append_xslt10_first_node_path_union_string(
                inputs,
                alternatives,
                context,
                true,
                result,
                control,
            )?;
        }
        ValueExpression::Xslt10CurrentPredicatePath(path) => {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            append_xslt10_first_node_location_path_string(inputs, path, context, result, control)?;
        }
        ValueExpression::Xslt10FirstDescendantSameNameAttribute { attribute, value } => {
            let (source, context) = required_source_context(inputs, context)?;
            if let Some(node) =
                super::xslt10_current_name::first_descendant_same_name_with_attribute(
                    source,
                    context,
                    attribute,
                    value,
                    inputs.request_id,
                    control,
                )?
            {
                append_source_string_value(inputs, node, result, control)?;
            }
        }
        ValueExpression::Xslt10CountCurrentNode => {
            required_source_context(inputs, context)?;
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            append_text(result, "1", inputs.request_id, control)?;
        }
        ValueExpression::Xslt10CountDescendantsSameNameAsCurrent => {
            let (source, context) = required_source_context(inputs, context)?;
            let count = super::xslt10_current_name::count_descendants_same_name(
                source,
                context,
                inputs.request_id,
                control,
            )?;
            append_text(result, &count.to_string(), inputs.request_id, control)?;
        }
        ValueExpression::CountLocationPath(path) => {
            append_location_path_count(inputs, path, context, result, control)?;
        }
        ValueExpression::Xslt10CountPathUnion(alternatives) => {
            append_xslt10_count_path_union(inputs, context, alternatives, result, control)?;
        }
        ValueExpression::Xslt10CountSourceDocumentsDescendants { references, name } => {
            let count = super::dynamic_document::count_source_document_descendants(
                inputs, context, references, name, control,
            )?;
            append_text(result, &count.to_string(), inputs.request_id, control)?;
        }
        ValueExpression::CountSourceNodeVariable(variable) => {
            let count = variables
                .source_nodes_in_context(inputs, variable)?
                .map(Vec::len)
                .or_else(|| {
                    variables
                        .detached_source_node_strings(variable)
                        .map(Vec::len)
                })
                .ok_or_else(|| {
                    failure(
                        "XPTY0004",
                        FailureCategory::Invalid,
                        Some(inputs.request_id),
                        format!("count requires a source-node sequence: ${variable}"),
                    )
                })?;
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            append_text(result, &count.to_string(), inputs.request_id, control)?;
        }
        ValueExpression::RootPath(path) => {
            append_root_path_string(inputs, path, context, result, control)?;
        }
        ValueExpression::RootVariable(name) => {
            append_root_variable_string(inputs, name, variables, result, control)?;
        }
        ValueExpression::GeneratedSourceIdentity(operand) => {
            let value = generated_identity_evaluator::source_value(
                inputs, context, operand, variables, control,
            )?;
            append_text(result, &value, inputs.request_id, control)?;
        }
        ValueExpression::GeneratedNodeIdentity(path)
        | ValueExpression::Xslt10FirstNodeIdentity(path) => {
            append_generated_node_identity(
                inputs,
                path,
                context,
                matches!(select, ValueExpression::Xslt10FirstNodeIdentity(_)),
                result,
                control,
            )?;
        }
        ValueExpression::Xslt10GeneratedUnionPosition(select) => {
            let value =
                xslt10_generated_union_identity(inputs, context, select, variables, control)?;
            append_text(result, &value, inputs.request_id, control)?;
        }
        ValueExpression::GeneratedRootIdentity(path) => {
            append_generated_root_identity(inputs, path, context, result, control)?;
        }
        ValueExpression::GeneratedTemporaryRootIdentity {
            variable,
            descendant_local,
        } => append_generated_temporary_root_identity(
            inputs,
            variable,
            descendant_local.as_deref(),
            variables,
            result,
            control,
        )?,
        ValueExpression::GeneratedDocumentRootIdentity(reference) => {
            append_generated_document_root_identity(inputs, reference, result, control)?;
        }
        ValueExpression::Xslt10LiteralDocumentPath {
            reference,
            path,
            outer_attribute_filter,
        } => {
            if outer_attribute_filter.is_some() && execution.temporary_focus.is_some() {
                return Err(failure_at(
                    "FXRT0007",
                    FailureCategory::Unsupported,
                    Some(inputs.request_id),
                    path.location.clone(),
                    "current-attribute document lookup requires ordinary source focus",
                ));
            }
            append_xslt10_literal_document_path(
                inputs,
                context,
                reference,
                path,
                outer_attribute_filter.as_ref(),
                result,
                control,
            )?;
        }
        ValueExpression::NodeIdentityEqual { left, right }
        | ValueExpression::Xslt10FirstNodeIdentityEqual { left, right } => {
            let equal = evaluate_node_identity_equal(
                inputs,
                left,
                right,
                context,
                matches!(select, ValueExpression::Xslt10FirstNodeIdentityEqual { .. }),
                control,
            )?;
            append_boolean(inputs, equal, result, control)?;
        }
        ValueExpression::ContextNodeName => {
            append_context_node_name(inputs, execution, result, control)?;
        }
        ValueExpression::NodeNamePath(path) => {
            append_node_name_path(inputs, context, path, true, result, control)?;
        }
        ValueExpression::Xslt10FirstNodeNamePath(path) => {
            append_node_name_path(inputs, context, path, false, result, control)?;
        }
        ValueExpression::Xslt10NodeNamePathUnionLast(alternatives) => {
            append_xslt10_node_name_path_union_last(
                inputs,
                context,
                alternatives,
                result,
                control,
            )?;
        }
        ValueExpression::ContextNodeLocalName => {
            append_context_node_local_name(inputs, execution, result, control)?;
        }
        ValueExpression::NodeLocalNamePath(path) => {
            append_node_expanded_name_component(
                inputs, context, path, true, true, result, control,
            )?;
        }
        ValueExpression::Xslt10FirstNodeLocalNamePath(path) => {
            append_node_expanded_name_component(
                inputs, context, path, true, false, result, control,
            )?;
        }
        ValueExpression::ContextNodeNamespaceUri => {
            append_context_node_namespace_uri(inputs, execution, result, control)?;
        }
        ValueExpression::NodeNamespaceUriPath(path) => {
            append_node_expanded_name_component(
                inputs, context, path, false, true, result, control,
            )?;
        }
        ValueExpression::Xslt10FirstNodeNamespaceUriPath(path) => {
            append_node_expanded_name_component(
                inputs, context, path, false, false, result, control,
            )?;
        }
        ValueExpression::ContextLanguageMatches(language) => {
            let (source, context) = required_source_context(inputs, context)?;
            let matches =
                crate::xpath::language_experiment::evaluate(source, context, language, control)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
            append_boolean(inputs, matches, result, control)?;
        }
        ValueExpression::ContextNodeNormalizedString => {
            append_context_node_normalized_string(inputs, context, result, control)?;
        }
        ValueExpression::Xslt10NormalizedVariable(variable) => {
            let value = xslt10_compatibility::variable_string_value_at(
                inputs,
                variable,
                variables,
                control,
                #[cfg(test)]
                read_location,
            )?;
            let normalized = normalized_lexical_string(&value, inputs.request_id, control)?;
            append_text(result, &normalized, inputs.request_id, control)?;
        }
        ValueExpression::NormalizedStringPath(path) => {
            append_normalized_string_path(inputs, context, path, true, result, control)?;
        }
        ValueExpression::Xslt10FirstNodeNormalizedStringPath(path) => {
            append_normalized_string_path(inputs, context, path, false, result, control)?;
        }
        ValueExpression::StringPath(path) => {
            append_string_path(inputs, context, path, true, result, control)?;
        }
        ValueExpression::Xslt10FirstNodeStringPath(path) => {
            append_string_path(inputs, context, path, false, result, control)?;
        }
        ValueExpression::Xslt10FirstNodeStringLengthPath(path) => {
            append_xslt10_first_node_string_length_path(inputs, path, context, result, control)?;
        }
        ValueExpression::IntegralFunctionPath {
            xslt10,
            function,
            path,
        } => {
            append_integral_function_path(
                inputs, context, *function, path, *xslt10, result, control,
            )?;
        }
        ValueExpression::Xslt10FirstNodeNumberPath(path) => {
            append_number_path(inputs, context, path, true, result, control)?;
        }
        ValueExpression::NumberPath(path) => {
            append_number_path(inputs, context, path, false, result, control)?;
        }
        ValueExpression::BinaryNumeric(expression) => {
            append_binary_numeric(inputs, execution, expression, variables, result, control)?;
        }
        ValueExpression::ContextNodeStringLength(location) => {
            append_context_node_string_length(inputs, context, location, result, control)?;
        }
        ValueExpression::ContextPosition(location) => {
            append_context_focus_value(inputs, focus, true, location, result, control)?;
        }
        ValueExpression::ContextSize(location) => {
            append_context_focus_value(inputs, focus, false, location, result, control)?;
        }
        ValueExpression::ContextFocusEquals {
            left,
            right,
            location,
        } => {
            append_context_focus_equality(inputs, focus, *left, *right, location, result, control)?;
        }
        ValueExpression::ContextRequiredOnly(location) => {
            if context.is_none() {
                return Err(failure_at(
                    "XPDY0002",
                    FailureCategory::Invalid,
                    Some(inputs.request_id),
                    location.clone(),
                    "the expression requires a context item, but none was supplied",
                ));
            }
            return Err(failure_at(
                "FXXP1021",
                FailureCategory::Unsupported,
                Some(inputs.request_id),
                location.clone(),
                "the context-dependent expression is outside the admitted evaluation slice",
            ));
        }
        ValueExpression::UpperCaseContextString => {
            append_upper_case_context_string(inputs, context, result, control)?;
        }
        ValueExpression::CaseConversion(expression) => {
            append_case_conversion(inputs, expression, separator, result, control)?;
        }
        ValueExpression::Variable(name) => {
            append_variable_value(inputs, name, separator, variables, result, control)?;
        }
        ValueExpression::LiteralVariableConcat { literal, variable } => {
            append_literal_variable_concat(inputs, literal, variable, variables, result, control)?;
        }
        ValueExpression::VariableLiteralConcat {
            variable,
            literal,
            location,
        } => {
            let value = variable_string_function_value(inputs, variable, variables, control)
                .map_err(|mut failure| {
                    if failure.location.is_none() {
                        failure.location = Some(location.clone());
                    }
                    failure
                })?;
            append_text(result, &value, inputs.request_id, control)?;
            append_text(result, literal, inputs.request_id, control)?;
        }
        ValueExpression::IntegerFor(expression) => {
            append_integer_for(inputs, expression, separator, result, control)?;
        }
        ValueExpression::FocusSumFor(expression) => {
            append_focus_sum_for(inputs, expression, context, result, control)?;
        }
        ValueExpression::DecimalSumFor(expression) => {
            let value = execute_decimal_sum(inputs, expression, context, control)?;
            append_text(result, &value, inputs.request_id, control)?;
        }
        ValueExpression::FormatNumber(expression) => {
            append_format_number(inputs, expression, context, variables, result, control)?;
        }
        ValueExpression::Xslt10NumberOfFormatNumber(expression) => {
            let formatted =
                evaluate_runtime_format_number(inputs, expression, context, variables, control)?;
            let value = xslt10_compatibility::number_lexical(&formatted);
            append_text(result, &value, inputs.request_id, control)?;
        }
        ValueExpression::Castable(expression) => {
            let value =
                execute_castable_expression(inputs, expression, context, variables, control)?;
            append_boolean(inputs, value, result, control)?;
        }
        ValueExpression::DeepEqual(expression) => {
            let value = execute_deep_equal(inputs, expression, context, control)?;
            append_boolean(inputs, value, result, control)?;
        }
        ValueExpression::DefaultCollation(expression) => {
            append_default_collation(inputs, expression, result, control)?;
        }
        ValueExpression::DurationComponent(expression) => {
            append_duration_component(inputs, expression, result, control)?;
        }
        ValueExpression::SequenceCardinality(expression) => {
            append_sequence_cardinality(inputs, expression, result, control)?;
        }
        ValueExpression::EmptyLocationPath(path) => {
            append_empty_location_path(inputs, path, context, result, control)?;
        }
        ValueExpression::VariableEffectiveBooleanValue(variable) => {
            let value = super::evaluate_variable_effective_boolean_value_at(
                inputs,
                variable,
                variables,
                control,
                #[cfg(test)]
                read_location,
            )?;
            append_boolean(inputs, value, result, control)?;
        }
        ValueExpression::VariableIsEmpty(variable) => {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            let value = variable_is_empty(inputs, variable, variables)?;
            append_boolean(inputs, value, result, control)?;
        }
        ValueExpression::VariableIsString(variable) => {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            let value = variable_is_string(inputs, variable, variables)?;
            append_boolean(inputs, value, result, control)?;
        }
        ValueExpression::TemporaryDescendantNames(variable) => {
            append_temporary_descendant_names(inputs, variable, variables, result, control)?;
        }
        ValueExpression::TemporaryDescendantIsUntypedElement { variable, name } => {
            let value = temporary_descendant_is_untyped_element(
                inputs, variable, name, variables, control,
            )?;
            append_boolean(inputs, value, result, control)?;
        }
        ValueExpression::VariableStringValueEquals { variable, value } => {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            let actual = variable_singleton_atomic(inputs, variable, variables)?;
            append_boolean(inputs, actual.lexical() == value, result, control)?;
        }
        ValueExpression::Xslt10VariableBooleanAnd { left, right } => {
            let left = super::evaluate_variable_effective_boolean_value_at(
                inputs,
                left,
                variables,
                control,
                #[cfg(test)]
                read_location,
            )?;
            let value = if left {
                super::evaluate_variable_effective_boolean_value_at(
                    inputs,
                    right,
                    variables,
                    control,
                    #[cfg(test)]
                    read_location,
                )?
            } else {
                false
            };
            append_boolean(inputs, value, result, control)?;
        }
        ValueExpression::Xslt10VariableString(variable) => {
            let value = xslt10_compatibility::variable_string_value_at(
                inputs,
                variable,
                variables,
                control,
                #[cfg(test)]
                read_location,
            )?;
            append_text(result, &value, inputs.request_id, control)?;
        }
        ValueExpression::Xslt10VariableStringLength(variable) => {
            let length = xslt10_compatibility::variable_string_length_at(
                inputs,
                variable,
                variables,
                control,
                #[cfg(test)]
                read_location,
            )?;
            append_text(result, &length.to_string(), inputs.request_id, control)?;
        }
        ValueExpression::Xslt10VariableStringLengthTimes { variable, factor } => {
            let length = xslt10_compatibility::variable_string_length_at(
                inputs,
                variable,
                variables,
                control,
                #[cfg(test)]
                read_location,
            )?;
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            let value = length.checked_mul(*factor).ok_or_else(|| {
                failure(
                    "FOAR0002",
                    FailureCategory::Invalid,
                    Some(inputs.request_id),
                    "variable string-length multiplication exceeds the supported integer range",
                )
            })?;
            append_text(result, &value.to_string(), inputs.request_id, control)?;
        }
        ValueExpression::Xslt10VariableNumber(variable) => {
            let value = xslt10_compatibility::variable_string_value_at(
                inputs,
                variable,
                variables,
                control,
                #[cfg(test)]
                read_location,
            )?;
            let value = xslt10_compatibility::number_lexical(&value);
            append_text(result, &value, inputs.request_id, control)?;
        }
        ValueExpression::VariableNumber { variable, location } => {
            let value = variable_string_function_value(inputs, variable, variables, control)
                .map_err(|mut failure| {
                    if failure.location.is_none() {
                        failure.location = Some(location.clone());
                    }
                    failure
                })?;
            let value = xslt10_compatibility::number_lexical(&value);
            append_text(result, &value, inputs.request_id, control)?;
        }
        ValueExpression::Xslt10VariableDivisionString {
            numerator,
            denominator,
        } => {
            xslt10_compatibility::append_variable_division_string(
                inputs,
                numerator,
                denominator,
                variables,
                result,
                control,
            )?;
        }
        ValueExpression::Xslt10VariablePositionPath {
            path,
            variable,
            explicit_position_comparison,
        } => {
            xslt10_compatibility::append_variable_position_path(
                inputs,
                context,
                (path, variable, *explicit_position_comparison),
                variables,
                result,
                control,
            )?;
        }
        ValueExpression::Xslt10VariableNodePosition { variable, position } => {
            xslt10_compatibility::append_variable_node_position(
                inputs, variable, *position, variables, result, control,
            )?;
        }
        ValueExpression::Xslt10DescendantChildVariablePositionPath { path, variable } => {
            xslt10_compatibility::append_descendant_child_variable_position_path(
                inputs, context, path, variable, variables, result, control,
            )?;
        }
        ValueExpression::Xslt10GroupedPositionPath {
            selection,
            position,
            suffix,
        } => {
            xslt10_compatibility::append_grouped_position_path(
                inputs, context, selection, position, suffix, variables, result, control,
            )?;
        }
        ValueExpression::Xslt10VariablePath { variable, path } => {
            xslt10_compatibility::append_variable_path(
                inputs, variable, path, variables, result, control,
            )?;
        }
        ValueExpression::Xslt10VariableStringFunction(expression) => {
            xslt10_compatibility::append_variable_string_function(
                inputs, expression, variables, result, control,
            )?;
        }
        ValueExpression::Xslt10PathStringFunction(expression) => {
            xslt10_compatibility::append_path_string_function(
                inputs, context, expression, result, control,
            )?;
        }
        ValueExpression::Xslt10SumPath(path) => {
            xslt10_compatibility::append_sum_path(inputs, context, path, result, control)?;
        }
        ValueExpression::Xslt10VariableSum(variable) => {
            xslt10_compatibility::append_variable_sum(
                inputs, variable, variables, result, control,
            )?;
        }
        ValueExpression::Xslt10PathSubstring(expression) => {
            xslt10_compatibility::append_path_substring(
                inputs, context, expression, result, control,
            )?;
        }
        ValueExpression::Xslt10ComposedString(expression) => {
            let value = composed_string_evaluator::evaluate(
                inputs, context, expression, variables, control,
            )?;
            append_text(result, &value, inputs.request_id, control)?;
        }
        ValueExpression::Xslt10VariableSubstring(expression) => {
            xslt10_compatibility::append_variable_substring(
                inputs, expression, variables, result, control,
            )?;
        }
        ValueExpression::Xslt10PathTranslate(expression) => {
            xslt10_compatibility::append_path_translate(
                inputs, context, expression, result, control,
            )?;
        }
        ValueExpression::Xslt10NormalizedVariableTranslate(expression) => {
            xslt10_compatibility::append_normalized_variable_translate(
                inputs,
                expression,
                variables,
                result,
                control,
                #[cfg(test)]
                read_location,
            )?;
        }
        ValueExpression::Xslt10ComposedPathTranslate(expression) => {
            xslt10_compatibility::append_composed_path_translate(
                inputs, context, expression, variables, result, control,
            )?;
        }
        ValueExpression::Xslt10Concat(expression) => {
            if execution.temporary_focus.is_some()
                && let Some(lookup) = expression.parts.iter().find_map(|part| match part {
                    crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::CurrentVariableLookup(lookup) => Some(lookup),
                    _ => None,
                })
            {
                return Err(failure_at("FXRT0007", FailureCategory::Unsupported,
                    Some(inputs.request_id), lookup.outer_attribute.location.clone(),
                    "current-variable lookup requires ordinary source focus"));
            }
            let value = xslt10_compatibility::concat_value_at(
                inputs,
                context,
                expression,
                variables,
                control,
                #[cfg(test)]
                read_location,
            )?;
            append_text(result, &value, inputs.request_id, control)?;
        }
        ValueExpression::Xslt10VariableBooleanComparison {
            variable,
            value,
            equal,
        } => {
            let actual = super::evaluate_variable_effective_boolean_value_at(
                inputs,
                variable,
                variables,
                control,
                #[cfg(test)]
                read_location,
            )?;
            append_boolean(inputs, (actual == *value) == *equal, result, control)?;
        }
        ValueExpression::Xslt10VariableStringComparison {
            variable,
            value,
            equal,
            negate,
        } => {
            let matches = xslt10_compatibility::variable_string_comparison_at(
                inputs,
                variable,
                value,
                *equal,
                variables,
                control,
                #[cfg(test)]
                read_location,
            )?;
            append_boolean(inputs, matches != *negate, result, control)?;
        }
        ValueExpression::Xslt10VariableStringVariablesComparison { left, right, equal } => {
            let matches = evaluate_xslt10_variable_string_variables_comparison(
                inputs,
                [(left, false), (right, false)],
                *equal,
                variables,
                control,
            )?;
            append_boolean(inputs, matches, result, control)?;
        }
        ValueExpression::Xslt10VariableContains { haystack, needle } => {
            let haystack = xslt10_compatibility::variable_string_value_at(
                inputs,
                haystack,
                variables,
                control,
                #[cfg(test)]
                read_location,
            )?;
            let needle = xslt10_compatibility::variable_string_value_at(
                inputs,
                needle,
                variables,
                control,
                #[cfg(test)]
                read_location,
            )?;
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            append_boolean(inputs, haystack.contains(needle.as_ref()), result, control)?;
        }
        ValueExpression::Xslt10ConcatContains { haystack, needle } => {
            let matches =
                xslt10_concat_contains(inputs, context, haystack, needle, variables, control)?;
            append_boolean(inputs, matches, result, control)?;
        }
        ValueExpression::Xslt10SourcePathStringComparison { left, right, equal } => {
            let matches = runtime_context::evaluate_source_path_string_comparison(
                inputs, context, left, right, *equal, control,
            )?;
            append_boolean(inputs, matches, result, control)?;
        }
        ValueExpression::Xslt10VariableNumberComparison {
            variable,
            value,
            equal,
            negate,
        } => {
            let matches = xslt10_compatibility::variable_number_comparison(
                inputs,
                variable,
                f64::from(*value),
                *equal,
                variables,
                control,
            )?;
            append_boolean(inputs, matches != *negate, result, control)?;
        }
        ValueExpression::Xslt10NumberPathComparison { path, value, equal } => {
            let dynamic = evaluate_number_path(inputs, context, path, true, control)?;
            let dynamic =
                crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(&dynamic)
                    .unwrap_or(f64::NAN);
            let compiled =
                crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(value)
                    .expect("compiled XSLT 1.0 numeric comparison retains a finite decimal");
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            let matches = dynamic.partial_cmp(&compiled).is_some_and(Ordering::is_eq);
            append_boolean(inputs, matches == *equal, result, control)?;
        }
        ValueExpression::SourceFreeScalar(expression) => {
            append_source_free_scalar(inputs, expression, result, control)?;
        }
        ValueExpression::DocumentBoolean(expression) => {
            append_document_boolean(inputs, expression, context, result, control)?;
        }
        ValueExpression::EncodeForUri(expression) => {
            append_encode_for_uri(inputs, expression, result, control)?;
        }
        ValueExpression::EscapeHtmlUri(expression) => {
            append_escape_html_uri(inputs, expression, result, control)?;
        }
        ValueExpression::IriToUri(expression) => {
            append_iri_to_uri(inputs, expression, result, control)?;
        }
        ValueExpression::StringLength(expression) => {
            append_string_length(inputs, expression, result, control)?;
        }
        ValueExpression::ConditionalInteger(expression) => {
            let value = evaluate_conditional_integer(inputs, expression, context, control)?;
            append_text(result, &value.to_string(), inputs.request_id, control)?;
        }
        ValueExpression::ConditionalPath(expression) => {
            append_conditional_path(inputs, expression, context, result, control)?;
        }
    }
    Ok(())
}

fn xslt10_id_variable_value(
    inputs: &SequenceInputs<'_>,
    lookup: &crate::xslt::golden_semantics_experiment::Xslt10IdLookup,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Option<String>, ExecutionFailure> {
    let crate::xslt::golden_semantics_experiment::Xslt10IdArgument::Variable(name) =
        &lookup.argument
    else {
        return Ok(None);
    };
    xslt10_compatibility::variable_string_value(inputs, name, variables, control).map(Some)
}

fn append_binary_numeric(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    expression: &BinaryNumericExpression,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = evaluate_binary_numeric_value(
        inputs,
        execution.node,
        execution.sequence_focus(),
        expression,
        variables,
        control,
    )?;
    append_text(result, &value, inputs.request_id, control)
}

pub(super) fn evaluate_xslt10_path_substring_lexical(
    source: &crate::xdm::owned_tree_experiment::Document,
    context: NodeId,
    expression: &crate::xslt::golden_semantics_experiment::Xslt10PathSubstring,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    xslt10_compatibility::path_substring_from_source(
        source, context, expression, request_id, control,
    )
}

pub(super) fn evaluate_binary_numeric_value(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    focus: Option<SequenceFocus>,
    expression: &BinaryNumericExpression,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    evaluate_with_variables(
        expression,
        source,
        context,
        focus.map(|focus| (focus.position, focus.size)),
        control,
        |name, control| match expression.selection {
            NumericOperandSelection::FirstInDocumentOrder => {
                xslt10_compatibility::variable_numeric_lexical_value(
                    inputs, name, variables, control,
                )
            }
            NumericOperandSelection::ZeroOrOne => {
                variable_string_function_value(inputs, name, variables, control)
            }
        },
    )
    .map_err(
        |failure| match failure {
            BinaryNumericEvaluationFailure::Control(failure) => {
                control_failure(failure, inputs.request_id)
            }
            BinaryNumericEvaluationFailure::Cardinality => failure_at(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                expression.location.clone(),
                "binary numeric operands require zero or one selected node",
            ),
            BinaryNumericEvaluationFailure::EmptyOperand => failure_at(
                "FXRT1022",
                FailureCategory::Unsupported,
                Some(inputs.request_id),
                expression.location.clone(),
                "empty binary numeric operands are outside the admitted exact-rational slice",
            ),
            BinaryNumericEvaluationFailure::UnsupportedLexical => failure_at(
                "FXRT1022",
                FailureCategory::Unsupported,
                Some(inputs.request_id),
                expression.location.clone(),
                "binary numeric operands are outside the admitted exact-decimal lexical slice",
            ),
            BinaryNumericEvaluationFailure::ZeroDivisor => failure_at(
                "FXRT1022",
                FailureCategory::Unsupported,
                Some(inputs.request_id),
                expression.location.clone(),
                "a zero divisor is outside the admitted source-dependent numeric slice",
            ),
            BinaryNumericEvaluationFailure::NonIntegral => failure_at(
                "FXRT1022",
                FailureCategory::Unsupported,
                Some(inputs.request_id),
                expression.location.clone(),
                "a non-terminating decimal result or fractional modulo is outside the admitted exact-rational slice",
            ),
            BinaryNumericEvaluationFailure::Overflow => failure_at(
                "FOAR0002",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                expression.location.clone(),
                "binary numeric operation exceeds the checked exact-rational domain",
            ),
            BinaryNumericEvaluationFailure::MissingFocus => failure_at(
                "XPDY0002",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                expression.location.clone(),
                "position() or last() requires a sequence focus",
            ),
            BinaryNumericEvaluationFailure::Variable(failure) => failure,
        },
    )
}

fn append_empty_location_path(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    context: Option<NodeId>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    append_boolean(inputs, selected.is_empty(), result, control)
}

fn append_document_boolean(
    inputs: &SequenceInputs<'_>,
    expression: &DocumentBooleanExpression,
    context: Option<NodeId>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let value = evaluate_document_boolean(expression, source, context, control).map_err(
        |evaluation_failure| match evaluation_failure {
            EffectiveBooleanFailure::Control(control) => {
                control_failure(control, inputs.request_id)
            }
            EffectiveBooleanFailure::InvalidTypeOrCardinality => failure(
                "FORG0006",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                "effective boolean value is undefined for the supplied sequence",
            ),
            EffectiveBooleanFailure::Path(_) | EffectiveBooleanFailure::Unsupported => failure(
                "FXRT1020",
                FailureCategory::Unsupported,
                Some(inputs.request_id),
                "compiled document-aware boolean expression violated its runtime contract",
            ),
        },
    )?;
    append_boolean(inputs, value, result, control)
}

fn append_source_free_scalar(
    inputs: &SequenceInputs<'_>,
    expression: &ScalarExpression,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = evaluate_scalar(expression, control).map_err(
        |BooleanEvaluationFailure::Control(control)| control_failure(control, inputs.request_id),
    )?;
    let value = match value {
        ScalarValue::Boolean(value) => value.to_string(),
        ScalarValue::String(value) => value,
        ScalarValue::Integer(value) => value.to_string(),
    };
    append_text(result, &value, inputs.request_id, control)
}

fn append_sequence_cardinality(
    inputs: &SequenceInputs<'_>,
    expression: &SequenceCardinalityExpression,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = evaluate_sequence_cardinality(expression, control).map_err(|empty_failure| {
        match empty_failure {
            EmptyFailure::Control(control) => control_failure(control, inputs.request_id),
            #[cfg(test)]
            EmptyFailure::Path(_) => failure(
                "FXRT1017",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                "compiled sequence-cardinality expression failed runtime validation",
            ),
            EmptyFailure::InvalidArity | EmptyFailure::Unsupported => failure(
                "FXRT1017",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                "compiled sequence-cardinality expression failed runtime validation",
            ),
        }
    })?;
    append_boolean(inputs, value, result, control)
}

fn append_duration_component(
    inputs: &SequenceInputs<'_>,
    expression: &DurationComponentExpression,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = evaluate_duration_component(expression, control).map_err(|duration_failure| {
        match duration_failure {
            DurationFailure::Control(control) => control_failure(control, inputs.request_id),
            DurationFailure::InvalidArity | DurationFailure::Unsupported => failure(
                "FXRT1016",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                "compiled duration-component expression failed runtime validation",
            ),
        }
    })?;
    let value = match value {
        DurationValue::Boolean(value) => value.to_string(),
        DurationValue::Empty => String::new(),
        DurationValue::Integer(value) => value.to_string(),
        DurationValue::Duration(_) => {
            return Err(failure(
                "FXRT1016",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                "compiled duration-component expression returned a duration value",
            ));
        }
    };
    append_text(result, &value, inputs.request_id, control)
}

fn append_string_length(
    inputs: &SequenceInputs<'_>,
    expression: &StringLengthExpression,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value =
        evaluate_string_length(expression, inputs.source, control).map_err(|string_failure| {
            match string_failure {
                StringLengthFailure::Control(control) => {
                    control_failure(control, inputs.request_id)
                }
                StringLengthFailure::InvalidArgumentType => failure(
                    "XPTY0004",
                    FailureCategory::Invalid,
                    Some(inputs.request_id),
                    "fn:string-length received more than one item",
                ),
                StringLengthFailure::InvalidArity
                | StringLengthFailure::MissingContext
                | StringLengthFailure::Path(_)
                | StringLengthFailure::Unsupported => failure(
                    "FXRT1015",
                    FailureCategory::Invalid,
                    Some(inputs.request_id),
                    "compiled string-length expression failed runtime validation",
                ),
            }
        })?;
    let value = match value {
        StringLengthValue::Empty => String::new(),
        StringLengthValue::Boolean(value) => value.to_string(),
        StringLengthValue::Integer(value) => value.to_string(),
        StringLengthValue::String(value) => value,
    };
    append_text(result, &value, inputs.request_id, control)
}

fn append_case_conversion(
    inputs: &SequenceInputs<'_>,
    expression: &CaseConversionExpression,
    separator: &str,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value =
        evaluate_case_conversion(expression, control).map_err(
            |case_failure| match case_failure {
                CaseFailure::Control(control) => control_failure(control, inputs.request_id),
                CaseFailure::InvalidArity
                | CaseFailure::InvalidArgumentType
                | CaseFailure::MissingContext
                | CaseFailure::Unsupported => failure(
                    "FXRT1014",
                    FailureCategory::Invalid,
                    Some(inputs.request_id),
                    "compiled case-conversion expression failed runtime validation",
                ),
            },
        )?;
    let value = match value {
        CaseValue::Boolean(value) => value.to_string(),
        CaseValue::Empty => String::new(),
        CaseValue::Integer(value) => value.to_string(),
        CaseValue::Integers(values) => values
            .into_iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join(separator),
        CaseValue::String(value) => value,
    };
    append_text(result, &value, inputs.request_id, control)
}

fn append_focus_sum_for(
    inputs: &SequenceInputs<'_>,
    expression: &crate::xpath::focus_sum_for_experiment::FocusSumForExpression,
    context: Option<NodeId>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let value = evaluate_focus_sum_for(expression, source, context, control).map_err(
        |evaluation_failure| match evaluation_failure {
            FocusSumEvaluationFailure::Control(failure) => {
                control_failure(failure, inputs.request_id)
            }
            FocusSumEvaluationFailure::Unsupported => failure(
                "FXRT1005",
                FailureCategory::Unsupported,
                Some(inputs.request_id),
                "non-empty numeric multiplication is outside the private focus-preserving sum slice",
            ),
        },
    )?;
    append_text(result, &value.to_string(), inputs.request_id, control)
}

fn append_iri_to_uri(
    inputs: &SequenceInputs<'_>,
    expression: &IriToUriExpression,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = evaluate_iri_to_uri(expression, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let value = match value {
        IriToUriValue::Boolean(value) => value.to_string(),
        IriToUriValue::String(value) => value,
    };
    append_text(result, &value, inputs.request_id, control)
}

fn append_encode_for_uri(
    inputs: &SequenceInputs<'_>,
    expression: &EncodeForUriExpression,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = evaluate_encode_for_uri(expression, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let value = match value {
        EncodeForUriValue::Boolean(value) => value.to_string(),
        EncodeForUriValue::String(value) => value,
    };
    append_text(result, &value, inputs.request_id, control)
}

fn append_escape_html_uri(
    inputs: &SequenceInputs<'_>,
    expression: &EscapeHtmlUriExpression,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = evaluate_escape_html_uri(expression, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let value = match value {
        EscapeHtmlUriValue::Boolean(value) => {
            if value {
                "true".to_owned()
            } else {
                "false".to_owned()
            }
        }
        EscapeHtmlUriValue::String(value) => value,
    };
    append_text(result, &value, inputs.request_id, control)
}

fn append_boolean(
    inputs: &SequenceInputs<'_>,
    value: bool,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    append_text(
        result,
        if value { "true" } else { "false" },
        inputs.request_id,
        control,
    )
}

fn append_default_collation(
    inputs: &SequenceInputs<'_>,
    expression: &crate::xpath::default_collation_experiment::DefaultCollationExpression,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = evaluate_default_collation(expression, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let value = match value {
        DefaultCollationValue::Boolean(value) => {
            if value {
                "true".to_owned()
            } else {
                "false".to_owned()
            }
        }
        DefaultCollationValue::Integer(value) => value.to_string(),
        DefaultCollationValue::String(value) => value,
    };
    append_text(result, &value, inputs.request_id, control)
}

fn append_conditional_path(
    inputs: &SequenceInputs<'_>,
    expression: &ConditionalPathExpression,
    context: Option<NodeId>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = evaluate_conditional_path(inputs, expression, context, control)?;
    append_text(result, &value, inputs.request_id, control)
}

fn evaluate_conditional_path(
    inputs: &SequenceInputs<'_>,
    expression: &ConditionalPathExpression,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let left = evaluate_integer_path(inputs, &expression.condition.left, context, control)?;
    let right = evaluate_integer_path(inputs, &expression.condition.right, context, control)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let condition = match expression.condition.operator {
        IntegerComparisonOperator::Equal => left == right,
        IntegerComparisonOperator::GreaterThan => left > right,
    };
    evaluate_conditional_path_branch(
        inputs,
        if condition {
            &expression.when_true
        } else {
            &expression.when_false
        },
        context,
        control,
    )
}

fn evaluate_conditional_path_branch(
    inputs: &SequenceInputs<'_>,
    branch: &ConditionalPathBranch,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    match branch {
        ConditionalPathBranch::Path(path) => evaluate_path_string(inputs, path, context, control),
        ConditionalPathBranch::Division {
            numerator,
            denominator,
        } => {
            let numerator = evaluate_integer_path(inputs, numerator, context, control)?;
            let denominator = evaluate_integer_path(inputs, denominator, context, control)?;
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            if denominator == 0 {
                return Err(failure(
                    "FOAR0001",
                    FailureCategory::Invalid,
                    Some(inputs.request_id),
                    "integer division by zero in selected conditional branch",
                ));
            }
            if numerator % denominator != 0 {
                return Err(failure(
                    "FXRT1007",
                    FailureCategory::Unsupported,
                    Some(inputs.request_id),
                    "a selected non-integral division branch exceeds the admitted conditional slice",
                ));
            }
            Ok((numerator / denominator).to_string())
        }
        ConditionalPathBranch::Conditional(expression) => {
            evaluate_conditional_path(inputs, expression, context, control)
        }
    }
}

fn evaluate_integer_path(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<i64, ExecutionFailure> {
    let value = evaluate_path_string(inputs, path, context, control)?;
    value.trim().parse::<i64>().map_err(|_| {
        failure(
            "FORG0001",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            format!("value is not a valid xs:integer lexical: {value}"),
        )
    })
}

fn evaluate_path_string(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let node = selected.first().ok_or_else(|| {
        failure(
            "XPTY0004",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            "empty sequence cannot supply the required singleton value",
        )
    })?;
    source
        .string_value_controlled(*node, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))
}

pub(super) fn evaluate_conditional_integer(
    inputs: &SequenceInputs<'_>,
    expression: &ConditionalIntegerExpression,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<i64, ExecutionFailure> {
    let condition = match &expression.condition {
        ConditionalIntegerCondition::Constant(value) => *value,
        ConditionalIntegerCondition::Contains { path, needle } => {
            let (source, context) = required_source_context(inputs, context)?;
            let selected = evaluate_location_path_controlled(source, context, path, control)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            let value = if let Some(node) = selected.first() {
                source
                    .string_value_controlled(*node, control)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?
            } else {
                String::new()
            };
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            value.contains(needle)
        }
    };
    evaluate_conditional_integer_branch(
        inputs,
        if condition {
            &expression.when_true
        } else {
            &expression.when_false
        },
        context,
        control,
    )
}

fn evaluate_conditional_integer_branch(
    inputs: &SequenceInputs<'_>,
    branch: &ConditionalIntegerBranch,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<i64, ExecutionFailure> {
    match branch {
        ConditionalIntegerBranch::Integer(value) => Ok(*value),
        ConditionalIntegerBranch::Conditional(expression) => {
            evaluate_conditional_integer(inputs, expression, context, control)
        }
    }
}

fn append_location_path_count(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    context: Option<NodeId>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    append_text(
        result,
        &selected.len().to_string(),
        inputs.request_id,
        control,
    )
}

fn append_literal_variable_concat(
    inputs: &SequenceInputs<'_>,
    literal: &str,
    variable: &str,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    append_text(result, literal, inputs.request_id, control)?;
    let value = variables.atomics.get(variable).ok_or_else(|| {
        failure(
            "FXRT0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            format!("unbound atomic variable: ${variable}"),
        )
    })?;
    append_text(result, value.lexical(), inputs.request_id, control)
}

fn append_format_number(
    inputs: &SequenceInputs<'_>,
    expression: &crate::xpath::format_number_experiment::FormatNumberExpression,
    context: Option<NodeId>,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let formatted =
        evaluate_runtime_format_number(inputs, expression, context, variables, control)?;
    append_text(result, &formatted, inputs.request_id, control)
}

fn evaluate_runtime_format_number(
    inputs: &SequenceInputs<'_>,
    expression: &crate::xpath::format_number_experiment::FormatNumberExpression,
    context: Option<NodeId>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    evaluate_runtime_format_number_with_number(
        inputs, expression, context, variables, control, None,
    )
}

fn evaluate_runtime_format_number_with_number(
    inputs: &SequenceInputs<'_>,
    expression: &crate::xpath::format_number_experiment::FormatNumberExpression,
    context: Option<NodeId>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
    supplied_number: Option<&str>,
) -> Result<String, ExecutionFailure> {
    let mut atomic_values = variables.atomics.as_ref().clone();
    for name in expression.variable_names() {
        if !atomic_values.contains_key(name) {
            let value =
                xslt10_compatibility::variable_string_value(inputs, name, variables, control)?;
            atomic_values.insert(name.to_owned(), AtomicValue::untyped(value));
        }
    }
    let number_path_value = if let Some(path) = expression.number_sum_path() {
        Some(xslt10_compatibility::sum_path_lexical(
            inputs, context, path, control,
        )?)
    } else {
        expression
            .number_path()
            .map(|path| xslt10_compatibility::first_path_string(inputs, context, path, control))
            .transpose()?
    };
    let picture_path_value = expression
        .picture_path()
        .map(|path| xslt10_compatibility::first_path_string(inputs, context, path, control))
        .transpose()?;
    evaluate_format_number(
        expression,
        &atomic_values,
        supplied_number.or(number_path_value.as_deref()),
        picture_path_value.as_deref(),
    )
    .map_err(|error| match error {
        FormatNumberEvaluationFailure::UnboundVariable(name) => failure(
            "FXRT0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            format!("unbound variable: ${name}"),
        ),
        FormatNumberEvaluationFailure::InvalidDecimalFormatName => failure(
            "XTDE1280",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            "format-number decimal-format name is invalid or unavailable",
        ),
        FormatNumberEvaluationFailure::InvalidPicture => failure(
            "XTDE1310",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            "format-number picture is invalid",
        ),
        FormatNumberEvaluationFailure::Unsupported(reason) => failure(
            "FXRT1007",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            format!(
                "dynamic format-number exceeds the admitted {} slice",
                reason.detail()
            ),
        ),
    })
    .map_err(|mut failure| {
        failure
            .location
            .get_or_insert_with(|| expression.location().clone());
        failure
    })
}

fn append_generated_document_root_identity(
    inputs: &SequenceInputs<'_>,
    reference: &crate::xslt::golden_semantics_experiment::DocumentRootReference,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let identity = super::dynamic_document::document_root_identity(inputs, reference, control)?;
    append_text(result, &identity, inputs.request_id, control)
}

fn append_integer_for(
    inputs: &SequenceInputs<'_>,
    expression: &crate::xpath::integer_for_experiment::IntegerForExpression,
    separator: &str,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let values = evaluate_integer_for(expression, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            append_text(result, separator, inputs.request_id, control)?;
        }
        append_text(result, &value.to_string(), inputs.request_id, control)?;
    }
    Ok(())
}

fn append_generated_temporary_root_identity(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    descendant_local: Option<&str>,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let tree = variables
        .temporary_tree(inputs.globals, variable)
        .ok_or_else(|| {
            failure(
                "FXRT0002",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("unbound temporary tree: ${variable}"),
            )
        })?;
    let Some(identity) = runtime_context::temporary_document_identity(
        tree,
        descendant_local,
        inputs.request_id,
        control,
    )?
    else {
        return Ok(());
    };
    append_text(
        result,
        &format!("fastxsltTemporaryD{identity}"),
        inputs.request_id,
        control,
    )
}

fn temporary_descendant_is_untyped_element(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    name: &crate::xml::quick_xml_experiment::ExpandedName,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let tree = variables
        .temporary_tree(inputs.globals, variable)
        .ok_or_else(|| {
            failure(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("element type test requires a temporary tree: ${variable}"),
            )
        })?;
    let mut matches = 0usize;
    for node in &tree.nodes {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if matches!(
            &node.kind,
            runtime_context::TemporaryNodeKind::Element { name: actual, .. } if actual == name
        ) {
            matches += 1;
        }
    }
    // FastXSLT's non-schema-aware prepared and temporary nodes are untyped by
    // construction. The exact element sequence type additionally requires one
    // and only one selected element.
    Ok(matches == 1)
}

fn append_location_path_string(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    separator: &str,
    context: Option<NodeId>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    for (index, node) in selected.into_iter().enumerate() {
        if index > 0 {
            append_text(result, separator, inputs.request_id, control)?;
        }
        append_source_string_value(inputs, node, result, control)?;
    }
    Ok(())
}

fn append_xslt10_key_lookup(
    inputs: &SequenceInputs<'_>,
    lookup: &Xslt10KeyLookup,
    context: Option<NodeId>,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let selected = super::key_lookup::select(inputs, lookup, context, variables, control)?;
    if let Some(node) = selected.first() {
        append_source_string_value(inputs, *node, result, control)?;
    }
    Ok(())
}

fn append_xslt10_first_node_location_path_string(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    context: Option<NodeId>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if let Some(node) = selected.first() {
        append_source_string_value(inputs, *node, result, control)?;
    }
    Ok(())
}

fn append_xslt10_first_node_path_union_string(
    inputs: &SequenceInputs<'_>,
    alternatives: &[crate::xpath::path_experiment::LocationPath],
    context: Option<NodeId>,
    take_last: bool,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = crate::xpath::path_experiment::evaluate_location_path_union_controlled(
        source,
        context,
        alternatives,
        control,
    )
    .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if let Some(node) = if take_last {
        selected.last()
    } else {
        selected.first()
    } {
        append_source_string_value(inputs, *node, result, control)?;
    }
    Ok(())
}

fn append_xslt10_first_node_string_length_path(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    context: Option<NodeId>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let mut length = 0_usize;
    if let Some(node) = selected.first() {
        source
            .visit_string_value_controlled(*node, control, &mut |part, control| {
                for _ in part.chars() {
                    control
                        .charge(WorkDomain::XPathOperation, 1)
                        .map_err(|failure| control_failure(failure, inputs.request_id))?;
                    length = length.checked_add(1).ok_or_else(|| {
                        failure(
                            "FOAR0002",
                            FailureCategory::Invalid,
                            Some(inputs.request_id),
                            "string-length result exceeds the supported integer range",
                        )
                    })?;
                }
                Ok(())
            })
            .map_err(|failure| match failure {
                StringValueVisitFailure::Control(failure) => {
                    control_failure(failure, inputs.request_id)
                }
                StringValueVisitFailure::Sink(failure) => failure,
            })?;
    }
    append_text(result, &length.to_string(), inputs.request_id, control)
}

fn append_root_path_string(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    context: Option<NodeId>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    append_root_nodes_string(inputs, &selected, result, control)
}

fn append_root_variable_string(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let nodes = variables
        .source_nodes_in_context(inputs, name)?
        .ok_or_else(|| {
            failure(
                "FXRT0002",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("unbound source-node variable: ${name}"),
            )
        })?;
    append_root_nodes_string(inputs, nodes, result, control)
}

fn append_root_nodes_string(
    inputs: &SequenceInputs<'_>,
    selected: &[NodeId],
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let Some(root) = root_node(inputs, selected, control)? else {
        return Ok(());
    };
    append_source_string_value(inputs, root, result, control)
}

fn append_generated_root_identity(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    context: Option<NodeId>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let Some(root) = root_node(inputs, &selected, control)? else {
        return Ok(());
    };
    append_text(
        result,
        &super::runtime_context::source_node_identity_in_context(inputs, source, root, control)?,
        inputs.request_id,
        control,
    )
}

fn append_generated_node_identity(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    context: Option<NodeId>,
    first_in_document_order: bool,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    if let Some(node) = super::runtime_context::source_node_for_identity_path(
        source,
        context,
        path,
        first_in_document_order,
        inputs.request_id,
        control,
    )? {
        let identity =
            super::runtime_context::source_node_identity_in_context(inputs, source, node, control)?;
        append_text(result, &identity, inputs.request_id, control)?;
    }
    Ok(())
}

fn evaluate_node_identity_equal(
    inputs: &SequenceInputs<'_>,
    left: &crate::xpath::path_experiment::LocationPath,
    right: &crate::xpath::path_experiment::LocationPath,
    context: Option<NodeId>,
    first_in_document_order: bool,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    super::runtime_context::source_node_identities_equal(
        source,
        context,
        left,
        right,
        first_in_document_order,
        inputs.request_id,
        control,
    )
}

fn root_node(
    inputs: &SequenceInputs<'_>,
    selected: &[NodeId],
    control: &mut InvocationControl,
) -> Result<Option<NodeId>, ExecutionFailure> {
    if selected.len() > 1 {
        return Err(failure(
            "XPTY0004",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            "root() requires a zero-or-one node argument",
        ));
    }
    let source = inputs.source.ok_or_else(|| {
        failure(
            "FXRT1004",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            "a source-node variable requires its principal source",
        )
    })?;
    let Some(mut root) = selected.first().copied() else {
        return Ok(None);
    };
    loop {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        let Some(parent) = source.parent(root) else {
            break;
        };
        root = parent;
    }
    Ok(Some(root))
}

fn append_upper_case_context_string(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    source
        .visit_string_value_controlled(context, control, &mut |part, control| {
            let mut upper = String::with_capacity(part.len());
            for character in part.chars() {
                control
                    .charge(WorkDomain::XPathOperation, 1)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
                upper.extend(character.to_uppercase());
            }
            append_text(result, &upper, inputs.request_id, control)
        })
        .map_err(|failure| match failure {
            StringValueVisitFailure::Control(failure) => {
                control_failure(failure, inputs.request_id)
            }
            StringValueVisitFailure::Sink(failure) => failure,
        })
}

fn append_context_node_name(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    if let Some(namespace) = execution.namespace_focus {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|error| control_failure(error, inputs.request_id))?;
        return append_text(result, namespace.prefix(), inputs.request_id, control);
    }
    let (source, context) = required_source_context(inputs, execution.node)?;
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let Some(name) = source.name(context) else {
        return Ok(());
    };
    append_source_lexical_name(inputs, source, context, name, result, control)
}

fn append_node_name_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    path: &crate::xpath::path_experiment::LocationPath,
    require_zero_or_one: bool,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if require_zero_or_one && selected.len() > 1 {
        return Err(failure_at(
            "XPTY0004",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            path.location.clone(),
            "fn:name requires a zero-or-one node argument",
        ));
    }
    let Some(node) = selected.first().copied() else {
        return Ok(());
    };
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let Some(name) = source.name(node) else {
        return Ok(());
    };
    append_source_lexical_name(inputs, source, node, name, result, control)
}

fn append_xslt10_node_name_path_union_last(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    alternatives: &[crate::xpath::path_experiment::LocationPath],
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let selected = crate::xpath::path_experiment::evaluate_location_path_union_controlled(
        source,
        context,
        alternatives,
        control,
    )
    .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let Some(node) = selected.last().copied() else {
        return Ok(());
    };
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let Some(name) = source.name(node) else {
        return Ok(());
    };
    append_source_lexical_name(inputs, source, node, name, result, control)
}

fn append_xslt10_count_path_union(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    alternatives: &[crate::xpath::path_experiment::LocationPath],
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = crate::xpath::path_experiment::evaluate_location_path_union_controlled(
        source,
        context,
        alternatives,
        control,
    )
    .map_err(|failure| control_failure(failure, inputs.request_id))?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    append_text(
        result,
        &selected.len().to_string(),
        inputs.request_id,
        control,
    )
}

fn append_source_lexical_name(
    inputs: &SequenceInputs<'_>,
    source: &crate::xdm::owned_tree_experiment::Document,
    node: NodeId,
    name: &crate::xml::quick_xml_experiment::ExpandedName,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let Some(prefix) = source.prefix(node) else {
        return append_text(result, &name.local, inputs.request_id, control);
    };
    let mut lexical = String::with_capacity(prefix.len() + 1 + name.local.len());
    lexical.push_str(prefix);
    lexical.push(':');
    lexical.push_str(&name.local);
    append_text(result, &lexical, inputs.request_id, control)
}

fn append_context_node_local_name(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    if execution.namespace_focus.is_some() {
        return append_context_node_name(inputs, execution, result, control);
    }
    let (source, context) = required_source_context(inputs, execution.node)?;
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if let Some(name) = source.name(context) {
        append_text(result, &name.local, inputs.request_id, control)?;
    }
    Ok(())
}

fn append_context_node_namespace_uri(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    if execution.namespace_focus.is_some() {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|error| control_failure(error, inputs.request_id))?;
        return Ok(());
    }
    let (source, context) = required_source_context(inputs, execution.node)?;
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if let Some(namespace) = source
        .name(context)
        .and_then(|name| name.namespace.as_deref())
    {
        append_text(result, namespace, inputs.request_id, control)?;
    }
    Ok(())
}

fn append_node_expanded_name_component(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    path: &crate::xpath::path_experiment::LocationPath,
    local_name: bool,
    require_zero_or_one: bool,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if require_zero_or_one && selected.len() > 1 {
        return Err(failure(
            "XPTY0004",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            "expanded-name function requires a zero-or-one node argument",
        ));
    }
    let Some(name) = selected.first().and_then(|node| source.name(*node)) else {
        return Ok(());
    };
    let value = if local_name {
        name.local.as_str()
    } else {
        name.namespace.as_deref().unwrap_or("")
    };
    append_text(result, value, inputs.request_id, control)
}

fn append_context_node_normalized_string(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    append_normalized_node_string(inputs, source, context, result, control)
}

fn append_normalized_string_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    path: &crate::xpath::path_experiment::LocationPath,
    require_zero_or_one: bool,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if require_zero_or_one && selected.len() > 1 {
        return Err(failure(
            "XPTY0004",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            "normalize-space() requires a zero-or-one item argument",
        ));
    }
    let Some(node) = selected.first().copied() else {
        return Ok(());
    };
    append_normalized_node_string(inputs, source, node, result, control)
}

fn append_string_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    path: &crate::xpath::path_experiment::LocationPath,
    require_zero_or_one: bool,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if require_zero_or_one && selected.len() > 1 {
        return Err(failure_at(
            "XPTY0004",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            path.location.clone(),
            "fn:string requires a zero-or-one item argument",
        ));
    }
    let Some(node) = selected.first().copied() else {
        return Ok(());
    };
    let value = source
        .string_value_controlled(node, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    append_text(result, &value, inputs.request_id, control)
}

fn append_integral_function_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    function: crate::xpath::constant_numeric_experiment::IntegralFunction,
    path: &crate::xpath::path_experiment::LocationPath,
    xslt10: bool,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if !xslt10 && selected.len() > 1 {
        return Err(failure_at(
            "XPTY0004",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            path.location.clone(),
            "integral numeric function requires a zero-or-one item argument",
        ));
    }
    let lexical = if let Some(node) = selected.first().copied() {
        source
            .string_value_controlled(node, control)
            .map_err(|failure| control_failure(failure, inputs.request_id))?
    } else if xslt10 {
        String::new()
    } else {
        return Ok(());
    };
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let value = if xslt10 {
        let number =
            crate::xpath::constant_boolean_experiment::parse_xpath10_numeric_string(&lexical)
                .unwrap_or(f64::NAN);
        Ok(
            crate::xpath::constant_numeric_experiment::xslt10_double_lexical(
                crate::xpath::constant_numeric_experiment::evaluate_xslt10_integral(
                    function, number,
                ),
            ),
        )
    } else {
        crate::xpath::constant_numeric_experiment::evaluate_integral_lexical(function, &lexical)
    }
    .map_err(|numeric_failure| match numeric_failure {
        crate::xpath::constant_numeric_experiment::ConstantNumericFailure::Invalid => failure_at(
            "FORG0001",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            path.location.clone(),
            format!("value is not a valid finite numeric lexical: {lexical}"),
        ),
        crate::xpath::constant_numeric_experiment::ConstantNumericFailure::Unsupported => {
            failure_at(
                "FXRT1015",
                FailureCategory::Unsupported,
                Some(inputs.request_id),
                path.location.clone(),
                format!("numeric lexical is outside the admitted finite-decimal slice: {lexical}"),
            )
        }
    })?;
    append_text(result, &value, inputs.request_id, control)
}

fn append_number_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    path: &crate::xpath::path_experiment::LocationPath,
    xslt10: bool,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = evaluate_number_path(inputs, context, path, xslt10, control)?;
    append_text(result, &value, inputs.request_id, control)
}

fn evaluate_number_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    path: &crate::xpath::path_experiment::LocationPath,
    xslt10: bool,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if !xslt10 && selected.len() > 1 {
        return Err(failure_at(
            "XPTY0004",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            path.location.clone(),
            "fn:number requires a zero-or-one item argument",
        ));
    }
    let Some(node) = selected.first().copied() else {
        return Ok("NaN".to_owned());
    };
    let lexical = source
        .string_value_controlled(node, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if xslt10 {
        return Ok(
            crate::xpath::constant_boolean_experiment::parse_xpath10_numeric_string(&lexical)
                .map_or_else(
                    || "NaN".to_owned(),
                    crate::xpath::constant_numeric_experiment::xslt10_double_lexical,
                ),
        );
    }
    crate::xpath::constant_numeric_experiment::evaluate_number_lexical(&lexical).map_err(
        |numeric_failure| match numeric_failure {
            crate::xpath::constant_numeric_experiment::ConstantNumericFailure::Invalid => {
                failure_at(
                    "FORG0001",
                    FailureCategory::Invalid,
                    Some(inputs.request_id),
                    path.location.clone(),
                    format!("value is not a valid finite numeric lexical: {lexical}"),
                )
            }
            crate::xpath::constant_numeric_experiment::ConstantNumericFailure::Unsupported => {
                failure_at(
                    "FXRT1015",
                    FailureCategory::Unsupported,
                    Some(inputs.request_id),
                    path.location.clone(),
                    format!(
                        "numeric lexical is outside the admitted finite-decimal slice: {lexical}"
                    ),
                )
            }
        },
    )
}

fn append_normalized_node_string(
    inputs: &SequenceInputs<'_>,
    source: &crate::xdm::owned_tree_experiment::Document,
    node: NodeId,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let normalized = normalized_node_string(source, node, inputs.request_id, control)?;
    append_text(result, &normalized, inputs.request_id, control)
}

fn normalized_lexical_string(
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let mut normalized = String::new();
    let mut pending_space = false;
    for character in value.chars() {
        control
            .charge(WorkDomain::XPathOperation, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if matches!(character, '\u{9}' | '\u{a}' | '\u{d}' | ' ') {
            pending_space = !normalized.is_empty();
        } else {
            if pending_space {
                normalized.push(' ');
                pending_space = false;
            }
            normalized.push(character);
        }
    }
    Ok(normalized)
}

pub(super) fn normalized_node_string(
    source: &crate::xdm::owned_tree_experiment::Document,
    node: NodeId,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let mut normalized = String::new();
    let mut pending_space = false;
    source
        .visit_string_value_controlled(node, control, &mut |part, control| {
            for character in part.chars() {
                control
                    .charge(WorkDomain::XPathOperation, 1)
                    .map_err(|failure| control_failure(failure, request_id))?;
                if matches!(character, '\u{9}' | '\u{a}' | '\u{d}' | ' ') {
                    pending_space = !normalized.is_empty();
                } else {
                    if pending_space {
                        normalized.push(' ');
                        pending_space = false;
                    }
                    normalized.push(character);
                }
            }
            Ok(())
        })
        .map_err(|failure| match failure {
            StringValueVisitFailure::Control(failure) => control_failure(failure, request_id),
            StringValueVisitFailure::Sink(failure) => failure,
        })?;
    Ok(normalized)
}

pub(super) fn normalized_node_string_length(
    inputs: &SequenceInputs<'_>,
    node: NodeId,
    control: &mut InvocationControl,
) -> Result<usize, ExecutionFailure> {
    let source = inputs.source.ok_or_else(|| {
        failure(
            "XPDY0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            "normalized string length requires a source document",
        )
    })?;
    let mut length = 0_usize;
    let mut has_content = false;
    let mut pending_space = false;
    source
        .visit_string_value_controlled(node, control, &mut |part, control| {
            for character in part.chars() {
                control
                    .charge(WorkDomain::XPathOperation, 1)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
                if matches!(character, '\u{9}' | '\u{a}' | '\u{d}' | ' ') {
                    pending_space = has_content;
                    continue;
                }
                if pending_space {
                    length = length
                        .checked_add(1)
                        .ok_or_else(|| normalized_length_overflow(inputs.request_id))?;
                    pending_space = false;
                }
                length = length
                    .checked_add(1)
                    .ok_or_else(|| normalized_length_overflow(inputs.request_id))?;
                has_content = true;
            }
            Ok(())
        })
        .map_err(|failure| match failure {
            StringValueVisitFailure::Control(failure) => {
                control_failure(failure, inputs.request_id)
            }
            StringValueVisitFailure::Sink(failure) => failure,
        })?;
    Ok(length)
}

fn normalized_length_overflow(request_id: &str) -> ExecutionFailure {
    failure(
        "FOAR0002",
        FailureCategory::Invalid,
        Some(request_id),
        "normalized context string length exceeds the supported integer range",
    )
}

fn append_context_node_string_length(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    location: &SourceLocation,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let length = context_node_string_length(inputs, context, location, control)?;
    append_text(result, &length.to_string(), inputs.request_id, control)
}

pub(super) fn context_node_string_length(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    location: &SourceLocation,
    control: &mut InvocationControl,
) -> Result<usize, ExecutionFailure> {
    if context.is_none() {
        return Err(failure_at(
            "XPDY0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            "string-length() requires a context item",
        ));
    }
    let (source, context) = required_source_context(inputs, context)?;
    let mut length = 0_usize;
    source
        .visit_string_value_controlled(context, control, &mut |part, control| {
            for _ in part.chars() {
                control
                    .charge(WorkDomain::XPathOperation, 1)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
                length = length.checked_add(1).ok_or_else(|| {
                    failure(
                        "FOAR0002",
                        FailureCategory::Invalid,
                        Some(inputs.request_id),
                        "context string length exceeds the supported integer range",
                    )
                })?;
            }
            Ok(())
        })
        .map_err(|failure| match failure {
            StringValueVisitFailure::Control(failure) => {
                control_failure(failure, inputs.request_id)
            }
            StringValueVisitFailure::Sink(failure) => failure,
        })?;
    Ok(length)
}

fn append_context_focus_value(
    inputs: &SequenceInputs<'_>,
    focus: Option<SequenceFocus>,
    use_position: bool,
    location: &SourceLocation,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let focus = focus.ok_or_else(|| {
        failure_at(
            "XPDY0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            "position() and last() require a dynamic focus",
        )
    })?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let value = if use_position {
        focus.position
    } else {
        focus.size
    };
    append_text(result, &value.to_string(), inputs.request_id, control)
}

fn append_context_focus_equality(
    inputs: &SequenceInputs<'_>,
    focus: Option<SequenceFocus>,
    left: FocusEqualityOperand,
    right: FocusEqualityOperand,
    location: &SourceLocation,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let focus = focus.ok_or_else(|| {
        failure_at(
            "XPDY0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            "position() and last() require a dynamic focus",
        )
    })?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    append_boolean(
        inputs,
        focus_equality_operand(focus, left) == focus_equality_operand(focus, right),
        result,
        control,
    )
}

fn focus_equality_operand(focus: SequenceFocus, operand: FocusEqualityOperand) -> usize {
    match operand {
        FocusEqualityOperand::Position => focus.position,
        FocusEqualityOperand::Size => focus.size,
        FocusEqualityOperand::CeilingHalfSize => focus.size / 2 + focus.size % 2,
        FocusEqualityOperand::Static(value) => value,
    }
}

fn execute_deep_equal(
    inputs: &SequenceInputs<'_>,
    expression: &crate::xpath::deep_equal_boolean_experiment::DeepEqualBooleanExpression,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, _) = required_source_context(inputs, context)?;
    evaluate_deep_equal(expression, Some(source), control).map_err(|evaluation_failure| {
        match evaluation_failure {
            DeepEqualEvaluationFailure::Control(control) => {
                control_failure(control, inputs.request_id)
            }
            DeepEqualEvaluationFailure::MissingNodeContext => failure(
                "FXRT1004",
                FailureCategory::Unsupported,
                Some(inputs.request_id),
                "node deep-equal requires a principal source",
            ),
        }
    })
}

fn append_variable_value(
    inputs: &SequenceInputs<'_>,
    name: &str,
    separator: &str,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    if let Some(value) = variables.atomics.get(name) {
        return append_text(result, value.lexical(), inputs.request_id, control);
    }
    if let Some(values) = variables.atomic_sequences.get(name) {
        for (index, value) in values.iter().enumerate() {
            if index > 0 {
                append_text(result, separator, inputs.request_id, control)?;
            }
            append_text(result, value.lexical(), inputs.request_id, control)?;
        }
        return Ok(());
    }
    if let Some(nodes) = variables.source_nodes_in_context(inputs, name)? {
        for (index, node) in nodes.iter().enumerate() {
            if index > 0 {
                append_text(result, separator, inputs.request_id, control)?;
            }
            append_source_string_value(inputs, *node, result, control)?;
        }
        return Ok(());
    }
    if let Some(tree) = variables.temporary_tree(inputs.globals, name) {
        let value = runtime_context::temporary_tree_string_value(tree, inputs.request_id, control)?;
        return append_text(result, &value, inputs.request_id, control);
    }
    Err(failure(
        "FXRT0002",
        FailureCategory::Invalid,
        Some(inputs.request_id),
        format!("unbound variable: ${name}"),
    ))
}

fn variable_is_empty(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
) -> Result<bool, ExecutionFailure> {
    if variables.atomics.contains_key(name) {
        return Ok(false);
    }
    if let Some(values) = variables.atomic_sequences.get(name) {
        return Ok(values.is_empty());
    }
    if let Some(nodes) = variables.source_nodes_in_context(inputs, name)? {
        return Ok(nodes.is_empty());
    }
    if variables.temporary_tree(inputs.globals, name).is_some() {
        return Ok(false);
    }
    if variables.allows_global_fallback(name) && inputs.globals.empty_sequences.contains(name) {
        return Ok(true);
    }
    Err(failure(
        "FXRT0002",
        FailureCategory::Invalid,
        Some(inputs.request_id),
        format!("unbound variable: ${name}"),
    ))
}

fn variable_is_string(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
) -> Result<bool, ExecutionFailure> {
    if let Some(value) = variables.atomics.get(name) {
        return Ok(value.atomic_type() == BuiltinAtomicType::String);
    }
    if let Some(values) = variables.atomic_sequences.get(name) {
        return Ok(
            matches!(values.as_slice(), [value] if value.atomic_type() == BuiltinAtomicType::String),
        );
    }
    if variables.source_nodes_in_context(inputs, name)?.is_some()
        || variables.temporary_tree(inputs.globals, name).is_some()
        || (variables.allows_global_fallback(name) && inputs.globals.empty_sequences.contains(name))
    {
        return Ok(false);
    }
    Err(failure(
        "FXRT0002",
        FailureCategory::Invalid,
        Some(inputs.request_id),
        format!("unbound variable: ${name}"),
    ))
}

fn append_temporary_descendant_names(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let tree = variables
        .temporary_tree(inputs.globals, name)
        .ok_or_else(|| {
            failure(
                "XPTY0019",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("temporary descendant name projection requires a node tree: ${name}"),
            )
        })?;
    let mut names = vec![String::new()];
    let mut pending = tree.roots.iter().rev().copied().collect::<Vec<_>>();
    while let Some(index) = pending.pop() {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        match &tree.nodes[index].kind {
            runtime_context::TemporaryNodeKind::Element {
                name, namespaces, ..
            } => {
                let lexical = name.namespace.as_deref().and_then(|namespace| {
                    namespaces.iter().find_map(|binding| {
                        (binding.namespace == namespace)
                            .then_some(binding.prefix.as_deref())
                            .flatten()
                    })
                });
                names.push(lexical.map_or_else(
                    || name.local.clone(),
                    |prefix| format!("{prefix}:{}", name.local),
                ));
                pending.extend(tree.nodes[index].children.iter().rev().copied());
            }
            runtime_context::TemporaryNodeKind::Attribute { name, .. } => {
                names.push(name.local.clone());
            }
            runtime_context::TemporaryNodeKind::Text(_)
            | runtime_context::TemporaryNodeKind::Comment(_)
            | runtime_context::TemporaryNodeKind::ProcessingInstruction { .. } => {
                names.push(String::new());
            }
        }
    }
    append_text(result, &names.join(" "), inputs.request_id, control)
}

fn variable_singleton_atomic<'a>(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &'a RuntimeVariables,
) -> Result<&'a AtomicValue, ExecutionFailure> {
    if let Some(value) = variables.atomics.get(name) {
        return Ok(value);
    }
    if let Some(values) = variables.atomic_sequences.get(name) {
        return match values.as_slice() {
            [value] => Ok(value),
            _ => Err(failure(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("variable must contain exactly one atomic value: ${name}"),
            )),
        };
    }
    Err(failure(
        "XPTY0004",
        FailureCategory::Invalid,
        Some(inputs.request_id),
        format!("variable is not an atomic value: ${name}"),
    ))
}

fn append_source_string_value(
    inputs: &SequenceInputs<'_>,
    node: NodeId,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let source = inputs.source.ok_or_else(|| {
        failure(
            "FXRT1004",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            "a source-derived value requires its principal source",
        )
    })?;
    source
        .visit_string_value_controlled(node, control, &mut |part, control| {
            append_text(result, part, inputs.request_id, control)
        })
        .map_err(|failure| match failure {
            StringValueVisitFailure::Control(failure) => {
                control_failure(failure, inputs.request_id)
            }
            StringValueVisitFailure::Sink(failure) => failure,
        })
}

fn execute_decimal_sum(
    inputs: &SequenceInputs<'_>,
    expression: &crate::xpath::decimal_sum_for_experiment::DecimalSumForExpression,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    evaluate_decimal_sum_for(expression, source, context, control).map_err(|evaluation_failure| {
        match evaluation_failure {
            DecimalSumEvaluationFailure::Control(control) => {
                control_failure(control, inputs.request_id)
            }
            DecimalSumEvaluationFailure::InvalidValue => failure(
                "FXRT0005",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                "an exact-decimal operand has an invalid lexical value",
            ),
            DecimalSumEvaluationFailure::Unsupported => failure(
                "FXRT1006",
                FailureCategory::Unsupported,
                Some(inputs.request_id),
                "decimal overflow or rounding is outside the private exact-decimal sum slice",
            ),
        }
    })
}

fn execute_castable_expression(
    inputs: &SequenceInputs<'_>,
    expression: &CastableExpression,
    context: Option<NodeId>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if let Some(name) = castable_variable_name(expression) {
        let value = variables.atomics.get(name).ok_or_else(|| {
            failure(
                "FXRT0002",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("unbound variable: ${name}"),
            )
        })?;
        return evaluate_castable_value(expression, value, control)
            .map_err(|control| control_failure(control, inputs.request_id));
    }
    let (source, context) = required_source_context(inputs, context)?;
    evaluate_castable(expression, source, context, control)
        .map_err(|control| control_failure(control, inputs.request_id))
}
