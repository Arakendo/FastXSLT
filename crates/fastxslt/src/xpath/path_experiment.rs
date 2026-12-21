use std::borrow::Cow;
use std::collections::HashSet;

use crate::execution_control_experiment::{ControlFailure, InvocationControl, WorkDomain};
use crate::xdm::owned_tree_experiment::SourceLocation;
use crate::xdm::owned_tree_experiment::{Document, NodeId, NodeKind};
use crate::xml::quick_xml_experiment::ExpandedName;
use crate::xpath::constant_boolean_experiment;
use crate::xpath::constant_integer_experiment;
use crate::xpath::constant_numeric_experiment;
use crate::xpath::language_experiment;

const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
const XSLT10_OUTER_ATTRIBUTE_MARKER: char = '\0';

#[path = "path_boolean_predicate.rs"]
mod path_boolean_predicate;
use path_boolean_predicate::{EvaluationFocus, PathBooleanPredicate};

#[path = "path_experiment/composed_string_predicate.rs"]
mod composed_string_predicate;

#[path = "path_experiment/qualified_nodes.rs"]
pub(crate) mod qualified_nodes;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LocationPath {
    pub(crate) steps: Vec<PathStep>,
    origin: PathOrigin,
    final_predicate: Option<Box<AxisPredicate>>,
    final_boolean_predicate: Option<Box<PathBooleanPredicate>>,
    final_context_predicate: Option<FinalContextPredicate>,
    sequence_position_predicate: Option<PositionPredicate>,
    first_step_predicates_use_document_order: bool,
    step_axis_predicates: Vec<Option<AxisPredicate>>,
    step_boolean_predicates: Vec<Option<Box<PathBooleanPredicate>>>,
    step_position_predicates: Vec<Vec<StepPredicate>>,
    pub(crate) location: SourceLocation,
}

impl LocationPath {
    pub(crate) fn plain_relative_attribute_step(&self) -> Option<&PathStep> {
        if self.origin != PathOrigin::Relative || !self.has_no_predicates() {
            return None;
        }
        match self.steps.as_slice() {
            [
                step @ (PathStep::AttributeNamed(_)
                | PathStep::AttributeExpandedName(_)
                | PathStep::AttributeNamespace(_)
                | PathStep::AttributeAny),
            ] => Some(step),
            _ => None,
        }
    }

    pub(crate) fn is_bare_context_item(&self) -> bool {
        self.origin == PathOrigin::ContextItem && self.steps.is_empty() && self.has_no_predicates()
    }

    pub(crate) fn is_bare_parent(&self) -> bool {
        self.origin == PathOrigin::Relative
            && matches!(self.steps.as_slice(), [PathStep::ParentAnyNode])
            && self.has_no_predicates()
    }

    pub(crate) fn has_no_predicates(&self) -> bool {
        self.final_boolean_predicate.is_none() && self.has_no_predicates_except_final_boolean()
    }

    fn has_no_predicates_except_final_boolean(&self) -> bool {
        self.final_predicate.is_none()
            && self.final_context_predicate.is_none()
            && self.sequence_position_predicate.is_none()
            && self.step_axis_predicates.iter().all(Option::is_none)
            && self.step_boolean_predicates.iter().all(Option::is_none)
            && self.step_position_predicates.iter().all(Vec::is_empty)
    }

    fn promote_xslt10_outer_attribute_markers(&mut self) {
        if let Some(predicate) = self.final_boolean_predicate.as_deref_mut() {
            path_boolean_predicate::promote_outer_attribute_marker(
                predicate,
                XSLT10_OUTER_ATTRIBUTE_MARKER,
            );
        }
        for predicate in self.step_boolean_predicates.iter_mut().flatten() {
            path_boolean_predicate::promote_outer_attribute_marker(
                predicate,
                XSLT10_OUTER_ATTRIBUTE_MARKER,
            );
        }
        for predicate in self
            .step_position_predicates
            .iter_mut()
            .flatten()
            .filter_map(|predicate| match predicate {
                StepPredicate::Boolean(predicate) => Some(predicate.as_mut()),
                StepPredicate::ContextName(_) | StepPredicate::Position(_) => None,
            })
        {
            path_boolean_predicate::promote_outer_attribute_marker(
                predicate,
                XSLT10_OUTER_ATTRIBUTE_MARKER,
            );
        }
    }

    pub(crate) fn starts_at_document_node(&self) -> bool {
        matches!(
            self.origin,
            PathOrigin::DocumentNode | PathOrigin::Descendant
        )
    }

    pub(crate) fn is_unfiltered_relative_path(&self) -> bool {
        self.origin == PathOrigin::Relative && self.has_no_predicates()
    }

    pub(crate) fn is_plain_relative_child_path(&self) -> bool {
        self.origin == PathOrigin::Relative
            && self.steps.iter().all(|step| {
                matches!(
                    step,
                    PathStep::ChildNamed(_)
                        | PathStep::ChildLocalName(_)
                        | PathStep::ChildExpandedName(_)
                )
            })
            && self.final_predicate.is_none()
            && self.final_boolean_predicate.is_none()
            && self.final_context_predicate.is_none()
            && self.sequence_position_predicate.is_none()
            && self.step_axis_predicates.iter().all(Option::is_none)
            && self.step_boolean_predicates.iter().all(Option::is_none)
            && self.step_position_predicates.iter().all(Vec::is_empty)
    }

    pub(crate) fn has_fixed_middle_and_last_child_positions(&self) -> bool {
        self.origin == PathOrigin::Relative
            && matches!(
                self.steps.as_slice(),
                [
                    PathStep::ChildNamed(_),
                    PathStep::ChildNamed(_),
                    PathStep::ChildNamed(_)
                ]
            )
            && self.final_predicate.is_none()
            && self.final_boolean_predicate.is_none()
            && self.final_context_predicate.is_none()
            && self.sequence_position_predicate.is_none()
            && self.step_boolean_predicates.iter().all(Option::is_none)
            && self.step_axis_predicates.iter().all(Option::is_none)
            && matches!(self.step_position_predicates.as_slice(), [first, middle, last]
                if first.is_empty()
                    && matches!(middle.as_slice(), [StepPredicate::Position(PositionPredicate::Select(1..))])
                    && matches!(last.as_slice(), [StepPredicate::Position(PositionPredicate::Last)]))
    }

    pub(crate) fn is_bounded_descendant_named_match_path(&self) -> bool {
        if self.origin != PathOrigin::Descendant
            || !matches!(
                self.steps.as_slice(),
                [PathStep::ChildNamed(_)]
                    | [PathStep::ChildNamed(_), PathStep::ChildNamed(_)]
                    | [
                        PathStep::ChildNamed(_),
                        PathStep::DescendantOrSelfAnyNode,
                        PathStep::ChildNamed(_)
                    ]
            )
            || self.final_boolean_predicate.is_some()
            || self.final_context_predicate.is_some()
            || self.sequence_position_predicate.is_some()
            || self.step_boolean_predicates.iter().any(Option::is_some)
        {
            return false;
        }
        let no_predicate = self.final_predicate.is_none()
            && self.step_axis_predicates.iter().all(Option::is_none)
            && self.step_position_predicates.iter().all(Vec::is_empty);
        if no_predicate {
            return true;
        }
        if !matches!(self.steps.as_slice(), [PathStep::ChildNamed(_)]) {
            return false;
        }
        let one_attribute_predicate = self.final_predicate.as_deref().is_some_and(|predicate| {
            predicate.axis == PredicateAxis::Attribute
                && predicate.position.is_none()
                && predicate.conjunct.is_none()
        }) && self.step_axis_predicates.iter().all(Option::is_none)
            && self.step_position_predicates.iter().all(Vec::is_empty);
        let one_static_position = self.final_predicate.is_none()
            && self.step_axis_predicates.iter().all(Option::is_none)
            && matches!(
                self.step_position_predicates.as_slice(),
                [predicates]
                    if matches!(predicates.as_slice(), [StepPredicate::Position(PositionPredicate::Select(_))])
            );
        one_attribute_predicate || one_static_position
    }

    pub(crate) fn has_non_simple_position_predicate(&self) -> bool {
        self.sequence_position_predicate.is_some()
            || self.final_boolean_predicate.is_some()
            || self.final_context_predicate.is_some()
            || self.step_position_predicates.iter().any(|predicates| {
                predicates.len() > 1
                    || predicates.iter().any(|predicate| {
                        matches!(
                            predicate,
                            StepPredicate::Position(
                                PositionPredicate::Compare { .. }
                                    | PositionPredicate::CompareLast { .. }
                                    | PositionPredicate::LastMinus(_)
                            ) | StepPredicate::ContextName(_)
                                | StepPredicate::Boolean(_)
                        )
                    })
            })
    }

    pub(crate) fn is_child_axis_match_path(&self) -> bool {
        self.sequence_position_predicate.is_none()
            && self.steps.iter().all(|step| {
                matches!(
                    step,
                    PathStep::ChildNamed(_)
                        | PathStep::ChildLocalName(_)
                        | PathStep::ChildExpandedName(_)
                        | PathStep::ChildAnyElement
                        | PathStep::ChildAnyNode
                )
            })
    }

    pub(crate) fn has_positional_child_string_predicate(&self) -> bool {
        matches!(
            self.final_boolean_predicate.as_deref(),
            Some(
                PathBooleanPredicate::PositionalChildStringEquals { .. }
                    | PathBooleanPredicate::NestedPositionalChildStringEquals(_)
            )
        )
    }

    pub(crate) fn is_descendant_pair_with_child_attribute_then_child_value(&self) -> bool {
        use path_boolean_predicate::RelativeChildStep;
        let [None, Some(first)] = self.step_boolean_predicates.as_slice() else {
            return false;
        };
        let [initial, filters] = self.step_position_predicates.as_slice() else {
            return false;
        };
        let [StepPredicate::Boolean(second)] = filters.as_slice() else {
            return false;
        };
        self.origin == PathOrigin::ContextDescendant
            && matches!(
                self.steps.as_slice(),
                [PathStep::ChildNamed(_), PathStep::ChildNamed(_)]
            )
            && self.final_predicate.is_none()
            && self.final_boolean_predicate.is_none()
            && self.final_context_predicate.is_none()
            && self.sequence_position_predicate.is_none()
            && self.step_axis_predicates.iter().all(Option::is_none)
            && initial.is_empty()
            && matches!(first.as_ref(), PathBooleanPredicate::ChildAttributeStringComparison { children, equal: true, .. }
                if matches!(children.as_slice(), [RelativeChildStep::Element(_)]))
            && matches!(second.as_ref(), PathBooleanPredicate::ChildPathStringComparison { path, equal: true, .. }
                if matches!(path.as_slice(), [RelativeChildStep::Element(_)]))
    }

    pub(crate) fn is_named_descendant_with_child_attribute_prefix(&self) -> bool {
        self.origin == PathOrigin::ContextDescendant
            && matches!(self.steps.as_slice(), [PathStep::ChildNamed(_)])
            && matches!(
                self.final_boolean_predicate.as_deref(),
                Some(PathBooleanPredicate::ChildAttributeStartsWith { .. })
            )
            && self.has_no_predicates_except_final_boolean()
    }

    pub(crate) fn is_named_child_with_nested_child_existence(&self) -> bool {
        use path_boolean_predicate::RelativeChildStep::Element;
        self.origin == PathOrigin::Relative
            && matches!(self.steps.as_slice(), [PathStep::ChildNamed(_)])
            && matches!(self.final_boolean_predicate.as_deref(),
                Some(PathBooleanPredicate::NestedChildPathExists {outer,inner})
                if matches!(outer.as_slice(), [Element(_),Element(_)])
                && matches!(inner.as_slice(), [Element(_)]))
            && self.has_no_predicates_except_final_boolean()
    }

    pub(crate) fn is_single_step_composed_string_match_path(&self) -> bool {
        self.origin == PathOrigin::Relative
            && matches!(
                self.steps.as_slice(),
                [PathStep::ChildNamed(_)
                    | PathStep::ChildAnyElement
                    | PathStep::AttributeNamed(_)
                    | PathStep::AttributeAny]
            )
            && matches!(
                self.final_boolean_predicate.as_deref(),
                Some(PathBooleanPredicate::ComposedString(_))
            )
            && self.final_predicate.is_none()
            && self.final_context_predicate.is_none()
            && self.sequence_position_predicate.is_none()
            && self.step_axis_predicates.iter().all(Option::is_none)
            && self.step_boolean_predicates.iter().all(Option::is_none)
            && self.step_position_predicates.iter().all(Vec::is_empty)
    }

    pub(crate) fn single_step_predicate_axis_is_reverse(&self) -> bool {
        matches!(
            self.steps.as_slice(),
            [PathStep::AncestorNamed(_)
                | PathStep::AncestorAnyElement
                | PathStep::AncestorAnyNode
                | PathStep::AncestorOrSelfNamed(_)
                | PathStep::AncestorOrSelfAnyElement
                | PathStep::AncestorOrSelfAnyNode
                | PathStep::ParentNamed(_)
                | PathStep::ParentAnyElement
                | PathStep::ParentAnyNode
                | PathStep::PrecedingNamed(_)
                | PathStep::PrecedingAnyElement
                | PathStep::PrecedingAnyNode
                | PathStep::PrecedingText
                | PathStep::PrecedingComment
                | PathStep::PrecedingProcessingInstruction
                | PathStep::PrecedingSiblingNamed(_)
                | PathStep::PrecedingSiblingAnyElement
                | PathStep::PrecedingSiblingAnyNode]
        )
    }

    #[cfg(feature = "workbench")]
    pub(crate) fn known_owned_capacity_bytes(&self) -> usize {
        self.steps.capacity() * std::mem::size_of::<PathStep>()
            + self
                .steps
                .iter()
                .map(PathStep::known_owned_capacity_bytes)
                .sum::<usize>()
            + self
                .final_predicate
                .as_deref()
                .map_or(0, AxisPredicate::known_owned_capacity_bytes)
            + self
                .final_boolean_predicate
                .as_deref()
                .map_or(0, PathBooleanPredicate::known_owned_capacity_bytes)
            + self.step_position_predicates.capacity() * std::mem::size_of::<Vec<StepPredicate>>()
            + self
                .step_position_predicates
                .iter()
                .map(|predicates| {
                    predicates.capacity() * std::mem::size_of::<StepPredicate>()
                        + predicates
                            .iter()
                            .map(|predicate| match predicate {
                                StepPredicate::ContextName(name) => name.len(),
                                StepPredicate::Position(_) => 0,
                                StepPredicate::Boolean(predicate) => {
                                    predicate.known_owned_capacity_bytes()
                                }
                            })
                            .sum::<usize>()
                })
                .sum::<usize>()
            + self.step_axis_predicates.capacity() * std::mem::size_of::<Option<AxisPredicate>>()
            + self
                .step_axis_predicates
                .iter()
                .flatten()
                .map(AxisPredicate::known_owned_capacity_bytes)
                .sum::<usize>()
            + self.step_boolean_predicates.capacity()
                * std::mem::size_of::<Option<Box<PathBooleanPredicate>>>()
            + self
                .step_boolean_predicates
                .iter()
                .flatten()
                .map(|predicate| predicate.known_owned_capacity_bytes())
                .sum::<usize>()
            + self.location.resource.capacity()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PathOrigin {
    ContextItem,
    DocumentNode,
    EmptySequence,
    Relative,
    Descendant,
    ContextDescendant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FinalContextPredicate {
    TextHasNonWhitespace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PathStep {
    ChildNamed(String),
    ChildLocalName(String),
    ChildExpandedName(ExpandedName),
    ChildNamespace(String),
    ChildAnyElement,
    ChildAnyNode,
    ChildText,
    ChildComment,
    ChildProcessingInstruction,
    ChildProcessingInstructionNamed(String),
    AttributeNamed(String),
    AttributeExpandedName(ExpandedName),
    AttributeNamespace(String),
    AttributeAny,
    AncestorNamed(String),
    AncestorAnyElement,
    AncestorAnyNode,
    AncestorOrSelfNamed(String),
    AncestorOrSelfAnyElement,
    AncestorOrSelfAnyNode,
    ParentNamed(String),
    ParentAnyElement,
    ParentAnyNode,
    SelfNamed(String),
    SelfAnyElement,
    SelfAnyNode,
    SelfText,
    SelfComment,
    SelfProcessingInstruction,
    DescendantNamed(String),
    DescendantAnyElement,
    DescendantAnyNode,
    DescendantOrSelfNamed(String),
    DescendantOrSelfAnyElement,
    DescendantOrSelfAnyNode,
    FollowingNamed(String),
    FollowingAnyElement,
    FollowingAnyNode,
    FollowingText,
    FollowingComment,
    FollowingProcessingInstruction,
    FollowingSiblingNamed(String),
    FollowingSiblingAnyElement,
    FollowingSiblingAnyNode,
    FollowingSiblingText,
    PrecedingNamed(String),
    PrecedingAnyElement,
    PrecedingAnyNode,
    PrecedingText,
    PrecedingComment,
    PrecedingProcessingInstruction,
    PrecedingSiblingNamed(String),
    PrecedingSiblingAnyElement,
    PrecedingSiblingAnyNode,
    PrecedingSiblingText,
}

impl PathStep {
    #[cfg(feature = "workbench")]
    fn known_owned_capacity_bytes(&self) -> usize {
        match self {
            Self::ChildNamed(value)
            | Self::ChildLocalName(value)
            | Self::ChildProcessingInstructionNamed(value)
            | Self::ChildNamespace(value)
            | Self::AttributeNamed(value)
            | Self::AttributeNamespace(value)
            | Self::AncestorNamed(value)
            | Self::AncestorOrSelfNamed(value)
            | Self::ParentNamed(value)
            | Self::SelfNamed(value)
            | Self::DescendantNamed(value)
            | Self::DescendantOrSelfNamed(value)
            | Self::FollowingNamed(value)
            | Self::FollowingSiblingNamed(value)
            | Self::PrecedingNamed(value)
            | Self::PrecedingSiblingNamed(value) => value.capacity(),
            Self::ChildExpandedName(name) | Self::AttributeExpandedName(name) => {
                name.local.capacity()
                    + name
                        .namespace
                        .as_ref()
                        .map_or(0, std::string::String::capacity)
            }
            _ => 0,
        }
    }

    fn from_validated(value: &str) -> Option<Self> {
        if value == "." {
            return Some(Self::SelfAnyNode);
        }
        if value == ".." {
            return Some(Self::ParentAnyNode);
        }
        if let Some(name_test) = value
            .strip_prefix("attribute::")
            .or_else(|| value.strip_prefix('@'))
        {
            return match name_test {
                "*" | "node()" => Some(Self::AttributeAny),
                "text()" => None,
                "xml:lang" => Some(Self::AttributeExpandedName(ExpandedName {
                    namespace: Some(XML_NAMESPACE.to_owned()),
                    local: "lang".to_owned(),
                })),
                _ => Some(Self::AttributeNamed(name_test.to_owned())),
            };
        }
        if let Some(name_test) = value.strip_prefix("ancestor::") {
            return Self::from_ancestor_name_test(name_test);
        }
        if let Some(name_test) = value.strip_prefix("ancestor-or-self::") {
            return Self::from_ancestor_or_self_name_test(name_test);
        }
        if let Some(name_test) = value.strip_prefix("parent::") {
            return match name_test {
                "*" => Some(Self::ParentAnyElement),
                "node()" => Some(Self::ParentAnyNode),
                "text()" => None,
                _ => Some(Self::ParentNamed(name_test.to_owned())),
            };
        }
        if let Some(name_test) = value.strip_prefix("self::") {
            return Some(Self::from_self_name_test(name_test));
        }
        if let Some(name_test) = value.strip_prefix("descendant::") {
            return match name_test {
                "*" => Some(Self::DescendantAnyElement),
                "node()" => Some(Self::DescendantAnyNode),
                "text()" => None,
                _ => Some(Self::DescendantNamed(name_test.to_owned())),
            };
        }
        if let Some(name_test) = value.strip_prefix("descendant-or-self::") {
            return match name_test {
                "*" => Some(Self::DescendantOrSelfAnyElement),
                "node()" => Some(Self::DescendantOrSelfAnyNode),
                "text()" => None,
                _ => Some(Self::DescendantOrSelfNamed(name_test.to_owned())),
            };
        }
        if let Some(name_test) = value.strip_prefix("following-sibling::") {
            return match name_test {
                "*" => Some(Self::FollowingSiblingAnyElement),
                "node()" => Some(Self::FollowingSiblingAnyNode),
                "text()" => Some(Self::FollowingSiblingText),
                _ => Some(Self::FollowingSiblingNamed(name_test.to_owned())),
            };
        }
        if let Some(name_test) = value.strip_prefix("following::") {
            return match name_test {
                "*" => Some(Self::FollowingAnyElement),
                "node()" => Some(Self::FollowingAnyNode),
                "text()" => Some(Self::FollowingText),
                "comment()" => Some(Self::FollowingComment),
                "processing-instruction()" => Some(Self::FollowingProcessingInstruction),
                _ => Some(Self::FollowingNamed(name_test.to_owned())),
            };
        }
        if let Some(name_test) = value.strip_prefix("preceding::") {
            return Some(Self::from_preceding_name_test(name_test));
        }
        if let Some(name_test) = value.strip_prefix("preceding-sibling::") {
            return match name_test {
                "*" => Some(Self::PrecedingSiblingAnyElement),
                "node()" => Some(Self::PrecedingSiblingAnyNode),
                "text()" => Some(Self::PrecedingSiblingText),
                _ => Some(Self::PrecedingSiblingNamed(name_test.to_owned())),
            };
        }
        let name_test = value.strip_prefix("child::").unwrap_or(value);
        if let Some(target) = processing_instruction_target(name_test) {
            return Some(Self::ChildProcessingInstructionNamed(target.to_owned()));
        }
        Some(match name_test {
            "*" | "element()" => Self::ChildAnyElement,
            "node()" => Self::ChildAnyNode,
            "text()" => Self::ChildText,
            "comment()" => Self::ChildComment,
            "processing-instruction()" => Self::ChildProcessingInstruction,
            _ if name_test.strip_prefix("*:").is_some_and(is_ncname) => {
                Self::ChildLocalName(name_test[2..].to_owned())
            }
            _ => Self::ChildNamed(name_test.to_owned()),
        })
    }

    fn from_ancestor_name_test(name_test: &str) -> Option<Self> {
        match name_test {
            "*" => Some(Self::AncestorAnyElement),
            "node()" => Some(Self::AncestorAnyNode),
            "text()" => None,
            _ => Some(Self::AncestorNamed(name_test.to_owned())),
        }
    }

    fn from_ancestor_or_self_name_test(name_test: &str) -> Option<Self> {
        match name_test {
            "*" => Some(Self::AncestorOrSelfAnyElement),
            "node()" => Some(Self::AncestorOrSelfAnyNode),
            "text()" => None,
            _ => Some(Self::AncestorOrSelfNamed(name_test.to_owned())),
        }
    }

    fn from_self_name_test(name_test: &str) -> Self {
        match name_test {
            "*" => Self::SelfAnyElement,
            "node()" => Self::SelfAnyNode,
            "text()" => Self::SelfText,
            "comment()" => Self::SelfComment,
            "processing-instruction()" => Self::SelfProcessingInstruction,
            _ => Self::SelfNamed(name_test.to_owned()),
        }
    }

    fn from_preceding_name_test(name_test: &str) -> Self {
        match name_test {
            "*" => Self::PrecedingAnyElement,
            "node()" => Self::PrecedingAnyNode,
            "text()" => Self::PrecedingText,
            "comment()" => Self::PrecedingComment,
            "processing-instruction()" => Self::PrecedingProcessingInstruction,
            _ => Self::PrecedingNamed(name_test.to_owned()),
        }
    }

    fn uses_attribute_axis(&self) -> bool {
        matches!(
            self,
            Self::AttributeNamed(_)
                | Self::AttributeExpandedName(_)
                | Self::AttributeNamespace(_)
                | Self::AttributeAny
        )
    }

    fn uses_parent_axis(&self) -> bool {
        matches!(
            self,
            Self::ParentNamed(_) | Self::ParentAnyElement | Self::ParentAnyNode
        )
    }

    fn uses_ancestor_axis(&self) -> bool {
        matches!(
            self,
            Self::AncestorNamed(_) | Self::AncestorAnyElement | Self::AncestorAnyNode
        )
    }

    fn uses_ancestor_or_self_axis(&self) -> bool {
        matches!(
            self,
            Self::AncestorOrSelfNamed(_)
                | Self::AncestorOrSelfAnyElement
                | Self::AncestorOrSelfAnyNode
        )
    }

    fn uses_self_axis(&self) -> bool {
        matches!(
            self,
            Self::SelfNamed(_)
                | Self::SelfAnyElement
                | Self::SelfAnyNode
                | Self::SelfText
                | Self::SelfComment
                | Self::SelfProcessingInstruction
        )
    }

    fn uses_descendant_axis(&self) -> bool {
        matches!(
            self,
            Self::DescendantNamed(_) | Self::DescendantAnyElement | Self::DescendantAnyNode
        )
    }

    fn uses_descendant_or_self_axis(&self) -> bool {
        matches!(
            self,
            Self::DescendantOrSelfNamed(_)
                | Self::DescendantOrSelfAnyElement
                | Self::DescendantOrSelfAnyNode
        )
    }

    fn uses_following_sibling_axis(&self) -> bool {
        matches!(
            self,
            Self::FollowingSiblingNamed(_)
                | Self::FollowingSiblingAnyElement
                | Self::FollowingSiblingAnyNode
                | Self::FollowingSiblingText
        )
    }

    fn uses_following_axis(&self) -> bool {
        matches!(
            self,
            Self::FollowingNamed(_)
                | Self::FollowingAnyElement
                | Self::FollowingAnyNode
                | Self::FollowingText
                | Self::FollowingComment
                | Self::FollowingProcessingInstruction
        )
    }

    fn uses_preceding_axis(&self) -> bool {
        matches!(
            self,
            Self::PrecedingNamed(_)
                | Self::PrecedingAnyElement
                | Self::PrecedingAnyNode
                | Self::PrecedingText
                | Self::PrecedingComment
                | Self::PrecedingProcessingInstruction
        )
    }

    fn uses_preceding_sibling_axis(&self) -> bool {
        matches!(
            self,
            Self::PrecedingSiblingNamed(_)
                | Self::PrecedingSiblingAnyElement
                | Self::PrecedingSiblingAnyNode
                | Self::PrecedingSiblingText
        )
    }
}

impl PartialEq<&str> for PathStep {
    fn eq(&self, other: &&str) -> bool {
        match self {
            Self::ChildNamed(value)
            | Self::ChildLocalName(value)
            | Self::AttributeNamed(value)
            | Self::AncestorNamed(value)
            | Self::AncestorOrSelfNamed(value)
            | Self::ParentNamed(value)
            | Self::SelfNamed(value)
            | Self::DescendantNamed(value)
            | Self::DescendantOrSelfNamed(value)
            | Self::FollowingNamed(value)
            | Self::FollowingSiblingNamed(value)
            | Self::PrecedingNamed(value)
            | Self::PrecedingSiblingNamed(value) => value == *other,
            Self::ChildExpandedName(value) | Self::AttributeExpandedName(value) => {
                value.namespace.is_none() && value.local == *other
            }
            Self::ChildNamespace(_) | Self::AttributeNamespace(_) => false,
            Self::ChildAnyElement
            | Self::AncestorAnyElement
            | Self::AncestorOrSelfAnyElement
            | Self::ParentAnyElement
            | Self::SelfAnyElement
            | Self::DescendantAnyElement
            | Self::DescendantOrSelfAnyElement
            | Self::FollowingAnyElement
            | Self::FollowingSiblingAnyElement
            | Self::PrecedingAnyElement
            | Self::PrecedingSiblingAnyElement => *other == "*",
            Self::ChildAnyNode
            | Self::AncestorAnyNode
            | Self::AncestorOrSelfAnyNode
            | Self::ParentAnyNode
            | Self::SelfAnyNode
            | Self::DescendantAnyNode
            | Self::DescendantOrSelfAnyNode
            | Self::FollowingAnyNode
            | Self::FollowingSiblingAnyNode
            | Self::PrecedingAnyNode
            | Self::PrecedingSiblingAnyNode => *other == "node()",
            Self::ChildText
            | Self::SelfText
            | Self::FollowingText
            | Self::FollowingSiblingText
            | Self::PrecedingText
            | Self::PrecedingSiblingText => *other == "text()",
            Self::ChildComment
            | Self::SelfComment
            | Self::FollowingComment
            | Self::PrecedingComment => *other == "comment()",
            Self::ChildProcessingInstruction
            | Self::SelfProcessingInstruction
            | Self::FollowingProcessingInstruction
            | Self::PrecedingProcessingInstruction => *other == "processing-instruction()",
            Self::ChildProcessingInstructionNamed(target) => {
                processing_instruction_target(other).is_some_and(|other| other == target)
            }
            Self::AttributeAny => matches!(*other, "*" | "node()"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PredicateAxis {
    Child,
    ChildText,
    Attribute,
    XmlAttribute,
    MissingAttribute,
    Ancestor,
    AncestorOrSelf,
    DescendantOrSelf,
    FollowingSibling,
    Parent,
    ContextLanguage,
    ContextLocalName,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AxisPredicate {
    axis: PredicateAxis,
    name: String,
    value: Option<String>,
    position: Option<PositionPredicate>,
    conjunct: Option<Box<AxisPredicate>>,
}

impl AxisPredicate {
    fn known_owned_capacity_bytes(&self) -> usize {
        self.name.capacity()
            + self.value.as_ref().map_or(0, String::capacity)
            + self
                .conjunct
                .as_ref()
                .map_or(0, |predicate| predicate.known_owned_capacity_bytes())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PositionPredicate {
    Select(usize),
    Compare {
        operator: PositionComparison,
        value: i64,
    },
    CompareLast {
        operator: PositionComparison,
    },
    Last,
    LastMinus(usize),
    Never,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum StepPredicate {
    Position(PositionPredicate),
    ContextName(Box<str>),
    Boolean(Box<PathBooleanPredicate>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PositionComparison {
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
}

struct ParsedPathSteps {
    steps: Vec<String>,
    position_predicates: Vec<Vec<StepPredicate>>,
    axis_predicates: Vec<Option<AxisPredicate>>,
    boolean_predicates: Vec<Option<Box<PathBooleanPredicate>>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PathFailure {
    Invalid {
        standard_code: &'static str,
        detail: String,
        location: SourceLocation,
    },
    Unsupported {
        detail: String,
        location: SourceLocation,
    },
}

pub(crate) fn parse_location_path(
    expression: &str,
    location: SourceLocation,
) -> Result<LocationPath, PathFailure> {
    parse_location_path_with_compatibility(expression, location, false)
}

pub(crate) fn parse_location_path_with_compatibility(
    expression: &str,
    location: SourceLocation,
    xslt10: bool,
) -> Result<LocationPath, PathFailure> {
    validate_expression_opening(expression, &location)?;
    let (expression, sequence_position_predicate) =
        parse_complete_path_position_filter(expression).unwrap_or((expression, None));
    if let Some(origin) = origin_only_expression(expression) {
        return Ok(origin_only_path(origin, location));
    }
    let normalized_position = normalize_grouped_reverse_axis_position(expression);
    let expression = normalized_position
        .as_ref()
        .map_or(expression, |(expression, _)| expression.as_str());
    let normalized_filter = unwrap_parenthesized_reverse_axis_filter(expression);
    let first_step_predicates_use_document_order = normalized_filter.is_some()
        || normalized_position
            .as_ref()
            .is_some_and(|(_, document_order)| *document_order);
    let expression = normalized_filter.as_deref().unwrap_or(expression);
    let normalized_prefix = unwrap_parenthesized_path_prefix(expression);
    let expression = normalized_prefix.as_deref().unwrap_or(expression);
    let (expression, final_context_predicate) = parse_final_context_predicate(expression);
    let (expression, final_boolean_predicate) =
        parse_final_boolean_predicate(expression, &location, xslt10);
    let (expression, final_predicate) = parse_final_axis_predicate(expression);
    let final_predicate = final_predicate.map(Box::new);
    let (expression, origin) = parse_path_origin(expression);
    if expression.is_empty() {
        return Err(invalid_syntax(
            "the descendant path separator must be followed by a step",
            &location,
        ));
    }
    let parsed_steps = if final_predicate.is_none() {
        parse_position_steps(expression, &location, xslt10)
    } else {
        Some(ParsedPathSteps {
            steps: expression.split('/').map(str::to_owned).collect(),
            position_predicates: vec![Vec::new(); expression.split('/').count()],
            axis_predicates: vec![None; expression.split('/').count()],
            boolean_predicates: vec![None; expression.split('/').count()],
        })
    };
    if expression.ends_with('/') {
        return Err(invalid_syntax(
            format!("the location path ends with an empty step: {expression}"),
            &location,
        ));
    }
    if expression.starts_with('/')
        || (final_predicate.is_some() && expression.contains("//"))
        || parsed_steps.is_none()
    {
        return Err(PathFailure::Unsupported {
            detail: format!(
                "the private slice does not yet support this location-path form: {expression}"
            ),
            location,
        });
    }

    let ParsedPathSteps {
        mut steps,
        position_predicates: step_position_predicates,
        axis_predicates: step_axis_predicates,
        boolean_predicates: step_boolean_predicates,
    } = parsed_steps.expect("checked above");
    for step in &mut steps {
        normalize_axis_separator_whitespace(step);
        normalize_node_test_whitespace(step);
    }
    validate_unambiguous_step_syntax(&steps, expression, &location)?;
    if steps.iter().any(|step| has_unadmitted_name_test(step)) {
        if steps.iter().any(|step| {
            step.chars().any(|character| {
                !character.is_ascii_alphanumeric() && !matches!(character, '_' | '-' | '.')
            })
        }) {
            return Err(PathFailure::Unsupported {
                detail: format!(
                    "the expression uses syntax outside the private location-path grammar: {expression}"
                ),
                location,
            });
        }
        return Err(invalid_syntax(
            format!("the private slice found an invalid name test in: {expression}"),
            &location,
        ));
    }
    let steps = lower_validated_steps(&steps, &location)?;
    Ok(LocationPath {
        steps,
        origin,
        final_predicate,
        final_boolean_predicate,
        final_context_predicate,
        sequence_position_predicate,
        first_step_predicates_use_document_order,
        step_axis_predicates,
        step_boolean_predicates,
        step_position_predicates,
        location,
    })
}

fn origin_only_expression(expression: &str) -> Option<PathOrigin> {
    match expression {
        "." => Some(PathOrigin::ContextItem),
        "/" => Some(PathOrigin::DocumentNode),
        "()" => Some(PathOrigin::EmptySequence),
        _ => None,
    }
}

pub(crate) fn parse_xslt10_location_path(
    expression: &str,
    location: SourceLocation,
) -> Result<LocationPath, PathFailure> {
    let parse_location_path = |expression: &str, location| {
        parse_location_path_with_compatibility(expression, location, true)
    };
    let expression = strip_enclosing_path_parentheses(expression.trim());
    if expression.trim() == "current()" {
        return parse_location_path(".", location);
    }
    let normalized = normalize_xslt10_following_sibling_boolean_predicate(expression);
    let expression = normalized.as_deref().unwrap_or(expression);
    if let Some((path, matches)) = xslt10_static_comparison_predicate(expression) {
        return parse_location_path(if matches { path } else { "()" }, location);
    }
    if let Some(normalized) = normalize_xslt10_outer_attribute_comparison(expression) {
        let mut path = parse_location_path(&normalized, location)?;
        path.promote_xslt10_outer_attribute_markers();
        return Ok(path);
    }
    if let Some(normalized) = normalize_xslt10_outer_context_comparison(expression)
        && let Ok(path) = parse_location_path(&normalized, location.clone())
    {
        return Ok(path);
    }
    parse_location_path(expression, location)
}

fn normalize_xslt10_outer_context_comparison(expression: &str) -> Option<String> {
    let marker = "current()";
    let start = find_xslt10_current_call(expression, marker)?;
    let mut normalized = String::with_capacity(expression.len() - marker.len() + 3);
    normalized.push_str(&expression[..start]);
    normalized.push('\'');
    normalized.push(XSLT10_OUTER_ATTRIBUTE_MARKER);
    normalized.push('\'');
    normalized.push_str(&expression[start + marker.len()..]);
    let predicate = normalized.rsplit_once('[')?.1.strip_suffix(']')?;
    (path_boolean_predicate::recognizes_parent_child_outer_context_equality(predicate)
        || path_boolean_predicate::recognizes_context_outer_context_equality(predicate)
        || path_boolean_predicate::recognizes_context_outer_ancestor_or_self_equality(predicate))
    .then_some(normalized)
}

fn normalize_xslt10_outer_attribute_comparison(expression: &str) -> Option<String> {
    let marker = "current()/@";
    let start = find_xslt10_current_call(expression, marker)?;
    let name_start = start + marker.len();
    let outer_attribute = expression[name_start..]
        .chars()
        .take_while(|character| is_ncname_char(*character))
        .collect::<String>();
    if !is_ncname(&outer_attribute) {
        return None;
    }
    let mut normalized = String::with_capacity(expression.len() + 3);
    normalized.push_str(&expression[..start]);
    normalized.push('\'');
    normalized.push(XSLT10_OUTER_ATTRIBUTE_MARKER);
    normalized.push_str(&outer_attribute);
    normalized.push('\'');
    normalized.push_str(&expression[name_start + outer_attribute.len()..]);
    Some(normalized)
}

// Only the unqualified XSLT function call is eligible for this private lowering.
// Literal text and similarly suffixed function names must remain untouched.
fn find_xslt10_current_call(expression: &str, marker: &str) -> Option<usize> {
    let mut quote = None;
    let mut previous = None;
    for (offset, character) in expression.char_indices() {
        match (quote, character) {
            (Some(delimiter), character) if character == delimiter => quote = None,
            (None, '\'' | '"') => quote = Some(character),
            (None, 'c')
                if expression[offset..].starts_with(marker)
                    && !previous
                        .is_some_and(|character| is_ncname_char(character) || character == ':') =>
            {
                return Some(offset);
            }
            _ => {}
        }
        previous = Some(character);
    }
    None
}

fn xslt10_static_comparison_predicate(expression: &str) -> Option<(&str, bool)> {
    let expression = expression.trim();
    let open = expression.rfind('[')?;
    let path = expression[..open].trim();
    let predicate = expression[open + 1..].strip_suffix(']')?.trim();
    if path.is_empty() || path.contains(['[', ']']) {
        return None;
    }
    let matches = constant_boolean_experiment::fold_xpath10_mixed_equality(predicate)
        .or_else(|| {
            constant_boolean_experiment::fold_xpath10_chained_ordered_literal_comparison(predicate)
        })
        .or_else(|| {
            constant_boolean_experiment::fold_xpath10_ordered_literal_comparison(predicate)
        })?;
    Some((path, matches))
}

fn normalize_xslt10_following_sibling_boolean_predicate(expression: &str) -> Option<String> {
    let expression = expression.trim();
    let open = expression.rfind('[')?;
    let path = expression[..open].trim();
    let predicate = expression[open + 1..].strip_suffix(']')?;
    if path.is_empty() || path.contains(['[', ']']) {
        return None;
    }
    let compact = predicate
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect::<Vec<_>>();
    matches!(
        compact.as_slice(),
        b"true()=following-sibling::*"
            | b"following-sibling::*=true()"
            | b"false()!=following-sibling::*"
            | b"following-sibling::*!=false()"
    )
    .then(|| format!("{path}[following-sibling::*]"))
}

fn normalize_axis_separator_whitespace(step: &mut String) {
    let Some((axis, node_test)) = step.split_once("::") else {
        return;
    };
    let axis = axis.trim_end_matches(is_xpath_whitespace);
    let node_test = node_test.trim_start_matches(is_xpath_whitespace);
    if axis.len() + 2 + node_test.len() != step.len() {
        *step = format!("{axis}::{node_test}");
    }
}

fn normalize_node_test_whitespace(step: &mut String) {
    let Some((head, arguments)) = step.rsplit_once('(') else {
        return;
    };
    let Some(arguments) = arguments.strip_suffix(')') else {
        return;
    };
    let head = head.trim_end_matches(is_xpath_whitespace);
    let node_test = head.rsplit_once("::").map_or(head, |(_, value)| value);
    let arguments = arguments.trim_matches(is_xpath_whitespace);
    let empty_node_test =
        matches!(node_test, "node" | "text" | "element" | "comment") && arguments.is_empty();
    let processing_instruction = node_test == "processing-instruction"
        && (arguments.is_empty()
            || processing_instruction_target(&format!("processing-instruction({arguments})"))
                .is_some());
    if empty_node_test || processing_instruction {
        *step = format!("{head}({arguments})");
    }
}

fn unwrap_parenthesized_reverse_axis_filter(expression: &str) -> Option<String> {
    let expression = expression.strip_prefix('(')?;
    let close = expression.find(')')?;
    let inner = &expression[..close];
    let suffix = &expression[close + 1..];
    let supported_reverse_axis = inner.starts_with("ancestor::")
        || inner.starts_with("ancestor-or-self::")
        || inner.starts_with("preceding::")
        || inner.starts_with("preceding-sibling::");
    if !supported_reverse_axis
        || inner.contains(['/', '[', ']', '(', ')'])
        || !suffix.starts_with('[')
    {
        return None;
    }
    Some(format!("{inner}{suffix}"))
}

fn parse_complete_path_position_filter(
    expression: &str,
) -> Option<(&str, Option<PositionPredicate>)> {
    let expression = expression.trim();
    if !expression.starts_with('(') {
        return None;
    }
    let close = matching_path_parenthesis(expression, 0)?;
    let suffix = expression[close + 1..].trim();
    let inner = expression[1..close].trim();
    let predicate = if suffix == "[last()]" {
        PositionPredicate::Last
    } else {
        // Numeric sequence filters are admitted only for simple location paths.
        // Do not steal parenthesized arithmetic/sequences from their compiler.
        if !inner.split('/').all(|step| {
            step.is_empty()
                || matches!(step, "." | ".." | "*")
                || is_ncname(step.strip_prefix('@').unwrap_or(step))
                || step.split_once("::").is_some_and(|(axis, test)| {
                    matches!(
                        axis,
                        "child"
                            | "descendant"
                            | "descendant-or-self"
                            | "ancestor"
                            | "ancestor-or-self"
                            | "following"
                            | "following-sibling"
                            | "preceding"
                            | "preceding-sibling"
                            | "self"
                            | "parent"
                            | "attribute"
                    ) && (test == "*" || is_ncname(test))
                })
        }) {
            return None;
        }
        let index = suffix.strip_prefix('[')?.strip_suffix(']')?.trim();
        if index.is_empty() || !index.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        match index.parse::<usize>().ok()? {
            0 => PositionPredicate::Never,
            value => PositionPredicate::Select(value),
        }
    };
    (!inner.is_empty() && !matches!(inner, "." | "/" | "()")).then_some((inner, Some(predicate)))
}

fn unwrap_parenthesized_path_prefix(expression: &str) -> Option<String> {
    if !expression.starts_with('(') {
        return None;
    }
    let close = matching_path_parenthesis(expression, 0)?;
    let inner = expression[1..close].trim();
    let suffix = expression[close + 1..].trim_start();
    if inner.is_empty()
        || inner.contains('|')
        || !suffix.starts_with('/')
        || suffix.starts_with("//")
    {
        return None;
    }
    Some(format!("{inner}{suffix}"))
}

fn normalize_grouped_reverse_axis_position(expression: &str) -> Option<(String, bool)> {
    let expression = strip_enclosing_path_parentheses(expression.trim());
    let slash = first_top_level_path_slash(expression)?;
    let lexical_group = expression[..slash].trim();
    let suffix = &expression[slash..];
    if suffix.starts_with("//") {
        return None;
    }
    let group = strip_enclosing_path_parentheses(lexical_group);
    let Some((base, predicate)) = group.rsplit_once('[') else {
        let supported_reverse_axis = group.starts_with("ancestor::")
            || group.starts_with("ancestor-or-self::")
            || group.starts_with("preceding::")
            || group.starts_with("preceding-sibling::");
        return (group != lexical_group
            && supported_reverse_axis
            && !group.contains(['/', '[', ']', '(', ')']))
        .then(|| (format!("{group}{suffix}"), true));
    };
    let position = predicate.strip_suffix(']')?.trim().parse::<usize>().ok()?;
    let base = base.trim();
    let step = strip_enclosing_path_parentheses(base);
    let predicate_uses_document_order = step != base;
    let supported_reverse_axis = step.starts_with("ancestor::")
        || step.starts_with("ancestor-or-self::")
        || step.starts_with("preceding::")
        || step.starts_with("preceding-sibling::");
    if position == 0 || !supported_reverse_axis || step.contains(['/', '[', ']', '(', ')']) {
        return None;
    }
    Some((
        format!("{step}[{position}]{suffix}"),
        predicate_uses_document_order,
    ))
}

pub(crate) fn strip_enclosing_path_parentheses(mut expression: &str) -> &str {
    loop {
        let Some(inner) = expression
            .strip_prefix('(')
            .and_then(|expression| expression.strip_suffix(')'))
        else {
            return expression;
        };
        if matching_path_parenthesis(expression, 0) != Some(expression.len() - 1) {
            return expression;
        }
        expression = inner.trim();
    }
}

fn first_top_level_path_slash(expression: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (index, character) in expression.char_indices() {
        match character {
            '(' => depth += 1,
            ')' => depth = depth.checked_sub(1)?,
            '/' if depth == 0 => return Some(index),
            _ => {}
        }
    }
    None
}

fn matching_path_parenthesis(expression: &str, opening: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (index, character) in expression
        .char_indices()
        .skip_while(|(index, _)| *index < opening)
    {
        match character {
            '(' => depth += 1,
            ')' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

fn is_xpath_whitespace(character: char) -> bool {
    matches!(character, '\u{9}' | '\u{A}' | '\u{D}' | ' ')
}

fn parse_qualified_path_axis_step(
    step: &str,
    location: &SourceLocation,
) -> Result<Option<PathStep>, PathFailure> {
    let Some((_, name_test)) = step.split_once("::") else {
        return Ok(None);
    };
    if name_test.contains(':') {
        return Err(PathFailure::Unsupported {
            detail: format!(
                "the private slice does not support a qualified name test on this axis step: {step}"
            ),
            location: location.clone(),
        });
    }
    PathStep::from_validated(step)
        .filter(|parsed| !matches!(parsed, PathStep::ChildNamed(name) if name == step))
        .map(Some)
        .ok_or_else(|| PathFailure::Unsupported {
            detail: format!(
                "the private slice does not support this qualified location-path axis step: {step}"
            ),
            location: location.clone(),
        })
}

fn parse_qualified_path_origin<'a>(
    expression: &'a str,
    location: &SourceLocation,
) -> Result<(PathOrigin, &'a str), PathFailure> {
    if let Some(path) = expression.strip_prefix(".//") {
        Ok((PathOrigin::ContextDescendant, path))
    } else if let Some(path) = expression.strip_prefix("//") {
        Ok((PathOrigin::Descendant, path))
    } else if let Some(path) = expression.strip_prefix('/') {
        Ok((PathOrigin::DocumentNode, path))
    } else if expression.contains("//") {
        Err(PathFailure::Unsupported {
            detail: format!(
                "the private slice does not support this qualified location-path form: {expression}"
            ),
            location: location.clone(),
        })
    } else {
        Ok((PathOrigin::Relative, expression))
    }
}

fn reject_qualified_function_path(
    expression: &str,
    location: &SourceLocation,
    resolve_prefix: &mut impl FnMut(&str) -> Option<String>,
) -> Result<(), PathFailure> {
    // A leading qualified function call is not a qualified child name test.
    // This selector does not implement function calls; leave their arguments
    // unparsed rather than diagnosing the whole call as a malformed QName.
    if let Some((name, _)) = expression.split_once('(')
        && let Some((prefix, local)) = name.trim().split_once(':')
        && is_ncname(prefix)
        && is_ncname(local)
    {
        if resolve_prefix(prefix).is_none() {
            return Err(PathFailure::Invalid {
                standard_code: "XPST0081",
                detail: format!("the XPath function name uses an unbound prefix: {prefix}"),
                location: location.clone(),
            });
        }
        return Err(PathFailure::Unsupported {
            detail: format!(
                "the private location-path selector does not support a qualified function call: {}",
                name.trim()
            ),
            location: location.clone(),
        });
    }
    Ok(())
}

/// Parses the deliberately narrow qualified-child path needed by static `XPath`
/// expressions while preserving the existing location-path execution backend.
pub(crate) fn parse_qualified_child_path(
    expression: &str,
    location: SourceLocation,
    mut resolve_prefix: impl FnMut(&str) -> Option<String>,
) -> Result<LocationPath, PathFailure> {
    validate_expression_opening(expression, &location)?;
    reject_qualified_function_path(expression, &location, &mut resolve_prefix)?;
    if !expression.is_ascii() || expression.ends_with('/') {
        return Err(PathFailure::Unsupported {
            detail: format!(
                "the private slice does not support this qualified location-path form: {expression}"
            ),
            location,
        });
    }

    if expression.contains('[')
        && let Some(path) = parse_predicated_qualified_child_path(
            expression,
            location.clone(),
            &mut resolve_prefix,
        )?
    {
        return Ok(path);
    }

    let (origin, expression) = parse_qualified_path_origin(expression, &location)?;
    if expression.is_empty() {
        return Err(invalid_syntax(
            "a descendant abbreviation requires a following name test",
            &location,
        ));
    }

    let mut found_qualified_step = false;
    let mut steps = Vec::new();
    for step in expression.split('/') {
        if let Some(parsed) = parse_qualified_path_axis_step(step, &location)? {
            steps.push(parsed);
            continue;
        }
        if let Some(parsed) = match step {
            "node()" => Some(PathStep::ChildAnyNode),
            "text()" => Some(PathStep::ChildText),
            "comment()" => Some(PathStep::ChildComment),
            "processing-instruction()" => Some(PathStep::ChildProcessingInstruction),
            _ => None,
        } {
            steps.push(parsed);
            continue;
        }
        let (attribute, name_test) = step
            .strip_prefix('@')
            .map_or((false, step), |name| (true, name));
        let Some((prefix, local)) = name_test.split_once(':') else {
            if !is_ncname(name_test) {
                return Err(invalid_syntax(
                    format!("the qualified path contains an invalid name test: {expression}"),
                    &location,
                ));
            }
            steps.push(if attribute {
                PathStep::AttributeNamed(name_test.to_owned())
            } else {
                PathStep::ChildNamed(name_test.to_owned())
            });
            continue;
        };
        if !is_ncname(prefix) || (local != "*" && !is_ncname(local)) || local.contains(':') {
            return Err(invalid_syntax(
                format!("the qualified path contains an invalid QName: {step}"),
                &location,
            ));
        }
        let namespace = resolve_prefix(prefix).ok_or_else(|| PathFailure::Invalid {
            standard_code: "XPST0081",
            detail: format!("the XPath name test uses an unbound prefix: {prefix}"),
            location: location.clone(),
        })?;
        found_qualified_step = true;
        steps.push(if local == "*" && attribute {
            PathStep::AttributeNamespace(namespace)
        } else if local == "*" {
            PathStep::ChildNamespace(namespace)
        } else {
            let name = ExpandedName {
                namespace: Some(namespace),
                local: local.to_owned(),
            };
            if attribute {
                PathStep::AttributeExpandedName(name)
            } else {
                PathStep::ChildExpandedName(name)
            }
        });
    }
    if !found_qualified_step {
        return Err(PathFailure::Unsupported {
            detail: format!("the location path has no qualified child step: {expression}"),
            location,
        });
    }
    Ok(qualified_location_path(steps, origin, location))
}

fn qualified_location_path(
    steps: Vec<PathStep>,
    origin: PathOrigin,
    location: SourceLocation,
) -> LocationPath {
    let step_count = steps.len();
    LocationPath {
        steps,
        origin,
        final_predicate: None,
        final_boolean_predicate: None,
        final_context_predicate: None,
        sequence_position_predicate: None,
        first_step_predicates_use_document_order: false,
        step_axis_predicates: vec![None; step_count],
        step_boolean_predicates: vec![None; step_count],
        step_position_predicates: vec![Vec::new(); step_count],
        location,
    }
}

fn parse_predicated_qualified_child_path(
    expression: &str,
    location: SourceLocation,
    resolve_prefix: &mut impl FnMut(&str) -> Option<String>,
) -> Result<Option<LocationPath>, PathFailure> {
    let mut rewritten = String::with_capacity(expression.len());
    let mut qualified_names = Vec::new();
    for (index, step) in expression.split('/').enumerate() {
        if index > 0 {
            rewritten.push('/');
        }
        if step.is_empty() {
            continue;
        }
        let predicate_start = step.find('[').unwrap_or(step.len());
        let (node_test, suffix) = step.split_at(predicate_start);
        let (attribute, name_test) = node_test
            .strip_prefix('@')
            .map_or((false, node_test), |name| (true, name));
        let Some((prefix, local)) = name_test.split_once(':') else {
            rewritten.push_str(step);
            continue;
        };
        if name_test.matches(':').count() != 1 || !is_ncname(prefix) || !is_ncname(local) {
            return Ok(None);
        }
        let namespace = resolve_prefix(prefix).ok_or_else(|| PathFailure::Invalid {
            standard_code: "XPST0081",
            detail: format!("the XPath name test uses an unbound prefix: {prefix}"),
            location: location.clone(),
        })?;
        let placeholder = format!("fastxsltQualifiedName{}", qualified_names.len());
        if attribute {
            rewritten.push('@');
        }
        rewritten.push_str(&placeholder);
        rewritten.push_str(suffix);
        qualified_names.push((
            placeholder,
            ExpandedName {
                namespace: Some(namespace),
                local: local.to_owned(),
            },
            attribute,
        ));
    }
    if qualified_names.is_empty() {
        return Ok(None);
    }
    let mut path = parse_location_path(&rewritten, location)?;
    for (placeholder, expanded, attribute) in qualified_names {
        let Some(step) = path.steps.iter_mut().find(|step| {
            matches!(step, PathStep::ChildNamed(name) | PathStep::AttributeNamed(name) if name == &placeholder)
        }) else {
            return Ok(None);
        };
        *step = if attribute {
            PathStep::AttributeExpandedName(expanded)
        } else {
            PathStep::ChildExpandedName(expanded)
        };
    }
    Ok(Some(path))
}

fn has_unadmitted_name_test(step: &str) -> bool {
    let name_test = step
        .strip_prefix("child::")
        .or_else(|| step.strip_prefix("attribute::"))
        .or_else(|| step.strip_prefix("ancestor::"))
        .or_else(|| step.strip_prefix("ancestor-or-self::"))
        .or_else(|| step.strip_prefix("parent::"))
        .or_else(|| step.strip_prefix("self::"))
        .or_else(|| step.strip_prefix("descendant::"))
        .or_else(|| step.strip_prefix("descendant-or-self::"))
        .or_else(|| step.strip_prefix("following::"))
        .or_else(|| step.strip_prefix("following-sibling::"))
        .or_else(|| step.strip_prefix("preceding::"))
        .or_else(|| step.strip_prefix("preceding-sibling::"))
        .or_else(|| step.strip_prefix('@'))
        .unwrap_or(if matches!(step, "." | "..") {
            "node()"
        } else {
            step
        });
    let admitted_axis_kind = (!step.contains("::")
        || step.starts_with("child::")
        || step.starts_with("following::")
        || step.starts_with("preceding::")
        || step.starts_with("self::"))
        && matches!(
            name_test,
            "element()" | "comment()" | "processing-instruction()"
        );
    let admitted_named_processing_instruction = (!step.contains("::")
        || step.starts_with("child::"))
        && processing_instruction_target(name_test).is_some();
    let admitted_local_wildcard = (!step.contains("::") || step.starts_with("child::"))
        && name_test.strip_prefix("*:").is_some_and(is_ncname);
    let admitted_xml_attribute =
        (step.starts_with('@') || step.starts_with("attribute::")) && name_test == "xml:lang";
    !matches!(name_test, "*" | "node()" | "text()")
        && !admitted_axis_kind
        && !admitted_named_processing_instruction
        && !admitted_local_wildcard
        && !admitted_xml_attribute
        && !is_ncname(name_test)
}

fn processing_instruction_target(name_test: &str) -> Option<&str> {
    let argument = name_test
        .strip_prefix("processing-instruction(")?
        .strip_suffix(')')?;
    for delimiter in ['\'', '"'] {
        let target = argument
            .strip_prefix(delimiter)
            .and_then(|value| value.strip_suffix(delimiter));
        if let Some(target) = target.filter(|value| *value == "*" || is_ncname(value)) {
            return Some(target);
        }
    }
    None
}

fn validate_expression_opening(
    expression: &str,
    location: &SourceLocation,
) -> Result<(), PathFailure> {
    if expression.is_empty() {
        return Err(invalid_syntax("the path expression is empty", location));
    }
    if is_declaration_shaped_xpath_syntax(expression) {
        return Err(invalid_syntax(
            "function declarations are not permitted in an XPath expression",
            location,
        ));
    }
    if expression.trim_start().starts_with('{') {
        return Err(invalid_syntax(
            "a path expression cannot begin with an enclosed-expression delimiter",
            location,
        ));
    }
    if contains_unquoted_forbidden_path_punctuation(expression) {
        return Err(invalid_syntax(
            "the path expression contains punctuation that is not part of XPath location-path syntax",
            location,
        ));
    }
    if has_adjacent_numeric_tokens(expression) {
        return Err(invalid_syntax(
            "the path expression contains adjacent numeric operands without an operator",
            location,
        ));
    }
    Ok(())
}

fn contains_unquoted_forbidden_path_punctuation(expression: &str) -> bool {
    let mut quote = None;
    for character in expression.chars() {
        if matches!(character, '\'' | '"') {
            if quote == Some(character) {
                quote = None;
            } else if quote.is_none() {
                quote = Some(character);
            }
        } else if quote.is_none() && matches!(character, ';' | '\\') {
            return true;
        }
    }
    false
}

fn has_adjacent_numeric_tokens(expression: &str) -> bool {
    let mut previous_was_numeric = false;
    for token in expression.split_ascii_whitespace() {
        let is_numeric = token.parse::<f64>().is_ok();
        if previous_was_numeric && is_numeric {
            return true;
        }
        previous_was_numeric = is_numeric;
    }
    false
}

fn is_declaration_shaped_xpath_syntax(expression: &str) -> bool {
    let mut tokens = expression.split_ascii_whitespace();
    matches!(tokens.next(), Some("declare" | "eclare")) && tokens.next() == Some("function")
}

/// Lexical routing fact; a colon in a string literal is not `QName` syntax.
pub(crate) fn has_unquoted_colon(expression: &str) -> bool {
    let mut quote = None;
    for character in expression.chars() {
        match (quote, character) {
            (Some(delimiter), character) if character == delimiter => quote = None,
            (None, '\'' | '"') => quote = Some(character),
            (None, ':') => return true,
            _ => {}
        }
    }
    false
}

fn validate_unambiguous_step_syntax(
    steps: &[String],
    expression: &str,
    location: &SourceLocation,
) -> Result<(), PathFailure> {
    let has_malformed_namespace_wildcard = steps.iter().any(|step| {
        has_unquoted_colon(step)
            && !step.contains("::")
            && (step.contains("(:") || step.chars().any(char::is_whitespace))
    });
    if has_malformed_namespace_wildcard {
        return Err(invalid_syntax(
            format!("the location path contains a malformed namespace wildcard: {expression}"),
            location,
        ));
    }
    let has_unknown_axis = steps.iter().any(|step| {
        step.split_once("::").is_some_and(|(axis, _)| {
            !matches!(
                axis,
                "ancestor"
                    | "ancestor-or-self"
                    | "attribute"
                    | "child"
                    | "descendant"
                    | "descendant-or-self"
                    | "following"
                    | "following-sibling"
                    | "namespace"
                    | "parent"
                    | "preceding"
                    | "preceding-sibling"
                    | "self"
            )
        })
    });
    if has_unknown_axis {
        return Err(invalid_syntax(
            format!("the location path uses an unknown axis name: {expression}"),
            location,
        ));
    }
    let has_invalid_axis_node_test = steps.iter().any(|step| {
        step.split_once("::").is_some_and(|(_, node_test)| {
            node_test
                .strip_suffix("()")
                .is_some_and(|name| !is_standard_kind_test_name(name))
        })
    });
    if has_invalid_axis_node_test {
        return Err(invalid_syntax(
            format!("the location path contains an invalid axis node test: {expression}"),
            location,
        ));
    }
    if steps.iter().any(|step| step.ends_with(':')) {
        return Err(invalid_syntax(
            format!("the location path contains an incomplete QName: {expression}"),
            location,
        ));
    }
    Ok(())
}

fn is_standard_kind_test_name(name: &str) -> bool {
    matches!(
        name,
        "attribute"
            | "comment"
            | "document-node"
            | "element"
            | "namespace-node"
            | "node"
            | "processing-instruction"
            | "schema-attribute"
            | "schema-element"
            | "text"
    )
}

fn invalid_syntax(detail: impl Into<String>, location: &SourceLocation) -> PathFailure {
    PathFailure::Invalid {
        standard_code: "XPST0003",
        detail: detail.into(),
        location: location.clone(),
    }
}

fn origin_only_path(origin: PathOrigin, location: SourceLocation) -> LocationPath {
    LocationPath {
        steps: Vec::new(),
        origin,
        final_predicate: None,
        final_boolean_predicate: None,
        final_context_predicate: None,
        sequence_position_predicate: None,
        first_step_predicates_use_document_order: false,
        step_axis_predicates: Vec::new(),
        step_boolean_predicates: Vec::new(),
        step_position_predicates: Vec::new(),
        location,
    }
}

fn parse_final_context_predicate(expression: &str) -> (&str, Option<FinalContextPredicate>) {
    let Some(path) = expression.strip_suffix("[normalize-space()]") else {
        return (expression, None);
    };
    let final_step = path.rsplit('/').next().unwrap_or(path);
    if path.is_empty()
        || path.contains(['[', ']'])
        || !matches!(final_step, "text()" | "child::text()")
    {
        return (expression, None);
    }
    (path, Some(FinalContextPredicate::TextHasNonWhitespace))
}

fn parse_path_origin(expression: &str) -> (&str, PathOrigin) {
    if let Some(expression) = expression.strip_prefix("()/") {
        (expression, PathOrigin::EmptySequence)
    } else if let Some(expression) = expression.strip_prefix(".//") {
        (expression, PathOrigin::ContextDescendant)
    } else if let Some(expression) = expression.strip_prefix("./") {
        (expression, PathOrigin::Relative)
    } else if let Some(expression) = expression.strip_prefix("//") {
        (expression, PathOrigin::Descendant)
    } else if let Some(expression) = expression.strip_prefix('/') {
        (expression, PathOrigin::DocumentNode)
    } else {
        (expression, PathOrigin::Relative)
    }
}

fn lower_validated_steps(
    steps: &[String],
    location: &SourceLocation,
) -> Result<Vec<PathStep>, PathFailure> {
    let steps: Option<Vec<_>> = steps
        .iter()
        .map(|step| PathStep::from_validated(step))
        .collect();
    let Some(steps) = steps else {
        return Err(PathFailure::Unsupported {
            detail: "the private slice does not support that kind test on the requested axis"
                .to_owned(),
            location: location.clone(),
        });
    };
    Ok(steps)
}

fn parse_final_axis_predicate(expression: &str) -> (&str, Option<AxisPredicate>) {
    let Some((path, predicate)) = expression.split_once('[') else {
        return (expression, None);
    };
    let Some(predicate) = predicate.strip_suffix(']') else {
        return (expression, None);
    };
    if predicate.contains(XSLT10_OUTER_ATTRIBUTE_MARKER) {
        return (expression, None);
    }
    let Some(predicate) = parse_axis_predicate(predicate) else {
        return (expression, None);
    };
    if path.is_empty() || path.contains('[') {
        return (expression, None);
    }
    (path, Some(predicate))
}

fn parse_final_boolean_predicate<'a>(
    expression: &'a str,
    location: &SourceLocation,
    xslt10: bool,
) -> (&'a str, Option<Box<PathBooleanPredicate>>) {
    let Some((path, predicate)) = expression.split_once('[') else {
        return (expression, None);
    };
    let Some(predicate) = predicate.strip_suffix(']') else {
        return (expression, None);
    };
    if path.is_empty()
        || path.contains('[')
        || (!predicate.contains(" or ")
            && !predicate.contains("not(")
            && !predicate.contains("descendant::*")
            && !predicate.contains("following-sibling::*")
            && !predicate.contains(".=")
            && !predicate.contains("!=")
            && !predicate.contains(" < ")
            && !predicate.contains(" <= ")
            && !predicate.contains(" > ")
            && !predicate.contains(" >= ")
            && !predicate.contains("starts-with(name(")
            && !predicate.contains("string-length(name(")
            && !predicate.contains("name()")
            && !predicate.contains("name(.)")
            && !predicate.contains("count(./")
            && !predicate.contains("string-length(@")
            && !predicate.contains(" = ")
            && !path_boolean_predicate::recognizes_child_path_string_comparison(predicate)
            && !path_boolean_predicate::recognizes_child_element_integer_equality(predicate)
            && !path_boolean_predicate::recognizes_parent_attribute_string_comparison(predicate)
            && !path_boolean_predicate::recognizes_parent_child_outer_context_equality(predicate)
            && !path_boolean_predicate::recognizes_context_outer_context_equality(predicate)
            && !predicate.contains('['))
    {
        return (expression, None);
    }
    let Some(predicate) = path_boolean_predicate::parse(predicate, location, xslt10) else {
        return (expression, None);
    };
    (path, Some(Box::new(predicate)))
}

fn parse_axis_predicate(predicate: &str) -> Option<AxisPredicate> {
    if let Some((left, right)) = split_top_level_predicate_and(predicate) {
        let mut left = parse_axis_predicate(left.trim())?;
        if let Some(position) = parse_position_predicate(right.trim()) {
            left.position = Some(position);
        } else {
            left.conjunct = Some(Box::new(parse_axis_predicate(right.trim())?));
        }
        return Some(left);
    }
    if let Some(language) = language_experiment::parse_literal(predicate) {
        return Some(AxisPredicate {
            axis: PredicateAxis::ContextLanguage,
            name: language,
            value: None,
            position: None,
            conjunct: None,
        });
    }
    if let Some(local_name) = parse_context_local_name_predicate(predicate) {
        return Some(AxisPredicate {
            axis: PredicateAxis::ContextLocalName,
            name: local_name,
            value: None,
            position: None,
            conjunct: None,
        });
    }
    let (predicate, value) = parse_attribute_value_predicate(predicate)
        .map_or((predicate, None), |(name, value)| (name, Some(value)));
    let (axis, name) = if matches!(predicate, "@xml:lang" | "attribute::xml:lang") {
        (PredicateAxis::XmlAttribute, "lang")
    } else if value.is_some() {
        (PredicateAxis::Attribute, predicate)
    } else if let Some(name) = predicate
        .strip_prefix("not(@")
        .and_then(|value| value.strip_suffix(')'))
    {
        (PredicateAxis::MissingAttribute, name)
    } else if matches!(predicate, "text()" | "child::text()") {
        (PredicateAxis::ChildText, "")
    } else if let Some(name) = predicate.strip_prefix("child::") {
        (PredicateAxis::Child, name)
    } else if let Some(name) = predicate
        .strip_prefix("attribute::")
        .or_else(|| predicate.strip_prefix('@'))
    {
        (PredicateAxis::Attribute, name)
    } else if let Some(name) = predicate.strip_prefix("ancestor::") {
        (PredicateAxis::Ancestor, name)
    } else if let Some(name) = predicate.strip_prefix("ancestor-or-self::") {
        (PredicateAxis::AncestorOrSelf, name)
    } else if let Some(name) = predicate.strip_prefix("descendant-or-self::") {
        (PredicateAxis::DescendantOrSelf, name)
    } else if let Some(name) = predicate.strip_prefix("following-sibling::") {
        (PredicateAxis::FollowingSibling, name)
    } else if let Some(name) = predicate.strip_prefix("parent::") {
        (PredicateAxis::Parent, name)
    } else if is_ncname(predicate) {
        (PredicateAxis::Child, predicate)
    } else {
        return None;
    };
    let wildcard_allowed = matches!(
        axis,
        PredicateAxis::Attribute
            | PredicateAxis::XmlAttribute
            | PredicateAxis::MissingAttribute
            | PredicateAxis::FollowingSibling
    );
    if axis != PredicateAxis::ChildText && (name != "*" || !wildcard_allowed) && !is_ncname(name) {
        return None;
    }
    Some(AxisPredicate {
        axis,
        name: name.to_owned(),
        value,
        position: None,
        conjunct: None,
    })
}

fn parse_context_local_name_predicate(predicate: &str) -> Option<String> {
    let (function, value) = predicate.split_once('=')?;
    if !matches!(function.trim(), "local-name()" | "local-name(.)") {
        return None;
    }
    let value = value.trim();
    for delimiter in ['\'', '"'] {
        if let Some(value) = value
            .strip_prefix(delimiter)
            .and_then(|value| value.strip_suffix(delimiter))
            .filter(|value| !value.contains(delimiter))
        {
            return Some(value.to_owned());
        }
    }
    None
}

fn split_top_level_predicate_and(predicate: &str) -> Option<(&str, &str)> {
    split_top_level_predicate_operator(predicate, " and ")
}

fn split_top_level_predicate_operator<'a>(
    predicate: &'a str,
    operator: &str,
) -> Option<(&'a str, &'a str)> {
    let mut quote = None;
    let mut depth = 0usize;
    for (index, character) in predicate.char_indices() {
        match character {
            '\'' | '"' if quote == Some(character) => quote = None,
            '\'' | '"' if quote.is_none() => quote = Some(character),
            '(' if quote.is_none() => depth += 1,
            ')' if quote.is_none() => depth = depth.checked_sub(1)?,
            _ if quote.is_none() && depth == 0 && predicate[index..].starts_with(operator) => {
                return Some((&predicate[..index], &predicate[index + operator.len()..]));
            }
            _ => {}
        }
    }
    None
}

fn parse_attribute_value_predicate(predicate: &str) -> Option<(&str, String)> {
    let (name, value) = predicate.split_once('=')?;
    let name = name.trim();
    let name = name
        .strip_prefix("attribute::")
        .or_else(|| name.strip_prefix('@'))?;
    if !is_ncname(name) {
        return None;
    }
    let value = value.trim();
    for delimiter in ['\'', '"'] {
        if let Some(value) = value
            .strip_prefix(delimiter)
            .and_then(|value| value.strip_suffix(delimiter))
            .filter(|value| !value.contains(delimiter))
        {
            return Some((name, value.to_owned()));
        }
    }
    None
}

fn parse_position_steps(
    expression: &str,
    location: &SourceLocation,
    xslt10: bool,
) -> Option<ParsedPathSteps> {
    let raw_steps = split_path_steps(expression)?;
    let mut steps = Vec::with_capacity(raw_steps.len());
    let mut position_predicates = Vec::with_capacity(raw_steps.len());
    let mut axis_predicates = Vec::with_capacity(raw_steps.len());
    let mut boolean_predicates = Vec::with_capacity(raw_steps.len());
    for (index, raw_step) in raw_steps.iter().copied().enumerate() {
        if raw_step.is_empty() {
            let is_isolated_internal_separator = index > 0
                && index + 1 < raw_steps.len()
                && !raw_steps[index - 1].is_empty()
                && !raw_steps[index + 1].is_empty();
            if !is_isolated_internal_separator {
                return None;
            }
            steps.push("descendant-or-self::node()".to_owned());
            position_predicates.push(Vec::new());
            axis_predicates.push(None);
            boolean_predicates.push(None);
            continue;
        }
        let (name, predicate_texts) = split_step_predicates(raw_step)?;
        let mut axis_predicate = None;
        let mut boolean_predicate = None;
        let mut position_predicate = Vec::new();
        for (predicate_index, predicate) in predicate_texts.into_iter().enumerate() {
            if let Some(position) = parse_position_predicate(predicate) {
                position_predicate.push(StepPredicate::Position(position));
            } else if predicate_index == 0 {
                if !predicate.contains(XSLT10_OUTER_ATTRIBUTE_MARKER)
                    && let Some(predicate) = parse_axis_predicate(predicate)
                {
                    axis_predicate = Some(predicate);
                } else {
                    boolean_predicate = Some(Box::new(path_boolean_predicate::parse(
                        predicate, location, xslt10,
                    )?));
                }
            } else {
                let predicate = if !position_predicate
                    .iter()
                    .any(|item| matches!(item, StepPredicate::ContextName(_)))
                    && let Some(name) = parse_context_name_predicate(predicate)
                {
                    StepPredicate::ContextName(name.into_boxed_str())
                } else {
                    StepPredicate::Boolean(Box::new(path_boolean_predicate::parse(
                        predicate, location, xslt10,
                    )?))
                };
                position_predicate.push(predicate);
            }
        }
        steps.push(name.to_owned());
        position_predicates.push(position_predicate);
        axis_predicates.push(axis_predicate);
        boolean_predicates.push(boolean_predicate);
    }
    Some(ParsedPathSteps {
        steps,
        position_predicates,
        axis_predicates,
        boolean_predicates,
    })
}

fn parse_context_name_predicate(predicate: &str) -> Option<String> {
    let value = predicate.strip_prefix("name()")?.trim_start();
    let value = value.strip_prefix('=')?.trim();
    for delimiter in ['\'', '"'] {
        if let Some(value) = value
            .strip_prefix(delimiter)
            .and_then(|value| value.strip_suffix(delimiter))
            .filter(|value| !value.contains(delimiter))
        {
            return Some(value.to_owned());
        }
    }
    None
}

fn split_step_predicates(step: &str) -> Option<(&str, Vec<&str>)> {
    let Some(first_open) = step.find('[') else {
        return Some((step, Vec::new()));
    };
    let name = &step[..first_open];
    if name.is_empty() {
        return None;
    }
    let mut predicates = Vec::new();
    let mut remaining = &step[first_open..];
    while let Some(body) = remaining.strip_prefix('[') {
        let close = body.find(']')?;
        let predicate = &body[..close];
        if predicate.is_empty() || predicate.contains(['[', ']']) {
            return None;
        }
        predicates.push(predicate);
        remaining = &body[close + 1..];
    }
    remaining.is_empty().then_some((name, predicates))
}

fn parse_position_predicate(predicate: &str) -> Option<PositionPredicate> {
    let predicate = predicate.trim();
    if matches!(
        predicate,
        "last()" | "last()=position()" | "position()=last()"
    ) {
        return Some(PositionPredicate::Last);
    }
    if let Some(operand) = predicate.strip_prefix("last()-") {
        let value = constant_integer_experiment::evaluate(operand.trim()).ok()?;
        return Some(
            usize::try_from(value)
                .ok()
                .map_or(PositionPredicate::Never, PositionPredicate::LastMinus),
        );
    }
    if let Some(remainder) = predicate.strip_prefix("position()") {
        let remainder = remainder.trim_start();
        for (token, operator) in [
            ("!=", PositionComparison::NotEqual),
            (">=", PositionComparison::GreaterThanOrEqual),
            ("<=", PositionComparison::LessThanOrEqual),
            (">", PositionComparison::GreaterThan),
            ("<", PositionComparison::LessThan),
        ] {
            if let Some(operand) = remainder.strip_prefix(token) {
                if operand.trim() == "last()" {
                    return Some(PositionPredicate::CompareLast { operator });
                }
                let value = constant_integer_experiment::evaluate(operand.trim()).ok()?;
                return Some(PositionPredicate::Compare { operator, value });
            }
        }
        if let Some(operand) = remainder.strip_prefix('=') {
            if let Some(offset) = operand.trim().strip_prefix("last()") {
                if offset.trim().is_empty() {
                    return Some(PositionPredicate::Last);
                }
                let offset = offset.trim().strip_prefix('-')?.trim();
                let offset = constant_integer_experiment::evaluate(offset).ok()?;
                return usize::try_from(offset)
                    .ok()
                    .map(PositionPredicate::LastMinus);
            }
            let value = constant_integer_experiment::evaluate(operand.trim()).ok()?;
            return Some(
                usize::try_from(value)
                    .ok()
                    .filter(|position| *position > 0)
                    .map_or(PositionPredicate::Never, PositionPredicate::Select),
            );
        }
        return None;
    }
    let folded_number = constant_numeric_experiment::fold_number_conversion(predicate);
    let numeric_expression = folded_number.as_deref().unwrap_or(predicate);
    let value = constant_integer_experiment::evaluate(numeric_expression).ok()?;
    Some(
        usize::try_from(value)
            .ok()
            .filter(|position| *position > 0)
            .map_or(PositionPredicate::Never, PositionPredicate::Select),
    )
}

fn position_predicate_matches(
    predicate: Option<&PositionPredicate>,
    position: usize,
    size: usize,
) -> bool {
    match predicate {
        Some(PositionPredicate::Select(selected)) => *selected == position,
        Some(PositionPredicate::Compare { operator, value }) => {
            compare_position(position, *operator, *value)
        }
        Some(PositionPredicate::CompareLast { operator }) => {
            i64::try_from(size).is_ok_and(|size| compare_position(position, *operator, size))
        }
        Some(PositionPredicate::Last) => position == size,
        Some(PositionPredicate::LastMinus(offset)) => size.checked_sub(*offset) == Some(position),
        Some(PositionPredicate::Never) => false,
        None => true,
    }
}

fn compare_position(position: usize, operator: PositionComparison, value: i64) -> bool {
    let Ok(value) = usize::try_from(value) else {
        return matches!(
            operator,
            PositionComparison::NotEqual
                | PositionComparison::GreaterThan
                | PositionComparison::GreaterThanOrEqual
        );
    };
    match operator {
        PositionComparison::NotEqual => position != value,
        PositionComparison::LessThan => position < value,
        PositionComparison::LessThanOrEqual => position <= value,
        PositionComparison::GreaterThan => position > value,
        PositionComparison::GreaterThanOrEqual => position >= value,
    }
}

fn split_path_steps(expression: &str) -> Option<Vec<&str>> {
    let mut steps = Vec::new();
    let mut start = 0;
    let mut bracket_depth: usize = 0;
    for (offset, character) in expression.char_indices() {
        match character {
            '[' => bracket_depth += 1,
            ']' => {
                bracket_depth = bracket_depth.checked_sub(1)?;
            }
            '/' if bracket_depth == 0 => {
                steps.push(&expression[start..offset]);
                start = offset + 1;
            }
            _ => {}
        }
    }
    if bracket_depth != 0 {
        return None;
    }
    steps.push(&expression[start..]);
    Some(steps)
}

fn is_ncname(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    is_ncname_start(first) && chars.all(is_ncname_char)
}

fn is_ncname_start(character: char) -> bool {
    matches!(character, 'A'..='Z' | '_' | 'a'..='z')
        || matches!(
            character as u32,
            0x00C0..=0x00D6
                | 0x00D8..=0x00F6
                | 0x00F8..=0x02FF
                | 0x0370..=0x037D
                | 0x037F..=0x1FFF
                | 0x200C..=0x200D
                | 0x2070..=0x218F
                | 0x2C00..=0x2FEF
                | 0x3001..=0xD7FF
                | 0xF900..=0xFDCF
                | 0xFDF0..=0xFFFD
                | 0x10000..=0xEFFFF
        )
}

fn is_ncname_char(character: char) -> bool {
    is_ncname_start(character)
        || matches!(character, '-' | '.' | '0'..='9' | '\u{00B7}')
        || matches!(character as u32, 0x0300..=0x036F | 0x203F..=0x2040)
}

#[cfg(test)]
pub(crate) fn evaluate_location_path(
    document: &Document,
    context: NodeId,
    path: &LocationPath,
) -> Vec<NodeId> {
    let mut control = InvocationControl::unbounded();
    evaluate_location_path_controlled(document, context, path, &mut control)
        .expect("unbounded private control cannot reject XPath work")
}

pub(crate) fn evaluate_location_path_controlled(
    document: &Document,
    context: NodeId,
    path: &LocationPath,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ControlFailure> {
    match path.origin {
        PathOrigin::ContextItem => {
            control.charge(WorkDomain::XPathNodeVisit, 1)?;
            return Ok(vec![context]);
        }
        PathOrigin::DocumentNode if path.steps.is_empty() => {
            control.charge(WorkDomain::XPathNodeVisit, 1)?;
            return Ok(vec![document.document_node()]);
        }
        PathOrigin::DocumentNode
        | PathOrigin::EmptySequence
        | PathOrigin::Relative
        | PathOrigin::Descendant
        | PathOrigin::ContextDescendant => {}
    }
    let mut current = initial_path_nodes(document, context, path.origin, control)?;
    for (step_index, step) in path.steps.iter().enumerate() {
        let mut next = Vec::new();
        for node in current {
            let candidates = step_candidates(document, node, step, control)?;
            let mut named_candidates = Vec::new();
            // Borrow sibling ranges in document order but apply proximity
            // predicates in axis order before normalizing the result.
            let mut remaining = candidates.iter();
            let reverse = step.uses_preceding_sibling_axis();
            while let Some(&child) = if reverse {
                remaining.next_back()
            } else {
                remaining.next()
            } {
                if !step.uses_descendant_axis()
                    && !step.uses_descendant_or_self_axis()
                    && !step.uses_following_axis()
                    && !step.uses_preceding_axis()
                {
                    control.charge(WorkDomain::XPathNodeVisit, 1)?;
                }
                if step_matches_candidate(document, child, step) {
                    named_candidates.push(child);
                }
            }
            if step_index == 0 && path.first_step_predicates_use_document_order {
                named_candidates.sort_unstable_by_key(|node| document.document_order(*node));
                named_candidates.dedup();
            }
            let mut predicate_candidates = Vec::with_capacity(named_candidates.len());
            let named_count = named_candidates.len();
            for (offset, child) in named_candidates.into_iter().enumerate() {
                let axis_matches = evaluate_optional_axis_predicate(
                    document,
                    child,
                    path.step_axis_predicates[step_index].as_ref(),
                    offset + 1,
                    named_count,
                    control,
                )?;
                let boolean_matches = if axis_matches {
                    path.step_boolean_predicates[step_index].as_deref().map_or(
                        Ok(true),
                        |predicate| {
                            path_boolean_predicate::evaluate(
                                document,
                                predicate,
                                EvaluationFocus::new(child, context, offset + 1, named_count),
                                control,
                            )
                        },
                    )?
                } else {
                    false
                };
                if boolean_matches {
                    predicate_candidates.push(child);
                }
            }
            let predicate_candidates = apply_sequential_predicates(
                document,
                context,
                predicate_candidates,
                &path.step_position_predicates[step_index],
                control,
            )?;
            let matching_count = predicate_candidates.len();
            for (offset, child) in predicate_candidates.into_iter().enumerate() {
                if final_predicates_match(
                    document,
                    path,
                    step_index,
                    EvaluationFocus::new(child, context, offset + 1, matching_count),
                    control,
                )? {
                    next.push(child);
                }
            }
        }
        next.sort_unstable_by_key(|node| document.document_order(*node));
        next.dedup();
        current = next;
    }
    apply_complete_sequence_position(document, context, current, path, control)
}

fn apply_complete_sequence_position(
    document: &Document,
    context: NodeId,
    candidates: Vec<NodeId>,
    path: &LocationPath,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ControlFailure> {
    let Some(predicate) = path.sequence_position_predicate else {
        return Ok(candidates);
    };
    apply_sequential_predicates(
        document,
        context,
        candidates,
        &[StepPredicate::Position(predicate)],
        control,
    )
}

fn final_predicates_match(
    document: &Document,
    path: &LocationPath,
    step_index: usize,
    focus: EvaluationFocus,
    control: &mut InvocationControl,
) -> Result<bool, ControlFailure> {
    let is_final_step = step_index + 1 == path.steps.len();
    let final_predicate = is_final_step
        .then_some(path.final_predicate.as_deref())
        .flatten();
    if !evaluate_optional_axis_predicate(
        document,
        focus.node,
        final_predicate,
        focus.position,
        focus.size,
        control,
    )? {
        return Ok(false);
    }
    if is_final_step
        && let Some(predicate) = path.final_boolean_predicate.as_deref()
        && !path_boolean_predicate::evaluate(document, predicate, focus, control)?
    {
        return Ok(false);
    }
    Ok(match path.final_context_predicate {
        Some(FinalContextPredicate::TextHasNonWhitespace) if is_final_step => {
            document.value(focus.node).is_some_and(|value| {
                value
                    .chars()
                    .any(|character| !matches!(character, '\u{9}' | '\u{A}' | '\u{D}' | ' '))
            })
        }
        _ => true,
    })
}

pub(crate) fn evaluate_location_path_union_controlled(
    document: &Document,
    context: NodeId,
    alternatives: &[LocationPath],
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ControlFailure> {
    let mut selected = Vec::new();
    for alternative in alternatives {
        selected.extend(evaluate_location_path_controlled(
            document,
            context,
            alternative,
            control,
        )?);
    }
    selected.sort_unstable_by_key(|node| document.document_order(*node));
    selected.dedup();
    Ok(selected)
}

fn apply_sequential_predicates(
    document: &Document,
    outer_context: NodeId,
    mut candidates: Vec<NodeId>,
    predicates: &[StepPredicate],
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ControlFailure> {
    for predicate in predicates {
        match predicate {
            StepPredicate::ContextName(required) => {
                let (required_prefix, required_local) = required
                    .split_once(':')
                    .map_or((None, required.as_ref()), |(prefix, local)| {
                        (Some(prefix), local)
                    });
                candidates.retain(|node| {
                    document.name(*node).is_some_and(|name| {
                        name.local == required_local && document.prefix(*node) == required_prefix
                    })
                });
            }
            StepPredicate::Position(predicate) => {
                let size = candidates.len();
                candidates = candidates
                    .into_iter()
                    .enumerate()
                    .filter_map(|(offset, node)| {
                        position_predicate_matches(Some(predicate), offset + 1, size)
                            .then_some(node)
                    })
                    .collect();
            }
            StepPredicate::Boolean(predicate) => {
                let size = candidates.len();
                let mut selected = Vec::with_capacity(size);
                for (offset, node) in candidates.into_iter().enumerate() {
                    if path_boolean_predicate::evaluate(
                        document,
                        predicate,
                        EvaluationFocus::new(node, outer_context, offset + 1, size),
                        control,
                    )? {
                        selected.push(node);
                    }
                }
                candidates = selected;
            }
        }
    }
    Ok(candidates)
}

fn initial_path_nodes(
    document: &Document,
    context: NodeId,
    origin: PathOrigin,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ControlFailure> {
    match origin {
        PathOrigin::EmptySequence => Ok(Vec::new()),
        PathOrigin::DocumentNode => Ok(vec![document.document_node()]),
        PathOrigin::Descendant => {
            descendant_or_self_nodes(document, document.document_node(), control)
        }
        PathOrigin::ContextDescendant => descendant_or_self_nodes(document, context, control),
        PathOrigin::ContextItem | PathOrigin::Relative => Ok(vec![context]),
    }
}

fn evaluate_optional_axis_predicate(
    document: &Document,
    node: NodeId,
    predicate: Option<&AxisPredicate>,
    context_position: usize,
    context_size: usize,
    control: &mut InvocationControl,
) -> Result<bool, ControlFailure> {
    predicate.map_or(Ok(true), |predicate| {
        evaluate_axis_predicate(
            document,
            node,
            predicate,
            context_position,
            context_size,
            control,
        )
    })
}

fn evaluate_axis_predicate(
    document: &Document,
    node: NodeId,
    predicate: &AxisPredicate,
    context_position: usize,
    context_size: usize,
    control: &mut InvocationControl,
) -> Result<bool, ControlFailure> {
    let matches = match predicate.axis {
        PredicateAxis::Child => has_named_child(document, node, &predicate.name, control),
        PredicateAxis::ChildText => has_text_child(document, node, control),
        PredicateAxis::Attribute => has_named_attribute(
            document,
            node,
            &predicate.name,
            predicate.value.as_deref(),
            control,
        ),
        PredicateAxis::XmlAttribute => has_expanded_attribute(
            document,
            node,
            XML_NAMESPACE,
            &predicate.name,
            predicate.value.as_deref(),
            control,
        ),
        PredicateAxis::MissingAttribute => {
            has_named_attribute(document, node, &predicate.name, None, control).map(|found| !found)
        }
        PredicateAxis::Ancestor => {
            has_named_ancestor(document, node, &predicate.name, false, control)
        }
        PredicateAxis::AncestorOrSelf => {
            has_named_ancestor(document, node, &predicate.name, true, control)
        }
        PredicateAxis::DescendantOrSelf => {
            has_named_descendant_or_self(document, node, &predicate.name, control)
        }
        PredicateAxis::FollowingSibling => {
            has_named_following_sibling(document, node, &predicate.name, control)
        }
        PredicateAxis::Parent => has_named_parent(document, node, &predicate.name, control),
        PredicateAxis::ContextLanguage => {
            language_experiment::evaluate(document, node, &predicate.name, control)
        }
        PredicateAxis::ContextLocalName => {
            control.charge(WorkDomain::XPathOperation, 1)?;
            Ok(document
                .name(node)
                .is_some_and(|name| name.local == predicate.name))
        }
    }?;
    if !matches {
        return Ok(false);
    }
    let position_matches =
        position_predicate_matches(predicate.position.as_ref(), context_position, context_size);
    if !position_matches {
        return Ok(false);
    }
    predicate.conjunct.as_ref().map_or(Ok(true), |conjunct| {
        evaluate_axis_predicate(
            document,
            node,
            conjunct,
            context_position,
            context_size,
            control,
        )
    })
}

fn step_candidates<'a>(
    document: &'a Document,
    node: NodeId,
    step: &PathStep,
    control: &mut InvocationControl,
) -> Result<Cow<'a, [NodeId]>, ControlFailure> {
    if step.uses_following_sibling_axis() {
        return following_siblings(document, node, control).map(Cow::Borrowed);
    }
    if step.uses_preceding_sibling_axis() {
        let (before, _) = sibling_ranges(document, node, control)?;
        return Ok(Cow::Borrowed(before));
    }
    if step.uses_attribute_axis() {
        return Ok(Cow::Borrowed(document.attributes(node)));
    }
    let candidates = if step.uses_ancestor_axis() {
        Ok(ancestor_nodes(document, node, false))
    } else if step.uses_ancestor_or_self_axis() {
        Ok(ancestor_nodes(document, node, true))
    } else if step.uses_parent_axis() {
        Ok(document.parent(node).into_iter().collect())
    } else if step.uses_self_axis() {
        Ok(vec![node])
    } else if step.uses_descendant_axis() {
        descendant_nodes(document, node, control)
    } else if step.uses_descendant_or_self_axis() {
        descendant_or_self_nodes(document, node, control)
    } else if step.uses_following_axis() {
        following_nodes(document, node, control)
    } else if step.uses_preceding_axis() {
        preceding_nodes(document, node, control)
    } else {
        return Ok(Cow::Borrowed(document.children(node)));
    }?;
    Ok(Cow::Owned(candidates))
}

fn step_matches_candidate(document: &Document, child: NodeId, name_test: &PathStep) -> bool {
    match name_test {
        PathStep::ChildNamed(required) => {
            candidate_has_unnamespaced_name(document, child, NodeKind::Element, required)
        }
        PathStep::ChildLocalName(required) => {
            candidate_has_local_name(document, child, NodeKind::Element, required)
        }
        PathStep::ChildExpandedName(required) => {
            candidate_has_expanded_name(document, child, NodeKind::Element, required)
        }
        PathStep::ChildNamespace(required) => {
            candidate_has_namespace(document, child, NodeKind::Element, required)
        }
        PathStep::ChildAnyElement
        | PathStep::AncestorAnyElement
        | PathStep::AncestorOrSelfAnyElement
        | PathStep::ParentAnyElement
        | PathStep::SelfAnyElement
        | PathStep::DescendantAnyElement
        | PathStep::DescendantOrSelfAnyElement
        | PathStep::FollowingAnyElement
        | PathStep::FollowingSiblingAnyElement
        | PathStep::PrecedingAnyElement
        | PathStep::PrecedingSiblingAnyElement => document.kind(child) == NodeKind::Element,
        PathStep::ChildAnyNode
        | PathStep::AncestorAnyNode
        | PathStep::AncestorOrSelfAnyNode
        | PathStep::ParentAnyNode
        | PathStep::SelfAnyNode
        | PathStep::DescendantAnyNode
        | PathStep::DescendantOrSelfAnyNode
        | PathStep::FollowingAnyNode
        | PathStep::FollowingSiblingAnyNode
        | PathStep::PrecedingAnyNode
        | PathStep::PrecedingSiblingAnyNode => true,
        PathStep::ChildText
        | PathStep::SelfText
        | PathStep::FollowingText
        | PathStep::FollowingSiblingText
        | PathStep::PrecedingText
        | PathStep::PrecedingSiblingText => document.kind(child) == NodeKind::Text,
        PathStep::ChildComment
        | PathStep::SelfComment
        | PathStep::FollowingComment
        | PathStep::PrecedingComment => document.kind(child) == NodeKind::Comment,
        PathStep::ChildProcessingInstruction
        | PathStep::SelfProcessingInstruction
        | PathStep::FollowingProcessingInstruction
        | PathStep::PrecedingProcessingInstruction => {
            document.kind(child) == NodeKind::ProcessingInstruction
        }
        PathStep::ChildProcessingInstructionNamed(required) => {
            document.kind(child) == NodeKind::ProcessingInstruction
                && document
                    .name(child)
                    .is_some_and(|name| name.namespace.is_none() && name.local == required.as_str())
        }
        PathStep::AttributeNamed(required) => {
            document.kind(child) == NodeKind::Attribute
                && document
                    .name(child)
                    .is_some_and(|name| name.namespace.is_none() && name.local == required.as_str())
        }
        PathStep::AttributeExpandedName(required) => {
            candidate_has_expanded_name(document, child, NodeKind::Attribute, required)
        }
        PathStep::AttributeNamespace(required) => {
            candidate_has_namespace(document, child, NodeKind::Attribute, required)
        }
        PathStep::AttributeAny => document.kind(child) == NodeKind::Attribute,
        PathStep::AncestorNamed(required) | PathStep::AncestorOrSelfNamed(required) => {
            document.kind(child) == NodeKind::Element
                && document
                    .name(child)
                    .is_some_and(|name| name.namespace.is_none() && name.local == required.as_str())
        }
        PathStep::ParentNamed(required) => {
            document.kind(child) == NodeKind::Element
                && document
                    .name(child)
                    .is_some_and(|name| name.namespace.is_none() && name.local == required.as_str())
        }
        PathStep::SelfNamed(required) => {
            document.kind(child) == NodeKind::Element
                && document
                    .name(child)
                    .is_some_and(|name| name.namespace.is_none() && name.local == required.as_str())
        }
        PathStep::DescendantNamed(required)
        | PathStep::DescendantOrSelfNamed(required)
        | PathStep::FollowingNamed(required)
        | PathStep::FollowingSiblingNamed(required)
        | PathStep::PrecedingNamed(required)
        | PathStep::PrecedingSiblingNamed(required) => {
            document.kind(child) == NodeKind::Element
                && document
                    .name(child)
                    .is_some_and(|name| name.namespace.is_none() && name.local == required.as_str())
        }
    }
}

fn candidate_has_expanded_name(
    document: &Document,
    candidate: NodeId,
    kind: NodeKind,
    required: &ExpandedName,
) -> bool {
    document.kind(candidate) == kind && document.name(candidate) == Some(required)
}

fn candidate_has_unnamespaced_name(
    document: &Document,
    candidate: NodeId,
    kind: NodeKind,
    required: &str,
) -> bool {
    document.kind(candidate) == kind
        && document
            .name(candidate)
            .is_some_and(|name| name.namespace.is_none() && name.local == required)
}

fn candidate_has_local_name(
    document: &Document,
    candidate: NodeId,
    kind: NodeKind,
    required: &str,
) -> bool {
    document.kind(candidate) == kind
        && document
            .name(candidate)
            .is_some_and(|name| name.local == required)
}

fn candidate_has_namespace(
    document: &Document,
    candidate: NodeId,
    kind: NodeKind,
    required: &str,
) -> bool {
    document.kind(candidate) == kind
        && document
            .name(candidate)
            .and_then(|name| name.namespace.as_deref())
            == Some(required)
}

fn following_siblings<'a>(
    document: &'a Document,
    context: NodeId,
    control: &InvocationControl,
) -> Result<&'a [NodeId], ControlFailure> {
    let (_, after) = sibling_ranges(document, context, control)?;
    Ok(after)
}

fn sibling_ranges<'a>(
    document: &'a Document,
    context: NodeId,
    control: &InvocationControl,
) -> Result<(&'a [NodeId], &'a [NodeId]), ControlFailure> {
    const WINDOW: usize = 256;
    if document.kind(context) == NodeKind::Attribute {
        return Ok((&[], &[]));
    }
    let Some(parent) = document.parent(context) else {
        return Ok((&[], &[]));
    };
    let children = document.children(parent);
    // Locating the context is navigation overhead. The caller charges visits
    // only for the candidates it consumes.
    for (block, chunk) in children.chunks(WINDOW).enumerate() {
        control.poll_cancellation(WorkDomain::XPathNodeVisit)?;
        if let Some(offset) = chunk.iter().position(|&child| child == context) {
            let index = block * WINDOW + offset;
            return Ok((&children[..index], &children[index + 1..]));
        }
    }
    Ok((&[], &[]))
}

fn ancestor_nodes(document: &Document, context: NodeId, include_self: bool) -> Vec<NodeId> {
    let mut ancestors = Vec::new();
    let mut current = if include_self {
        Some(context)
    } else {
        document.parent(context)
    };
    while let Some(node) = current {
        ancestors.push(node);
        current = document.parent(node);
    }
    ancestors
}

fn following_nodes(
    document: &Document,
    context: NodeId,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ControlFailure> {
    let descendants: HashSet<_> = descendant_nodes(document, context, control)?
        .into_iter()
        .collect();
    let context_order = document.document_order(context);
    let mut following = descendant_nodes(document, document.document_node(), control)?;
    following.retain(|candidate| {
        document.document_order(*candidate) > context_order && !descendants.contains(candidate)
    });
    Ok(following)
}

fn preceding_nodes(
    document: &Document,
    context: NodeId,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ControlFailure> {
    let mut ancestors = HashSet::new();
    let mut current = document.parent(context);
    while let Some(ancestor) = current {
        ancestors.insert(ancestor);
        current = document.parent(ancestor);
    }
    let context_order = document.document_order(context);
    let mut preceding = descendant_nodes(document, document.document_node(), control)?;
    preceding.retain(|candidate| {
        document.document_order(*candidate) < context_order && !ancestors.contains(candidate)
    });
    preceding.reverse();
    Ok(preceding)
}

fn descendant_or_self_nodes(
    document: &Document,
    context: NodeId,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ControlFailure> {
    control.charge(WorkDomain::XPathNodeVisit, 1)?;
    let mut nodes = vec![context];
    nodes.extend(descendant_nodes(document, context, control)?);
    Ok(nodes)
}

fn descendant_nodes(
    document: &Document,
    context: NodeId,
    control: &mut InvocationControl,
) -> Result<Vec<NodeId>, ControlFailure> {
    let mut descendants = Vec::new();
    // Borrow unvisited siblings. Only a branch with siblings to resume
    // needs a stack entry, regardless of the width of either child list.
    let mut pending = Vec::new();
    let mut siblings = document.children(context);
    loop {
        let Some((&node, rest)) = siblings.split_first() else {
            let Some(resume) = pending.pop() else {
                break;
            };
            siblings = resume;
            continue;
        };
        control.charge(WorkDomain::XPathNodeVisit, 1)?;
        descendants.push(node);
        let children = document.children(node);
        if children.is_empty() {
            siblings = rest;
        } else {
            if !rest.is_empty() {
                pending.push(rest);
            }
            siblings = children;
        }
    }
    Ok(descendants)
}

fn has_named_child(
    document: &Document,
    node: NodeId,
    required: &str,
    control: &mut InvocationControl,
) -> Result<bool, ControlFailure> {
    for child in document.children(node).iter().copied() {
        control.charge(WorkDomain::XPathNodeVisit, 1)?;
        if node_has_unnamespaced_name(document, child, required) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn has_text_child(
    document: &Document,
    node: NodeId,
    control: &mut InvocationControl,
) -> Result<bool, ControlFailure> {
    for child in document.children(node).iter().copied() {
        control.charge(WorkDomain::XPathNodeVisit, 1)?;
        if document.kind(child) == NodeKind::Text {
            return Ok(true);
        }
    }
    Ok(false)
}

fn has_named_attribute(
    document: &Document,
    node: NodeId,
    required: &str,
    required_value: Option<&str>,
    control: &mut InvocationControl,
) -> Result<bool, ControlFailure> {
    for attribute in document.attributes(node).iter().copied() {
        control.charge(WorkDomain::XPathNodeVisit, 1)?;
        if document.kind(attribute) == NodeKind::Attribute
            && (required == "*"
                || document
                    .name(attribute)
                    .is_some_and(|name| name.namespace.is_none() && name.local == required))
            && required_value.is_none_or(|required| document.value(attribute) == Some(required))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn has_expanded_attribute(
    document: &Document,
    node: NodeId,
    namespace: &str,
    local: &str,
    required_value: Option<&str>,
    control: &mut InvocationControl,
) -> Result<bool, ControlFailure> {
    for attribute in document.attributes(node).iter().copied() {
        control.charge(WorkDomain::XPathNodeVisit, 1)?;
        if document.kind(attribute) == NodeKind::Attribute
            && document.name(attribute).is_some_and(|name| {
                name.namespace.as_deref() == Some(namespace) && name.local == local
            })
            && required_value.is_none_or(|required| document.value(attribute) == Some(required))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn has_named_descendant_or_self(
    document: &Document,
    node: NodeId,
    required: &str,
    control: &mut InvocationControl,
) -> Result<bool, ControlFailure> {
    let mut pending = vec![node];
    while let Some(candidate) = pending.pop() {
        control.charge(WorkDomain::XPathNodeVisit, 1)?;
        if node_has_unnamespaced_name(document, candidate, required) {
            return Ok(true);
        }
        pending.extend(document.children(candidate).iter().rev().copied());
    }
    Ok(false)
}

fn has_named_parent(
    document: &Document,
    node: NodeId,
    required: &str,
    control: &mut InvocationControl,
) -> Result<bool, ControlFailure> {
    let Some(parent) = document.parent(node) else {
        return Ok(false);
    };
    control.charge(WorkDomain::XPathNodeVisit, 1)?;
    Ok(node_has_unnamespaced_name(document, parent, required))
}

fn has_named_following_sibling(
    document: &Document,
    node: NodeId,
    required: &str,
    control: &mut InvocationControl,
) -> Result<bool, ControlFailure> {
    for &sibling in following_siblings(document, node, control)? {
        control.charge(WorkDomain::XPathNodeVisit, 1)?;
        if document.kind(sibling) == NodeKind::Element
            && (required == "*" || node_has_unnamespaced_name(document, sibling, required))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn has_named_ancestor(
    document: &Document,
    node: NodeId,
    required: &str,
    include_self: bool,
    control: &mut InvocationControl,
) -> Result<bool, ControlFailure> {
    let mut ancestor = include_self
        .then_some(node)
        .or_else(|| document.parent(node));
    while let Some(node) = ancestor {
        control.charge(WorkDomain::XPathNodeVisit, 1)?;
        if node_has_unnamespaced_name(document, node, required) {
            return Ok(true);
        }
        ancestor = document.parent(node);
    }
    Ok(false)
}

fn node_has_unnamespaced_name(document: &Document, node: NodeId, required: &str) -> bool {
    document.kind(node) == NodeKind::Element
        && document
            .name(node)
            .is_some_and(|name| name.namespace.is_none() && name.local == required)
}

#[cfg(test)]
#[path = "path_experiment_tests.rs"]
mod evaluation_tests;

#[cfg(test)]
#[path = "path_syntax_tests.rs"]
mod syntax_tests;
