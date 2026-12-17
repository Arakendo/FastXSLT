use std::{
    cell::RefCell,
    collections::{BTreeMap, HashSet},
    sync::Arc,
};

use crate::execution_control_experiment::{InvocationControl, WorkDomain};
use crate::resources::ResourceSnapshot;
use crate::xdm::atomic_value_experiment::{AtomicValue, BuiltinAtomicType};
use crate::xdm::owned_tree_experiment::{
    Document, NodeId, NodeKind, SourceLocation, StringValueVisitFailure,
};
use crate::xml::quick_xml_experiment::{ExpandedName, NamespaceBinding, ParseLimits};
use crate::xpath::castable_experiment::{CastEvaluationFailure, CastExpression, evaluate_cast};
use crate::xpath::for_distinct_values_experiment::{
    ForDistinctValuesExpression, evaluate as evaluate_for_distinct_values,
};
use crate::xpath::path_experiment::{
    LocationPath, evaluate_location_path_controlled, evaluate_location_path_union_controlled,
};
use crate::xslt::golden_semantics_experiment::{
    ApplySelection, BooleanExpression, ComputedAttribute, DocumentRootReference, FocusComparison,
    FocusEqualityOperand, Instruction, LiteralAttribute, NodeTest, OnMultipleMatchPolicy,
    OnNoMatchPolicy, SequenceItemExpression, SortCaseOrder, SortDataType, SortKey, SortLanguage,
    SortOrder, SortSelect, SourceWhitespacePolicy, StringComparison, StylesheetProgram,
    TemplateArgument, Xslt10AncestorFilter, Xslt10KeyLookup,
};

#[path = "atomic_template_executor.rs"]
mod atomic_template_executor;
#[cfg(any(test, feature = "workbench"))]
#[path = "golden_runtime_experiment/byte_encoding.rs"]
mod byte_encoding;
#[cfg(test)]
pub(super) use byte_encoding::decode_iso_8859_2_byte;
#[path = "golden_runtime_experiment/boolean_focus.rs"]
mod boolean_focus;
#[path = "golden_runtime_experiment/source_selection/bound_variable_path.rs"]
mod bound_variable_path;
#[path = "golden_runtime_experiment/source_selection/copied_union.rs"]
mod copied_source_union;
#[path = "golden_runtime_experiment/document_variable_dispatch.rs"]
mod document_variable_dispatch;
#[path = "dynamic_attribute_name.rs"]
mod dynamic_attribute_name;
#[path = "dynamic_document.rs"]
mod dynamic_document;
#[path = "dynamic_element_name.rs"]
mod dynamic_element_name;
mod for_each;
#[path = "id_lookup.rs"]
mod id_lookup;
#[path = "key_lookup.rs"]
mod key_lookup;
#[path = "match_boolean_predicate.rs"]
mod match_boolean_predicate;
#[path = "match_sequence_predicate.rs"]
mod match_sequence_predicate;
#[path = "golden_runtime_experiment/namespace_focus.rs"]
mod namespace_focus;
#[path = "golden_runtime_experiment/source_selection/unions.rs"]
mod source_unions;
use boolean_focus::BooleanNodeFocus;
#[path = "number_executor.rs"]
mod number_executor;
#[cfg(test)]
#[path = "preparation_pipeline_controller_tests.rs"]
mod preparation_pipeline_controller_tests;
#[cfg(test)]
#[path = "preparation_pipeline_experiment.rs"]
mod preparation_pipeline_experiment;
#[cfg(test)]
#[path = "preparation_pipeline_topology_tests.rs"]
mod preparation_pipeline_topology_tests;
#[path = "resource_compiler.rs"]
mod resource_compiler;
#[path = "result_tree.rs"]
mod result_tree;
#[path = "runtime_context.rs"]
mod runtime_context;
#[path = "runtime_failure.rs"]
mod runtime_failure;
mod serialization;
mod sort_keys;
use sort_keys::{
    SortFocus, evaluate_sort_control, evaluate_sort_key_value, sort_keyed_items,
    sort_selected_nodes, typed_sort_key,
};
#[path = "stylesheet_dependency_loader.rs"]
mod stylesheet_dependency_loader;
#[path = "template_selector.rs"]
mod template_selector;
#[path = "temporary_tree_executor.rs"]
mod temporary_tree_executor;
#[cfg(test)]
#[path = "transform_set_experiment.rs"]
mod transform_set_experiment;
#[path = "value_evaluator.rs"]
mod value_evaluator;
#[path = "variable_filtered_path.rs"]
mod variable_filtered_path;
#[path = "xslt10_current_name.rs"]
mod xslt10_current_name;

use dynamic_element_name::{
    DynamicElementNameRequest, resolve_dynamic_element_name, resolve_dynamic_element_namespace,
};
use number_executor::execute as execute_number_instruction;
pub(super) use resource_compiler::{
    StylesheetCompileLimits, compile_resource_with_preprocessing_control,
};
#[cfg(test)]
pub(super) use resource_compiler::{compile_resource, compile_resource_with_denied_and_limits};
use result_tree::{
    LiteralAttributeFocus, ResultAttribute, ResultNode, literal_attributes_require_context_string,
    materialize_computed_attributes, materialize_literal_attribute_value,
    materialize_literal_attributes,
};
use runtime_context::{
    GlobalDocumentContext, InvocationParameter, InvocationParameterValue, RuntimeVariables,
    SequenceInputs, TemporaryNodeKind, TemporaryTree, bind_template_parameters,
    evaluate_template_arguments, materialize_global_defaults, materialize_result_nodes,
    materialize_temporary_tree, required_source_context,
};
pub(super) use runtime_failure::ExecutionFailure;
use runtime_failure::{FailureCategory, control_failure, failure, failure_at};
pub(super) use serialization::serialize_xml;
#[cfg(test)]
pub(super) use serialization::serialize_xml_bytes;
#[cfg(any(test, feature = "workbench"))]
pub(super) use serialization::serialize_xml_bytes_with_stylesheet_version;
#[cfg(test)]
pub(super) use serialization::serialize_xml_complete_namespace_reference;
use template_selector::{
    TemplateSelectionContext, select_imported_template, select_next_template,
    select_template_with_index,
};
use temporary_tree_executor::{apply_temporary_roots, apply_temporary_template};
#[cfg(test)]
use transform_set_experiment::{
    ExecutionPolicy, InvocationEntry, TransformRequest, TransformSetBuilder, execute_transform_set,
};
use value_evaluator::execute_value_of;

const XML_LIMITS: ParseLimits = ParseLimits {
    max_events: 1_024,
    max_depth: 64,
};
const MAX_NAMED_TEMPLATE_CALL_DEPTH: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MultipleMatchPolicy {
    UseLast,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SemanticResult {
    children: Vec<ResultNode>,
}

#[cfg(test)]
pub(super) fn execute_program(
    program: &StylesheetProgram,
    source: &Document,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<SemanticResult, ExecutionFailure> {
    execute_program_with_parameters(
        program,
        source,
        &BTreeMap::new(),
        MultipleMatchPolicy::UseLast,
        request_id,
        control,
    )
}

pub(super) fn execute_program_with_resources(
    program: &StylesheetProgram,
    source: &Document,
    resource_snapshot: &ResourceSnapshot,
    denied_resources: Option<&HashSet<String>>,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<SemanticResult, ExecutionFailure> {
    execute_program_with_parameters_and_resources(
        program,
        source,
        &BTreeMap::new(),
        MultipleMatchPolicy::UseLast,
        request_id,
        Some(resource_snapshot),
        denied_resources,
        control,
    )
}

#[cfg(test)]
pub(crate) fn execute_compiled_stylesheet_for_test(
    program: &StylesheetProgram,
    source: &Document,
    request_id: &str,
) -> Result<String, String> {
    let mut control = InvocationControl::unbounded();
    execute_compiled_stylesheet_controlled_for_test(program, source, request_id, &mut control)
}

#[cfg(test)]
pub(crate) fn execute_compiled_stylesheet_controlled_for_test(
    program: &StylesheetProgram,
    source: &Document,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<String, String> {
    let result = execute_program(program, source, request_id, control)
        .map_err(|failure| format!("{failure:?}"))?;
    serialize_xml(&result, &program.output, request_id, 64 * 1024, control)
        .map_err(|failure| format!("{failure:?}"))
}

#[cfg(test)]
pub(crate) fn execute_compiled_initial_template_without_source_for_test(
    program: &StylesheetProgram,
    name: &str,
    request_id: &str,
) -> Result<String, String> {
    let mut control = InvocationControl::unbounded();
    let result = execute_initial_template(
        program,
        name,
        &BTreeMap::new(),
        MultipleMatchPolicy::UseLast,
        request_id,
        &mut control,
    )
    .map_err(|failure| format!("{failure:?}"))?;
    serialize_xml(
        &result,
        &program.output,
        request_id,
        64 * 1024,
        &mut control,
    )
    .map_err(|failure| format!("{failure:?}"))
}

#[cfg(test)]
fn execute_program_with_parameters(
    program: &StylesheetProgram,
    source: &Document,
    parameters: &BTreeMap<String, InvocationParameter>,
    multiple_match_policy: MultipleMatchPolicy,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<SemanticResult, ExecutionFailure> {
    execute_program_with_parameters_and_resources(
        program,
        source,
        parameters,
        multiple_match_policy,
        request_id,
        None,
        None,
        control,
    )
}

#[allow(clippy::too_many_arguments)]
fn execute_program_with_parameters_and_resources(
    program: &StylesheetProgram,
    source: &Document,
    parameters: &BTreeMap<String, InvocationParameter>,
    multiple_match_policy: MultipleMatchPolicy,
    request_id: &str,
    resource_snapshot: Option<&ResourceSnapshot>,
    denied_resources: Option<&HashSet<String>>,
    control: &mut InvocationControl,
) -> Result<SemanticResult, ExecutionFailure> {
    execute_program_with_parameters_using(
        program,
        source,
        parameters,
        multiple_match_policy,
        request_id,
        WhitespaceRepresentation::VisibilityView,
        resource_snapshot,
        denied_resources,
        control,
    )
}

#[derive(Clone, Copy)]
enum WhitespaceRepresentation {
    VisibilityView,
    #[cfg(test)]
    CompleteReference,
}

fn derive_effective_source(
    policy: &SourceWhitespacePolicy,
    source: &Document,
    representation: WhitespaceRepresentation,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Option<Document>, ExecutionFailure> {
    let derived = match (policy, representation) {
        (
            SourceWhitespacePolicy::Preserve
            | SourceWhitespacePolicy::PreserveAllDeclared
            | SourceWhitespacePolicy::PreserveExpandedNames(_),
            _,
        ) => None,
        (
            SourceWhitespacePolicy::StripAllElementWhitespace,
            WhitespaceRepresentation::VisibilityView,
        ) => Some(source.view_stripping_all_element_whitespace(control)),
        (
            SourceWhitespacePolicy::StripExpandedNames(names),
            WhitespaceRepresentation::VisibilityView,
        ) => Some(source.view_stripping_named_element_whitespace(names, control)),
        (
            SourceWhitespacePolicy::Mixed {
                strip_all,
                stripped_names,
                preserved_names,
                stripped_namespaces,
                preserved_namespaces,
            },
            WhitespaceRepresentation::VisibilityView,
        ) => Some(source.view_stripping_mixed_element_whitespace(
            *strip_all,
            stripped_names,
            preserved_names,
            stripped_namespaces,
            preserved_namespaces,
            control,
        )),
        #[cfg(test)]
        (
            SourceWhitespacePolicy::StripAllElementWhitespace,
            WhitespaceRepresentation::CompleteReference,
        ) => Some(source.derive_stripping_all_element_whitespace(control)),
        #[cfg(test)]
        (
            SourceWhitespacePolicy::StripExpandedNames(names),
            WhitespaceRepresentation::CompleteReference,
        ) => Some(source.derive_stripping_named_element_whitespace(names, control)),
        #[cfg(test)]
        (
            SourceWhitespacePolicy::Mixed {
                strip_all,
                stripped_names,
                preserved_names,
                stripped_namespaces,
                preserved_namespaces,
            },
            WhitespaceRepresentation::CompleteReference,
        ) => Some(source.derive_stripping_mixed_element_whitespace(
            *strip_all,
            stripped_names,
            preserved_names,
            stripped_namespaces,
            preserved_namespaces,
            control,
        )),
    };
    derived
        .transpose()
        .map_err(|failure| control_failure(failure, request_id))
}

#[allow(
    clippy::too_many_arguments,
    reason = "the test-only representation choice preserves the complete runtime invocation contract"
)]
fn execute_program_with_parameters_using(
    program: &StylesheetProgram,
    source: &Document,
    parameters: &BTreeMap<String, InvocationParameter>,
    multiple_match_policy: MultipleMatchPolicy,
    request_id: &str,
    representation: WhitespaceRepresentation,
    resource_snapshot: Option<&ResourceSnapshot>,
    denied_resources: Option<&HashSet<String>>,
    control: &mut InvocationControl,
) -> Result<SemanticResult, ExecutionFailure> {
    if let Some(name) = program.default_initial_mode.as_deref() {
        return execute_initial_mode(
            InitialModeInvocation {
                program,
                source,
                initial_node: source.document_node(),
                name,
                parameters,
                multiple_match_policy,
                request_id,
            },
            control,
        );
    }
    let effective_source = derive_effective_source(
        &program.source_whitespace,
        source,
        representation,
        request_id,
        control,
    )?;
    let source = effective_source.as_ref().unwrap_or(source);
    let dynamic_documents = RefCell::default();
    let globals = materialize_global_defaults(
        program,
        Some(source),
        parameters,
        request_id,
        &GlobalDocumentContext {
            multiple_match_policy,
            resource_snapshot,
            denied_resources,
            dynamic_documents: &dynamic_documents,
        },
        control,
    )?;
    let inputs = SequenceInputs {
        initializing_globals: None,
        program,
        source: Some(source),
        request_id,
        globals: &globals,
        multiple_match_policy,
        document_rooted_matches: RefCell::default(),
        key_indexes: RefCell::default(),
        complete_atomic_frame_clones: control.complete_atomic_frame_clones(),
        resource_snapshot,
        denied_resources,
        dynamic_documents: &dynamic_documents,
    };
    let children = if let Some(root_template) = program
        .root_template
        .as_ref()
        .filter(|_| program.root_template_modes.is_empty())
    {
        let variables = bind_template_parameters(
            root_template,
            &BTreeMap::new(),
            &inputs,
            Some(source.document_node()),
            control,
        )?;
        execute_sequence(
            &inputs,
            &root_template.body,
            SequenceContext::new(Some(source.document_node()), None),
            &variables,
            control,
        )?
    } else {
        apply_template(
            &inputs,
            source.document_node(),
            None,
            &BTreeMap::new(),
            control,
        )?
    };
    Ok(SemanticResult { children })
}

#[derive(Clone, Copy)]
struct InitialModeInvocation<'a> {
    program: &'a StylesheetProgram,
    source: &'a Document,
    initial_node: NodeId,
    name: &'a str,
    parameters: &'a BTreeMap<String, InvocationParameter>,
    multiple_match_policy: MultipleMatchPolicy,
    request_id: &'a str,
}

fn execute_initial_mode(
    invocation: InitialModeInvocation<'_>,
    control: &mut InvocationControl,
) -> Result<SemanticResult, ExecutionFailure> {
    let InitialModeInvocation {
        program,
        source,
        initial_node,
        name,
        parameters,
        multiple_match_policy,
        request_id,
    } = invocation;
    if !program_has_mode(program, name) {
        return Err(failure(
            "XTDE0045",
            FailureCategory::Invalid,
            Some(request_id),
            format!("unknown initial mode: {name}"),
        ));
    }
    if let Some(requirement) = program
        .typed_mode_requirements
        .iter()
        .find(|requirement| requirement.name == name)
    {
        return Err(failure_at(
            "XTTE3100",
            FailureCategory::Invalid,
            Some(request_id),
            requirement.location.clone(),
            "the requested typed mode cannot accept an untyped source node",
        ));
    }
    let effective_source = derive_effective_source(
        &program.source_whitespace,
        source,
        WhitespaceRepresentation::VisibilityView,
        request_id,
        control,
    )?;
    let source = effective_source.as_ref().unwrap_or(source);
    let dynamic_documents = RefCell::default();
    let globals = materialize_global_defaults(
        program,
        Some(source),
        parameters,
        request_id,
        &GlobalDocumentContext {
            multiple_match_policy,
            resource_snapshot: None,
            denied_resources: None,
            dynamic_documents: &dynamic_documents,
        },
        control,
    )?;
    let inputs = SequenceInputs {
        initializing_globals: None,
        program,
        source: Some(source),
        request_id,
        globals: &globals,
        multiple_match_policy,
        document_rooted_matches: RefCell::default(),
        key_indexes: RefCell::default(),
        complete_atomic_frame_clones: control.complete_atomic_frame_clones(),
        resource_snapshot: None,
        denied_resources: None,
        dynamic_documents: &dynamic_documents,
    };
    let children = if initial_node == source.document_node()
        && program.root_template_modes.iter().any(|mode| mode == name)
    {
        let template = program
            .root_template
            .as_ref()
            .expect("a compiled root initial mode has a root template");
        let variables =
            bind_template_parameters(template, parameters, &inputs, Some(initial_node), control)?;
        execute_sequence(
            &inputs,
            &template.body,
            SequenceContext::new(Some(initial_node), Some(name)),
            &variables,
            control,
        )?
    } else {
        apply_initial_mode_template(&inputs, initial_node, name, parameters, control)?
    };
    Ok(SemanticResult { children })
}

fn apply_initial_mode_template(
    inputs: &SequenceInputs<'_>,
    node: NodeId,
    mode: &str,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let source = inputs
        .source
        .expect("initial-mode template dispatch requires a source document");
    charge_xslt_instruction(control, inputs.request_id)?;
    if let Some((template_index, template)) = select_template_with_index(
        inputs.program,
        &TemplateSelectionContext {
            program: inputs.program,
            source,
            node,
            mode: Some(mode),
            variables: &inputs.globals.atomics,
            request_id: inputs.request_id,
            document_rooted_matches: &inputs.document_rooted_matches,
        },
        effective_multiple_match_policy(inputs, Some(mode)),
        control,
    )? {
        let variables =
            bind_template_parameters(&template.template, parameters, inputs, Some(node), control)?;
        return execute_sequence(
            inputs,
            &template.template.body,
            SequenceContext::for_template(Some(node), Some(mode), template_index),
            &variables,
            control,
        );
    }
    apply_builtin_template(inputs, node, Some(mode), parameters, control)
}

fn program_has_mode(program: &StylesheetProgram, name: &str) -> bool {
    program.root_template_modes.iter().any(|mode| mode == name)
        || program
            .matched_templates
            .iter()
            .any(|template| template.modes.iter().any(|mode| mode == name))
        || program
            .typed_mode_requirements
            .iter()
            .any(|requirement| requirement.name == name)
        || program
            .mode_policies
            .iter()
            .any(|policy| policy.name.as_deref() == Some(name))
}

#[cfg(test)]
fn execute_initial_template(
    program: &StylesheetProgram,
    name: &str,
    parameters: &BTreeMap<String, InvocationParameter>,
    multiple_match_policy: MultipleMatchPolicy,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<SemanticResult, ExecutionFailure> {
    execute_initial_template_with_optional_source(
        program,
        name,
        None,
        parameters,
        multiple_match_policy,
        request_id,
        control,
    )
}

#[cfg(test)]
fn execute_initial_template_with_source(
    program: &StylesheetProgram,
    name: &str,
    source: &Document,
    parameters: &BTreeMap<String, InvocationParameter>,
    multiple_match_policy: MultipleMatchPolicy,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<SemanticResult, ExecutionFailure> {
    execute_initial_template_with_optional_source(
        program,
        name,
        Some(source),
        parameters,
        multiple_match_policy,
        request_id,
        control,
    )
}

#[cfg(test)]
fn execute_initial_template_with_optional_source(
    program: &StylesheetProgram,
    name: &str,
    source: Option<&Document>,
    parameters: &BTreeMap<String, InvocationParameter>,
    multiple_match_policy: MultipleMatchPolicy,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<SemanticResult, ExecutionFailure> {
    let template = program
        .named_templates
        .iter()
        .find(|template| template.name == name)
        .expect("initial-template entries are validated during request admission");
    let dynamic_documents = RefCell::default();
    let globals = materialize_global_defaults(
        program,
        source,
        parameters,
        request_id,
        &GlobalDocumentContext {
            multiple_match_policy,
            resource_snapshot: None,
            denied_resources: None,
            dynamic_documents: &dynamic_documents,
        },
        control,
    )?;
    let inputs = SequenceInputs {
        initializing_globals: None,
        program,
        source,
        request_id,
        globals: &globals,
        multiple_match_policy,
        document_rooted_matches: RefCell::default(),
        key_indexes: RefCell::default(),
        complete_atomic_frame_clones: control.complete_atomic_frame_clones(),
        resource_snapshot: None,
        denied_resources: None,
        dynamic_documents: &dynamic_documents,
    };
    let variables = bind_template_parameters(
        &template.template,
        &BTreeMap::new(),
        &inputs,
        source.map(Document::document_node),
        control,
    )?;
    let children = execute_sequence(
        &inputs,
        &template.template.body,
        SequenceContext::new(source.map(Document::document_node), None),
        &variables,
        control,
    )?;
    Ok(SemanticResult { children })
}

#[derive(Clone, Copy)]
struct SequenceContext<'a> {
    node: Option<NodeId>,
    namespace_focus: Option<crate::xdm::qualified_nodes::NamespaceOccurrence<'a>>,
    temporary_focus: Option<TemporaryFocus<'a>>,
    atomic_focus: Option<i64>,
    current_mode: Option<&'a str>,
    current_template_index: Option<usize>,
    focus_position: usize,
    focus_size: usize,
    call_depth: usize,
}

impl<'a> SequenceContext<'a> {
    fn new(node: Option<NodeId>, current_mode: Option<&'a str>) -> Self {
        Self {
            node,
            namespace_focus: None,
            temporary_focus: None,
            atomic_focus: None,
            current_mode,
            current_template_index: None,
            focus_position: 1,
            focus_size: 1,
            call_depth: 0,
        }
    }

    fn for_template(node: Option<NodeId>, current_mode: Option<&'a str>, index: usize) -> Self {
        Self {
            current_template_index: Some(index),
            ..Self::new(node, current_mode)
        }
    }

    fn for_template_at(
        node: NodeId,
        current_mode: Option<&'a str>,
        index: usize,
        focus_position: usize,
        focus_size: usize,
    ) -> Self {
        Self {
            focus_position,
            focus_size,
            ..Self::for_template(Some(node), current_mode, index)
        }
    }

    fn for_temporary_template(
        focus: TemporaryFocus<'a>,
        current_mode: Option<&'a str>,
        index: usize,
        sequence_focus: SequenceFocus,
    ) -> Self {
        Self {
            temporary_focus: Some(focus),
            current_template_index: Some(index),
            focus_position: sequence_focus.position,
            focus_size: sequence_focus.size,
            ..Self::new(None, current_mode)
        }
    }

    fn for_atomic_template(
        value: i64,
        current_mode: Option<&'a str>,
        index: usize,
        focus: SequenceFocus,
    ) -> Self {
        Self {
            atomic_focus: Some(value),
            current_template_index: Some(index),
            focus_position: focus.position,
            focus_size: focus.size,
            ..Self::new(None, current_mode)
        }
    }

    fn sequence_focus(self) -> Option<SequenceFocus> {
        (self.node.is_some()
            || self.namespace_focus.is_some()
            || self.temporary_focus.is_some()
            || self.atomic_focus.is_some())
        .then_some(SequenceFocus {
            position: self.focus_position,
            size: self.focus_size,
        })
    }
}

#[derive(Clone, Copy)]
struct SequenceFocus {
    position: usize,
    size: usize,
}

#[derive(Clone, Copy)]
enum TemporaryFocus<'a> {
    Document(&'a TemporaryTree),
    Node(&'a TemporaryTree, usize),
}

fn execute_sequence(
    inputs: &SequenceInputs<'_>,
    instructions: &[Instruction],
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    #[cfg(test)]
    {
        let (atomic_sequences, source_nodes, temporary_trees, local_bindings) =
            variables.clone_population();
        control.observe_sequence_frame_clone(
            atomic_sequences,
            source_nodes,
            temporary_trees,
            local_bindings,
        );
    }
    let mut result = Vec::new();
    let mut scope = variables.clone();
    #[cfg(test)]
    if control.complete_sequence_frame_clones() {
        scope = variables.clone_complete_for_sequence();
    }
    for instruction in instructions {
        charge_xslt_instruction(control, inputs.request_id)?;
        if let Some(owner) = inputs.initializing_globals {
            owner.validate_constructor_instruction(instruction)?;
        }
        execute_instruction(
            inputs,
            instruction,
            execution,
            &mut scope,
            &mut result,
            control,
        )?;
    }
    Ok(result)
}

#[allow(
    clippy::too_many_lines,
    reason = "the exhaustive instruction dispatcher keeps one visible owner for runtime routing"
)]
fn execute_instruction(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    execution: SequenceContext<'_>,
    scope: &mut RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    match instruction {
        Instruction::LiteralElement { .. }
        | Instruction::ContextNameElement { .. }
        | Instruction::DynamicNameElement { .. } => result.push(execute_literal_element(
            inputs,
            instruction,
            execution,
            scope,
            control,
        )?),
        Instruction::Text { .. } | Instruction::CopyOfStaticAtomicText { .. } => {
            execute_text_instruction(inputs, instruction, result, control)?;
        }
        Instruction::ProcessingInstructionNode { .. }
        | Instruction::Xslt10ProcessingInstructionNode { .. }
        | Instruction::CommentNode { .. }
        | Instruction::Xslt10CommentNode { .. }
        | Instruction::Attribute { .. } => result.push(execute_node_constructor(
            inputs,
            instruction,
            execution,
            scope,
            control,
        )?),
        Instruction::ValueOf { .. } => {
            execute_value_of_instruction(inputs, instruction, execution, scope, result, control)?;
        }
        Instruction::Xslt10Message {
            terminate,
            body,
            location,
        } => execute_xslt10_message(
            inputs, body, *terminate, location, execution, scope, control,
        )?,
        Instruction::Xslt10DeferredFailure {
            code,
            detail,
            location,
        } => return Err(execute_deferred_failure(inputs, code, detail, location)),
        Instruction::SequenceNodes { .. } | Instruction::SequenceItems { .. } => result.extend(
            execute_sequence_instruction(inputs, instruction, execution, scope, control)?,
        ),
        Instruction::Variable { .. }
        | Instruction::StaticAtomicVariable { .. }
        | Instruction::VariableAlias { .. }
        | Instruction::ContextPositionVariable { .. }
        | Instruction::ContextNodeNameVariable { .. }
        | Instruction::ContextCountPathVariable { .. }
        | Instruction::Xslt10BinaryNumericVariable { .. }
        | Instruction::Xslt10ConcatVariable { .. }
        | Instruction::Xslt10GeneratedUnionIdentityVariable { .. }
        | Instruction::Xslt10KeyVariable { .. }
        | Instruction::Xslt10LiteralDocumentVariable { .. }
        | Instruction::SourceNodeVariable { .. }
        | Instruction::Xslt10SourceNodesAttributeEqualsCurrentName { .. }
        | Instruction::SourceVariablePathVariable { .. }
        | Instruction::SourceNodeUnionVariable { .. }
        | Instruction::IntegerRangeVariable { .. }
        | Instruction::TemporaryTreeVariable { .. }
        | Instruction::Xslt10TextTreeVariable { .. }
        | Instruction::Xslt10ValueOfTreeVariable { .. }
        | Instruction::Xslt10ForEachTextTreeVariable { .. }
        | Instruction::SequenceTreeVariable { .. } => {
            execute_binding(inputs, instruction, execution, scope, control)?;
        }
        Instruction::ApplyTemplates { .. } => result.extend(execute_apply_instruction(
            inputs,
            instruction,
            execution,
            scope,
            control,
        )?),
        Instruction::Number { .. }
        | Instruction::ForEachVariable { .. }
        | Instruction::ForEachStaticIntegerRange { .. }
        | Instruction::ForEachNodes { .. }
        | Instruction::NextMatch { .. }
        | Instruction::ApplyImports { .. }
        | Instruction::If { .. }
        | Instruction::Choose { .. }
        | Instruction::CallTemplate { .. }
        | Instruction::CopyOfCurrent { .. }
        | Instruction::CopyOfChildElements { .. }
        | Instruction::CopyOfAncestorOrSelfElements { .. }
        | Instruction::CopyOfLocationPath { .. }
        | Instruction::CopyOfDocument { .. }
        | Instruction::CopyOfVariableDocument { .. }
        | Instruction::CopyOfNestedDocuments { .. }
        | Instruction::CopyOfSourceDocuments { .. }
        | Instruction::CopyOfXslt10KeyLookup { .. }
        | Instruction::CopyOfPathUnion { .. }
        | Instruction::CopyOfXslt10MixedUnion { .. }
        | Instruction::CopyOfVariable { .. }
        | Instruction::CopyOfAtomicValue { .. }
        | Instruction::Copy { .. } => result.extend(execute_result_instruction(
            inputs,
            instruction,
            execution,
            scope,
            control,
        )?),
    }
    Ok(())
}

fn execute_text_instruction(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (value, disable_output_escaping) = match instruction {
        Instruction::Text {
            value,
            disable_output_escaping,
            ..
        } => (value, *disable_output_escaping),
        Instruction::CopyOfStaticAtomicText { value, .. } => (value, false),
        _ => unreachable!("text executor receives one text instruction"),
    };
    if disable_output_escaping {
        append_disable_output_escaping_text(result, value, inputs.request_id, control)
    } else {
        append_text(result, value, inputs.request_id, control)
    }
}

fn execute_value_of_instruction(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    execution: SequenceContext<'_>,
    scope: &RuntimeVariables,
    result: &mut Vec<ResultNode>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let Instruction::ValueOf {
        select,
        separator,
        disable_output_escaping,
        ..
    } = instruction
    else {
        unreachable!("value-of executor receives one value-of instruction")
    };
    if !disable_output_escaping {
        return execute_value_of(
            inputs,
            select,
            separator,
            execution,
            scope,
            result,
            control,
            #[cfg(test)]
            Some(match instruction {
                Instruction::ValueOf { location, .. } => location,
                _ => unreachable!(),
            }),
        );
    }
    let mut value = Vec::new();
    execute_value_of(
        inputs,
        select,
        separator,
        execution,
        scope,
        &mut value,
        control,
        #[cfg(test)]
        Some(match instruction {
            Instruction::ValueOf { location, .. } => location,
            _ => unreachable!(),
        }),
    )?;
    for node in value {
        match node {
            ResultNode::Text(value) => {
                append_disable_output_escaping_text(result, &value, inputs.request_id, control)?;
            }
            _ => unreachable!("the typed xsl:value-of evaluator emits only text"),
        }
    }
    Ok(())
}

fn execute_deferred_failure(
    inputs: &SequenceInputs<'_>,
    code: &'static str,
    detail: &str,
    location: &SourceLocation,
) -> ExecutionFailure {
    failure_at(
        code,
        FailureCategory::Invalid,
        Some(inputs.request_id),
        location.clone(),
        detail.to_owned(),
    )
}

fn execute_sequence_instruction(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    execution: SequenceContext<'_>,
    scope: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    match instruction {
        Instruction::SequenceNodes { select, .. } => {
            execute_sequence_nodes(inputs, select, execution.node, control)
        }
        Instruction::SequenceItems { select, .. } => {
            execute_sequence_items(inputs, select, execution.node, scope, control)
        }
        _ => unreachable!("only sequence instructions are delegated here"),
    }
}

fn execute_xslt10_message(
    inputs: &SequenceInputs<'_>,
    body: &[Instruction],
    terminate: bool,
    location: &SourceLocation,
    execution: SequenceContext<'_>,
    scope: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let nodes = execute_sequence(inputs, body, execution, scope, control)?;
    let content = message_string_value(&nodes);
    control.record_message(content.clone());
    if terminate {
        return Err(failure_at(
            "XTMM9000",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            format!("xsl:message requested termination: {content}"),
        ));
    }
    Ok(())
}

fn message_string_value(nodes: &[ResultNode]) -> String {
    fn append(node: &ResultNode, value: &mut String) {
        match node {
            ResultNode::Element { children, .. } => {
                for child in children {
                    append(child, value);
                }
            }
            ResultNode::Text(text) | ResultNode::Xslt10DisableOutputEscapingText(text) => {
                value.push_str(text);
            }
            ResultNode::PendingNamespace { .. }
            | ResultNode::PendingAttribute(_)
            | ResultNode::Xslt10RecoverableAttribute(_)
            | ResultNode::ProcessingInstruction { .. }
            | ResultNode::Comment(_) => {}
        }
    }

    let mut value = String::new();
    for node in nodes {
        append(node, &mut value);
    }
    value
}

fn execute_node_constructor(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    execution: SequenceContext<'_>,
    scope: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<ResultNode, ExecutionFailure> {
    match instruction {
        Instruction::ProcessingInstructionNode { target, value, .. } => {
            construct_processing_instruction(target, value, inputs.request_id, control)
        }
        Instruction::Xslt10ProcessingInstructionNode {
            target,
            body,
            location,
        } => execute_xslt10_processing_instruction(
            inputs, target, body, location, execution, scope, control,
        ),
        Instruction::CommentNode { value, .. } => {
            construct_comment(value, inputs.request_id, control)
        }
        Instruction::Xslt10CommentNode { body, .. } => {
            let value =
                execute_xslt10_text_constructor_value(inputs, body, execution, scope, control)?;
            let value = recover_xslt10_comment_content(&value);
            construct_comment(&value, inputs.request_id, control)
        }
        Instruction::Attribute {
            attribute,
            recover_unattached,
            ..
        } => execute_attribute_instruction(
            inputs,
            attribute,
            *recover_unattached,
            execution,
            scope,
            control,
        ),
        _ => unreachable!("only node constructors are delegated here"),
    }
}

fn execute_xslt10_processing_instruction(
    inputs: &SequenceInputs<'_>,
    target: &crate::xslt::golden_semantics_experiment::LiteralAttributeValue,
    body: &[Instruction],
    location: &SourceLocation,
    execution: SequenceContext<'_>,
    scope: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<ResultNode, ExecutionFailure> {
    let context_string = (target
        == &crate::xslt::golden_semantics_experiment::LiteralAttributeValue::ContextStringValue)
        .then(|| execution_context_string_value(inputs, execution, control))
        .transpose()?
        .flatten();
    let target = materialize_literal_attribute_value(
        inputs,
        target,
        location,
        scope,
        LiteralAttributeFocus {
            position: execution.focus_position,
            size: execution.focus_size,
            name: execution_context_name(inputs, execution),
            value: context_string
                .as_deref()
                .or_else(|| execution_context_value(inputs, execution)),
            source: execution_source_focus(inputs, execution),
        },
        inputs.request_id,
        control,
    )?;
    if !is_ascii_ncname(&target) || target.eq_ignore_ascii_case("xml") {
        return Err(failure_at(
            "XTDE0890",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            "the processing-instruction target must evaluate to an NCName other than XML",
        ));
    }
    let value = execute_xslt10_text_constructor_value(inputs, body, execution, scope, control)?;
    let value = value.replace("?>", "? >");
    construct_processing_instruction(&target, &value, inputs.request_id, control)
}

fn is_ascii_ncname(value: &str) -> bool {
    let mut characters = value.chars();
    matches!(characters.next(), Some(first) if first == '_' || first.is_ascii_alphabetic())
        && characters.all(|character| {
            character == '_'
                || character == '-'
                || character == '.'
                || character.is_ascii_alphanumeric()
        })
}

fn execute_xslt10_text_constructor_value(
    inputs: &SequenceInputs<'_>,
    body: &[Instruction],
    execution: SequenceContext<'_>,
    scope: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let nodes = execute_sequence(inputs, body, execution, scope, control)?;
    Ok(nodes
        .into_iter()
        .filter_map(|node| match node {
            ResultNode::Text(text) | ResultNode::Xslt10DisableOutputEscapingText(text) => {
                Some(text)
            }
            _ => None,
        })
        .collect())
}

fn recover_xslt10_comment_content(value: &str) -> String {
    let characters = value.chars().collect::<Vec<_>>();
    let mut recovered = String::with_capacity(value.len() + 1);
    for (index, character) in characters.iter().copied().enumerate() {
        recovered.push(character);
        if character == '-'
            && (characters.get(index + 1) == Some(&'-') || index + 1 == characters.len())
        {
            recovered.push(' ');
        }
    }
    recovered
}

fn execute_attribute_instruction(
    inputs: &SequenceInputs<'_>,
    attribute: &ComputedAttribute,
    recover_unattached: bool,
    execution: SequenceContext<'_>,
    scope: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<ResultNode, ExecutionFailure> {
    let context_string =
        result_tree::computed_attributes_require_context_string(std::slice::from_ref(attribute))
            .then(|| attribute_context_string_value(inputs, execution, control))
            .transpose()?
            .flatten();
    let mut materialized = materialize_computed_attributes(
        inputs,
        std::slice::from_ref(attribute),
        scope,
        execution,
        LiteralAttributeFocus {
            position: execution.focus_position,
            size: execution.focus_size,
            name: execution_context_name(inputs, execution),
            value: context_string
                .as_deref()
                .or_else(|| execution_context_value(inputs, execution)),
            source: execution_source_focus(inputs, execution),
        },
        inputs.request_id,
        control,
    )?;
    Ok(result_tree::pending_attribute(
        materialized
            .pop()
            .expect("one compiled attribute materializes one result attribute"),
        recover_unattached,
    ))
}

fn execute_result_instruction<'a>(
    inputs: &SequenceInputs<'a>,
    instruction: &Instruction,
    execution: SequenceContext<'a>,
    scope: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    match instruction {
        Instruction::Number { .. } => {
            let mut result = Vec::new();
            execute_number_instruction(
                inputs,
                instruction,
                execution,
                scope,
                &mut result,
                control,
            )?;
            Ok(result)
        }
        Instruction::ForEachVariable { .. }
        | Instruction::ForEachStaticIntegerRange { .. }
        | Instruction::ForEachNodes { .. } => {
            for_each::execute(inputs, instruction, execution, scope, control)
        }
        Instruction::NextMatch { .. } | Instruction::ApplyImports { .. } => {
            execute_continuation_instruction(inputs, instruction, execution, scope, control)
        }
        Instruction::If { test, body, .. } => execute_if(
            inputs,
            test,
            body,
            execution,
            scope,
            control,
            #[cfg(test)]
            Some(match instruction {
                Instruction::If { location, .. } => location,
                _ => unreachable!(),
            }),
        ),
        Instruction::Choose {
            branches,
            otherwise,
            ..
        } => execute_choose(inputs, branches, otherwise, execution, scope, control),
        Instruction::CallTemplate { .. } => {
            execute_call(inputs, instruction, execution, scope, control)
        }
        Instruction::CopyOfCurrent { .. }
        | Instruction::CopyOfChildElements { .. }
        | Instruction::CopyOfAncestorOrSelfElements { .. }
        | Instruction::CopyOfLocationPath { .. }
        | Instruction::CopyOfDocument { .. }
        | Instruction::CopyOfVariableDocument { .. }
        | Instruction::CopyOfNestedDocuments { .. }
        | Instruction::CopyOfSourceDocuments { .. }
        | Instruction::CopyOfXslt10KeyLookup { .. }
        | Instruction::CopyOfPathUnion { .. }
        | Instruction::CopyOfXslt10MixedUnion { .. }
        | Instruction::CopyOfVariable { .. } => {
            execute_copy_of_instruction(inputs, instruction, execution, scope, control)
        }
        Instruction::CopyOfAtomicValue { select, .. } => {
            let value = value_evaluator::evaluate_binary_numeric_value(
                inputs,
                execution.node,
                execution.sequence_focus(),
                select,
                scope,
                control,
            )?;
            let mut result = Vec::new();
            append_text(&mut result, &value, inputs.request_id, control)?;
            Ok(result)
        }
        Instruction::Copy { .. } => execute_copy(inputs, instruction, execution, scope, control),
        _ => unreachable!("result dispatch receives only result-producing instructions"),
    }
}

fn execute_copy_of_instruction<'a>(
    inputs: &SequenceInputs<'a>,
    instruction: &Instruction,
    execution: SequenceContext<'a>,
    scope: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    match instruction {
        Instruction::CopyOfCurrent {
            recover_unattached_attributes,
            ..
        } => execute_copy_of_current(
            inputs,
            execution.node,
            *recover_unattached_attributes,
            control,
        ),
        Instruction::CopyOfChildElements {
            recover_unattached_attributes,
            ..
        } => execute_copy_of_child_elements(
            inputs,
            execution.node,
            *recover_unattached_attributes,
            control,
        ),
        Instruction::CopyOfAncestorOrSelfElements {
            recover_unattached_attributes,
            location,
        } => execute_copy_of_ancestor_or_self(
            inputs,
            execution.node,
            location,
            *recover_unattached_attributes,
            control,
        ),
        Instruction::CopyOfLocationPath {
            select,
            recover_unattached_attributes,
            ..
        } => execute_copy_of_location_path(
            inputs,
            execution.node,
            select,
            *recover_unattached_attributes,
            control,
        ),
        Instruction::CopyOfDocument { .. } | Instruction::CopyOfVariableDocument { .. } => {
            execute_copy_of_document_instruction(
                inputs,
                instruction,
                execution.node,
                scope,
                control,
            )
        }
        Instruction::CopyOfNestedDocuments { .. } => {
            execute_copy_of_nested_documents(inputs, instruction, execution.node, control)
        }
        Instruction::CopyOfSourceDocuments {
            references,
            base,
            path,
            recover_unattached_attributes,
            ..
        } => execute_copy_of_source_documents(
            inputs,
            execution,
            references,
            base.as_ref(),
            path.as_ref(),
            *recover_unattached_attributes,
            control,
        ),
        Instruction::CopyOfXslt10KeyLookup {
            select,
            recover_unattached_attributes,
            ..
        } => execute_copy_of_xslt10_key_lookup(
            inputs,
            execution.node,
            select,
            scope,
            *recover_unattached_attributes,
            control,
        ),
        Instruction::CopyOfPathUnion {
            alternatives,
            recover_unattached_attributes,
            ..
        } => execute_copy_of_path_union(
            inputs,
            execution.node,
            alternatives,
            *recover_unattached_attributes,
            control,
        ),
        Instruction::CopyOfXslt10MixedUnion { .. } => {
            copied_source_union::execute(inputs, instruction, execution.node, scope, control)
        }
        Instruction::CopyOfVariable { .. } => {
            execute_copy_of_variable_instruction(inputs, instruction, scope, control)
        }
        _ => unreachable!("copy-of dispatch receives only copy-of instructions"),
    }
}

fn execute_copy_of_nested_documents(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let Instruction::CopyOfNestedDocuments {
        references,
        path,
        recover_unattached_attributes,
        ..
    } = instruction
    else {
        unreachable!("nested document dispatch requires a nested document instruction");
    };
    dynamic_document::copy_nested_documents(
        inputs,
        context,
        references,
        path.as_ref(),
        *recover_unattached_attributes,
        control,
    )
}

fn execute_copy_of_document_instruction(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    context: Option<NodeId>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    if let Instruction::CopyOfDocument {
        select,
        base,
        path,
        recover_unattached_attributes,
        ..
    } = instruction
    {
        return dynamic_document::copy_document(
            inputs,
            context,
            select,
            base.as_ref(),
            path.as_ref(),
            *recover_unattached_attributes,
            control,
        );
    }
    execute_copy_of_variable_document(inputs, instruction, context, variables, control)
}

fn execute_copy_of_variable_document(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    context: Option<NodeId>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let Instruction::CopyOfVariableDocument {
        variable,
        static_base,
        base,
        path,
        recover_unattached_attributes,
        location,
    } = instruction
    else {
        unreachable!("variable document dispatch requires a variable document instruction");
    };
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let value = variables.atomics.get(variable).ok_or_else(|| {
        failure_at(
            "FXXP1003",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            location.clone(),
            format!("document() variable argument is not a supported scalar: ${variable}"),
        )
    })?;
    dynamic_document::copy_document(
        inputs,
        context,
        &crate::xslt::golden_semantics_experiment::DocumentRootReference {
            base: static_base.to_owned(),
            reference: value.lexical().to_owned(),
            descendant_name: None,
        },
        base.as_ref(),
        path.as_ref(),
        *recover_unattached_attributes,
        control,
    )
}

fn execute_copy_of_variable_instruction(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    scope: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let Instruction::CopyOfVariable {
        variable,
        recover_unattached_attributes,
        location,
    } = instruction
    else {
        unreachable!("variable copy dispatch requires a variable instruction");
    };
    execute_copy_of_variable(
        inputs,
        variable,
        location,
        scope,
        *recover_unattached_attributes,
        control,
    )
}

fn execute_copy_of_source_documents(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    references: &LocationPath,
    base: Option<&crate::xslt::golden_semantics_experiment::DocumentBaseReference>,
    path: Option<&LocationPath>,
    recover_unattached_attributes: bool,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    dynamic_document::copy_source_documents(
        inputs,
        execution.node,
        references,
        base,
        path,
        recover_unattached_attributes,
        control,
    )
}

fn execute_copy_of_xslt10_key_lookup(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    select: &crate::xslt::golden_semantics_experiment::Xslt10KeyLookup,
    variables: &RuntimeVariables,
    recover_unattached_attributes: bool,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let source = inputs.source.expect("key lookup requires a source");
    let selected = key_lookup::select(inputs, select, context, variables, control)?;
    let mut copied = Vec::new();
    for node in selected {
        copied.extend(copy_source_node(
            source,
            inputs.request_id,
            node,
            recover_unattached_attributes,
            control,
        )?);
    }
    Ok(copied)
}

fn execute_copy_of_path_union(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    alternatives: &[crate::xpath::path_experiment::LocationPath],
    recover_unattached_attributes: bool,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_source_path_union(inputs, source, context, alternatives, control)?;

    let mut copied = Vec::new();
    for node in selected {
        copied.extend(copy_source_node(
            source,
            inputs.request_id,
            node,
            recover_unattached_attributes,
            control,
        )?);
    }
    Ok(copied)
}

fn evaluate_source_path_union(
    inputs: &SequenceInputs<'_>,
    source: &Document,
    context: NodeId,
    alternatives: &[crate::xpath::path_experiment::LocationPath],
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    evaluate_location_path_union_controlled(source, context, alternatives, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))
}

fn execute_copy_of_variable(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    location: &crate::xdm::owned_tree_experiment::SourceLocation,
    variables: &RuntimeVariables,
    recover_unattached_attributes: bool,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;

    let mut copied = Vec::new();
    if let Some(value) = variables.atomics.get(variable) {
        append_text(&mut copied, value.lexical(), inputs.request_id, control)?;
        return Ok(copied);
    }
    if let Some(values) = variables.atomic_sequences.get(variable) {
        for (index, value) in values.iter().enumerate() {
            if index != 0 {
                append_text(&mut copied, " ", inputs.request_id, control)?;
            }
            append_text(&mut copied, value.lexical(), inputs.request_id, control)?;
        }
        return Ok(copied);
    }
    if let Some(nodes) = variables.source_nodes_in_context(inputs, variable)? {
        let source = inputs.source.ok_or_else(|| {
            failure(
                "XPDY0002",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("source-node variable ${variable} requires a source document"),
            )
        })?;
        for node in nodes.iter().copied() {
            copied.extend(copy_source_node(
                source,
                inputs.request_id,
                node,
                recover_unattached_attributes,
                control,
            )?);
        }
        return Ok(copied);
    }
    if let Some(tree) = variables.temporary_tree(inputs.globals, variable) {
        return temporary_tree_executor::copy_temporary_tree(inputs, tree, control);
    }
    if let Some(document) = variables.literal_document(inputs.globals, variable) {
        return dynamic_document::copy_prepared_variable_document(
            inputs,
            document,
            recover_unattached_attributes,
            control,
        );
    }
    if variables.allows_global_fallback(variable)
        && inputs.globals.empty_sequences.contains(variable)
    {
        return Ok(copied);
    }
    #[cfg(test)]
    if variables.allows_global_fallback(variable)
        && let Some(reader) = &inputs.globals.demand_temporary_reference
        && let Some(tree) = reader.read(variable, location, control)?
    {
        return temporary_tree_executor::copy_temporary_tree(inputs, &tree, control);
    }
    Err(failure_at(
        "FXRT0002",
        FailureCategory::Invalid,
        Some(inputs.request_id),
        location.clone(),
        format!("unbound variable: ${variable}"),
    ))
}

fn execute_copy_of_location_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    select: &crate::xpath::path_experiment::LocationPath,
    recover_unattached_attributes: bool,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let selected = evaluate_location_path_controlled(source, context, select, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let mut copied = Vec::new();
    for node in selected {
        copied.extend(copy_source_node(
            source,
            inputs.request_id,
            node,
            recover_unattached_attributes,
            control,
        )?);
    }
    Ok(copied)
}

fn execute_copy_of_current(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    recover_unattached_attributes: bool,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let (source, node) = required_source_context(inputs, context)?;
    copy_source_node(
        source,
        inputs.request_id,
        node,
        recover_unattached_attributes,
        control,
    )
}

fn execute_copy_of_ancestor_or_self(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    location: &crate::xdm::owned_tree_experiment::SourceLocation,
    recover_unattached_attributes: bool,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let Some(source) = inputs.source else {
        return Err(failure_at(
            "XPDY0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            "ancestor-or-self::* requires a context item",
        ));
    };
    let Some(context) = context else {
        return Err(failure_at(
            "XPDY0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            "ancestor-or-self::* requires a context item",
        ));
    };
    let mut result = Vec::new();
    let mut current = Some(context);
    while let Some(node) = current {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if source.kind(node) == NodeKind::Element {
            result.extend(copy_source_node(
                source,
                inputs.request_id,
                node,
                recover_unattached_attributes,
                control,
            )?);
        }
        current = source.parent(node);
    }
    Ok(result)
}

fn execute_copy_of_child_elements(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    recover_unattached_attributes: bool,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let (source, node) = required_source_context(inputs, context)?;
    let mut copied = Vec::new();
    for child in source.children(node).iter().copied() {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if source.kind(child) == NodeKind::Element {
            copied.extend(copy_source_node(
                source,
                inputs.request_id,
                child,
                recover_unattached_attributes,
                control,
            )?);
        }
    }
    Ok(copied)
}

fn execute_continuation_instruction(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let (outcome, location) = match instruction {
        Instruction::NextMatch {
            arguments,
            location,
        } => (
            execute_next_match(inputs, arguments, execution, variables, control),
            location,
        ),
        Instruction::ApplyImports {
            arguments,
            location,
        } => (
            execute_apply_imports(inputs, arguments, execution, variables, control),
            location,
        ),
        _ => unreachable!("continuation dispatch receives only continuation instructions"),
    };
    outcome.map_err(|mut failure| {
        if failure.location.is_none() {
            failure.location = Some(location.clone());
        }
        failure
    })
}

fn execute_binding(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    execution: SequenceContext<'_>,
    scope: &mut RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    match instruction {
        Instruction::Variable { name, select, .. } => {
            let value = execute_variable_binding(inputs, name, select, execution.node, control)?;
            scope.bind_atomic(name.clone(), value);
        }
        Instruction::StaticAtomicVariable { name, value, .. } => {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            scope.bind_atomic(name.clone(), value.clone());
        }
        Instruction::VariableAlias {
            name,
            source,
            location,
        } => {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            if !scope.bind_alias(name.clone(), source, inputs.globals) {
                return Err(failure_at(
                    "FXRT0002",
                    FailureCategory::Invalid,
                    Some(inputs.request_id),
                    location.clone(),
                    format!("unbound local variable alias: ${source}"),
                ));
            }
        }
        Instruction::ContextPositionVariable { name, offset, .. } => {
            bind_context_position(inputs, execution, name, *offset, scope, control)?;
        }
        Instruction::ContextNodeNameVariable { name, location } => {
            bind_context_node_name(inputs, execution, name, location, scope, control)?;
        }
        Instruction::ContextCountPathVariable { name, select, .. } => {
            bind_context_count_path(inputs, execution, name, select, scope, control)?;
        }
        Instruction::Xslt10BinaryNumericVariable { name, select, .. } => {
            bind_binary_numeric_variable(inputs, execution, name, select, scope, control)?;
        }
        Instruction::Xslt10GeneratedUnionIdentityVariable { name, select, .. } => {
            bind_union_identity(inputs, execution, name, select, scope, control)?;
        }
        Instruction::Xslt10ConcatVariable { name, select, .. } => {
            bind_xslt10_concat_variable(inputs, execution, name, select, scope, control)?;
        }
        Instruction::Xslt10KeyVariable { name, select, .. } => {
            let selected = key_lookup::select(inputs, select, execution.node, scope, control)?;
            scope.bind_source_nodes(name.clone(), selected);
        }
        instruction @ Instruction::Xslt10LiteralDocumentVariable { .. } => {
            bind_literal_document_variable(inputs, instruction, scope, control)?;
        }
        Instruction::SourceNodeVariable { name, select, .. } => {
            bind_source_node_variable(inputs, execution, name, select, scope, control)?;
        }
        instruction @ Instruction::Xslt10SourceNodesAttributeEqualsCurrentName { .. } => {
            bind_xslt10_source_nodes_attribute_equals_current_name(
                inputs,
                execution,
                instruction,
                scope,
                control,
            )?;
        }
        instruction @ Instruction::SourceVariablePathVariable { .. } => {
            bound_variable_path::bind(inputs, instruction, scope, control)?;
        }
        instruction @ Instruction::SourceNodeUnionVariable { .. } => {
            bind_source_node_union(inputs, instruction, scope, control)?;
        }
        Instruction::IntegerRangeVariable {
            name, start, end, ..
        } => {
            let values = materialize_integer_range(*start, *end, inputs.request_id, control)?;
            scope.bind_atomic_sequence(name.clone(), values);
        }
        Instruction::TemporaryTreeVariable { name, elements, .. } => {
            let tree = materialize_temporary_tree(elements, inputs.request_id, control)?;
            scope.bind_temporary_tree(name.clone(), tree);
        }
        Instruction::Xslt10TextTreeVariable { name, value, .. } => {
            bind_xslt10_text_tree(scope, name, value, inputs.request_id, control)?;
        }
        Instruction::Xslt10ValueOfTreeVariable { name, select, .. } => {
            bind_xslt10_value_of_tree(inputs, execution, scope, name, select, control)?;
        }
        Instruction::Xslt10ForEachTextTreeVariable { name, select, .. } => {
            bind_xslt10_for_each_text_tree(inputs, scope, name, select, execution.node, control)?;
        }
        Instruction::SequenceTreeVariable { name, body, .. } => {
            let nodes = execute_sequence(inputs, body, execution, scope, control)?;
            let tree = materialize_result_nodes(&nodes, inputs.request_id, control)?;
            scope.bind_temporary_tree(name.clone(), tree);
        }
        _ => unreachable!("execute_binding receives a variable instruction"),
    }
    Ok(())
}

fn bind_literal_document_variable(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    scope: &mut RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let Instruction::Xslt10LiteralDocumentVariable {
        name, select, path, ..
    } = instruction
    else {
        unreachable!("literal document binder receives a literal document binding")
    };
    let document = dynamic_document::prepare_document(inputs, select, control)?;
    if let Some(path) = path {
        let (owner, nodes) =
            bound_variable_path::select_document_path(inputs, &document.document, path, control)?;
        scope.bind_retained_source_nodes(name.to_owned(), owner, nodes);
        return Ok(());
    }
    scope.bind_literal_document(name.to_owned(), document);
    Ok(())
}

fn bind_union_identity(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    name: &str,
    select: &crate::xslt::golden_semantics_experiment::Xslt10GeneratedUnionPosition,
    scope: &mut RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = value_evaluator::xslt10_generated_union_identity(
        inputs,
        execution.node,
        select,
        scope,
        control,
    )?;
    scope.bind_atomic(name.to_owned(), AtomicValue::string(value));
    Ok(())
}

fn bind_xslt10_concat_variable(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    name: &str,
    select: &crate::xslt::golden_semantics_experiment::Xslt10ConcatExpression,
    scope: &mut RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value =
        value_evaluator::xslt10_concat_value(inputs, execution.node, select, scope, control)?;
    scope.bind_atomic(name.to_owned(), AtomicValue::string(value));
    Ok(())
}

fn bind_source_node_union(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    scope: &mut RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let Instruction::SourceNodeUnionVariable { name, sources, .. } = instruction else {
        unreachable!("source-node union binder receives one union binding")
    };
    let source = inputs.source.ok_or_else(|| {
        failure(
            "XPDY0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            "source-node union variable requires a source document",
        )
    })?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let mut nodes = Vec::new();
    for source_name in sources {
        let selected = scope
            .source_nodes_in_context(inputs, source_name)?
            .ok_or_else(|| {
                failure(
                    "XPTY0004",
                    FailureCategory::Invalid,
                    Some(inputs.request_id),
                    format!("node-set union requires a source-node sequence: ${source_name}"),
                )
            })?;
        nodes.extend(selected.iter().copied());
    }
    nodes.sort_unstable_by_key(|node| source.document_order(*node));
    nodes.dedup();
    scope.bind_source_nodes(name.clone(), nodes);
    Ok(())
}

fn bind_source_node_variable(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    name: &str,
    select: &crate::xpath::path_experiment::LocationPath,
    scope: &mut RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, execution.node)?;
    let nodes = evaluate_location_path_controlled(source, context, select, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    scope.bind_source_nodes(name.to_owned(), nodes);
    Ok(())
}

fn bind_xslt10_source_nodes_attribute_equals_current_name(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    instruction: &Instruction,
    scope: &mut RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let Instruction::Xslt10SourceNodesAttributeEqualsCurrentName {
        name,
        select,
        attribute,
        ..
    } = instruction
    else {
        unreachable!("current-name lookup binder receives one matching binding")
    };
    let (source, current) = required_source_context(inputs, execution.node)?;
    let candidates = evaluate_location_path_controlled(source, current, select, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let selected = xslt10_current_name::retain_attribute_equal_to_current_name(
        source,
        current,
        candidates,
        attribute,
        inputs.request_id,
        control,
    )?;
    scope.bind_source_nodes(name.to_owned(), selected);
    Ok(())
}

fn bind_binary_numeric_variable(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    name: &str,
    select: &crate::xpath::binary_numeric_experiment::BinaryNumericExpression,
    scope: &mut RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = value_evaluator::evaluate_binary_numeric_value(
        inputs,
        execution.node,
        execution.sequence_focus(),
        select,
        scope,
        control,
    )?;
    scope.bind_atomic(
        name.to_owned(),
        AtomicValue::from_validated_lexical(BuiltinAtomicType::Double, value),
    );
    Ok(())
}

fn bind_context_position(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    name: &str,
    offset: usize,
    scope: &mut RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let position = execution
        .focus_position
        .checked_add(offset)
        .ok_or_else(|| {
            failure(
                "FOAR0002",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                "context position offset exceeds the supported integer range",
            )
        })?;
    let value =
        AtomicValue::from_validated_lexical(BuiltinAtomicType::Integer, position.to_string());
    scope.bind_atomic(name.to_owned(), value);
    Ok(())
}

fn bind_context_node_name(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    name: &str,
    location: &SourceLocation,
    scope: &mut RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let value = execution_context_lexical_name(inputs, execution, location, control)?;
    scope.bind_atomic(name.to_owned(), AtomicValue::string(value));
    Ok(())
}

fn bind_context_count_path(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    name: &str,
    select: &crate::xpath::path_experiment::LocationPath,
    scope: &mut RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, execution.node)?;
    let count = evaluate_location_path_controlled(source, context, select, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?
        .len();
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    scope.bind_atomic(
        name.to_owned(),
        AtomicValue::from_validated_lexical(BuiltinAtomicType::Integer, count.to_string()),
    );
    Ok(())
}

fn bind_xslt10_value_of_tree(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    scope: &mut RuntimeVariables,
    name: &str,
    select: &crate::xslt::golden_semantics_experiment::ValueExpression,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let value = value_evaluator::evaluate_as_temporary_text(
        inputs,
        select,
        execution.node,
        execution.focus_position,
        execution.focus_size,
        scope,
        control,
    )?;
    let tree = runtime_context::materialize_parentless_temporary_node(
        TemporaryNodeKind::Text(value),
        inputs.request_id,
        control,
    )?;
    scope.bind_temporary_tree(name.to_owned(), tree);
    Ok(())
}

fn bind_xslt10_text_tree(
    scope: &mut RuntimeVariables,
    name: &str,
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let tree = runtime_context::materialize_parentless_temporary_node(
        TemporaryNodeKind::Text(value.to_owned()),
        request_id,
        control,
    )?;
    scope.bind_temporary_tree(name.to_owned(), tree);
    Ok(())
}

fn bind_xslt10_for_each_text_tree(
    inputs: &SequenceInputs<'_>,
    scope: &mut RuntimeVariables,
    name: &str,
    select: &crate::xpath::path_experiment::LocationPath,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let tree = runtime_context::materialize_xslt10_for_each_text_tree(
        source,
        context,
        select,
        inputs.request_id,
        control,
    )?;
    scope.bind_temporary_tree(name.to_owned(), tree);
    Ok(())
}

fn execute_call(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let Instruction::CallTemplate {
        name, arguments, ..
    } = instruction
    else {
        unreachable!("execute_call_instruction receives xsl:call-template")
    };
    execute_named_call(inputs, name, arguments, execution, variables, control)
}

fn execute_copy(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let Instruction::Copy {
        attributes,
        body,
        recover_unattached_attributes,
        ..
    } = instruction
    else {
        unreachable!("execute_copy_instruction receives xsl:copy")
    };
    if let Some(namespace) = execution.namespace_focus {
        control
            .charge(WorkDomain::ResultNode, 1)
            .and_then(|()| control.charge(WorkDomain::ResultTextByte, namespace.prefix().len()))
            .and_then(|()| {
                control.charge(WorkDomain::ResultTextByte, namespace.string_value().len())
            })
            .map_err(|error| control_failure(error, inputs.request_id))?;
        return Ok(vec![ResultNode::PendingNamespace {
            binding: crate::xml::quick_xml_experiment::NamespaceBinding {
                prefix: (!namespace.prefix().is_empty()).then(|| namespace.prefix().to_owned()),
                namespace: namespace.string_value().to_owned(),
            },
            location: match instruction {
                Instruction::Copy { location, .. } => location.clone(),
                _ => unreachable!(),
            },
        }]);
    }
    if execution.temporary_focus.is_some() {
        return temporary_tree_executor::execute_temporary_copy(
            inputs,
            attributes,
            body,
            *recover_unattached_attributes,
            execution,
            variables,
            control,
        );
    }
    execute_source_element_copy(
        inputs,
        attributes,
        body,
        *recover_unattached_attributes,
        execution,
        variables,
        control,
    )
}

fn execute_source_element_copy(
    inputs: &SequenceInputs<'_>,
    attributes: &[ComputedAttribute],
    body: &[Instruction],
    recover_unattached_attributes: bool,
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let (source, node) = required_source_context(inputs, execution.node)?;
    match source.kind(node) {
        NodeKind::Document => {
            let context_string =
                result_tree::computed_attributes_require_context_string(attributes)
                    .then(|| source.string_value_controlled(node, control))
                    .transpose()
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
            let mut copied = materialize_computed_attributes(
                inputs,
                attributes,
                variables,
                execution,
                LiteralAttributeFocus {
                    position: execution.focus_position,
                    size: execution.focus_size,
                    name: None,
                    value: context_string.as_deref(),
                    source: Some((source, node)),
                },
                inputs.request_id,
                control,
            )?
            .into_iter()
            .map(|attribute| {
                result_tree::pending_attribute(attribute, recover_unattached_attributes)
            })
            .collect::<Vec<_>>();
            copied.extend(execute_sequence(
                inputs, body, execution, variables, control,
            )?);
            Ok(copied)
        }
        NodeKind::Element => execute_source_element_copy_element(
            inputs, source, node, attributes, body, execution, variables, control,
        ),
        NodeKind::Text => {
            let mut copied = Vec::new();
            append_text(
                &mut copied,
                source.value(node).unwrap_or_default(),
                inputs.request_id,
                control,
            )?;
            Ok(copied)
        }
        NodeKind::ProcessingInstruction => Ok(vec![construct_processing_instruction(
            &source
                .name(node)
                .expect("processing-instruction context has a target")
                .local,
            source.value(node).unwrap_or_default(),
            inputs.request_id,
            control,
        )?]),
        NodeKind::Comment => Ok(vec![construct_comment(
            source.value(node).unwrap_or_default(),
            inputs.request_id,
            control,
        )?]),
        NodeKind::Attribute => Ok(vec![result_tree::pending_attribute(
            copied_attribute(
                source.name(node).expect("source attribute has a name"),
                source.value(node).expect("source attribute has a value"),
                inputs.request_id,
                control,
            )?,
            recover_unattached_attributes,
        )]),
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_source_element_copy_element(
    inputs: &SequenceInputs<'_>,
    source: &Document,
    node: NodeId,
    attributes: &[ComputedAttribute],
    body: &[Instruction],
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let context_string = result_tree::computed_attributes_require_context_string(attributes)
        .then(|| source.string_value_controlled(node, control))
        .transpose()
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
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
            name: source.name(node),
            value: context_string.as_deref(),
            source: Some((source, node)),
        },
        inputs.request_id,
        control,
    )?;
    let mut result_attributes = Vec::with_capacity(materialized_attributes.len());
    for (definition, attribute) in attributes.iter().zip(materialized_attributes) {
        if definition.recover_duplicate {
            result_attributes.retain(|existing: &ResultAttribute| existing.name != attribute.name);
        }
        result_attributes.push(attribute);
    }
    let body = execute_sequence(inputs, body, execution, variables, control)?;
    let mut namespaces: std::sync::Arc<[_]> = source.in_scope_namespaces(node).into();
    let children = result_tree::assemble_element_content(
        source.name(node).expect("element has a name"),
        &mut namespaces,
        &mut result_attributes,
        body,
        inputs.request_id,
        control,
    )?;
    let namespaces =
        result_tree::retain_dynamic_attribute_namespace_bindings(namespaces, &result_attributes);
    Ok(vec![ResultNode::Element {
        name: source
            .name(node)
            .expect("element context has a name")
            .clone(),
        namespaces,
        attributes: result_attributes,
        children,
    }])
}

fn execute_literal_element(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<ResultNode, ExecutionFailure> {
    let ElementExecutionParts {
        name,
        namespaces,
        attributes,
        computed_attributes,
        body,
    } = prepare_element_execution(inputs, instruction, execution, variables, control)?;
    control
        .charge(WorkDomain::ResultNode, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let context_string = (literal_attributes_require_context_string(attributes)
        || result_tree::computed_attributes_require_context_string(computed_attributes))
    .then(|| attribute_context_string_value(inputs, execution, control))
    .transpose()?
    .flatten();
    let mut attributes = materialize_literal_attributes(
        inputs,
        attributes,
        variables,
        execution,
        LiteralAttributeFocus {
            position: execution.focus_position,
            size: execution.focus_size,
            name: execution_context_name(inputs, execution),
            value: context_string.as_deref(),
            source: execution_source_focus(inputs, execution),
        },
        inputs.request_id,
        control,
    )?;
    let materialized_computed_attributes = materialize_computed_attributes(
        inputs,
        computed_attributes,
        variables,
        execution,
        LiteralAttributeFocus {
            position: execution.focus_position,
            size: execution.focus_size,
            name: execution_context_name(inputs, execution),
            value: context_string.as_deref(),
            source: execution_source_focus(inputs, execution),
        },
        inputs.request_id,
        control,
    )?;
    for (definition, attribute) in computed_attributes
        .iter()
        .zip(materialized_computed_attributes)
    {
        if definition.recover_duplicate {
            attributes.retain(|existing| existing.name != attribute.name);
        }
        attributes.push(attribute);
    }
    let body = execute_sequence(inputs, body, execution, variables, control)?;
    let mut namespaces = namespaces;
    let children = result_tree::assemble_element_content(
        &name,
        &mut namespaces,
        &mut attributes,
        body,
        inputs.request_id,
        control,
    )?;
    let result_namespaces =
        result_tree::retain_dynamic_attribute_namespace_bindings(namespaces, &attributes);
    #[cfg(test)]
    let result_namespaces = if control.complete_result_namespace_clones() {
        Arc::from(result_namespaces.as_ref())
    } else {
        result_namespaces
    };
    Ok(ResultNode::Element {
        name,
        namespaces: result_namespaces,
        attributes,
        children,
    })
}

struct ElementExecutionParts<'a> {
    name: ExpandedName,
    namespaces: Arc<[NamespaceBinding]>,
    attributes: &'a [LiteralAttribute],
    computed_attributes: &'a [ComputedAttribute],
    body: &'a [Instruction],
}

fn prepare_element_execution<'a>(
    inputs: &SequenceInputs<'_>,
    instruction: &'a Instruction,
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<ElementExecutionParts<'a>, ExecutionFailure> {
    match instruction {
        Instruction::LiteralElement {
            name,
            namespaces,
            attributes,
            computed_attributes,
            body,
            ..
        } => Ok(ElementExecutionParts {
            name: name.clone(),
            namespaces: Arc::clone(namespaces),
            attributes,
            computed_attributes,
            body,
        }),
        Instruction::ContextNameElement {
            xslt10_compatibility,
            namespace_override,
            static_namespaces,
            computed_attributes,
            body,
            location,
            ..
        } => {
            let namespace_override = resolve_dynamic_element_namespace(
                inputs,
                execution,
                namespace_override.as_ref(),
                control,
            )?;
            let (name, namespaces) = resolve_context_element_name(
                inputs,
                execution,
                namespace_override.as_deref(),
                static_namespaces,
                *xslt10_compatibility,
                location,
                control,
            )?;
            Ok(ElementExecutionParts {
                name,
                namespaces,
                attributes: &[],
                computed_attributes,
                body,
            })
        }
        Instruction::DynamicNameElement {
            xslt10_compatibility,
            name,
            namespace_override,
            static_namespaces,
            computed_attributes,
            body,
            location,
            ..
        } => {
            let (name, namespaces) = resolve_dynamic_element_name(
                inputs,
                execution,
                DynamicElementNameRequest {
                    xslt10_compatibility: *xslt10_compatibility,
                    name,
                    variables,
                    namespace_override: namespace_override.as_ref(),
                    static_namespaces,
                    location,
                },
                control,
            )?;
            Ok(ElementExecutionParts {
                name,
                namespaces,
                attributes: &[],
                computed_attributes,
                body,
            })
        }
        _ => unreachable!("execute_literal_element receives an element instruction"),
    }
}

fn resolve_context_element_name(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    namespace_override: Option<&str>,
    static_namespaces: &[crate::xml::quick_xml_experiment::NamespaceBinding],
    xslt10_compatibility: bool,
    location: &crate::xdm::owned_tree_experiment::SourceLocation,
    control: &mut InvocationControl,
) -> Result<
    (
        crate::xml::quick_xml_experiment::ExpandedName,
        Arc<[crate::xml::quick_xml_experiment::NamespaceBinding]>,
    ),
    ExecutionFailure,
> {
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if let Some(namespace) = execution.namespace_focus {
        return dynamic_element_name::resolve_lexical_element_name(
            namespace.prefix(),
            namespace_override,
            static_namespaces,
            xslt10_compatibility,
            location,
            inputs.request_id,
        );
    }
    let context_name = execution_context_name(inputs, execution).ok_or_else(|| {
        failure_at(
            "XTDE0820",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            "xsl:element name AVT evaluated to an empty lexical QName",
        )
    })?;
    let prefix = execution_context_prefix(inputs, execution);
    if xslt10_compatibility && namespace_override.is_some() {
        let lexical = prefix.map_or_else(
            || context_name.local.clone(),
            |prefix| format!("{prefix}:{}", context_name.local),
        );
        return dynamic_element_name::resolve_lexical_element_name(
            &lexical,
            namespace_override,
            static_namespaces,
            xslt10_compatibility,
            location,
            inputs.request_id,
        );
    }
    let namespace = match namespace_override {
        Some("") => None,
        Some(namespace) => Some(namespace.to_owned()),
        None => static_namespaces
            .iter()
            .find(|binding| binding.prefix.as_deref() == prefix)
            .map(|binding| binding.namespace.clone()),
    };
    if prefix.is_some() && namespace.is_none() {
        return Err(failure_at(
            "XTDE0830",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            "xsl:element dynamic name uses a prefix not bound by its static namespace context",
        ));
    }
    let namespaces = match (prefix, namespace.as_deref()) {
        (Some(prefix), Some(namespace)) => {
            Arc::from([crate::xml::quick_xml_experiment::NamespaceBinding {
                prefix: Some(prefix.to_owned()),
                namespace: namespace.to_owned(),
            }])
        }
        (None, Some(namespace)) => {
            Arc::from([crate::xml::quick_xml_experiment::NamespaceBinding {
                prefix: None,
                namespace: namespace.to_owned(),
            }])
        }
        _ => Arc::from([]),
    };
    Ok((
        crate::xml::quick_xml_experiment::ExpandedName {
            namespace,
            local: context_name.local.clone(),
        },
        namespaces,
    ))
}

fn execution_source_focus<'a>(
    inputs: &'a SequenceInputs<'a>,
    execution: SequenceContext<'a>,
) -> Option<(&'a Document, NodeId)> {
    if execution.temporary_focus.is_some() || execution.atomic_focus.is_some() {
        return None;
    }
    inputs.source.zip(execution.node)
}

fn execution_context_name<'a>(
    inputs: &'a SequenceInputs<'a>,
    execution: SequenceContext<'a>,
) -> Option<&'a ExpandedName> {
    if let Some(TemporaryFocus::Node(tree, node)) = execution.temporary_focus {
        return match &tree.nodes[node].kind {
            TemporaryNodeKind::Element { name, .. } | TemporaryNodeKind::Attribute { name, .. } => {
                Some(name)
            }
            TemporaryNodeKind::Text(_)
            | TemporaryNodeKind::Comment(_)
            | TemporaryNodeKind::ProcessingInstruction { .. } => None,
        };
    }
    execution
        .node
        .and_then(|node| inputs.source.and_then(|source| source.name(node)))
}

fn execution_context_prefix<'a>(
    inputs: &'a SequenceInputs<'a>,
    execution: SequenceContext<'a>,
) -> Option<&'a str> {
    if execution.temporary_focus.is_some() || execution.atomic_focus.is_some() {
        return None;
    }
    execution
        .node
        .and_then(|node| inputs.source.and_then(|source| source.prefix(node)))
}

fn execution_context_lexical_name(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    location: &SourceLocation,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if let Some(TemporaryFocus::Node(tree, node)) = execution.temporary_focus {
        return Ok(match &tree.nodes[node].kind {
            TemporaryNodeKind::Element { name, .. } | TemporaryNodeKind::Attribute { name, .. } => {
                name.local.clone()
            }
            TemporaryNodeKind::Text(_)
            | TemporaryNodeKind::Comment(_)
            | TemporaryNodeKind::ProcessingInstruction { .. } => String::new(),
        });
    }
    if execution.atomic_focus.is_some() {
        return Err(failure_at(
            "XPTY0004",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            "fn:name requires a node context item",
        ));
    }
    let (source, node) = execution_source_focus(inputs, execution).ok_or_else(|| {
        failure_at(
            "XPDY0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            "fn:name requires a context node",
        )
    })?;
    let Some(name) = source.name(node) else {
        return Ok(String::new());
    };
    Ok(source.prefix(node).map_or_else(
        || name.local.clone(),
        |prefix| format!("{prefix}:{}", name.local),
    ))
}

fn execution_context_value<'a>(
    inputs: &'a SequenceInputs<'a>,
    execution: SequenceContext<'a>,
) -> Option<&'a str> {
    if let Some(TemporaryFocus::Node(tree, node)) = execution.temporary_focus {
        return match &tree.nodes[node].kind {
            TemporaryNodeKind::Attribute { value, .. }
            | TemporaryNodeKind::Text(value)
            | TemporaryNodeKind::Comment(value)
            | TemporaryNodeKind::ProcessingInstruction { value, .. } => Some(value),
            TemporaryNodeKind::Element { .. } => None,
        };
    }
    execution
        .node
        .and_then(|node| inputs.source.and_then(|source| source.value(node)))
}

// An attribute owns its copy and pays for it during materialization. Borrow
// the immutable namespace URI instead of first allocating a second copy.
fn attribute_context_string_value<'a>(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'a>,
    control: &mut InvocationControl,
) -> Result<Option<std::borrow::Cow<'a, str>>, ExecutionFailure> {
    if let Some(namespace) = execution.namespace_focus {
        control
            .charge(WorkDomain::XdmStringValueNode, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        return Ok(Some(std::borrow::Cow::Borrowed(namespace.string_value())));
    }
    execution_context_string_value(inputs, execution, control)
        .map(|value| value.map(std::borrow::Cow::Owned))
}

fn execution_context_string_value(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    control: &mut InvocationControl,
) -> Result<Option<String>, ExecutionFailure> {
    if let Some(namespace) = execution.namespace_focus {
        control
            .charge(WorkDomain::XdmStringValueNode, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        control
            .charge(WorkDomain::ResultTextByte, namespace.string_value().len())
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        return Ok(Some(namespace.string_value().to_owned()));
    }
    if let Some(focus) = execution.temporary_focus {
        return match focus {
            TemporaryFocus::Document(tree) => {
                runtime_context::temporary_tree_string_value(tree, inputs.request_id, control)
                    .map(Some)
            }
            TemporaryFocus::Node(tree, node) => {
                runtime_context::temporary_node_string_value(tree, node, inputs.request_id, control)
                    .map(Some)
            }
        };
    }
    if let Some(value) = execution.atomic_focus {
        return Ok(Some(value.to_string()));
    }
    execution
        .node
        .map(|node| {
            inputs
                .source
                .expect("source focus requires a source document")
                .string_value_controlled(node, control)
                .map_err(|failure| control_failure(failure, inputs.request_id))
        })
        .transpose()
}

fn execute_apply_instruction(
    inputs: &SequenceInputs<'_>,
    instruction: &Instruction,
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let Instruction::ApplyTemplates {
        select,
        sorts,
        mode,
        arguments,
        location,
    } = instruction
    else {
        unreachable!("apply instruction dispatch receives only xsl:apply-templates")
    };
    let requested_mode = match mode {
        Some(mode) if mode == "#current" => execution.current_mode,
        Some(mode) if mode == "#default" => None,
        Some(mode) => Some(mode.as_str()),
        None => None,
    };
    let parameters = evaluate_template_arguments(arguments, variables, inputs, execution, control)?;
    if let Some(ApplySelection::VariableSequence(name)) = select
        && variables.literal_document(inputs.globals, name).is_some()
        && !sorts.is_empty()
    {
        return Err(failure_at(
            "FXRT0007",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            location.clone(),
            format!(
                "secondary-document variable selection is unsupported by xsl:apply-templates: ${name}"
            ),
        ));
    }
    execute_apply_templates(
        inputs,
        ApplyExecutionPlan {
            select: select.as_ref(),
            sorts,
            mode: requested_mode,
            location,
        },
        execution,
        &parameters,
        variables,
        control,
    )
}

#[derive(Clone, Copy)]
struct ApplyExecutionPlan<'a> {
    location: &'a SourceLocation,
    select: Option<&'a ApplySelection>,
    sorts: &'a [SortKey],
    mode: Option<&'a str>,
}

fn execute_apply_templates(
    inputs: &SequenceInputs<'_>,
    plan: ApplyExecutionPlan<'_>,
    execution: SequenceContext<'_>,
    parameters: &BTreeMap<String, InvocationParameter>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let ApplyExecutionPlan {
        location,
        select,
        sorts,
        mode,
    } = plan;
    if let Some(ApplySelection::Xslt10SourceDocumentsDescendants { references, name }) = select {
        return execute_apply_source_document_descendants(
            inputs,
            execution.node,
            references,
            name,
            sorts,
            mode,
            parameters,
            variables,
            control,
        );
    }
    if let Some(ApplySelection::Xslt10SourceDocumentsChildren { references, base }) = select {
        return execute_apply_source_document_children(
            inputs,
            execution.node,
            references,
            base,
            mode,
            parameters,
            variables,
            control,
        );
    }
    if let Some(ApplySelection::Xslt10SourceDocumentsPath { references, path }) = select {
        return execute_apply_source_document_path(
            inputs,
            execution.node,
            references,
            path,
            mode,
            parameters,
            variables,
            control,
        );
    }
    if sorts.is_empty()
        && let Some(result) = execute_special_apply_selection(
            inputs, select, mode, execution, parameters, variables, control,
        )?
    {
        return Ok(result);
    }
    // Remaining selectors require ordinary source navigation. A temporary focus
    // exists, but this selector cannot consume it; it is not an absent context.
    if execution.temporary_focus.is_some() {
        return Err(failure_at(
            "FXRT0007",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            location.clone(),
            "this xsl:apply-templates selection or sort is unsupported on temporary-tree focus",
        ));
    }
    let (_, context) = required_source_context(inputs, execution.node)?;
    let selected = select_apply_nodes(inputs, select, context, variables, control)?;
    let selected = sort_selected_nodes(inputs, selected, sorts, variables, control)?;
    let mut result = Vec::new();
    let focus_size = selected.len();
    for (offset, node) in selected.into_iter().enumerate() {
        result.extend(apply_template_at(
            inputs,
            node,
            mode,
            parameters,
            offset + 1,
            focus_size,
            control,
        )?);
    }
    Ok(result)
}

fn apply_variable_sequence(
    inputs: &SequenceInputs<'_>,
    name: &str,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    if let Some(document) = variables.literal_document(inputs.globals, name) {
        return document_variable_dispatch::apply_document_root(
            inputs, document, mode, parameters, control,
        );
    }
    if let Some((owner, nodes)) = variables.retained_source(inputs.globals, name) {
        return document_variable_dispatch::apply_retained_source(
            inputs, owner, nodes, mode, parameters, control,
        );
    }
    if let Some(nodes) = variables.source_nodes_in_context(inputs, name)? {
        let mut result = Vec::new();
        let focus_size = nodes.len();
        for (offset, node) in nodes.iter().copied().enumerate() {
            result.extend(apply_template_at(
                inputs,
                node,
                mode,
                parameters,
                offset + 1,
                focus_size,
                control,
            )?);
        }
        return Ok(result);
    }
    if let Some(tree) = variables.temporary_tree(inputs.globals, name) {
        return apply_temporary_roots(inputs, tree, mode, parameters, control);
    }
    Err(failure(
        "FXRT0002",
        FailureCategory::Invalid,
        Some(inputs.request_id),
        format!("unbound or unsupported sequence variable: ${name}"),
    ))
}

fn execute_special_apply_selection(
    inputs: &SequenceInputs<'_>,
    select: Option<&ApplySelection>,
    mode: Option<&str>,
    execution: SequenceContext<'_>,
    parameters: &BTreeMap<String, InvocationParameter>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Option<Vec<ResultNode>>, ExecutionFailure> {
    if let Some(target) = literal_document_target(select) {
        return execute_apply_literal_document_root(
            inputs, target, mode, parameters, variables, control,
        )
        .map(Some);
    }
    if let Some(ApplySelection::AtomicIntegerRange { start, end }) = select {
        return atomic_template_executor::apply_integer_range(
            inputs, *start, *end, mode, parameters, control,
        )
        .map(Some);
    }
    if let Some(ApplySelection::VariableSequence(name)) = select {
        return apply_variable_sequence(inputs, name, mode, parameters, variables, control)
            .map(Some);
    }
    if let Some(ApplySelection::TemporaryPath { variable, steps }) = select {
        if let Some(selected) =
            select_source_variable_path(inputs, variables, variable, steps, control)
        {
            let selected = selected?;
            let mut result = Vec::new();
            let focus_size = selected.len();
            for (offset, node) in selected.into_iter().enumerate() {
                result.extend(apply_template_at(
                    inputs,
                    node,
                    mode,
                    parameters,
                    offset + 1,
                    focus_size,
                    control,
                )?);
            }
            return Ok(Some(result));
        }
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
        return temporary_tree_executor::apply_temporary_path(
            inputs, tree, steps, mode, parameters, control,
        )
        .map(Some);
    }
    if let Some(ApplySelection::GlobalTemporaryChildren(name)) = select {
        let tree = inputs.globals.temporary_trees.get(name).ok_or_else(|| {
            failure(
                "FXRT0002",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("unbound temporary tree: ${name}"),
            )
        })?;
        let mut result = Vec::new();
        let focus_size = tree.roots.len();
        for (offset, node) in tree.roots.iter().enumerate() {
            result.extend(apply_temporary_template(
                inputs,
                tree,
                *node,
                mode,
                parameters,
                SequenceFocus {
                    position: offset + 1,
                    size: focus_size,
                },
                control,
            )?);
        }
        return Ok(Some(result));
    }
    if select.is_none()
        && let Some(focus) = execution.temporary_focus
    {
        return temporary_tree_executor::apply_temporary_children(
            inputs, focus, mode, parameters, control,
        )
        .map(Some);
    }
    Ok(None)
}

#[allow(clippy::too_many_arguments)]
fn execute_apply_source_document_descendants(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    references: &LocationPath,
    name: &ExpandedName,
    sorts: &[SortKey],
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let has_source_node_parameters = parameters.values().any(|parameter| {
        matches!(
            &parameter.value,
            InvocationParameterValue::SourceNodes(nodes) if !nodes.is_empty()
        )
    });
    validate_literal_document_context(
        inputs,
        variables.has_source_node_values() || has_source_node_parameters,
    )?;
    let prepared =
        dynamic_document::prepare_source_documents(inputs, context, references, control)?;
    let mut documents = Vec::with_capacity(prepared.len());
    for dynamic in prepared {
        let effective = derive_effective_source(
            &inputs.program.source_whitespace,
            dynamic.document.as_ref(),
            WhitespaceRepresentation::VisibilityView,
            inputs.request_id,
            control,
        )?;
        documents.push(effective.map_or(dynamic.document, Arc::new));
    }
    let mut selected = Vec::new();
    for (document_index, document) in documents.iter().enumerate() {
        let mut pending = document
            .children(document.document_node())
            .iter()
            .rev()
            .copied()
            .collect::<Vec<_>>();
        while let Some(node) = pending.pop() {
            control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            if document.kind(node) == NodeKind::Element && document.name(node) == Some(name) {
                selected.push((document_index, node));
            }
            pending.extend(document.children(node).iter().rev().copied());
        }
    }
    if !sorts.is_empty() && selected.len() >= 2 {
        let sort_controls = sorts
            .iter()
            .map(|sort| evaluate_sort_control(inputs, sort, variables, control))
            .collect::<Result<Vec<_>, ExecutionFailure>>()?;
        let focus_size = selected.len();
        let mut keyed = Vec::with_capacity(focus_size);
        for (offset, (document_index, node)) in selected.into_iter().enumerate() {
            let document = documents[document_index].as_ref();
            let external_inputs = external_document_inputs(inputs, document);
            let mut values = Vec::with_capacity(sorts.len());
            for (sort, sort_control) in sorts.iter().zip(&sort_controls) {
                let value = evaluate_sort_key_value(
                    &external_inputs,
                    SortFocus {
                        source: document,
                        node,
                        position: offset + 1,
                        size: focus_size,
                    },
                    sort,
                    variables,
                    control,
                )?;
                values.push(typed_sort_key(
                    sort_control.data_type,
                    sort.xslt10_numeric_conversion,
                    value,
                ));
            }
            keyed.push(((document_index, node), values));
        }
        selected = sort_keyed_items(inputs.request_id, keyed, &sort_controls, control)?;
    }
    let focus_size = selected.len();
    let mut result = Vec::new();
    for (index, (document_index, node)) in selected.into_iter().enumerate() {
        let document = documents[document_index].as_ref();
        let external_inputs = external_document_inputs(inputs, document);
        result.extend(apply_template_at(
            &external_inputs,
            node,
            mode,
            parameters,
            index + 1,
            focus_size,
            control,
        )?);
    }
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn execute_apply_source_document_children(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    references: &LocationPath,
    base: &LocationPath,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let has_source_node_parameters = parameters.values().any(|parameter| {
        matches!(
            &parameter.value,
            InvocationParameterValue::SourceNodes(nodes) if !nodes.is_empty()
        )
    });
    validate_literal_document_context(
        inputs,
        variables.has_source_node_values() || has_source_node_parameters,
    )?;
    let base =
        crate::xslt::golden_semantics_experiment::DocumentBaseReference::SourcePath(base.clone());
    let prepared = dynamic_document::prepare_source_documents_with_base(
        inputs,
        context,
        references,
        Some(&base),
        control,
    )?;
    let mut selected = Vec::new();
    for dynamic in prepared {
        let effective = derive_effective_source(
            &inputs.program.source_whitespace,
            dynamic.document.as_ref(),
            WhitespaceRepresentation::VisibilityView,
            inputs.request_id,
            control,
        )?;
        let document = effective.map_or(dynamic.document, Arc::new);
        let children = document.children(document.document_node()).to_vec();
        for node in children {
            control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            if document.kind(node) == NodeKind::Element {
                selected.push((Arc::clone(&document), node));
            }
        }
    }
    let focus_size = selected.len();
    let mut result = Vec::new();
    for (offset, (document, node)) in selected.into_iter().enumerate() {
        let external_inputs = external_document_inputs(inputs, document.as_ref());
        result.extend(apply_template_at(
            &external_inputs,
            node,
            mode,
            parameters,
            offset + 1,
            focus_size,
            control,
        )?);
    }
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn execute_apply_source_document_path(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    references: &LocationPath,
    path: &LocationPath,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let has_source_node_parameters = parameters.values().any(|parameter| {
        matches!(
            &parameter.value,
            InvocationParameterValue::SourceNodes(nodes) if !nodes.is_empty()
        )
    });
    validate_literal_document_context(
        inputs,
        variables.has_source_node_values() || has_source_node_parameters,
    )?;
    let prepared =
        dynamic_document::prepare_source_documents(inputs, context, references, control)?;
    let mut selected = Vec::new();
    for dynamic in prepared {
        let effective = derive_effective_source(
            &inputs.program.source_whitespace,
            dynamic.document.as_ref(),
            WhitespaceRepresentation::VisibilityView,
            inputs.request_id,
            control,
        )?;
        let document = effective.map_or(dynamic.document, Arc::new);
        let nodes = evaluate_location_path_controlled(
            document.as_ref(),
            document.document_node(),
            path,
            control,
        )
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
        selected.extend(nodes.into_iter().map(|node| (Arc::clone(&document), node)));
    }
    let focus_size = selected.len();
    let mut result = Vec::new();
    for (offset, (document, node)) in selected.into_iter().enumerate() {
        let external_inputs = external_document_inputs(inputs, document.as_ref());
        result.extend(apply_template_at(
            &external_inputs,
            node,
            mode,
            parameters,
            offset + 1,
            focus_size,
            control,
        )?);
    }
    Ok(result)
}

fn external_document_inputs<'a>(
    inputs: &SequenceInputs<'a>,
    document: &'a Document,
) -> SequenceInputs<'a> {
    SequenceInputs {
        initializing_globals: inputs.initializing_globals,
        program: inputs.program,
        source: Some(document),
        request_id: inputs.request_id,
        globals: inputs.globals,
        multiple_match_policy: inputs.multiple_match_policy,
        document_rooted_matches: RefCell::default(),
        key_indexes: RefCell::default(),
        complete_atomic_frame_clones: inputs.complete_atomic_frame_clones,
        resource_snapshot: inputs.resource_snapshot,
        denied_resources: inputs.denied_resources,
        dynamic_documents: inputs.dynamic_documents,
    }
}

fn execute_apply_literal_document_root(
    inputs: &SequenceInputs<'_>,
    target: LiteralDocumentTarget<'_>,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let has_source_node_parameters = parameters.values().any(|parameter| {
        matches!(
            &parameter.value,
            InvocationParameterValue::SourceNodes(nodes) if !nodes.is_empty()
        )
    });
    validate_literal_document_context(inputs, has_source_node_parameters)?;
    let dynamic = dynamic_document::prepare_document(inputs, target.reference(), control)?;
    let effective_document = derive_effective_source(
        &inputs.program.source_whitespace,
        dynamic.document.as_ref(),
        WhitespaceRepresentation::VisibilityView,
        inputs.request_id,
        control,
    )?;
    let document = effective_document
        .as_ref()
        .unwrap_or(dynamic.document.as_ref());
    let external_inputs = SequenceInputs {
        initializing_globals: inputs.initializing_globals,
        program: inputs.program,
        source: Some(document),
        request_id: inputs.request_id,
        globals: inputs.globals,
        multiple_match_policy: inputs.multiple_match_policy,
        document_rooted_matches: RefCell::default(),
        key_indexes: RefCell::default(),
        complete_atomic_frame_clones: inputs.complete_atomic_frame_clones,
        resource_snapshot: inputs.resource_snapshot,
        denied_resources: inputs.denied_resources,
        dynamic_documents: inputs.dynamic_documents,
    };
    let selected = select_literal_document_nodes(
        inputs,
        &external_inputs,
        document,
        target,
        variables,
        control,
    )?;
    let focus_size = selected.len();
    let mut result = Vec::new();
    for (index, node) in selected.into_iter().enumerate() {
        result.extend(apply_template_at(
            &external_inputs,
            node,
            mode,
            parameters,
            index + 1,
            focus_size,
            control,
        )?);
    }
    Ok(result)
}

fn select_literal_document_nodes(
    principal_inputs: &SequenceInputs<'_>,
    inputs: &SequenceInputs<'_>,
    document: &Document,
    target: LiteralDocumentTarget<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    match target {
        LiteralDocumentTarget::Root(_) => Ok(vec![document.document_node()]),
        LiteralDocumentTarget::Children { name, .. } => {
            let mut selected = Vec::new();
            for child in document.children(document.document_node()) {
                control
                    .charge(WorkDomain::XPathNodeVisit, 1)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
                if document.kind(*child) == NodeKind::Element
                    && name.is_none_or(|expected| document.name(*child) == Some(expected))
                {
                    selected.push(*child);
                }
            }
            Ok(selected)
        }
        LiteralDocumentTarget::Descendants { name, .. } => {
            let mut selected = Vec::new();
            let mut pending = document
                .children(document.document_node())
                .iter()
                .rev()
                .copied()
                .collect::<Vec<_>>();
            while let Some(node) = pending.pop() {
                control
                    .charge(WorkDomain::XPathNodeVisit, 1)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
                if document.kind(node) == NodeKind::Element && document.name(node) == Some(name) {
                    selected.push(node);
                }
                pending.extend(document.children(node).iter().rev().copied());
            }
            Ok(selected)
        }
        LiteralDocumentTarget::Path { path, .. } => {
            evaluate_location_path_controlled(document, document.document_node(), path, control)
                .map_err(|failure| control_failure(failure, inputs.request_id))
        }
        LiteralDocumentTarget::VariableFilteredPath {
            path,
            attribute,
            variable,
            ..
        } => {
            let expected = value_evaluator::xslt10_variable_string_value(
                principal_inputs,
                variable,
                variables,
                control,
            )?;
            let candidates = evaluate_location_path_controlled(
                document,
                document.document_node(),
                path,
                control,
            )
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
            let mut selected = Vec::new();
            for candidate in candidates {
                for candidate_attribute in document.attributes(candidate) {
                    control
                        .charge(WorkDomain::XPathNodeVisit, 1)
                        .map_err(|failure| control_failure(failure, inputs.request_id))?;
                    if document.name(*candidate_attribute) == Some(attribute)
                        && document.string_value(*candidate_attribute) == expected
                    {
                        selected.push(candidate);
                        break;
                    }
                }
            }
            Ok(selected)
        }
    }
}

#[derive(Clone, Copy)]
enum LiteralDocumentTarget<'a> {
    Root(&'a DocumentRootReference),
    Children {
        reference: &'a DocumentRootReference,
        name: Option<&'a ExpandedName>,
    },
    Descendants {
        reference: &'a DocumentRootReference,
        name: &'a ExpandedName,
    },
    Path {
        reference: &'a DocumentRootReference,
        path: &'a LocationPath,
    },
    VariableFilteredPath {
        reference: &'a DocumentRootReference,
        path: &'a LocationPath,
        attribute: &'a ExpandedName,
        variable: &'a str,
    },
}

fn literal_document_target(
    selection: Option<&ApplySelection>,
) -> Option<LiteralDocumentTarget<'_>> {
    match selection? {
        ApplySelection::LiteralDocumentRoot(reference) => {
            Some(LiteralDocumentTarget::Root(reference))
        }
        ApplySelection::LiteralDocumentChildren { reference, name } => {
            Some(LiteralDocumentTarget::Children {
                reference,
                name: name.as_ref(),
            })
        }
        ApplySelection::LiteralDocumentDescendants { reference, name } => {
            Some(LiteralDocumentTarget::Descendants { reference, name })
        }
        ApplySelection::LiteralDocumentPath { reference, path } => {
            Some(LiteralDocumentTarget::Path { reference, path })
        }
        ApplySelection::Xslt10LiteralDocumentVariableFilteredPath {
            reference,
            path,
            attribute,
            variable,
        } => Some(LiteralDocumentTarget::VariableFilteredPath {
            reference,
            path,
            attribute,
            variable,
        }),
        _ => None,
    }
}

impl LiteralDocumentTarget<'_> {
    fn reference(&self) -> &DocumentRootReference {
        match self {
            Self::Root(reference)
            | Self::Children { reference, .. }
            | Self::Descendants { reference, .. }
            | Self::Path { reference, .. }
            | Self::VariableFilteredPath { reference, .. } => reference,
        }
    }
}

fn validate_literal_document_context(
    inputs: &SequenceInputs<'_>,
    has_unqualified_source_node_values: bool,
) -> Result<(), ExecutionFailure> {
    if (!inputs.globals.nodes.is_empty() && inputs.globals.principal_owner.is_none())
        || has_unqualified_source_node_values
    {
        return Err(failure(
            "FXRT1017",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            "document-root execution with source-node variables or parameters is outside the admitted multi-document slice",
        ));
    }
    Ok(())
}

fn select_source_variable_path(
    inputs: &SequenceInputs<'_>,
    variables: &RuntimeVariables,
    variable: &str,
    steps: &[ExpandedName],
    control: &mut InvocationControl,
) -> Option<Result<Vec<NodeId>, ExecutionFailure>> {
    let source = inputs.source?;
    let mut selected = match variables.source_nodes_in_context(inputs, variable) {
        Ok(Some(nodes)) => nodes.clone(),
        Ok(None) => return None,
        Err(failure) => return Some(Err(failure)),
    };
    for step in steps {
        let mut next = Vec::new();
        for node in selected {
            for child in source.children(node).iter().copied() {
                if let Err(charge_failure) = control.charge(WorkDomain::XPathNodeVisit, 1) {
                    return Some(Err(control_failure(charge_failure, inputs.request_id)));
                }
                if source.kind(child) == NodeKind::Element && source.name(child) == Some(step) {
                    next.push(child);
                }
            }
        }
        next.sort_unstable_by_key(|node| source.document_order(*node));
        next.dedup();
        selected = next;
    }
    Some(Ok(selected))
}

fn execute_next_match(
    inputs: &SequenceInputs<'_>,
    arguments: &[TemplateArgument],
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let current_index = execution.current_template_index.ok_or_else(|| {
        failure(
            "XTDE0560",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            "xsl:next-match requires a current matched template rule",
        )
    })?;
    let parameters = evaluate_template_arguments(arguments, variables, inputs, execution, control)?;
    if let Some(focus) = execution.temporary_focus {
        return temporary_tree_executor::apply_temporary_next(
            inputs,
            focus,
            execution.current_mode,
            current_index,
            &parameters,
            SequenceFocus {
                position: execution.focus_position,
                size: execution.focus_size,
            },
            control,
        );
    }
    let (source, node) = required_source_context(inputs, execution.node)?;
    if let Some((next_index, template)) = select_next_template(
        inputs.program,
        &TemplateSelectionContext {
            program: inputs.program,
            source,
            node,
            mode: execution.current_mode,
            variables: &inputs.globals.atomics,
            request_id: inputs.request_id,
            document_rooted_matches: &inputs.document_rooted_matches,
        },
        current_index,
        effective_multiple_match_policy(inputs, execution.current_mode),
        control,
    )? {
        let variables = bind_template_parameters(
            &template.template,
            &parameters,
            inputs,
            execution.node,
            control,
        )?;
        return execute_sequence(
            inputs,
            &template.template.body,
            SequenceContext {
                current_template_index: Some(next_index),
                ..execution
            },
            &variables,
            control,
        );
    }
    apply_builtin_template(inputs, node, execution.current_mode, &parameters, control)
}

fn execute_apply_imports(
    inputs: &SequenceInputs<'_>,
    arguments: &[TemplateArgument],
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let current_index = execution.current_template_index.ok_or_else(|| {
        failure(
            "XTDE0560",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            "xsl:apply-imports requires a current matched template rule",
        )
    })?;
    let parameters = evaluate_template_arguments(arguments, variables, inputs, execution, control)?;
    if let Some(value) = execution.atomic_focus {
        return atomic_template_executor::apply_imports(
            inputs,
            value,
            execution.current_mode,
            current_index,
            &parameters,
            SequenceFocus {
                position: execution.focus_position,
                size: execution.focus_size,
            },
            control,
        );
    }
    if let Some(focus) = execution.temporary_focus {
        return temporary_tree_executor::apply_temporary_builtin(
            inputs,
            focus,
            execution.current_mode,
            &parameters,
            control,
        );
    }
    let (source, node) = required_source_context(inputs, execution.node)?;
    if let Some((next_index, template)) = select_imported_template(
        inputs.program,
        &TemplateSelectionContext {
            program: inputs.program,
            source,
            node,
            mode: execution.current_mode,
            variables: &inputs.globals.atomics,
            request_id: inputs.request_id,
            document_rooted_matches: &inputs.document_rooted_matches,
        },
        current_index,
        control,
    )? {
        let variables = bind_template_parameters(
            &template.template,
            &parameters,
            inputs,
            execution.node,
            control,
        )?;
        return execute_sequence(
            inputs,
            &template.template.body,
            SequenceContext {
                current_template_index: Some(next_index),
                ..execution
            },
            &variables,
            control,
        );
    }
    apply_builtin_template(inputs, node, execution.current_mode, &parameters, control)
}

fn charge_xslt_instruction(
    control: &mut InvocationControl,
    request_id: &str,
) -> Result<(), ExecutionFailure> {
    control
        .charge(WorkDomain::XsltInstruction, 1)
        .map_err(|failure| control_failure(failure, request_id))
}

fn execute_sequence_nodes(
    inputs: &SequenceInputs<'_>,
    select: &ForDistinctValuesExpression,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let (source, _) = required_source_context(inputs, context)?;
    let selected = evaluate_for_distinct_values(select, source, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let mut result = Vec::new();
    for node in selected {
        result.extend(copy_source_node(
            source,
            inputs.request_id,
            node,
            false,
            control,
        )?);
    }
    Ok(result)
}

fn execute_sequence_items(
    inputs: &SequenceInputs<'_>,
    select: &[SequenceItemExpression],
    context: Option<NodeId>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let mut result = Vec::new();
    let mut previous_was_atomic = false;
    for item in select {
        match item {
            SequenceItemExpression::ChildElements => {
                let (source, context) = required_source_context(inputs, context)?;
                for child in source.children(context).iter().copied() {
                    control
                        .charge(WorkDomain::XPathNodeVisit, 1)
                        .map_err(|failure| control_failure(failure, inputs.request_id))?;
                    if source.kind(child) == NodeKind::Element {
                        result.extend(copy_source_node(
                            source,
                            inputs.request_id,
                            child,
                            false,
                            control,
                        )?);
                    }
                }
                previous_was_atomic = false;
            }
            SequenceItemExpression::Variable(name) => {
                let values = variable_atomic_values(variables, name, inputs.request_id)?;
                for value in values {
                    if previous_was_atomic {
                        append_text(&mut result, " ", inputs.request_id, control)?;
                    }
                    append_text(&mut result, value.lexical(), inputs.request_id, control)?;
                    previous_was_atomic = true;
                }
            }
        }
    }
    Ok(result)
}

fn execute_if(
    inputs: &SequenceInputs<'_>,
    test: &BooleanExpression,
    body: &[Instruction],
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
    #[cfg(test)] location: Option<&SourceLocation>,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    if evaluate_boolean_at(
        inputs,
        test,
        execution.into(),
        execution.sequence_focus(),
        variables,
        control,
        #[cfg(test)]
        location,
    )? {
        execute_sequence(inputs, body, execution, variables, control)
    } else {
        Ok(Vec::new())
    }
}

fn execute_choose(
    inputs: &SequenceInputs<'_>,
    branches: &[crate::xslt::golden_semantics_experiment::ChooseBranch],
    otherwise: &[Instruction],
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    for branch in branches {
        if evaluate_boolean_at(
            inputs,
            &branch.test,
            execution.into(),
            execution.sequence_focus(),
            variables,
            control,
            #[cfg(test)]
            Some(&branch.condition_reference),
        )? {
            return execute_sequence(inputs, &branch.body, execution, variables, control);
        }
    }
    execute_sequence(inputs, otherwise, execution, variables, control)
}

fn evaluate_xslt10_template_parameter_text_choice(
    inputs: &SequenceInputs<'_>,
    branches: &[crate::xslt::golden_semantics_experiment::Xslt10TextChoiceBranch],
    otherwise: &str,
    context: Option<NodeId>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    for branch in branches {
        if evaluate_boolean(
            inputs,
            &branch.test,
            context.into(),
            None,
            variables,
            control,
        )? {
            return Ok(branch.value.clone());
        }
    }
    Ok(otherwise.to_owned())
}

fn evaluate_boolean(
    inputs: &SequenceInputs<'_>,
    expression: &BooleanExpression,
    node_focus: BooleanNodeFocus<'_>,
    focus: Option<SequenceFocus>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    evaluate_boolean_at(
        inputs,
        expression,
        node_focus,
        focus,
        variables,
        control,
        #[cfg(test)]
        None,
    )
}

fn evaluate_boolean_at(
    inputs: &SequenceInputs<'_>,
    expression: &BooleanExpression,
    node_focus: BooleanNodeFocus<'_>,
    focus: Option<SequenceFocus>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
    #[cfg(test)] location: Option<&SourceLocation>,
) -> Result<bool, ExecutionFailure> {
    if let BooleanExpression::Xslt10DeferredFailure {
        code,
        detail,
        location,
    } = expression
    {
        control
            .charge(WorkDomain::XPathOperation, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        return Err(execute_deferred_failure(inputs, code, detail, location));
    }
    if matches!(
        expression,
        BooleanExpression::Not(_) | BooleanExpression::And { .. } | BooleanExpression::Or { .. }
    ) {
        return evaluate_boolean_logic(
            inputs,
            expression,
            node_focus,
            focus,
            variables,
            control,
            #[cfg(test)]
            location,
        );
    }
    if let BooleanExpression::Xslt10VariableStringLength(variable) = expression {
        return value_evaluator::xslt10_variable_string_length_boolean(
            inputs,
            variable,
            variables,
            control,
            #[cfg(test)]
            location,
        );
    }
    if let BooleanExpression::VariableEffectiveBooleanValue(variable) = expression {
        return evaluate_variable_effective_boolean_value_at(
            inputs,
            variable,
            variables,
            control,
            #[cfg(test)]
            location,
        );
    }
    if let BooleanExpression::Xslt10VariableStringLiteralEquals {
        variable,
        literal,
        equal,
    } = expression
    {
        return value_evaluator::evaluate_xslt10_variable_string_comparison_at(
            inputs,
            variable,
            literal,
            *equal,
            variables,
            control,
            #[cfg(test)]
            location,
        );
    }
    evaluate_nonlogical_boolean(inputs, expression, node_focus, focus, variables, control)
}

fn evaluate_nonlogical_boolean(
    inputs: &SequenceInputs<'_>,
    expression: &BooleanExpression,
    node_focus: BooleanNodeFocus<'_>,
    focus: Option<SequenceFocus>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let context = node_focus.node;
    if let BooleanExpression::ContextStringContains { value, location } = expression {
        return boolean_focus::contains(inputs, node_focus, value, location, control);
    }
    if let BooleanExpression::Xslt10ConcatContains { haystack, needle } = expression {
        return value_evaluator::xslt10_concat_contains(
            inputs, context, haystack, needle, variables, control,
        );
    }
    if let Some(identity) =
        evaluate_identity_boolean(inputs, expression, context, variables, control)?
    {
        return Ok(identity);
    }
    if let BooleanExpression::Xslt10VariableStringLengthComparison {
        string_variable,
        operator,
        numeric_variable,
    } = expression
    {
        return evaluate_xslt10_variable_string_length_comparison(
            inputs,
            string_variable,
            *operator,
            numeric_variable,
            variables,
            control,
        );
    }
    if let Some(result) = evaluate_xslt10_numeric_boolean(inputs, expression, variables, control) {
        return result;
    }
    if let BooleanExpression::Xslt10VariableLessThanNodeCount {
        numeric_variable,
        nodes_variable,
    } = expression
    {
        return evaluate_xslt10_variable_less_than_node_count(
            inputs,
            numeric_variable,
            nodes_variable,
            variables,
            control,
        );
    }
    if let BooleanExpression::Xslt10ContextTranslateStartsWith(expression) = expression {
        return evaluate_xslt10_context_translate_starts_with(inputs, context, expression, control);
    }
    if let BooleanExpression::Xslt10ContextPositionModuloVariable { divisor, location } = expression
    {
        return evaluate_xslt10_context_position_modulo_variable(
            inputs, focus, divisor, location, variables, control,
        );
    }
    if let Some(value) =
        evaluate_child_attribute_variable_boolean(inputs, expression, context, variables, control)
    {
        return value;
    }
    if let BooleanExpression::Xslt10ContextNodeSetEqualsVariable { variable, location } = expression
    {
        return evaluate_xslt10_context_node_set_equals_variable(
            inputs, context, variable, location, variables, control,
        );
    }
    if let BooleanExpression::Xslt10AncestorFilter(filter) = expression {
        return evaluate_xslt10_ancestor_filter(inputs, context, filter, control);
    }
    if let BooleanExpression::Xslt10KeyLookupEffectiveBooleanValue(lookup) = expression {
        return key_lookup::select(inputs, lookup, context, variables, control)
            .map(|selected| !selected.is_empty());
    }
    if let Some(value) =
        evaluate_xslt10_current_name_boolean(inputs, expression, context, variables, control)
    {
        return value;
    }
    if let BooleanExpression::ContextStringEquals(expected) = expression {
        return evaluate_context_string_equals(inputs, context, expected, control);
    }
    if let BooleanExpression::Xslt10ContextNumberIsNaN = expression {
        return evaluate_xslt10_context_number_is_nan(inputs, context, control);
    }
    evaluate_ordinary_boolean(inputs, expression, node_focus, focus, variables, control)
}

fn evaluate_xslt10_current_name_boolean(
    inputs: &SequenceInputs<'_>,
    expression: &BooleanExpression,
    context: Option<NodeId>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Option<Result<bool, ExecutionFailure>> {
    match expression {
        BooleanExpression::Xslt10DescendantOrFollowingSameNameAsCurrent => {
            let (source, context) = match required_source_context(inputs, context) {
                Ok(value) => value,
                Err(failure) => return Some(Err(failure)),
            };
            Some(xslt10_current_name::has_descendant_or_following(
                source,
                context,
                inputs.request_id,
                control,
            ))
        }
        BooleanExpression::Xslt10PriorDescendantSameNameAsCurrent(position_variable) => {
            Some(evaluate_xslt10_prior_descendant_same_name(
                inputs,
                context,
                position_variable,
                variables,
                control,
            ))
        }
        BooleanExpression::Xslt10PriorDescendantSameNameAsVariable {
            position_variable,
            name_variable,
        } => Some(evaluate_xslt10_prior_descendant_variable_name(
            inputs,
            context,
            position_variable,
            name_variable,
            variables,
            control,
        )),
        BooleanExpression::Xslt10PriorChildOfVariableNamedElementsSameNameAsCurrent {
            parent_name_variable,
            position_variable,
        } => Some(evaluate_xslt10_prior_child_of_variable_named_elements(
            inputs,
            context,
            parent_name_variable,
            position_variable,
            variables,
            control,
        )),
        _ => None,
    }
}

fn evaluate_xslt10_prior_child_of_variable_named_elements(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    parent_name_variable: &str,
    position_variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let parent_name = value_evaluator::xslt10_variable_string_value(
        inputs,
        parent_name_variable,
        variables,
        control,
    )?;
    let position =
        value_evaluator::xslt10_variable_number(inputs, position_variable, variables, control)?;
    xslt10_current_name::has_prior_child_of_named_elements_same_name(
        source,
        context,
        &parent_name,
        position,
        inputs.request_id,
        control,
    )
}

fn evaluate_xslt10_prior_descendant_variable_name(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    position_variable: &str,
    name_variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, _) = required_source_context(inputs, context)?;
    let position =
        value_evaluator::xslt10_variable_number(inputs, position_variable, variables, control)?;
    let expected_name =
        value_evaluator::xslt10_variable_string_value(inputs, name_variable, variables, control)?;
    xslt10_current_name::has_prior_descendant_named(
        source,
        position,
        &expected_name,
        inputs.request_id,
        control,
    )
}

fn evaluate_xslt10_prior_descendant_same_name(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    position_variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let position =
        value_evaluator::xslt10_variable_number(inputs, position_variable, variables, control)?;
    xslt10_current_name::has_prior_descendant_same_name(
        source,
        context,
        position,
        inputs.request_id,
        control,
    )
}

fn evaluate_xslt10_variable_less_than_node_count(
    inputs: &SequenceInputs<'_>,
    numeric_variable: &str,
    nodes_variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let left =
        value_evaluator::xslt10_variable_number(inputs, numeric_variable, variables, control)?;
    let count = variables
        .source_nodes_in_context(inputs, nodes_variable)?
        .ok_or_else(|| {
            failure(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("count() requires a source-node sequence: ${nodes_variable}"),
            )
        })?
        .len();
    let right = count
        .to_string()
        .parse::<f64>()
        .expect("a usize count always has a finite XPath number representation");
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    Ok(left < right)
}

fn evaluate_ordinary_boolean(
    inputs: &SequenceInputs<'_>,
    expression: &BooleanExpression,
    node_focus: BooleanNodeFocus<'_>,
    focus: Option<SequenceFocus>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let context = node_focus.node;
    match expression {
        BooleanExpression::GeneratedSourceIdentityComparison { left, right, equal } => {
            value_evaluator::generated_identity_evaluator::compare(
                inputs, context, left, right, *equal, variables, control,
            )
        }
        BooleanExpression::Constant(value) => Ok(*value),
        BooleanExpression::Xslt10PathStringPredicate(expression) => {
            boolean_focus::path_string_predicate(inputs, node_focus, expression, control)
        }
        BooleanExpression::NodeExists(path) => node_exists(inputs, path, context, control),
        BooleanExpression::NodeStringEquals { path, value } => {
            evaluate_node_string_equals(inputs, path, value, context, control)
        }
        BooleanExpression::NodeNumericLessThan { path, value_bits } => {
            let value = f64::from_bits(*value_bits);
            evaluate_node_numeric_less_than(inputs, path, value, context, control)
        }
        BooleanExpression::CountPathEquals { path, expected } => {
            count_path_eq(inputs, path, *expected, context, control)
        }
        BooleanExpression::UnqualifiedNodeNameEquals {
            path,
            local,
            comparison,
        } => node_name_path_equals(inputs, path, local, *comparison, context, control),
        BooleanExpression::ContextNodeNameEquals {
            lexical,
            comparison,
        } => evaluate_context_node_name_equals(inputs, context, lexical, *comparison, control),
        BooleanExpression::ContextStringLengthEquals(expected) => {
            evaluate_context_string_length(inputs, context, *expected, control)
        }
        position @ (BooleanExpression::ContextPositionNotEqualSize(_)
        | BooleanExpression::ContextPositionModuloEquals { .. }
        | BooleanExpression::ContextFocusEquals { .. }
        | BooleanExpression::ContextFocusCompares { .. }) => {
            evaluate_context_position_boolean(inputs, position, focus, control)
        }
        BooleanExpression::ContextLanguageMatches(language) => {
            evaluate_context_language_matches(inputs, context, language, control)
        }
        BooleanExpression::Xslt10DeferredFailure { .. }
        | BooleanExpression::Or { .. }
        | BooleanExpression::And { .. }
        | BooleanExpression::Not(_)
        | BooleanExpression::NodeIdentityEqual { .. }
        | BooleanExpression::Xslt10FirstNodeIdentityEqual { .. }
        | BooleanExpression::RootIdentityEqualsVariable { .. }
        | BooleanExpression::TemporaryRootIdentityEqual { .. }
        | BooleanExpression::DocumentRootIdentityEqual { .. }
        | BooleanExpression::Xslt10VariableStringLengthComparison { .. }
        | BooleanExpression::Xslt10VariableNumericComparison { .. }
        | BooleanExpression::Xslt10VariableNumericLiteralComparison { .. }
        | BooleanExpression::Xslt10VariableLessThanNodeCount { .. }
        | BooleanExpression::Xslt10ContextTranslateStartsWith(_)
        | BooleanExpression::Xslt10ContextPositionModuloVariable { .. }
        | BooleanExpression::Xslt10VariableStringLength(_)
        | BooleanExpression::Xslt10ChildAttributeVariableEquals { .. }
        | BooleanExpression::ChildAttributeVariableStringEquals { .. }
        | BooleanExpression::Xslt10ContextNodeSetEqualsVariable { .. }
        | BooleanExpression::Xslt10AncestorFilter(_)
        | BooleanExpression::Xslt10KeyLookupEffectiveBooleanValue(_)
        | BooleanExpression::Xslt10DescendantOrFollowingSameNameAsCurrent
        | BooleanExpression::Xslt10PriorDescendantSameNameAsCurrent(_)
        | BooleanExpression::Xslt10PriorDescendantSameNameAsVariable { .. }
        | BooleanExpression::Xslt10PriorChildOfVariableNamedElementsSameNameAsCurrent { .. }
        | BooleanExpression::ContextStringEquals(_)
        | BooleanExpression::ContextStringContains { .. }
        | BooleanExpression::Xslt10ConcatContains { .. }
        | BooleanExpression::Xslt10ContextNumberIsNaN => {
            unreachable!("specialized expressions return before ordinary boolean dispatch")
        }
        variable @ (BooleanExpression::VariableEqualsInteger(_)
        | BooleanExpression::VariableEqualsEmptySequence(_)
        | BooleanExpression::VariableEffectiveBooleanValue(_)
        | BooleanExpression::VariableStringEquals { .. }
        | BooleanExpression::Xslt10VariableStringLiteralEquals { .. }) => {
            evaluate_variable_boolean(inputs, variable, variables, control)
        }
        BooleanExpression::Xslt10SourcePathStringComparison { left, right, equal } => {
            runtime_context::evaluate_source_path_string_comparison(
                inputs, context, left, right, *equal, control,
            )
        }
        BooleanExpression::ConditionalInteger(expression) => {
            value_evaluator::evaluate_conditional_integer(inputs, expression, context, control)
                .map(|value| value != 0)
        }
    }
}

fn evaluate_variable_boolean(
    inputs: &SequenceInputs<'_>,
    expression: &BooleanExpression,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    match expression {
        BooleanExpression::VariableEqualsInteger(test) => {
            evaluate_variable_integer_equality(inputs, test, variables, control)
        }
        BooleanExpression::VariableEqualsEmptySequence(variable) => {
            ensure_variable_is_bound(inputs, variable, variables).map(|()| false)
        }
        BooleanExpression::VariableEffectiveBooleanValue(variable) => {
            evaluate_variable_effective_boolean_value(inputs, variable, variables, control)
        }
        BooleanExpression::VariableStringEquals {
            left,
            right,
            comparison,
            xslt10_compatibility,
            explicit_string,
        } => {
            if *xslt10_compatibility && *explicit_string != [true, true] {
                return value_evaluator::evaluate_xslt10_variable_string_variables_comparison(
                    inputs,
                    [(left, explicit_string[0]), (right, explicit_string[1])],
                    true,
                    variables,
                    control,
                );
            }
            let explicit = *xslt10_compatibility && *explicit_string == [true, true];
            evaluate_variable_string_equality(
                inputs,
                [left, right],
                *comparison,
                explicit,
                variables,
                control,
            )
        }
        BooleanExpression::Xslt10VariableStringLiteralEquals {
            variable,
            literal,
            equal,
        } => value_evaluator::evaluate_xslt10_variable_string_comparison(
            inputs, variable, literal, *equal, variables, control,
        ),
        _ => unreachable!("variable boolean dispatcher receives only variable plans"),
    }
}

fn evaluate_xslt10_context_node_set_equals_variable(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    variable: &str,
    location: &SourceLocation,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let nodes = variables
        .source_nodes_in_context(inputs, variable)?
        .ok_or_else(|| {
            failure_at(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                location.clone(),
                format!("node-set comparison requires a source-node variable: ${variable}"),
            )
        })?;
    let context_value = source
        .string_value_controlled(context, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    for node in nodes {
        let value = source
            .string_value_controlled(*node, control)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if value == context_value {
            return Ok(true);
        }
    }
    Ok(false)
}

fn evaluate_xslt10_ancestor_filter(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    filter: &Xslt10AncestorFilter,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let mut current = source.parent(context);
    let mut element_position = 0_usize;
    while let Some(ancestor) = current {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        current = source.parent(ancestor);
        if source.kind(ancestor) != NodeKind::Element {
            continue;
        }
        element_position += 1;
        if filter
            .position
            .is_some_and(|required| required != element_position)
        {
            continue;
        }
        let mut attribute_matches = false;
        for attribute in source.attributes(ancestor) {
            control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            if source
                .name(*attribute)
                .is_some_and(|name| name.namespace.is_none() && name.local == filter.attribute)
                && filter
                    .value
                    .as_deref()
                    .is_none_or(|value| source.value(*attribute) == Some(value))
            {
                attribute_matches = true;
                break;
            }
        }
        if attribute_matches
            && (!filter.require_absent_text_child
                || !ancestor_has_text_child(source, ancestor, inputs.request_id, control)?)
        {
            return Ok(true);
        }
        if filter.position.is_some() {
            return Ok(false);
        }
    }
    Ok(false)
}

fn ancestor_has_text_child(
    source: &Document,
    ancestor: NodeId,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    for child in source.children(ancestor) {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source.kind(*child) == NodeKind::Text {
            return Ok(true);
        }
    }
    Ok(false)
}

fn evaluate_child_attribute_variable_boolean(
    inputs: &SequenceInputs<'_>,
    expression: &BooleanExpression,
    context: Option<NodeId>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Option<Result<bool, ExecutionFailure>> {
    let (child_name, attribute_name, variable, xslt10) = match expression {
        BooleanExpression::Xslt10ChildAttributeVariableEquals {
            child,
            attribute,
            variable,
        } => (child, attribute, variable, true),
        BooleanExpression::ChildAttributeVariableStringEquals {
            child,
            attribute,
            variable,
        } => (child, attribute, variable, false),
        _ => return None,
    };
    let expected = if xslt10 {
        value_evaluator::xslt10_variable_string_value(inputs, variable, variables, control)
    } else {
        value_evaluator::variable_string_function_value(inputs, variable, variables, control)
    };
    Some(expected.and_then(|expected| {
        evaluate_child_attribute_equals(
            inputs,
            context,
            child_name,
            attribute_name,
            &expected,
            control,
        )
    }))
}

fn evaluate_child_attribute_equals(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    child_name: &ExpandedName,
    attribute_name: &ExpandedName,
    expected: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    for child in source.children(context) {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if source.kind(*child) != NodeKind::Element || source.name(*child) != Some(child_name) {
            continue;
        }
        for attribute in source.attributes(*child) {
            control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            if source.name(*attribute) == Some(attribute_name)
                && source.string_value(*attribute) == expected
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn evaluate_xslt10_context_position_modulo_variable(
    inputs: &SequenceInputs<'_>,
    focus: Option<SequenceFocus>,
    divisor: &str,
    location: &crate::xdm::owned_tree_experiment::SourceLocation,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let focus = focus.ok_or_else(|| {
        failure_at(
            "XPDY0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            "position() requires a dynamic focus",
        )
    })?;
    let divisor = value_evaluator::xslt10_variable_number(inputs, divisor, variables, control)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let position = focus
        .position
        .to_string()
        .parse::<f64>()
        .expect("a usize lexical always converts to f64");
    let remainder = position % divisor;
    Ok(remainder != 0.0 && !remainder.is_nan())
}

fn evaluate_xslt10_context_translate_starts_with(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expression: &crate::xslt::golden_semantics_experiment::Xslt10ContextTranslateStartsWith,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let value = source
        .string_value_controlled(context, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    control
        .charge(WorkDomain::XPathOperation, 2)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if expression.prefix.is_empty() {
        return Ok(true);
    }
    let translate = crate::xpath::static_string_experiment::character_translation(
        &expression.search,
        &expression.replacement,
    );
    let mut source_chars = value.chars();
    for expected in expression.prefix.chars() {
        loop {
            let Some(ch) = source_chars.next() else {
                return Ok(false);
            };
            // Deletions can consume the entire source without emitting a scalar.
            control
                .poll_cancellation(WorkDomain::XPathOperation)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            if let Some(mapped) = translate(ch) {
                if mapped != expected {
                    return Ok(false);
                }
                break;
            }
        }
    }
    Ok(true)
}

fn evaluate_xslt10_variable_string_length_comparison(
    inputs: &SequenceInputs<'_>,
    string_variable: &str,
    operator: FocusComparison,
    numeric_variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let length = value_evaluator::xslt10_variable_string_length(
        inputs,
        string_variable,
        variables,
        control,
    )?;
    let numeric =
        value_evaluator::xslt10_variable_number(inputs, numeric_variable, variables, control)?;
    let length = length
        .to_string()
        .parse::<f64>()
        .expect("usize lexical values are valid XPath doubles");
    Ok(compare_xpath_numbers(length, operator, numeric))
}

fn compare_xpath_numbers(left: f64, operator: FocusComparison, right: f64) -> bool {
    let ordering = left.partial_cmp(&right);
    match operator {
        FocusComparison::NotEqual => ordering != Some(std::cmp::Ordering::Equal),
        FocusComparison::LessThan => ordering == Some(std::cmp::Ordering::Less),
        FocusComparison::LessThanOrEqual => matches!(
            ordering,
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        ),
        FocusComparison::GreaterThan => ordering == Some(std::cmp::Ordering::Greater),
        FocusComparison::GreaterThanOrEqual => matches!(
            ordering,
            Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
        ),
    }
}

fn evaluate_xslt10_variable_numeric_comparison(
    inputs: &SequenceInputs<'_>,
    left: &str,
    operator: FocusComparison,
    right: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    value_evaluator::xslt10_variable_pair_relation(
        inputs, left, right, operator, variables, control,
    )
}

fn evaluate_xslt10_numeric_boolean(
    inputs: &SequenceInputs<'_>,
    expression: &BooleanExpression,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Option<Result<bool, ExecutionFailure>> {
    match expression {
        BooleanExpression::Xslt10VariableNumericComparison {
            left,
            operator,
            right,
        } => Some(evaluate_xslt10_variable_numeric_comparison(
            inputs, left, *operator, right, variables, control,
        )),
        BooleanExpression::Xslt10VariableNumericLiteralComparison {
            variable,
            operator,
            value_bits,
        } => Some(value_evaluator::xslt10_variable_number_relation(
            inputs,
            variable,
            f64::from_bits(*value_bits),
            *operator,
            variables,
            control,
        )),
        _ => None,
    }
}

fn evaluate_identity_boolean(
    inputs: &SequenceInputs<'_>,
    expression: &BooleanExpression,
    context: Option<NodeId>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Option<bool>, ExecutionFailure> {
    let value = match expression {
        BooleanExpression::NodeIdentityEqual { left, right }
        | BooleanExpression::Xslt10FirstNodeIdentityEqual { left, right } => {
            evaluate_node_identity_equal(
                inputs,
                left,
                right,
                context,
                matches!(
                    expression,
                    BooleanExpression::Xslt10FirstNodeIdentityEqual { .. }
                ),
                control,
            )?
        }
        BooleanExpression::RootIdentityEqualsVariable { path, variable } => {
            evaluate_root_identity_equals_variable(
                inputs, path, variable, variables, context, control,
            )?
        }
        BooleanExpression::TemporaryRootIdentityEqual {
            variable,
            descendant_local,
        } => evaluate_temporary_root_identity_equal(
            inputs,
            variable,
            descendant_local,
            variables,
            control,
        )?,
        BooleanExpression::DocumentRootIdentityEqual { left, right } => {
            let left = dynamic_document::document_root_identity(inputs, left, control)?;
            let right = dynamic_document::document_root_identity(inputs, right, control)?;
            left == right
        }
        _ => return Ok(None),
    };
    Ok(Some(value))
}

fn evaluate_boolean_logic(
    inputs: &SequenceInputs<'_>,
    expression: &BooleanExpression,
    context: BooleanNodeFocus<'_>,
    focus: Option<SequenceFocus>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
    #[cfg(test)] location: Option<&SourceLocation>,
) -> Result<bool, ExecutionFailure> {
    if let BooleanExpression::Not(operand) = expression {
        return evaluate_boolean_at(
            inputs,
            operand,
            context,
            focus,
            variables,
            control,
            #[cfg(test)]
            location,
        )
        .map(|value| !value);
    }
    let (left, right, conjunction) = match expression {
        BooleanExpression::And { left, right } => (left.as_ref(), right.as_ref(), true),
        BooleanExpression::Or { left, right } => (left.as_ref(), right.as_ref(), false),
        _ => unreachable!("boolean composition helper receives only and/or expressions"),
    };
    let left = evaluate_boolean_at(
        inputs,
        left,
        context,
        focus,
        variables,
        control,
        #[cfg(test)]
        location,
    )?;
    match (conjunction, left) {
        (true, false) => Ok(false),
        (false, true) => Ok(true),
        _ => evaluate_boolean_at(
            inputs,
            right,
            context,
            focus,
            variables,
            control,
            #[cfg(test)]
            location,
        ),
    }
}

fn node_exists(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    evaluate_location_path_controlled(source, context, path, control)
        .map(|nodes| !nodes.is_empty())
        .map_err(|failure| control_failure(failure, inputs.request_id))
}

fn evaluate_context_position_not_equal_size(
    inputs: &SequenceInputs<'_>,
    focus: Option<SequenceFocus>,
    location: &crate::xdm::owned_tree_experiment::SourceLocation,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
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
    Ok(focus.position != focus.size)
}

fn evaluate_context_focus_equality(
    inputs: &SequenceInputs<'_>,
    focus: Option<SequenceFocus>,
    left: FocusEqualityOperand,
    right: FocusEqualityOperand,
    location: &crate::xdm::owned_tree_experiment::SourceLocation,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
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
    Ok(focus_operand_value(focus, left) == focus_operand_value(focus, right))
}

fn evaluate_context_focus_comparison(
    inputs: &SequenceInputs<'_>,
    focus: Option<SequenceFocus>,
    left: FocusEqualityOperand,
    operator: FocusComparison,
    right: FocusEqualityOperand,
    location: &crate::xdm::owned_tree_experiment::SourceLocation,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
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
    let left = focus_operand_value(focus, left);
    let right = focus_operand_value(focus, right);
    Ok(match operator {
        FocusComparison::NotEqual => left != right,
        FocusComparison::LessThan => left < right,
        FocusComparison::LessThanOrEqual => left <= right,
        FocusComparison::GreaterThan => left > right,
        FocusComparison::GreaterThanOrEqual => left >= right,
    })
}

fn focus_operand_value(focus: SequenceFocus, operand: FocusEqualityOperand) -> usize {
    match operand {
        FocusEqualityOperand::Position => focus.position,
        FocusEqualityOperand::Size => focus.size,
        FocusEqualityOperand::CeilingHalfSize => focus.size / 2 + focus.size % 2,
        FocusEqualityOperand::Static(value) => value,
    }
}

fn evaluate_context_position_boolean(
    inputs: &SequenceInputs<'_>,
    expression: &BooleanExpression,
    focus: Option<SequenceFocus>,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    match expression {
        BooleanExpression::ContextFocusEquals {
            left,
            right,
            location,
        } => evaluate_context_focus_equality(inputs, focus, *left, *right, location, control),
        BooleanExpression::ContextFocusCompares {
            left,
            operator,
            right,
            location,
        } => evaluate_context_focus_comparison(
            inputs, focus, *left, *operator, *right, location, control,
        ),
        BooleanExpression::ContextPositionNotEqualSize(location) => {
            evaluate_context_position_not_equal_size(inputs, focus, location, control)
        }
        BooleanExpression::ContextPositionModuloEquals {
            divisor,
            remainder,
            location,
        } => evaluate_context_position_modulo_equality(
            inputs, focus, *divisor, *remainder, location, control,
        ),
        _ => unreachable!("position expressions are selected before this helper"),
    }
}

fn evaluate_context_position_modulo_equality(
    inputs: &SequenceInputs<'_>,
    focus: Option<SequenceFocus>,
    divisor: usize,
    remainder: usize,
    location: &crate::xdm::owned_tree_experiment::SourceLocation,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let focus = focus.ok_or_else(|| {
        failure_at(
            "XPDY0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            location.clone(),
            "position() requires a dynamic focus",
        )
    })?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    Ok(focus.position % divisor == remainder)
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
    runtime_context::source_node_identities_equal(
        source,
        context,
        left,
        right,
        first_in_document_order,
        inputs.request_id,
        control,
    )
}

fn evaluate_context_language_matches(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    language: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    crate::xpath::language_experiment::evaluate(source, context, language, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))
}

fn evaluate_node_numeric_less_than(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    expected: f64,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let nodes = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    for node in nodes {
        let actual = source
            .string_value_controlled(node, control)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(&actual)
            .is_some_and(|actual| actual < expected)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn count_path_eq(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    expected: usize,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let count = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?
        .len();
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    Ok(count == expected)
}

fn evaluate_node_string_equals(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    expected: &str,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let nodes = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    for node in nodes {
        let actual = source
            .string_value_controlled(node, control)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if actual == expected {
            return Ok(true);
        }
    }
    Ok(false)
}

fn evaluate_variable_string_equality(
    inputs: &SequenceInputs<'_>,
    operands: [&str; 2],
    comparison: StringComparison,
    explicit_legacy_strings: bool,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    // Explicit legacy string() converts a node-set's first node. Bare equality
    // must not acquire that meaning; modern cardinality rules are separate too.
    let convert = if explicit_legacy_strings {
        value_evaluator::xslt10_variable_string_value
    } else {
        variable_string_value
    };
    let left = convert(inputs, operands[0], variables, control)?;
    let right = convert(inputs, operands[1], variables, control)?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    Ok(match comparison {
        StringComparison::Codepoint => left == right,
        StringComparison::HtmlAsciiCaseInsensitive => left.eq_ignore_ascii_case(&right),
    })
}

fn variable_string_value(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    if let Some(value) = variables.atomics.get(variable) {
        return Ok(value.lexical().to_owned());
    }
    if variables.allows_global_fallback(variable)
        && let Some(value) = inputs.globals.atomics.get(variable)
    {
        return Ok(value.lexical().to_owned());
    }
    #[cfg(test)]
    if variables.temporary_tree(inputs.globals, variable).is_none()
        && variables.allows_global_fallback(variable)
        && let Some(reader) = &inputs.globals.demand_string_reference
        && let Some(value) = reader.read(variable, None, true, control)?
    {
        return Ok(value);
    }
    let tree = variables
        .temporary_tree(inputs.globals, variable)
        .ok_or_else(|| {
            failure(
                "FXRT0002",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("unbound string-compatible variable: ${variable}"),
            )
        })?;
    runtime_context::temporary_tree_string_value(tree, inputs.request_id, control)
}

fn node_name_path_equals(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    local: &str,
    comparison: StringComparison,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let nodes = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    // The compiler supplies an NCName literal. name(path) uses the first node
    // in document order, and an unprefixed name may have a default namespace.
    // Keep full charged selection; do not turn this string comparison into an
    // existential node-set comparison or allocate a temporary QName string.
    Ok(nodes.first().is_some_and(|node| {
        source.prefix(*node).is_none()
            && source.name(*node).is_some_and(|name| match comparison {
                StringComparison::Codepoint => name.local == local,
                StringComparison::HtmlAsciiCaseInsensitive => {
                    name.local.eq_ignore_ascii_case(local)
                }
            })
    }))
}

fn evaluate_context_node_name_equals(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expected: &str,
    comparison: StringComparison,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let actual = source.name(context).map_or_else(String::new, |name| {
        source.prefix(context).map_or_else(
            || name.local.clone(),
            |prefix| format!("{prefix}:{}", name.local),
        )
    });
    Ok(match comparison {
        StringComparison::Codepoint => actual == expected,
        StringComparison::HtmlAsciiCaseInsensitive => actual.eq_ignore_ascii_case(expected),
    })
}

fn evaluate_variable_integer_equality(
    inputs: &SequenceInputs<'_>,
    test: &crate::xslt::golden_semantics_experiment::EqualityTest,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if test.xslt10_compatibility {
        return value_evaluator::xslt10_variable_integer_equality(
            inputs,
            &test.variable,
            test.integer,
            variables,
            control,
        );
    }
    let value = variables.atomics.get(&test.variable).ok_or_else(|| {
        failure(
            "FXRT0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            format!("unbound variable: ${}", test.variable),
        )
    })?;
    Ok(value.lexical().trim().parse::<i64>() == Ok(test.integer))
}

fn evaluate_variable_effective_boolean_value(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    evaluate_variable_effective_boolean_value_at(
        inputs,
        variable,
        variables,
        control,
        #[cfg(test)]
        None,
    )
}

fn evaluate_variable_effective_boolean_value_at(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
    #[cfg(test)] location: Option<&SourceLocation>,
) -> Result<bool, ExecutionFailure> {
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if let Some(value) = variables.atomics.get(variable) {
        return atomic_effective_boolean_value(value, inputs.request_id);
    }
    if variables.allows_global_fallback(variable)
        && let Some(owner) = inputs.initializing_globals
    {
        return owner.read_effective_boolean(variable, control);
    }
    if variables.allows_global_fallback(variable)
        && let Some(value) =
            runtime_context::completed_global_boolean(inputs.globals, variable, inputs.request_id)?
    {
        return Ok(value);
    }
    if let Some(nodes) = variables.source_nodes(inputs.globals, variable) {
        return Ok(!nodes.is_empty());
    }
    if let Some(values) = variables.detached_source_node_strings(variable) {
        return Ok(!values.is_empty());
    }
    if variables.temporary_trees.contains_key(variable) {
        return Ok(true);
    }
    if let Some(values) = variables.atomic_sequences.get(variable) {
        return match values.as_slice() {
            [] => Ok(false),
            [value] => atomic_effective_boolean_value(value, inputs.request_id),
            _ => Err(invalid_effective_boolean_value(inputs.request_id)),
        };
    }
    #[cfg(test)]
    if variables.allows_global_fallback(variable)
        && let Some(reader) = &inputs.globals.demand_boolean_reference
        && let Some(value) = reader.read(variable, location, control)?
    {
        return Ok(value);
    }
    Err(failure(
        "FXRT0002",
        FailureCategory::Invalid,
        Some(inputs.request_id),
        format!("unbound variable: ${variable}"),
    ))
}

fn ensure_variable_is_bound(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    variables: &RuntimeVariables,
) -> Result<(), ExecutionFailure> {
    let is_bound = variables.atomics.contains_key(variable)
        || variables.atomic_sequences.contains_key(variable)
        || variables.source_nodes.contains_key(variable)
        || variables
            .retained_source(inputs.globals, variable)
            .is_some()
        || variables.detached_source_node_strings(variable).is_some()
        || variables.temporary_trees.contains_key(variable)
        || inputs.globals.atomics.contains_key(variable)
        || inputs.globals.empty_sequences.contains(variable)
        || inputs.globals.nodes.contains_key(variable)
        || inputs.globals.temporary_trees.contains_key(variable);
    if is_bound {
        return Ok(());
    }
    Err(failure(
        "FXRT0002",
        FailureCategory::Invalid,
        Some(inputs.request_id),
        format!("unbound variable: ${variable}"),
    ))
}

fn atomic_effective_boolean_value(
    value: &AtomicValue,
    request_id: &str,
) -> Result<bool, ExecutionFailure> {
    match value.atomic_type() {
        BuiltinAtomicType::String | BuiltinAtomicType::UntypedAtomic => {
            Ok(!value.lexical().is_empty())
        }
        BuiltinAtomicType::Boolean => Ok(matches!(value.lexical(), "true" | "1")),
        BuiltinAtomicType::Integer
        | BuiltinAtomicType::Decimal
        | BuiltinAtomicType::Float
        | BuiltinAtomicType::Double => value
            .lexical()
            .parse::<f64>()
            .map(|number| number != 0.0 && !number.is_nan())
            .map_err(|_| invalid_effective_boolean_value(request_id)),
        _ => Err(invalid_effective_boolean_value(request_id)),
    }
}

fn invalid_effective_boolean_value(request_id: &str) -> ExecutionFailure {
    failure(
        "FORG0006",
        FailureCategory::Invalid,
        Some(request_id),
        "the variable value has no effective boolean value",
    )
}

fn evaluate_context_string_equals(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expected: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    source
        .string_value_controlled(context, control)
        .map(|actual| actual == expected)
        .map_err(|failure| control_failure(failure, inputs.request_id))
}

fn evaluate_xslt10_context_number_is_nan(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let lexical = source
        .string_value_controlled(context, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    control
        .charge(WorkDomain::XPathOperation, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    Ok(crate::xpath::constant_boolean_experiment::parse_xpath10_numeric_string(&lexical).is_none())
}

fn evaluate_context_string_length(
    inputs: &SequenceInputs<'_>,
    context: Option<NodeId>,
    expected: usize,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let actual = source
        .string_value_controlled(context, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let length = actual.chars().count();
    control
        .charge(WorkDomain::XPathOperation, length.max(1))
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    Ok(length == expected)
}

fn evaluate_temporary_root_identity_equal(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    descendant_local: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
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
    let document =
        runtime_context::temporary_document_identity(tree, None, inputs.request_id, control)?;
    let descendant = runtime_context::temporary_document_identity(
        tree,
        Some(descendant_local),
        inputs.request_id,
        control,
    )?;
    Ok(document.is_some() && document == descendant)
}

fn evaluate_root_identity_equals_variable(
    inputs: &SequenceInputs<'_>,
    path: &crate::xpath::path_experiment::LocationPath,
    variable: &str,
    variables: &RuntimeVariables,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    let nodes = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    let [node] = nodes.as_slice() else {
        return Err(failure(
            "XPTY0004",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            "root() requires a single node in this identity comparison",
        ));
    };
    let mut root = *node;
    loop {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        let Some(parent) = source.parent(root) else {
            break;
        };
        root = parent;
    }
    let expected = variables.atomics.get(variable).ok_or_else(|| {
        failure(
            "FXRT0002",
            FailureCategory::Invalid,
            Some(inputs.request_id),
            format!("unbound variable: ${variable}"),
        )
    })?;
    Ok(expected.lexical()
        == runtime_context::source_node_identity_in_context(inputs, source, root, control)?)
}

fn execute_variable_binding(
    inputs: &SequenceInputs<'_>,
    name: &str,
    select: &CastExpression,
    context: Option<NodeId>,
    control: &mut InvocationControl,
) -> Result<AtomicValue, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, context)?;
    evaluate_cast(select, source, context, control).map_err(|evaluation_failure| {
        match evaluation_failure {
            CastEvaluationFailure::Control(control) => control_failure(control, inputs.request_id),
            CastEvaluationFailure::InvalidValue => failure(
                "FXRT0006",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("the value selected for ${name} cannot be cast to its target type"),
            ),
        }
    })
}

fn materialize_integer_range(
    start: i64,
    end: i64,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Vec<AtomicValue>, ExecutionFailure> {
    let mut values = Vec::new();
    if start > end {
        return Ok(values);
    }
    let mut value = start;
    loop {
        control
            .charge(WorkDomain::XPathOperation, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        values.push(AtomicValue::from_validated_lexical(
            BuiltinAtomicType::Integer,
            value.to_string(),
        ));
        if value == end {
            break;
        }
        value = value.checked_add(1).ok_or_else(|| {
            failure(
                "FXRT0007",
                FailureCategory::Invalid,
                Some(request_id),
                "integer range overflowed during materialization",
            )
        })?;
    }
    Ok(values)
}

fn variable_atomic_values<'a>(
    variables: &'a RuntimeVariables,
    name: &str,
    request_id: &str,
) -> Result<Vec<&'a AtomicValue>, ExecutionFailure> {
    if let Some(value) = variables.atomics.get(name) {
        return Ok(vec![value]);
    }
    if let Some(values) = variables.atomic_sequences.get(name) {
        return Ok(values.iter().collect());
    }
    Err(failure(
        "FXRT0002",
        FailureCategory::Invalid,
        Some(request_id),
        format!("unbound variable: ${name}"),
    ))
}

fn copied_attribute(
    name: &ExpandedName,
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<ResultAttribute, ExecutionFailure> {
    control
        .charge(WorkDomain::ResultNode, 1)
        .and_then(|()| control.charge(WorkDomain::ResultTextByte, value.len()))
        .map_err(|failure| control_failure(failure, request_id))?;
    Ok(ResultAttribute {
        name: name.clone(),
        value: value.to_owned(),
    })
}

fn copy_source_node(
    source: &Document,
    request_id: &str,
    node: NodeId,
    recover_unattached_attributes: bool,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    match source.kind(node) {
        NodeKind::Document => {
            let mut copied = Vec::new();
            for child in source.children(node).iter().copied() {
                copied.extend(copy_source_node(
                    source,
                    request_id,
                    child,
                    recover_unattached_attributes,
                    control,
                )?);
            }
            Ok(copied)
        }
        NodeKind::Element => {
            control
                .charge(WorkDomain::ResultNode, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            let mut children = Vec::new();
            for child in source.children(node).iter().copied() {
                children.extend(copy_source_node(
                    source,
                    request_id,
                    child,
                    recover_unattached_attributes,
                    control,
                )?);
            }
            let attributes = source
                .attributes(node)
                .iter()
                .map(|attribute| {
                    copied_attribute(
                        source
                            .name(*attribute)
                            .expect("source attribute has a name"),
                        source
                            .value(*attribute)
                            .expect("source attribute has a value"),
                        request_id,
                        control,
                    )
                })
                .collect::<Result<Vec<_>, ExecutionFailure>>()?;
            Ok(vec![ResultNode::Element {
                name: source
                    .name(node)
                    .expect("source element nodes have names")
                    .clone(),
                namespaces: source.in_scope_namespaces(node).into(),
                attributes,
                children,
            }])
        }
        NodeKind::Text => {
            let mut copied = Vec::new();
            append_text(
                &mut copied,
                source.value(node).unwrap_or_default(),
                request_id,
                control,
            )?;
            Ok(copied)
        }
        NodeKind::Attribute => Ok(vec![result_tree::pending_attribute(
            copied_attribute(
                source.name(node).expect("source attribute has a name"),
                source.value(node).expect("source attribute has a value"),
                request_id,
                control,
            )?,
            recover_unattached_attributes,
        )]),
        NodeKind::Comment => Ok(vec![construct_comment(
            source.value(node).unwrap_or_default(),
            request_id,
            control,
        )?]),
        NodeKind::ProcessingInstruction => Ok(vec![construct_processing_instruction(
            &source
                .name(node)
                .expect("source processing instruction has a target")
                .local,
            source.value(node).unwrap_or_default(),
            request_id,
            control,
        )?]),
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "the exhaustive private apply-selection dispatch remains one semantic ownership point"
)]
fn select_apply_nodes(
    inputs: &SequenceInputs<'_>,
    select: Option<&ApplySelection>,
    context: NodeId,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let source = inputs.source.expect("apply selection requires a source");
    let Some(select) = select else {
        return Ok(source.children(context).to_vec());
    };
    match select {
        ApplySelection::LocationPath(path) => {
            evaluate_location_path_controlled(source, context, path, control)
                .map_err(|failure| control_failure(failure, inputs.request_id))
        }
        ApplySelection::QualifiedPath(_) => Err(failure(
            "FXRT0007",
            FailureCategory::Unsupported,
            Some(inputs.request_id),
            "qualified namespace selection requires qualified focus execution",
        )),
        ApplySelection::LiteralDocumentRoot(_)
        | ApplySelection::LiteralDocumentChildren { .. }
        | ApplySelection::LiteralDocumentDescendants { .. }
        | ApplySelection::LiteralDocumentPath { .. }
        | ApplySelection::Xslt10LiteralDocumentVariableFilteredPath { .. }
        | ApplySelection::Xslt10SourceDocumentsDescendants { .. }
        | ApplySelection::Xslt10SourceDocumentsChildren { .. }
        | ApplySelection::Xslt10SourceDocumentsPath { .. } => {
            unreachable!("literal document selection is dispatched before source selection")
        }
        ApplySelection::Xslt10IdLookup(lookup) => {
            let variable_value =
                if let crate::xslt::golden_semantics_experiment::Xslt10IdArgument::Variable(name) =
                    &lookup.argument
                {
                    Some(value_evaluator::xslt10_variable_string_value(
                        inputs, name, variables, control,
                    )?)
                } else {
                    None
                };
            id_lookup::select(
                inputs.source.expect("ID lookup requires a source"),
                context,
                lookup,
                variable_value.as_deref(),
                inputs.request_id,
                control,
            )
        }
        ApplySelection::Xslt10KeyLookup(lookup) => {
            key_lookup::select(inputs, lookup, Some(context), variables, control)
        }
        ApplySelection::Xslt10MuenchianKeyGroup { selection, first } => {
            select_xslt10_muenchian_key_group(
                inputs, source, context, selection, first, variables, control,
            )
        }
        ApplySelection::Xslt10KeyUnion(lookups) => {
            source_unions::select_keys(inputs, lookups, context, variables, control)
        }
        ApplySelection::Xslt10MixedUnion(alternatives) => {
            source_unions::select_mixed(inputs, alternatives, context, variables, control)
        }
        ApplySelection::PathUnion(alternatives) => {
            evaluate_source_path_union(inputs, source, context, alternatives, control)
        }
        ApplySelection::Xslt10PathUnionPosition {
            alternatives,
            position,
        } => select_xslt10_path_union_position(
            inputs,
            source,
            context,
            alternatives,
            *position,
            control,
        ),
        ApplySelection::VariablePathUnion {
            variable,
            alternatives,
        } => evaluate_variable_path_union(
            inputs,
            source,
            context,
            variable,
            alternatives,
            variables,
            control,
        ),
        ApplySelection::SourceVariablePath { variable, path } => {
            bound_variable_path::evaluate_eligible_path(
                inputs, source, variable, path, variables, control,
            )
        }
        ApplySelection::Xslt10VariableNodeSetComparisonPath {
            selection,
            variable,
            comparison,
        } => select_xslt10_variable_node_set_comparison(
            inputs, context, selection, variable, comparison, variables, control,
        ),
        ApplySelection::ChildElement(name) => {
            select_child_elements(source, context, name, inputs.request_id, control)
        }
        ApplySelection::DescendantElement(name) => {
            select_descendant_apply_nodes(inputs, source, context, name, control)
        }
        ApplySelection::ChildNodes(node_test) => {
            select_child_nodes(source, context, *node_test, inputs.request_id, control)
        }
        ApplySelection::Attribute(name) => {
            select_attribute(source, context, name, inputs.request_id, control)
        }
        ApplySelection::VariableFilteredElementPath(path) => variable_filtered_path::select(
            source,
            context,
            path,
            &variables.atomics,
            inputs.request_id,
            control,
        ),
        selection @ (ApplySelection::Xslt10ChildrenOfSameNameElementsAsCurrent
        | ApplySelection::Xslt10ChildrenOfSameNameElementsAsVariable(_)) => {
            select_xslt10_children_of_named_elements(
                inputs, source, context, selection, variables, control,
            )
        }
        ApplySelection::VariableSequence(name) => source_variable_nodes(inputs, name, variables),
        selection @ (ApplySelection::Xslt10VariablePosition { .. }
        | ApplySelection::Xslt10VariableNodePosition { .. }
        | ApplySelection::Xslt10VariableUnionPosition { .. }) => {
            select_xslt10_variable_position_nodes(inputs, source, selection, variables, control)
        }
        ApplySelection::GlobalTemporaryChildren(_)
        | ApplySelection::TemporaryPath { .. }
        | ApplySelection::AtomicIntegerRange { .. } => {
            unreachable!("temporary-tree selection is dispatched before source selection")
        }
    }
}

fn select_xslt10_muenchian_key_group(
    inputs: &SequenceInputs<'_>,
    source: &Document,
    context: NodeId,
    selection: &crate::xslt::golden_semantics_experiment::Xslt10MuenchianSelection,
    first: &Xslt10KeyLookup,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let candidates = match selection {
        crate::xslt::golden_semantics_experiment::Xslt10MuenchianSelection::LocationPath(path) => {
            evaluate_location_path_controlled(source, context, path, control)
                .map_err(|failure| control_failure(failure, inputs.request_id))?
        }
        crate::xslt::golden_semantics_experiment::Xslt10MuenchianSelection::KeyLookup(lookup) => {
            key_lookup::select(inputs, lookup, Some(context), variables, control)?
        }
    };
    key_lookup::retain_muenchian_first(inputs, first, candidates, variables, control)
}

fn select_xslt10_children_of_named_elements(
    inputs: &SequenceInputs<'_>,
    source: &Document,
    context: NodeId,
    selection: &ApplySelection,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    match selection {
        ApplySelection::Xslt10ChildrenOfSameNameElementsAsCurrent => {
            xslt10_current_name::select_children_of_same_name_elements(
                source,
                context,
                inputs.request_id,
                control,
            )
        }
        ApplySelection::Xslt10ChildrenOfSameNameElementsAsVariable(variable) => {
            let expected_name = value_evaluator::xslt10_variable_string_value(
                inputs, variable, variables, control,
            )?;
            xslt10_current_name::select_children_of_named_elements(
                source,
                &expected_name,
                inputs.request_id,
                control,
            )
        }
        _ => unreachable!("name-selected child dispatch accepts only XSLT 1.0 name plans"),
    }
}

fn select_descendant_apply_nodes(
    inputs: &SequenceInputs<'_>,
    source: &Document,
    context: NodeId,
    name: &ExpandedName,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let mut selected = Vec::new();
    select_descendant_elements(
        source,
        context,
        name,
        inputs.request_id,
        control,
        &mut selected,
    )?;
    Ok(selected)
}

fn select_xslt10_path_union_position(
    inputs: &SequenceInputs<'_>,
    source: &Document,
    context: NodeId,
    alternatives: &[crate::xpath::path_experiment::LocationPath],
    position: crate::xslt::golden_semantics_experiment::Xslt10NodePosition,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let selected = evaluate_source_path_union(inputs, source, context, alternatives, control)?;
    Ok(select_xslt10_node_position(&selected, position)
        .into_iter()
        .collect())
}

fn select_xslt10_node_position(
    nodes: &[NodeId],
    position: crate::xslt::golden_semantics_experiment::Xslt10NodePosition,
) -> Option<NodeId> {
    match position {
        crate::xslt::golden_semantics_experiment::Xslt10NodePosition::Index(position) => {
            nodes.get(position.saturating_sub(1)).copied()
        }
        crate::xslt::golden_semantics_experiment::Xslt10NodePosition::Last => nodes.last().copied(),
        crate::xslt::golden_semantics_experiment::Xslt10NodePosition::LastMinus(offset) => nodes
            .len()
            .checked_sub(offset.saturating_add(1))
            .and_then(|index| nodes.get(index).copied()),
    }
}

fn select_attribute(
    source: &Document,
    context: NodeId,
    name: &ExpandedName,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let mut selected = Vec::new();
    for attribute in source.attributes(context).iter().copied() {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source.name(attribute) == Some(name) {
            selected.push(attribute);
        }
    }
    Ok(selected)
}

fn select_xslt10_variable_position_nodes(
    inputs: &SequenceInputs<'_>,
    source: &Document,
    selection: &ApplySelection,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    match selection {
        ApplySelection::Xslt10VariablePosition {
            variable,
            position_variable,
        } => {
            select_xslt10_variable_position(inputs, variable, position_variable, variables, control)
        }
        ApplySelection::Xslt10VariableNodePosition { variable, position } => {
            select_xslt10_variable_node_position(inputs, variable, *position, variables, control)
        }
        ApplySelection::Xslt10VariableUnionPosition {
            variables: names,
            position,
        } => select_xslt10_variable_union_position(
            inputs, source, names, *position, variables, control,
        ),
        _ => unreachable!("variable-position dispatch receives only typed position selections"),
    }
}

fn select_xslt10_variable_position(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    position_variable: &str,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    Ok(value_evaluator::xslt10_variable_position_source_node(
        inputs,
        variable,
        position_variable,
        variables,
        control,
    )?
    .into_iter()
    .collect())
}

fn select_xslt10_variable_node_position(
    inputs: &SequenceInputs<'_>,
    variable: &str,
    position: crate::xslt::golden_semantics_experiment::Xslt10NodePosition,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    Ok(value_evaluator::xslt10_variable_node_position_source_node(
        inputs, variable, position, variables, control,
    )?
    .into_iter()
    .collect())
}

fn select_xslt10_variable_union_position(
    inputs: &SequenceInputs<'_>,
    source: &Document,
    names: &[String],
    position: crate::xslt::golden_semantics_experiment::Xslt10NodePosition,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let mut selected = Vec::new();
    for name in names {
        selected.extend(source_variable_nodes(inputs, name, variables)?);
    }
    control
        .charge(WorkDomain::XPathOperation, selected.len().saturating_add(1))
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    selected.sort_unstable_by_key(|node| source.document_order(*node));
    selected.dedup();
    let selected = select_xslt10_node_position(&selected, position);
    Ok(selected.into_iter().collect())
}

fn select_child_nodes(
    source: &Document,
    context: NodeId,
    node_test: NodeTest,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let mut selected = Vec::new();
    for child in source.children(context).iter().copied() {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        let matches = match node_test {
            NodeTest::Comment => source.kind(child) == NodeKind::Comment,
            NodeTest::ProcessingInstruction => {
                source.kind(child) == NodeKind::ProcessingInstruction
            }
            NodeTest::AnyNode => true,
        };
        if matches {
            selected.push(child);
        }
    }
    Ok(selected)
}

fn select_child_elements(
    source: &Document,
    context: NodeId,
    name: &ExpandedName,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let mut selected = Vec::new();
    for child in source.children(context).iter().copied() {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source.kind(child) == NodeKind::Element && source.name(child) == Some(name) {
            selected.push(child);
        }
    }
    Ok(selected)
}

fn source_variable_nodes(
    inputs: &SequenceInputs<'_>,
    name: &str,
    variables: &RuntimeVariables,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    variables
        .source_nodes_in_context(inputs, name)?
        .cloned()
        .ok_or_else(|| {
            failure(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("sorted variable selection requires source nodes: ${name}"),
            )
        })
}

fn select_xslt10_variable_node_set_comparison(
    inputs: &SequenceInputs<'_>,
    context: NodeId,
    selection: &crate::xpath::path_experiment::LocationPath,
    variable: &str,
    comparison: &crate::xpath::path_experiment::LocationPath,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let source = inputs
        .source
        .expect("node-set comparison selection requires a source");
    let candidates = evaluate_location_path_controlled(source, context, selection, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if let Some(tree) = variables.temporary_tree(inputs.globals, variable) {
        let value = runtime_context::temporary_tree_string_value(tree, inputs.request_id, control)?;
        let mut selected = Vec::new();
        for candidate in candidates {
            let compared =
                evaluate_location_path_controlled(source, candidate, comparison, control)
                    .map_err(|failure| control_failure(failure, inputs.request_id))?;
            if value_evaluator::source_string_comparison(
                source,
                &compared,
                &value,
                true,
                inputs.request_id,
                control,
            )? {
                selected.push(candidate);
            }
        }
        return Ok(selected);
    }
    let variable_nodes = variables
        .source_nodes_in_context(inputs, variable)?
        .ok_or_else(|| {
            failure(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("node-set comparison requires source nodes: ${variable}"),
            )
        })?;
    let mut selected = Vec::new();
    for candidate in candidates {
        let compared = evaluate_location_path_controlled(source, candidate, comparison, control)
            .map_err(|failure| control_failure(failure, inputs.request_id))?;
        if source_node_sets_have_equal_string_value(
            source,
            variable_nodes,
            &compared,
            inputs.request_id,
            control,
        )? {
            selected.push(candidate);
        }
    }
    Ok(selected)
}

fn source_node_sets_have_equal_string_value(
    source: &Document,
    left: &[NodeId],
    right: &[NodeId],
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    for left_node in left {
        let left_value = source
            .string_value_controlled(*left_node, control)
            .map_err(|failure| control_failure(failure, request_id))?;
        for right_node in right {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            let right_value = source
                .string_value_controlled(*right_node, control)
                .map_err(|failure| control_failure(failure, request_id))?;
            if left_value == right_value {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn evaluate_variable_path_union(
    inputs: &SequenceInputs<'_>,
    source: &Document,
    context: NodeId,
    variable: &str,
    alternatives: &[crate::xpath::path_experiment::LocationPath],
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ExecutionFailure> {
    let mut selected = variables
        .source_nodes_in_context(inputs, variable)?
        .cloned()
        .ok_or_else(|| {
            failure(
                "XPTY0004",
                FailureCategory::Invalid,
                Some(inputs.request_id),
                format!("path union requires a source-node sequence: ${variable}"),
            )
        })?;
    for alternative in alternatives {
        selected.extend(
            evaluate_location_path_controlled(source, context, alternative, control)
                .map_err(|failure| control_failure(failure, inputs.request_id))?,
        );
    }
    selected.sort_unstable_by_key(|node| source.document_order(*node));
    selected.dedup();
    Ok(selected)
}

fn select_descendant_elements(
    source: &Document,
    parent: NodeId,
    name: &ExpandedName,
    request_id: &str,
    control: &mut InvocationControl,
    selected: &mut Vec<NodeId>,
) -> Result<(), ExecutionFailure> {
    for child in source.children(parent).iter().copied() {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source.kind(child) == NodeKind::Element && source.name(child) == Some(name) {
            selected.push(child);
        }
        select_descendant_elements(source, child, name, request_id, control, selected)?;
    }
    Ok(())
}

fn execute_named_call(
    inputs: &SequenceInputs<'_>,
    name: &str,
    arguments: &[TemplateArgument],
    execution: SequenceContext<'_>,
    variables: &RuntimeVariables,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    if execution.call_depth >= MAX_NAMED_TEMPLATE_CALL_DEPTH {
        return Err(failure(
            "FXRT0003",
            FailureCategory::Limit,
            Some(inputs.request_id),
            format!(
                "named-template call depth exceeds private limit {MAX_NAMED_TEMPLATE_CALL_DEPTH}"
            ),
        ));
    }
    let target = inputs
        .program
        .named_templates
        .iter()
        .find(|template| template.name == name)
        .expect("named-template references were validated during compilation");
    if inputs.complete_atomic_frame_clones {
        control.observe_global_atomic_frame_clone(inputs.globals.atomics.len());
    }
    let supplied = evaluate_template_arguments(arguments, variables, inputs, execution, control)?;
    let frame =
        bind_template_parameters(&target.template, &supplied, inputs, execution.node, control)?;
    execute_sequence(
        inputs,
        &target.template.body,
        SequenceContext {
            call_depth: execution.call_depth + 1,
            ..execution
        },
        &frame,
        control,
    )
}

fn apply_template(
    inputs: &SequenceInputs<'_>,
    node: NodeId,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    apply_template_at(inputs, node, mode, parameters, 1, 1, control)
}

fn apply_template_at(
    inputs: &SequenceInputs<'_>,
    node: NodeId,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    focus_position: usize,
    focus_size: usize,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let source = inputs
        .source
        .expect("matched and built-in source templates require a source document");
    control
        .charge(WorkDomain::XsltInstruction, 1)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    if let Some((template_index, template)) = select_template_with_index(
        inputs.program,
        &TemplateSelectionContext {
            program: inputs.program,
            source,
            node,
            mode,
            variables: &inputs.globals.atomics,
            request_id: inputs.request_id,
            document_rooted_matches: &inputs.document_rooted_matches,
        },
        effective_multiple_match_policy(inputs, mode),
        control,
    )? {
        let variables =
            bind_template_parameters(&template.template, parameters, inputs, Some(node), control)?;
        return execute_sequence(
            inputs,
            &template.template.body,
            SequenceContext::for_template_at(
                node,
                mode,
                template_index,
                focus_position,
                focus_size,
            ),
            &variables,
            control,
        );
    }

    apply_builtin_template(inputs, node, mode, parameters, control)
}

fn effective_multiple_match_policy(
    inputs: &SequenceInputs<'_>,
    mode: Option<&str>,
) -> MultipleMatchPolicy {
    if inputs.program.mode_policies.iter().any(|policy| {
        policy.name.as_deref() == mode
            && policy.on_multiple_match == Some(OnMultipleMatchPolicy::Fail)
    }) {
        MultipleMatchPolicy::Error
    } else {
        inputs.multiple_match_policy
    }
}

fn apply_builtin_template(
    inputs: &SequenceInputs<'_>,
    node: NodeId,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    if let Some(mode_policy) = inputs
        .program
        .mode_policies
        .iter()
        .find(|policy| policy.name.as_deref() == mode && policy.on_no_match.is_some())
    {
        if let Some(on_no_match) = mode_policy.on_no_match {
            match on_no_match {
                OnNoMatchPolicy::DeepSkip => {
                    return apply_deep_skip_template(inputs, node, mode, parameters, control);
                }
                OnNoMatchPolicy::Fail => {
                    return Err(failure_at(
                        "XTDE0555",
                        FailureCategory::Invalid,
                        Some(inputs.request_id),
                        mode_policy.location.clone(),
                        "the active mode's on-no-match='fail' policy rejected an unmatched node",
                    ));
                }
                OnNoMatchPolicy::ShallowCopy => {
                    return apply_shallow_copy_template(inputs, node, mode, parameters, control);
                }
                OnNoMatchPolicy::ShallowSkip => {
                    return apply_shallow_skip_template(inputs, node, mode, parameters, control);
                }
                OnNoMatchPolicy::TextOnlyCopy => {
                    return apply_text_only_copy_template(inputs, node, mode, parameters, control);
                }
            }
        }
    }
    apply_text_only_copy_template(inputs, node, mode, parameters, control)
}

fn apply_deep_skip_template(
    inputs: &SequenceInputs<'_>,
    node: NodeId,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let source = inputs
        .source
        .expect("deep-skip built-in templates require a source document");
    if source.kind(node) == NodeKind::Document {
        apply_child_templates(inputs, node, mode, parameters, control)
    } else {
        Ok(Vec::new())
    }
}

fn apply_shallow_skip_template(
    inputs: &SequenceInputs<'_>,
    node: NodeId,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let source = inputs
        .source
        .expect("shallow-skip built-in templates require a source document");
    match source.kind(node) {
        NodeKind::Document | NodeKind::Element => {
            apply_child_templates(inputs, node, mode, parameters, control)
        }
        NodeKind::Text
        | NodeKind::Attribute
        | NodeKind::Comment
        | NodeKind::ProcessingInstruction => Ok(Vec::new()),
    }
}

fn apply_text_only_copy_template(
    inputs: &SequenceInputs<'_>,
    node: NodeId,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let source = inputs
        .source
        .expect("built-in source templates require a source document");
    match source.kind(node) {
        NodeKind::Document | NodeKind::Element => {
            let mut result = Vec::new();
            let children = source.children(node);
            let focus_size = children.len();
            for (offset, child) in children.iter().copied().enumerate() {
                result.extend(apply_template_at(
                    inputs,
                    child,
                    mode,
                    parameters,
                    offset + 1,
                    focus_size,
                    control,
                )?);
            }
            Ok(result)
        }
        NodeKind::Text | NodeKind::Attribute => {
            let mut result = Vec::new();
            append_text(
                &mut result,
                source.value(node).unwrap_or_default(),
                inputs.request_id,
                control,
            )?;
            Ok(result)
        }
        NodeKind::Comment | NodeKind::ProcessingInstruction => Ok(Vec::new()),
    }
}

fn apply_shallow_copy_template(
    inputs: &SequenceInputs<'_>,
    node: NodeId,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let source = inputs
        .source
        .expect("shallow-copy built-in templates require a source document");
    match source.kind(node) {
        NodeKind::Document => apply_child_templates(inputs, node, mode, parameters, control),
        NodeKind::Element => {
            control
                .charge(WorkDomain::ResultNode, 1)
                .map_err(|failure| control_failure(failure, inputs.request_id))?;
            let attributes = source.attributes(node);
            let children = source.children(node);
            let focus_size = attributes.len() + children.len();
            let (attributes, mut generated_children) =
                shallow_copy_attributes(inputs, node, mode, parameters, focus_size, control)?;
            generated_children.extend(apply_child_templates_with_focus(
                inputs,
                node,
                mode,
                parameters,
                source.attributes(node).len(),
                focus_size,
                control,
            )?);
            Ok(vec![ResultNode::Element {
                name: source
                    .name(node)
                    .expect("source element has a name")
                    .clone(),
                namespaces: source.namespace_declarations(node).to_vec().into(),
                attributes,
                children: generated_children,
            }])
        }
        NodeKind::Text => {
            let mut result = Vec::new();
            append_text(
                &mut result,
                source.value(node).unwrap_or_default(),
                inputs.request_id,
                control,
            )?;
            Ok(result)
        }
        NodeKind::ProcessingInstruction => Ok(vec![construct_processing_instruction(
            &source
                .name(node)
                .expect("processing instruction has a target")
                .local,
            source.value(node).unwrap_or_default(),
            inputs.request_id,
            control,
        )?]),
        NodeKind::Attribute => Ok(vec![ResultNode::PendingAttribute(copied_attribute(
            source.name(node).expect("source attribute has a name"),
            source.value(node).expect("source attribute has a value"),
            inputs.request_id,
            control,
        )?)]),
        NodeKind::Comment => Ok(vec![construct_comment(
            source.value(node).unwrap_or_default(),
            inputs.request_id,
            control,
        )?]),
    }
}

fn shallow_copy_attributes(
    inputs: &SequenceInputs<'_>,
    element: NodeId,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    focus_size: usize,
    control: &mut InvocationControl,
) -> Result<(Vec<ResultAttribute>, Vec<ResultNode>), ExecutionFailure> {
    let source = inputs
        .source
        .expect("shallow-copy attributes require a source");
    let mut result_attributes = Vec::new();
    let mut generated_children = Vec::new();
    for (offset, attribute) in source.attributes(element).iter().copied().enumerate() {
        for item in apply_template_at(
            inputs,
            attribute,
            mode,
            parameters,
            offset + 1,
            focus_size,
            control,
        )? {
            match item {
                ResultNode::PendingAttribute(result_attribute) => {
                    if result_attributes
                        .iter()
                        .any(|existing: &ResultAttribute| existing.name == result_attribute.name)
                    {
                        return Err(failure_at(
                            "XTDE0410",
                            FailureCategory::Invalid,
                            Some(inputs.request_id),
                            source.location(attribute).clone(),
                            "shallow-copy attribute templates produced duplicate expanded names",
                        ));
                    }
                    result_attributes.push(result_attribute);
                }
                child => generated_children.push(child),
            }
        }
    }
    Ok((result_attributes, generated_children))
}

fn apply_child_templates(
    inputs: &SequenceInputs<'_>,
    node: NodeId,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let child_count = inputs
        .source
        .expect("built-in traversal requires a source")
        .children(node)
        .len();
    apply_child_templates_with_focus(inputs, node, mode, parameters, 0, child_count, control)
}

#[allow(clippy::too_many_arguments)]
fn apply_child_templates_with_focus(
    inputs: &SequenceInputs<'_>,
    node: NodeId,
    mode: Option<&str>,
    parameters: &BTreeMap<String, InvocationParameter>,
    position_offset: usize,
    focus_size: usize,
    control: &mut InvocationControl,
) -> Result<Vec<ResultNode>, ExecutionFailure> {
    let source = inputs.source.expect("built-in traversal requires a source");
    let mut result = Vec::new();
    let children = source.children(node);
    for (offset, child) in children.iter().copied().enumerate() {
        result.extend(apply_template_at(
            inputs,
            child,
            mode,
            parameters,
            position_offset + offset + 1,
            focus_size,
            control,
        )?);
    }
    Ok(result)
}

fn append_text(
    nodes: &mut Vec<ResultNode>,
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    if value.is_empty() {
        return Ok(());
    }
    charged_text_destination(nodes, value.len(), request_id, control)?.push_str(value);
    Ok(())
}

// A caller with an exact nonzero UTF-8 length can fill the result directly
// after the same coalescing and byte charges as a complete text value.
fn charged_text_destination<'a>(
    nodes: &'a mut Vec<ResultNode>,
    bytes: usize,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<&'a mut String, ExecutionFailure> {
    debug_assert_ne!(bytes, 0);
    let new_node = !matches!(nodes.last(), Some(ResultNode::Text(_)));
    if new_node {
        control
            .charge(WorkDomain::ResultNode, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
    }
    control
        .charge(WorkDomain::ResultTextByte, bytes)
        .map_err(|failure| control_failure(failure, request_id))?;
    if new_node {
        nodes.push(ResultNode::Text(String::with_capacity(bytes)));
    }
    let Some(ResultNode::Text(text)) = nodes.last_mut() else {
        unreachable!("charged text destination")
    };
    Ok(text)
}

fn append_disable_output_escaping_text(
    nodes: &mut Vec<ResultNode>,
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<(), ExecutionFailure> {
    if value.is_empty() {
        return Ok(());
    }
    if !matches!(
        nodes.last(),
        Some(ResultNode::Xslt10DisableOutputEscapingText(_))
    ) {
        control
            .charge(WorkDomain::ResultNode, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
    }
    control
        .charge(WorkDomain::ResultTextByte, value.len())
        .map_err(|failure| control_failure(failure, request_id))?;
    if let Some(ResultNode::Xslt10DisableOutputEscapingText(existing)) = nodes.last_mut() {
        existing.push_str(value);
    } else {
        nodes.push(ResultNode::Xslt10DisableOutputEscapingText(
            value.to_owned(),
        ));
    }
    Ok(())
}

fn construct_processing_instruction(
    target: &str,
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<ResultNode, ExecutionFailure> {
    control
        .charge(WorkDomain::ResultNode, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    control
        .charge(WorkDomain::ResultTextByte, target.len() + value.len())
        .map_err(|failure| control_failure(failure, request_id))?;
    Ok(ResultNode::ProcessingInstruction {
        target: target.to_owned(),
        value: value.to_owned(),
    })
}

fn construct_comment(
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<ResultNode, ExecutionFailure> {
    control
        .charge(WorkDomain::ResultNode, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    control
        .charge(WorkDomain::ResultTextByte, value.len())
        .map_err(|failure| control_failure(failure, request_id))?;
    Ok(ResultNode::Comment(value.to_owned()))
}

#[cfg(test)]
#[path = "golden_runtime_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "golden_runtime_control_tests.rs"]
mod control_phase_tests;

#[cfg(test)]
#[path = "computed_attribute_namespace_tests.rs"]
mod computed_attribute_namespace_tests;

#[cfg(test)]
#[path = "whitespace_view_measurement_tests.rs"]
mod whitespace_view_measurement_tests;

#[cfg(test)]
#[path = "whitespace_view_runtime_tests.rs"]
mod whitespace_view_runtime_tests;

#[cfg(test)]
#[path = "golden_runtime_workflow_tests.rs"]
mod workflow_tests;

#[cfg(test)]
#[path = "xslt30_template_dispatch_tests.rs"]
mod xslt30_template_dispatch_tests;

#[cfg(test)]
#[path = "xslt30_path_tests.rs"]
mod xslt30_path_tests;

#[cfg(test)]
#[path = "xslt30_apply_templates_inventory_tests.rs"]
mod xslt30_apply_templates_inventory_tests;

#[cfg(test)]
#[path = "xslt30_for_inventory_tests.rs"]
mod xslt30_for_inventory_tests;

#[cfg(test)]
#[path = "xslt30_castable_inventory_tests.rs"]
mod xslt30_castable_inventory_tests;
#[cfg(test)]
#[path = "xslt30_data_manipulation_inventory_tests.rs"]
mod xslt30_data_manipulation_inventory_tests;
#[cfg(test)]
#[path = "xslt30_initial_mode_inventory_tests.rs"]
mod xslt30_initial_mode_inventory_tests;

#[cfg(test)]
#[path = "xslt30_output_inventory_tests.rs"]
mod xslt30_output_inventory_tests;

#[cfg(test)]
#[path = "xslt30_include_inventory_tests.rs"]
mod xslt30_include_inventory_tests;

#[cfg(test)]
#[path = "xslt30_mode_qname_tests.rs"]
mod xslt30_mode_qname_tests;

#[cfg(test)]
#[path = "xslt30_strip_space_tests.rs"]
mod xslt30_strip_space_tests;

#[cfg(test)]
#[path = "xslt30_built_in_templates_tests.rs"]
mod xslt30_built_in_templates_tests;

#[cfg(test)]
#[path = "xslt30_deep_equal_inventory_tests.rs"]
mod xslt30_deep_equal_inventory_tests;

#[cfg(test)]
#[path = "xslt30_root_inventory_tests.rs"]
mod xslt30_root_inventory_tests;

#[cfg(test)]
#[path = "xslt30_apply_imports_inventory_tests.rs"]
mod xslt30_apply_imports_inventory_tests;

#[cfg(test)]
#[path = "xslt30_choose_inventory_tests.rs"]
mod xslt30_choose_inventory_tests;

#[cfg(test)]
#[path = "xslt30_call_template_inventory_tests.rs"]
mod xslt30_call_template_inventory_tests;
