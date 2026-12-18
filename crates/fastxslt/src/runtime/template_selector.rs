//! Private compiled-template selection and source-pattern evaluation.

use std::{cell::RefCell, collections::BTreeMap, mem::size_of};

use crate::execution_control_experiment::{InvocationControl, WorkDomain};
use crate::xdm::atomic_value_experiment::AtomicValue;
use crate::xdm::owned_tree_experiment::{Document, NodeId, NodeKind};
use crate::xpath::path_experiment::{PathStep, evaluate_location_path_controlled};
use crate::xslt::golden_semantics_experiment::{
    ChildPresenceTest, MatchBooleanPredicate, MatchNodeTest, MatchPattern, MatchStringPredicate,
    MatchedTemplate, NamedSiblingBoundary, StylesheetProgram,
};

use super::MultipleMatchPolicy;
use super::match_sequence_predicate::{
    evaluate as evaluate_sequence_predicate, required_attribute,
};
use super::runtime_failure::{
    ExecutionFailure, FailureCategory, control_failure, failure, failure_at,
};
use super::variable_filtered_path::{attribute_equals_atomic, matches as matches_variable_path};

pub(super) struct TemplateSelectionContext<'a> {
    pub(super) program: &'a StylesheetProgram,
    pub(super) source: &'a Document,
    pub(super) node: NodeId,
    pub(super) mode: Option<&'a str>,
    pub(super) variables: &'a BTreeMap<String, AtomicValue>,
    pub(super) request_id: &'a str,
    pub(super) document_rooted_matches: &'a RefCell<DocumentRootedMatchCache>,
}

const MAX_DOCUMENT_ROOTED_MATCH_CACHE_BYTES: usize = 1_048_576;
const MAX_DOCUMENT_ROOTED_MATCH_CACHE_ENTRIES: usize = 1_024;

#[derive(Debug, Default)]
pub(super) struct DocumentRootedMatchCache {
    memberships: BTreeMap<usize, Box<[u64]>>,
    retained_membership_bytes: usize,
}

impl DocumentRootedMatchCache {
    fn lookup(&self, template_index: usize, node: NodeId) -> Option<bool> {
        self.memberships.get(&template_index).map(|membership| {
            let index = node.index();
            membership[index / u64::BITS as usize] & (1_u64 << (index % u64::BITS as usize)) != 0
        })
    }

    fn insert(
        &mut self,
        template_index: usize,
        node_count: usize,
        selected: &[NodeId],
    ) -> Option<usize> {
        let word_count = node_count.div_ceil(u64::BITS as usize);
        let retained_bytes = word_count * size_of::<u64>();
        if self.memberships.len() >= MAX_DOCUMENT_ROOTED_MATCH_CACHE_ENTRIES
            || retained_bytes
                > MAX_DOCUMENT_ROOTED_MATCH_CACHE_BYTES
                    .saturating_sub(self.retained_membership_bytes)
        {
            return None;
        }
        let mut membership = vec![0_u64; word_count].into_boxed_slice();
        for node in selected {
            let index = node.index();
            membership[index / u64::BITS as usize] |= 1_u64 << (index % u64::BITS as usize);
        }
        self.memberships.insert(template_index, membership);
        self.retained_membership_bytes += retained_bytes;
        Some(retained_bytes)
    }
}

pub(super) fn select_template_with_index<'a>(
    program: &'a StylesheetProgram,
    selection: &TemplateSelectionContext<'_>,
    multiple_match_policy: MultipleMatchPolicy,
    control: &mut InvocationControl,
) -> Result<Option<(usize, &'a MatchedTemplate)>, ExecutionFailure> {
    let mut selected_template = None;
    let mut selected_semantic_rank = None;
    let mut top_rank_is_ambiguous = false;
    for (index, template) in program.matched_templates.iter().enumerate() {
        control
            .charge_template_candidate()
            .map_err(|failure| control_failure(failure, selection.request_id))?;
        if !accepts_mode(&template.modes, selection.mode)
            || !matches_pattern(index, &template.pattern, selection, control)?
        {
            continue;
        }
        let semantic_rank = (template.import_precedence, template.priority);
        if selected_semantic_rank.is_none_or(|selected| semantic_rank > selected) {
            selected_template = Some((index, template));
            selected_semantic_rank = Some(semantic_rank);
            top_rank_is_ambiguous = false;
        } else if selected_semantic_rank == Some(semantic_rank) {
            selected_template = Some((index, template));
            top_rank_is_ambiguous = true;
        }
    }
    if multiple_match_policy == MultipleMatchPolicy::Error && top_rank_is_ambiguous {
        let (_, selected) = selected_template.expect("an ambiguous top rank has a template");
        return Err(failure_at(
            "XTDE0540",
            FailureCategory::Invalid,
            Some(selection.request_id),
            selected.template.location.clone(),
            "more than one template rule matches at the highest import precedence and priority",
        ));
    }
    Ok(selected_template)
}

pub(super) fn select_next_template<'a>(
    program: &'a StylesheetProgram,
    selection: &TemplateSelectionContext<'_>,
    current_index: usize,
    multiple_match_policy: MultipleMatchPolicy,
    control: &mut InvocationControl,
) -> Result<Option<(usize, &'a MatchedTemplate)>, ExecutionFailure> {
    let current = &program.matched_templates[current_index];
    let current_rank = (current.import_precedence, current.priority, current_index);
    let mut selected_template = None;
    let mut selected_semantic_rank = None;
    let mut top_rank_is_ambiguous = false;
    for (index, template) in program.matched_templates.iter().enumerate() {
        control
            .charge_template_candidate()
            .map_err(|failure| control_failure(failure, selection.request_id))?;
        let rank = (template.import_precedence, template.priority, index);
        let lower_rank = rank < current_rank;
        if !lower_rank
            || !accepts_mode(&template.modes, selection.mode)
            || !matches_pattern(index, &template.pattern, selection, control)?
        {
            continue;
        }
        let semantic_rank = (template.import_precedence, template.priority);
        if selected_semantic_rank.is_none_or(|selected| semantic_rank > selected) {
            selected_template = Some((index, template));
            selected_semantic_rank = Some(semantic_rank);
            top_rank_is_ambiguous = false;
        } else if selected_semantic_rank == Some(semantic_rank) {
            selected_template = Some((index, template));
            top_rank_is_ambiguous = true;
        }
    }
    if multiple_match_policy == MultipleMatchPolicy::Error && top_rank_is_ambiguous {
        let (_, selected) = selected_template.expect("an ambiguous top rank has a template");
        return Err(failure_at(
            "XTDE0540",
            FailureCategory::Invalid,
            Some(selection.request_id),
            selected.template.location.clone(),
            "more than one next-match template rule matches at the highest eligible import precedence and priority",
        ));
    }
    Ok(selected_template)
}

pub(super) fn select_imported_template<'a>(
    program: &'a StylesheetProgram,
    selection: &TemplateSelectionContext<'_>,
    current_index: usize,
    control: &mut InvocationControl,
) -> Result<Option<(usize, &'a MatchedTemplate)>, ExecutionFailure> {
    let current = &program.matched_templates[current_index];
    let current_precedence = current.import_precedence;
    let minimum_precedence = current.apply_imports_min_precedence;
    let mut selected_template = None;
    let mut selected_rank = None;
    for (index, template) in program.matched_templates.iter().enumerate() {
        control
            .charge_template_candidate()
            .map_err(|failure| control_failure(failure, selection.request_id))?;
        if template.import_precedence >= current_precedence
            || template.import_precedence < minimum_precedence
            || !accepts_mode(&template.modes, selection.mode)
            || !matches_pattern(index, &template.pattern, selection, control)?
        {
            continue;
        }
        let rank = (template.import_precedence, template.priority, index);
        if selected_rank.is_none_or(|selected| rank >= selected) {
            selected_template = Some((index, template));
            selected_rank = Some(rank);
        }
    }
    Ok(selected_template)
}

pub(super) fn accepts_mode(modes: &[String], mode: Option<&str>) -> bool {
    if modes.is_empty() {
        return mode.is_none();
    }
    modes.iter().any(|candidate| {
        candidate == "#all"
            || (matches!(candidate.as_str(), "#default" | "#unnamed") && mode.is_none())
            || mode.is_some_and(|requested| candidate == requested)
    })
}

#[allow(
    clippy::too_many_lines,
    reason = "the exhaustive private pattern dispatch remains one semantic ownership point"
)]
pub(super) fn matches_pattern(
    template_index: usize,
    pattern: &MatchPattern,
    selection: &TemplateSelectionContext<'_>,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let source = selection.source;
    let node = selection.node;
    let variables = selection.variables;
    let request_id = selection.request_id;
    match pattern {
        MatchPattern::AtomicIntegerGreaterOrEqual(_) => Ok(false),
        MatchPattern::Document => Ok(source.kind(node) == NodeKind::Document),
        MatchPattern::DocumentElement(required) => {
            matches_document_element(source, node, required.as_ref(), request_id, control)
        }
        MatchPattern::DocumentChildElement(required) => {
            matches_document_child_element(source, node, required.as_ref(), request_id, control)
        }
        MatchPattern::Element(name) => Ok(is_named_element(source, node, name)),
        MatchPattern::ElementLocal(local) => Ok(source.kind(node) == NodeKind::Element
            && source
                .name(node)
                .is_some_and(|name| name.local == local.as_str())),
        MatchPattern::ElementNamespace(namespace) => Ok(source.kind(node) == NodeKind::Element
            && source
                .name(node)
                .is_some_and(|name| name.namespace.as_deref() == Some(namespace.as_str()))),
        MatchPattern::DescendantAnyElement | MatchPattern::AnyElement => {
            Ok(source.kind(node) == NodeKind::Element)
        }
        MatchPattern::ElementWithAttribute { element, attribute } => {
            if source.name(node) != Some(element) {
                return Ok(false);
            }
            for candidate in source.attributes(node) {
                control
                    .charge(WorkDomain::XPathNodeVisit, 1)
                    .map_err(|failure| control_failure(failure, request_id))?;
                if source.name(*candidate) == Some(attribute) {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        MatchPattern::AnyElementWithAttribute(attribute) => {
            if source.kind(node) != NodeKind::Element {
                return Ok(false);
            }
            for candidate in source.attributes(node) {
                control
                    .charge(WorkDomain::XPathNodeVisit, 1)
                    .map_err(|failure| control_failure(failure, request_id))?;
                if source.name(*candidate) == Some(attribute) {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        MatchPattern::AnyElementWithAttributeValue { attribute, value } => {
            if source.kind(node) != NodeKind::Element {
                return Ok(false);
            }
            source_has_attribute_value(source, node, attribute, value, request_id, control)
        }
        MatchPattern::AnyElementNumberEquals(expected) => {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            Ok(source.kind(node) == NodeKind::Element
                && crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(
                    &source.string_value(node),
                ) == Some(f64::from(*expected)))
        }
        MatchPattern::AnyElementWithAttributeNumberEquals { attribute, value } => {
            if source.kind(node) != NodeKind::Element {
                return Ok(false);
            }
            for candidate in source.attributes(node) {
                control
                    .charge(WorkDomain::XPathNodeVisit, 1)
                    .map_err(|failure| control_failure(failure, request_id))?;
                if source.name(*candidate) == Some(attribute) {
                    control
                        .charge(WorkDomain::XPathOperation, 1)
                        .map_err(|failure| control_failure(failure, request_id))?;
                    if source
                        .attribute_string_value_controlled(*candidate, control)
                        .map_err(|failure| control_failure(failure, request_id))?
                        .and_then(
                            crate::xpath::constant_boolean_experiment::parse_xpath10_numeric_string,
                        )
                        == Some(f64::from(*value))
                    {
                        return Ok(true);
                    }
                }
            }
            Ok(false)
        }
        MatchPattern::AnyElementBooleanPredicate(predicate) => {
            matches_boolean_predicate(source, node, predicate, request_id, control)
        }
        MatchPattern::ElementBooleanPredicate { element, predicate } => {
            if source.name(node) == Some(element) {
                matches_boolean_predicate(source, node, predicate, request_id, control)
            } else {
                Ok(false)
            }
        }
        MatchPattern::ElementNodeSetStringEquals {
            element,
            children,
            attributes,
            value,
        } => matches_node_set_string_equals(
            source, node, element, children, attributes, value, request_id, control,
        ),
        MatchPattern::NodeStringPredicate {
            node_test,
            predicate,
        } => {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            if !source_node_test_matches(source, node, node_test) {
                return Ok(false);
            }
            let value = source
                .string_value_controlled(node, control)
                .map_err(|failure| control_failure(failure, request_id))?;
            Ok(match_string_predicate(&value, predicate))
        }
        MatchPattern::ElementWithAttributeValue {
            element,
            attribute,
            value,
        } => {
            if source.name(node) != Some(element) {
                return Ok(false);
            }
            source_has_attribute_value(source, node, attribute, value, request_id, control)
        }
        MatchPattern::ElementWithTwoAttributeValues {
            element,
            first_attribute,
            first_value,
            second_attribute,
            second_value,
        } => {
            if source.name(node) != Some(element) {
                return Ok(false);
            }
            let mut first_matches = false;
            let mut second_matches = false;
            for candidate in source.attributes(node) {
                control
                    .charge(WorkDomain::XPathNodeVisit, 1)
                    .map_err(|failure| control_failure(failure, request_id))?;
                let name = source.name(*candidate);
                if name != Some(first_attribute) && name != Some(second_attribute) {
                    continue;
                }
                let value = source
                    .attribute_string_value_controlled(*candidate, control)
                    .map_err(|failure| control_failure(failure, request_id))?;
                first_matches |=
                    name == Some(first_attribute) && value == Some(first_value.as_str());
                second_matches |=
                    name == Some(second_attribute) && value == Some(second_value.as_str());
            }
            Ok(first_matches && second_matches)
        }
        MatchPattern::ElementWithChild { element, child } => {
            if source.name(node) != Some(element) {
                return Ok(false);
            }
            for candidate in source.children(node) {
                control
                    .charge(WorkDomain::XPathNodeVisit, 1)
                    .map_err(|failure| control_failure(failure, request_id))?;
                let matches = match child {
                    ChildPresenceTest::Element(name) => source.name(*candidate) == Some(name),
                    ChildPresenceTest::Text => source.kind(*candidate) == NodeKind::Text,
                };
                if matches {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        MatchPattern::AnyElementWithAttributeVariable {
            attribute,
            variable,
        } => {
            if source.kind(node) != NodeKind::Element {
                return Ok(false);
            }
            let Some(value) = variables.get(variable) else {
                return Ok(false);
            };
            for candidate in source.attributes(node) {
                control
                    .charge(WorkDomain::XPathNodeVisit, 1)
                    .map_err(|failure| control_failure(failure, request_id))?;
                if source.name(*candidate) == Some(attribute)
                    && attribute_equals_atomic(&source.string_value(*candidate), value)
                {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        MatchPattern::VariableFilteredElementPath(path) => {
            matches_variable_path(source, node, path, variables, request_id, control)
        }
        MatchPattern::ElementWithSameNamedChild
        | MatchPattern::ElementWithSameNamedParent
        | MatchPattern::ElementWithSameNamedParentAtPosition(_) => {
            matches_name_relation(pattern, source, node, request_id, control)
        }
        MatchPattern::ElementAtNamedSiblingBoundary { element, boundary } => {
            matches_named_sibling_boundary(source, node, element, *boundary, request_id, control)
        }
        MatchPattern::ElementAtNamedSiblingWithAttributeValue {
            element,
            position,
            attribute,
            value,
            attribute_filters_position,
        } => matches_named_sibling_attribute_value(
            source,
            node,
            element,
            *position,
            attribute,
            value,
            *attribute_filters_position,
            request_id,
            control,
        ),
        MatchPattern::ElementWithSequentialPredicates {
            element,
            predicates,
        } => matches_sequential_predicates(source, node, element, predicates, request_id, control),
        MatchPattern::DescendantElementPathAtPosition {
            ancestor,
            positioned,
            position,
            leaf,
        } => matches_descendant_positioned_path(
            source, node, ancestor, positioned, *position, leaf, request_id, control,
        ),
        MatchPattern::DescendantElementAtNamedSiblingBoundary {
            ancestor,
            element,
            boundary,
        } => matches_descendant_sibling_boundary(
            source, node, ancestor, element, *boundary, request_id, control,
        ),
        MatchPattern::Xslt10IdLookup(lookup) => {
            if let Some(matches) = selection
                .document_rooted_matches
                .borrow()
                .lookup(template_index, node)
            {
                return Ok(matches);
            }
            let selected =
                super::id_lookup::select(source, node, lookup, None, request_id, control)?;
            let matches = selected.contains(&node);
            selection.document_rooted_matches.borrow_mut().insert(
                template_index,
                source.node_count(),
                &selected,
            );
            Ok(matches)
        }
        MatchPattern::Xslt10KeyLookup(lookup) => {
            if let Some(matches) = selection
                .document_rooted_matches
                .borrow()
                .lookup(template_index, node)
            {
                return Ok(matches);
            }
            let selected = super::key_lookup::select_static_pattern(
                selection.program,
                source,
                lookup,
                request_id,
                selection.document_rooted_matches,
                control,
            )?;
            let matches = selected.contains(&node);
            selection.document_rooted_matches.borrow_mut().insert(
                template_index,
                source.node_count(),
                &selected,
            );
            Ok(matches)
        }
        MatchPattern::Path(path) => match_path_pattern(
            source,
            node,
            template_index,
            path,
            selection.document_rooted_matches,
            request_id,
            control,
        ),
        MatchPattern::QualifiedElementPathAlternatives(alternatives) => {
            matches_qualified_path_alternatives(selection, alternatives, control)
        }
        MatchPattern::UnionAlternatives(alternatives) => {
            for alternative in alternatives {
                if matches_pattern(template_index, alternative, selection, control)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        MatchPattern::Attribute(name) => {
            Ok(source.kind(node) == NodeKind::Attribute && source.name(node) == Some(name))
        }
        MatchPattern::AttributeNamespace(namespace) => Ok(source.kind(node) == NodeKind::Attribute
            && source
                .name(node)
                .is_some_and(|name| name.namespace.as_deref() == Some(namespace.as_str()))),
        MatchPattern::AttributeNameEquals(expected) => {
            control
                .charge(WorkDomain::XPathOperation, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            Ok(source.kind(node) == NodeKind::Attribute
                && source.prefix(node).is_none()
                && source
                    .name(node)
                    .is_some_and(|name| name.namespace.is_none() && name.local == *expected))
        }
        MatchPattern::AnyAttribute => Ok(source.kind(node) == NodeKind::Attribute),
        MatchPattern::Comment => Ok(source.kind(node) == NodeKind::Comment),
        MatchPattern::Text => Ok(source.kind(node) == NodeKind::Text),
        MatchPattern::ProcessingInstruction => {
            Ok(source.kind(node) == NodeKind::ProcessingInstruction)
        }
        MatchPattern::ProcessingInstructionNamed(required) => Ok(source.kind(node)
            == NodeKind::ProcessingInstruction
            && source
                .name(node)
                .is_some_and(|name| name.namespace.is_none() && name.local == required.as_str())),
        MatchPattern::AnyNode => Ok(matches_any_node(source.kind(node))),
    }
}

#[allow(clippy::too_many_arguments)]
fn matches_node_set_string_equals(
    source: &Document,
    node: NodeId,
    element: &crate::xml::quick_xml_experiment::ExpandedName,
    children: &[crate::xml::quick_xml_experiment::ExpandedName],
    attributes: &[crate::xml::quick_xml_experiment::ExpandedName],
    value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if source.name(node) != Some(element) {
        return Ok(false);
    }
    for child in source.children(node) {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source
            .name(*child)
            .is_some_and(|name| children.contains(name))
            && source.string_value(*child) == value
        {
            return Ok(true);
        }
    }
    for attribute in source.attributes(node) {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source
            .name(*attribute)
            .is_some_and(|name| attributes.contains(name))
            && source.string_value(*attribute) == value
        {
            return Ok(true);
        }
    }
    Ok(false)
}

struct SourceBooleanContext<'a> {
    source: &'a Document,
    node: NodeId,
    position: usize,
    request_id: &'a str,
    control: &'a mut InvocationControl,
}

impl super::match_boolean_predicate::Context for SourceBooleanContext<'_> {
    type Error = ExecutionFailure;

    fn charge_operation(&mut self) -> Result<(), Self::Error> {
        self.control
            .charge(WorkDomain::XPathOperation, 1)
            .map_err(|failure| control_failure(failure, self.request_id))
    }

    fn context_number_equals(&mut self, value: i32) -> Result<bool, Self::Error> {
        Ok(
            crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(
                &self.source.string_value(self.node),
            ) == Some(f64::from(value)),
        )
    }

    fn position(&self) -> usize {
        self.position
    }

    fn attribute_equals(
        &mut self,
        name: &crate::xml::quick_xml_experiment::ExpandedName,
        value: &str,
    ) -> Result<bool, Self::Error> {
        source_has_attribute_value(
            self.source,
            self.node,
            name,
            value,
            self.request_id,
            self.control,
        )
    }

    fn attribute_number(
        &mut self,
        name: &crate::xml::quick_xml_experiment::ExpandedName,
        relation: crate::xslt::golden_semantics_experiment::MatchNumericRelation,
        value: i32,
    ) -> Result<bool, Self::Error> {
        for attribute in self.source.attributes(self.node) {
            self.control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, self.request_id))?;
            if self.source.name(*attribute) == Some(name) {
                return Ok(self
                    .source
                    .attribute_string_value_controlled(*attribute, self.control)
                    .map_err(|failure| control_failure(failure, self.request_id))?
                    .and_then(
                        crate::xpath::constant_boolean_experiment::parse_xpath10_numeric_string,
                    )
                    .is_some_and(|actual| {
                        super::match_boolean_predicate::compare_number(actual, value, relation)
                    }));
            }
        }
        Ok(false)
    }
}

fn matches_boolean_predicate(
    source: &Document,
    node: NodeId,
    predicate: &MatchBooleanPredicate,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if source.kind(node) != NodeKind::Element {
        return Ok(false);
    }
    let Some(parent) = source.parent(node) else {
        return Ok(false);
    };
    let mut position = 0usize;
    for sibling in source.children(parent) {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source.kind(*sibling) == NodeKind::Element {
            position += 1;
            if *sibling == node {
                break;
            }
        }
    }
    let mut context = SourceBooleanContext {
        source,
        node,
        position,
        request_id,
        control,
    };
    super::match_boolean_predicate::evaluate(predicate, &mut context)
}

#[allow(clippy::too_many_arguments)]
fn matches_descendant_positioned_path(
    source: &Document,
    node: NodeId,
    ancestor: &crate::xml::quick_xml_experiment::ExpandedName,
    positioned: &crate::xml::quick_xml_experiment::ExpandedName,
    position: usize,
    leaf: &crate::xml::quick_xml_experiment::ExpandedName,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if source.name(node) != Some(leaf) {
        return Ok(false);
    }
    let Some(parent) = source.parent(node) else {
        return Ok(false);
    };
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    if source.name(parent) != Some(positioned) {
        return Ok(false);
    }
    let Some(grandparent) = source.parent(parent) else {
        return Ok(false);
    };
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    if source.name(grandparent) != Some(ancestor) {
        return Ok(false);
    }
    let mut filtered_position = 0usize;
    for sibling in source.children(grandparent) {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source.name(*sibling) == Some(positioned) {
            filtered_position += 1;
        }
        if *sibling == parent {
            return Ok(filtered_position == position);
        }
    }
    Ok(false)
}

#[allow(clippy::too_many_arguments)]
fn matches_descendant_sibling_boundary(
    source: &Document,
    node: NodeId,
    ancestor: &crate::xml::quick_xml_experiment::ExpandedName,
    element: &crate::xml::quick_xml_experiment::ExpandedName,
    boundary: NamedSiblingBoundary,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if !is_named_element(source, node, element) {
        return Ok(false);
    }
    let Some(parent) = source.parent(node) else {
        return Ok(false);
    };
    let mut named_position = 0usize;
    let mut candidate_position = None;
    let mut later_match = false;
    for sibling in source.children(parent).iter().copied() {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if is_named_element(source, sibling, element) {
            named_position += 1;
            if candidate_position.is_some() {
                later_match = true;
            }
        }
        if sibling == node {
            candidate_position = Some(named_position);
        }
    }
    if !sibling_boundary_accepts(candidate_position, later_match, boundary) {
        return Ok(false);
    }
    let mut current = Some(parent);
    while let Some(candidate_ancestor) = current {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if is_named_element(source, candidate_ancestor, ancestor) {
            return Ok(true);
        }
        current = source.parent(candidate_ancestor);
    }
    Ok(false)
}

pub(super) fn sibling_boundary_accepts(
    candidate_position: Option<usize>,
    later_match: bool,
    boundary: NamedSiblingBoundary,
) -> bool {
    match boundary {
        NamedSiblingBoundary::Exact(expected) => candidate_position == Some(expected),
        NamedSiblingBoundary::NotExact(expected) => {
            candidate_position.is_some_and(|p| p != expected)
        }
        NamedSiblingBoundary::Before(expected) => candidate_position.is_some_and(|p| p < expected),
        NamedSiblingBoundary::BeforeLast => later_match,
        NamedSiblingBoundary::Last => !later_match,
    }
}

fn matches_sequential_predicates(
    source: &Document,
    node: NodeId,
    element: &crate::xml::quick_xml_experiment::ExpandedName,
    predicates: &[crate::xslt::golden_semantics_experiment::MatchSequencePredicate],
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if !is_named_element(source, node, element) {
        return Ok(false);
    }
    let Some(parent) = source.parent(node) else {
        return Ok(false);
    };
    let mut candidates = Vec::new();
    for sibling in source.children(parent) {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if is_named_element(source, *sibling, element) {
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
                let mut value = None;
                for attribute in source.attributes(candidate) {
                    control
                        .charge(WorkDomain::XPathNodeVisit, 1)
                        .map_err(|failure| control_failure(failure, request_id))?;
                    if source.name(*attribute) == Some(required) {
                        value = source
                            .attribute_string_value_controlled(*attribute, control)
                            .map_err(|failure| control_failure(failure, request_id))?;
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

fn match_string_predicate(value: &str, predicate: &MatchStringPredicate) -> bool {
    match predicate {
        MatchStringPredicate::Equals(expected) => value == expected,
        MatchStringPredicate::NotEquals(expected) => value != expected,
        MatchStringPredicate::EqualsEither(left, right) => value == left || value == right,
        MatchStringPredicate::Contains(expected) => value.contains(expected),
    }
}

fn is_named_element(
    source: &Document,
    node: NodeId,
    name: &crate::xml::quick_xml_experiment::ExpandedName,
) -> bool {
    source.kind(node) == NodeKind::Element && source.name(node) == Some(name)
}

fn source_node_test_matches(source: &Document, node: NodeId, node_test: &MatchNodeTest) -> bool {
    match node_test {
        MatchNodeTest::Element(name) => is_named_element(source, node, name),
        MatchNodeTest::Text => source.kind(node) == NodeKind::Text,
        MatchNodeTest::Comment => source.kind(node) == NodeKind::Comment,
        MatchNodeTest::ProcessingInstruction(target) => {
            source.kind(node) == NodeKind::ProcessingInstruction
                && target.as_ref().is_none_or(|target| {
                    source
                        .name(node)
                        .is_some_and(|name| name.namespace.is_none() && name.local == *target)
                })
        }
    }
}

fn matches_qualified_path_alternatives(
    selection: &TemplateSelectionContext<'_>,
    alternatives: &[Vec<crate::xml::quick_xml_experiment::ExpandedName>],
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let TemplateSelectionContext {
        source,
        node,
        request_id,
        ..
    } = selection;
    for path in alternatives {
        let mut current = Some(*node);
        let mut matches = true;
        for expected in path.iter().rev() {
            let Some(candidate) = current else {
                matches = false;
                break;
            };
            control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            if !is_named_element(source, candidate, expected) {
                matches = false;
                break;
            }
            current = source.parent(candidate);
        }
        if matches {
            return Ok(true);
        }
    }
    Ok(false)
}

fn matches_any_node(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Element | NodeKind::Text | NodeKind::Comment | NodeKind::ProcessingInstruction
    )
}

fn matches_named_sibling_boundary(
    source: &Document,
    node: NodeId,
    element: &crate::xml::quick_xml_experiment::ExpandedName,
    boundary: NamedSiblingBoundary,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if !is_named_element(source, node, element) {
        return Ok(false);
    }
    let Some(parent) = source.parent(node) else {
        return Ok(false);
    };
    let mut reached_candidate = false;
    let mut later_match = false;
    let mut named_position = 0usize;
    let mut candidate_position = None;
    for sibling in source.children(parent).iter().copied() {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        let named = is_named_element(source, sibling, element);
        if named {
            named_position += 1;
        }
        if sibling == node {
            reached_candidate = true;
            candidate_position = Some(named_position);
        } else if reached_candidate && named {
            later_match = true;
        }
    }
    Ok(sibling_boundary_accepts(
        candidate_position,
        later_match,
        boundary,
    ))
}

#[allow(clippy::too_many_arguments)]
fn matches_named_sibling_attribute_value(
    source: &Document,
    node: NodeId,
    element: &crate::xml::quick_xml_experiment::ExpandedName,
    position: usize,
    attribute: &crate::xml::quick_xml_experiment::ExpandedName,
    value: &str,
    attribute_filters_position: bool,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if !is_named_element(source, node, element)
        || !source_has_attribute_value(source, node, attribute, value, request_id, control)?
    {
        return Ok(false);
    }
    let Some(parent) = source.parent(node) else {
        return Ok(false);
    };
    let mut filtered_position = 0usize;
    for sibling in source.children(parent).iter().copied() {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if !is_named_element(source, sibling, element) {
            continue;
        }
        if !attribute_filters_position
            || source_has_attribute_value(source, sibling, attribute, value, request_id, control)?
        {
            filtered_position += 1;
        }
        if sibling == node {
            return Ok(filtered_position == position);
        }
    }
    Ok(false)
}

fn source_has_attribute_value(
    source: &Document,
    node: NodeId,
    required_name: &crate::xml::quick_xml_experiment::ExpandedName,
    required_value: &str,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    for attribute in source.attributes(node) {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source.name(*attribute) == Some(required_name)
            && source
                .attribute_string_value_controlled(*attribute, control)
                .map_err(|failure| control_failure(failure, request_id))?
                == Some(required_value)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn matches_name_relation(
    pattern: &MatchPattern,
    source: &Document,
    node: NodeId,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    match pattern {
        MatchPattern::ElementWithSameNamedChild => {
            matches_same_named_child(source, node, request_id, control)
        }
        MatchPattern::ElementWithSameNamedParent => {
            matches_same_named_parent(source, node, request_id, control)
        }
        MatchPattern::ElementWithSameNamedParentAtPosition(position) => {
            matches_same_named_parent_at_position(source, node, *position, request_id, control)
        }
        _ => unreachable!("matches_name_relation receives a name relation"),
    }
}

fn matches_same_named_child(
    source: &Document,
    node: NodeId,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if source.kind(node) != NodeKind::Element {
        return Ok(false);
    }
    let parent_name = source
        .name(node)
        .expect("element pattern candidate has a name");
    if parent_name.namespace.is_some() {
        return Err(unsupported_name_comparison(request_id));
    }
    for child in source.children(node) {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source.kind(*child) != NodeKind::Element {
            continue;
        }
        let child_name = source.name(*child).expect("element child has a name");
        if child_name.namespace.is_some() {
            return Err(unsupported_name_comparison(request_id));
        }
        if child_name.local == parent_name.local {
            return Ok(true);
        }
    }
    Ok(false)
}

fn matches_same_named_parent(
    source: &Document,
    node: NodeId,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if source.kind(node) != NodeKind::Element {
        return Ok(false);
    }
    let Some(parent) = source.parent(node) else {
        return Ok(false);
    };
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    if source.kind(parent) != NodeKind::Element {
        return Ok(false);
    }
    let node_name = source.name(node).expect("element candidate has a name");
    let parent_name = source.name(parent).expect("element parent has a name");
    if node_name.namespace.is_some() || parent_name.namespace.is_some() {
        return Err(unsupported_name_comparison(request_id));
    }
    Ok(node_name.local == parent_name.local)
}

fn matches_same_named_parent_at_position(
    source: &Document,
    node: NodeId,
    required_position: usize,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if !matches_same_named_parent(source, node, request_id, control)? {
        return Ok(false);
    }
    let parent = source
        .parent(node)
        .expect("same-named candidate has a parent");
    let Some(grandparent) = source.parent(parent) else {
        return Ok(false);
    };
    let candidate_name = source.name(node).expect("element candidate has a name");
    let mut filtered_position = 0;
    for sibling in source.children(grandparent) {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source.kind(*sibling) != NodeKind::Element {
            continue;
        }
        let sibling_name = source.name(*sibling).expect("element sibling has a name");
        if sibling_name.namespace.is_some() {
            return Err(unsupported_name_comparison(request_id));
        }
        if sibling_name.local == candidate_name.local {
            filtered_position += 1;
        }
        if *sibling == parent {
            return Ok(filtered_position == required_position);
        }
    }
    Ok(false)
}

fn unsupported_name_comparison(request_id: &str) -> ExecutionFailure {
    failure(
        "FXRT1013",
        FailureCategory::Unsupported,
        Some(request_id),
        "name() pattern comparison requires unnamespaced elements in the private slice",
    )
}

fn matches_document_element(
    source: &Document,
    node: NodeId,
    required: Option<&crate::xml::quick_xml_experiment::ExpandedName>,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if source.kind(node) != NodeKind::Document {
        return Ok(false);
    }
    for child in source.children(node) {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source.kind(*child) == NodeKind::Element {
            return Ok(required.is_none_or(|name| source.name(*child) == Some(name)));
        }
    }
    Ok(false)
}

fn matches_document_child_element(
    source: &Document,
    node: NodeId,
    required: Option<&crate::xml::quick_xml_experiment::ExpandedName>,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if source.kind(node) != NodeKind::Element {
        return Ok(false);
    }
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    Ok(source
        .parent(node)
        .is_some_and(|parent| source.kind(parent) == NodeKind::Document)
        && required.is_none_or(|name| source.name(node) == Some(name)))
}

fn match_path_pattern(
    source: &Document,
    node: NodeId,
    template_index: usize,
    path: &crate::xpath::path_experiment::LocationPath,
    document_rooted_matches: &RefCell<DocumentRootedMatchCache>,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    if path.starts_at_document_node() {
        if control.document_rooted_match_cache_enabled()
            && let Some(matches) = document_rooted_matches
                .borrow()
                .lookup(template_index, node)
        {
            control.observe_document_rooted_match_cache_hit();
            return Ok(matches);
        }
        control.observe_document_rooted_match_evaluation();
        let selected =
            evaluate_location_path_controlled(source, source.document_node(), path, control)
                .map_err(|failure| control_failure(failure, request_id))?;
        let matches = selected.contains(&node);
        if control.document_rooted_match_cache_enabled()
            && let Some(retained_bytes) = document_rooted_matches.borrow_mut().insert(
                template_index,
                source.node_count(),
                &selected,
            )
        {
            control.observe_document_rooted_match_cache_build(retained_bytes);
        }
        return Ok(matches);
    }
    if path.is_plain_relative_child_path() {
        return matches_plain_relative_child_path(source, node, path, request_id, control);
    }
    if let Some(matches) = match_descendant_pair(source, node, path, request_id, control)? {
        return Ok(matches);
    }
    if path.is_unfiltered_relative_path()
        && let Some(matches) =
            match_three_name_descendant_path(source, node, &path.steps, request_id, control)?
    {
        return Ok(matches);
    }
    let mut first_step = node;
    for _ in 1..path.steps.len() {
        let Some(parent) = source.parent(first_step) else {
            return Ok(false);
        };
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        first_step = parent;
    }
    let Some(context) = source.parent(first_step) else {
        return Ok(false);
    };
    control
        .charge(WorkDomain::XPathNodeVisit, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    evaluate_location_path_controlled(source, context, path, control)
        .map(|selected| selected.contains(&node))
        .map_err(|failure| control_failure(failure, request_id))
}

fn match_descendant_pair(
    source: &Document,
    node: NodeId,
    path: &crate::xpath::path_experiment::LocationPath,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Option<bool>, ExecutionFailure> {
    use PathStep::{ChildNamed as Child, DescendantOrSelfAnyNode as Gap};
    // A descendant gap can span zero or more intermediate elements.
    // The wildcard admits elements in any namespace.
    let (ancestor, candidate) = match path.steps.as_slice() {
        [Child(a), PathStep::DescendantNamed(b)] | [Child(a), Gap, Child(b)] => (a, Some(b)),
        [Child(a), Gap, PathStep::ChildAnyElement] if path.has_no_predicates() => (a, None),
        _ => return Ok(None),
    };
    if source.kind(node) != NodeKind::Element
        || candidate.is_some_and(|candidate| {
            source
                .name(node)
                .is_none_or(|name| name.namespace.is_some() || name.local != *candidate)
        })
    {
        return Ok(Some(false));
    }
    let mut current = source.parent(node);
    while let Some(parent) = current {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if source.kind(parent) == NodeKind::Element
            && source
                .name(parent)
                .is_some_and(|name| name.namespace.is_none() && name.local == *ancestor)
        {
            if path.has_no_predicates() {
                return Ok(Some(true));
            }
            // The ancestor name alone cannot prove a filtered match.
            // Evaluate from its parent so the first child step selects it.
            if let Some(context) = source.parent(parent)
                && evaluate_location_path_controlled(source, context, path, control)
                    .map_err(|failure| control_failure(failure, request_id))?
                    .contains(&node)
            {
                return Ok(Some(true));
            }
        }
        current = source.parent(parent);
    }
    Ok(Some(false))
}

// A descendant separator admits zero or more intervening elements. Walk
// strictly upwards once, retaining only whether a suitable middle step
// has been seen below the current candidate.
fn match_three_name_descendant_path(
    source: &Document,
    node: NodeId,
    steps: &[PathStep],
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<Option<bool>, ExecutionFailure> {
    use PathStep::{ChildNamed as Child, DescendantOrSelfAnyNode as Gap};
    let (first, middle, last, first_gap, last_gap) = match steps {
        [Child(a), Child(b), Gap, Child(c)] => (a, b, c, false, true),
        [Child(a), Gap, Child(b), Child(c)] => (a, b, c, true, false),
        [Child(a), Gap, Child(b), Gap, Child(c)] => (a, b, c, true, true),
        _ => return Ok(None),
    };
    let named = |id, required: &str| {
        source.kind(id) == NodeKind::Element
            && source
                .name(id)
                .is_some_and(|name| name.namespace.is_none() && name.local == required)
    };
    if !named(node, last) {
        return Ok(Some(false));
    }
    let mut found_middle = false;
    let mut current = node;
    while let Some(parent) = source.parent(current) {
        control
            .charge(WorkDomain::XPathNodeVisit, 1)
            .map_err(|failure| control_failure(failure, request_id))?;
        if found_middle && named(parent, first) {
            return Ok(Some(true));
        }
        // For a/b//c a failed parent must allow another b farther up.
        // For a//b/c only the immediate parent of c can be b.
        found_middle = (first_gap && found_middle) || named(parent, middle);
        if !last_gap && !found_middle {
            return Ok(Some(false));
        }
        current = parent;
    }
    Ok(Some(false))
}

fn matches_plain_relative_child_path(
    source: &Document,
    node: NodeId,
    path: &crate::xpath::path_experiment::LocationPath,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<bool, ExecutionFailure> {
    let mut candidate = node;
    for (index, step) in path.steps.iter().enumerate().rev() {
        if source.kind(candidate) != NodeKind::Element {
            return Ok(false);
        }
        let matches = match step {
            PathStep::ChildNamed(required) => source
                .name(candidate)
                .is_some_and(|name| name.namespace.is_none() && name.local == required.as_str()),
            PathStep::ChildLocalName(required) => source
                .name(candidate)
                .is_some_and(|name| name.local == required.as_str()),
            PathStep::ChildExpandedName(required) => source.name(candidate) == Some(required),
            _ => unreachable!("plain relative child path admitted only child-name steps"),
        };
        if !matches {
            return Ok(false);
        }
        if index != 0 {
            let Some(parent) = source.parent(candidate) else {
                return Ok(false);
            };
            control
                .charge(WorkDomain::XPathNodeVisit, 1)
                .map_err(|failure| control_failure(failure, request_id))?;
            candidate = parent;
        }
    }
    Ok(true)
}

#[cfg(test)]
mod cache_tests {
    use super::{
        DocumentRootedMatchCache, MAX_DOCUMENT_ROOTED_MATCH_CACHE_BYTES,
        MAX_DOCUMENT_ROOTED_MATCH_CACHE_ENTRIES,
    };

    #[test]
    fn cache_refuses_membership_beyond_its_byte_ceiling_without_mutation() {
        let mut cache = DocumentRootedMatchCache::default();
        let oversized_nodes =
            (MAX_DOCUMENT_ROOTED_MATCH_CACHE_BYTES / size_of::<u64>() + 1) * u64::BITS as usize;

        assert_eq!(cache.insert(0, oversized_nodes, &[]), None);
        assert!(cache.memberships.is_empty());
        assert_eq!(cache.retained_membership_bytes, 0);
    }

    #[test]
    fn cache_refuses_entries_beyond_its_count_ceiling() {
        let mut cache = DocumentRootedMatchCache::default();
        for index in 0..MAX_DOCUMENT_ROOTED_MATCH_CACHE_ENTRIES {
            assert_eq!(cache.insert(index, 0, &[]), Some(0));
        }

        assert_eq!(
            cache.insert(MAX_DOCUMENT_ROOTED_MATCH_CACHE_ENTRIES, 0, &[]),
            None
        );
        assert_eq!(
            cache.memberships.len(),
            MAX_DOCUMENT_ROOTED_MATCH_CACHE_ENTRIES
        );
    }
}
