//! First document-order match for explicit `XPath` 1.0 position equality.
use super::{
    EqualityOperand, ExecutionFailure, InvocationControl, NodeId, RuntimeVariables, SequenceInputs,
    WorkDomain, control_failure, required_comparison_source, variable_string_value,
};
use crate::xpath::constant_boolean_experiment::parse_xpath10_numeric_string;

pub(super) fn first(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
    nodes: &[NodeId],
    reverse: bool,
    control: &mut InvocationControl,
) -> Result<Option<NodeId>, ExecutionFailure> {
    let failure = |err| control_failure(err, inputs.request_id);
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(failure)?;
    let numeric = |number: f64| {
        if !number.is_finite() || number < 1.0 || number.fract() != 0.0 {
            return None;
        }
        let position = number.to_string().parse::<usize>().ok()?;
        let index = if reverse {
            nodes.len().checked_sub(position)?
        } else {
            position.checked_sub(1)?
        };
        (index < nodes.len()).then_some(index)
    };
    // Proximity follows the axis; conversion to a string uses the earliest
    // matching node in document order, irrespective of operand order.
    let mut best = None;
    let mut consider =
        |text: &str, control: &mut InvocationControl| -> Result<(), ExecutionFailure> {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(failure)?;
            if let Some(index) = parse_xpath10_numeric_string(text).and_then(numeric) {
                best = Some(best.map_or(index, |old: usize| old.min(index)));
            }
            Ok(())
        };
    let typed = if variables.allows_global_fallback(name)
        && let Some(owner) = inputs.initializing_globals
    {
        Some(owner.read_equality_operand(name, control)?)
    } else {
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
                    .and_then(|values| values.first())
            });
        atomic.and_then(super::variable_equality::boolean_or_number)
    };
    if let Some(operand) = typed {
        match operand {
            EqualityOperand::Boolean(value) => return Ok(nodes.first().copied().filter(|_| value)),
            EqualityOperand::Number(value) => return Ok(numeric(value).map(|i| nodes[i])),
            EqualityOperand::String(value) | EqualityOperand::Temporary(value) => {
                consider(&value, control)?;
            }
            EqualityOperand::Nodes(values) => {
                for value in values {
                    consider(&value, control)?;
                }
            }
        }
    } else if let Some(values) = variables.detached_source_node_strings(name) {
        for value in values {
            consider(value, control)?;
        }
    } else if let Some((source, selected)) = match variables.retained_source(inputs.globals, name) {
        Some((owner, ids)) => Some((owner.as_ref(), ids)),
        None => variables
            .source_nodes_in_context(inputs, name)?
            .map(|ids| required_comparison_source(inputs).map(|source| (source, ids)))
            .transpose()?,
    } {
        for id in selected {
            let text = source
                .string_value_controlled(*id, control)
                .map_err(failure)?;
            consider(&text, control)?;
        }
    } else {
        let value = variable_string_value(inputs, name, variables, control)?;
        return Ok(parse_xpath10_numeric_string(&value)
            .and_then(numeric)
            .map(|i| nodes[i]));
    }
    Ok(best.map(|i| nodes[i]))
}
