use std::sync::Arc;

use crate::xdm::atomic_value_experiment::AtomicValue;
use crate::xdm::owned_tree_experiment::SourceLocation;
use crate::xml::quick_xml_experiment::{ExpandedName, NamespaceBinding};
use crate::xpath::binary_numeric_experiment::BinaryNumericExpression;
use crate::xpath::case_conversion_experiment::CaseConversionExpression;
use crate::xpath::castable_experiment::{CastExpression, CastableExpression};
use crate::xpath::constant_boolean_experiment::ScalarExpression;
use crate::xpath::decimal_sum_for_experiment::DecimalSumForExpression;
use crate::xpath::deep_equal_boolean_experiment::DeepEqualBooleanExpression;
use crate::xpath::default_collation_experiment::DefaultCollationExpression;
use crate::xpath::duration_component_experiment::DurationComponentExpression;
use crate::xpath::effective_boolean_value_experiment::DocumentBooleanExpression;
use crate::xpath::empty_experiment::SequenceCardinalityExpression;
use crate::xpath::encode_for_uri_expression::EncodeForUriExpression;
use crate::xpath::escape_html_uri_expression::EscapeHtmlUriExpression;
use crate::xpath::focus_sum_for_experiment::FocusSumForExpression;
use crate::xpath::for_distinct_values_experiment::ForDistinctValuesExpression;
use crate::xpath::format_number_experiment::DecimalFormat;
use crate::xpath::format_number_experiment::FormatNumberExpression;
use crate::xpath::integer_for_experiment::IntegerForExpression;
use crate::xpath::iri_to_uri_expression::IriToUriExpression;
use crate::xpath::path_experiment::LocationPath;
use crate::xpath::string_length_experiment::StringLengthExpression;

pub(crate) const STANDARD_INITIAL_TEMPLATE_NAME: &str =
    "Q{http://www.w3.org/1999/XSL/Transform}initial-template";

#[cfg(feature = "workbench")]
#[path = "golden_semantics_retention.rs"]
mod retention;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StylesheetProgram {
    // Compilation provenance, not local version compatibility or host policy.
    pub(crate) preprocessing: StylesheetPreprocessingStamp,
    pub(crate) processor: ProcessorPolicyStamp,
    pub(crate) declared_version: String,
    pub(crate) default_initial_mode: Option<String>,
    pub(crate) source_whitespace: SourceWhitespacePolicy,
    pub(crate) typed_mode_requirements: Vec<TypedModeRequirement>,
    pub(crate) private_initial_modes: Vec<PrivateInitialMode>,
    pub(crate) mode_policies: Vec<ModePolicy>,
    pub(crate) output: OutputSettings,
    pub(crate) output_specified_properties: Vec<String>,
    pub(crate) output_same_precedence_properties: Vec<String>,
    pub(crate) character_maps: Vec<CharacterMapDefinition>,
    pub(crate) decimal_formats: Vec<DecimalFormatDefinition>,
    pub(crate) output_character_map_names: Vec<ExpandedName>,
    pub(crate) output_character_map_location: Option<SourceLocation>,
    pub(crate) attribute_set_declarations: Vec<AttributeSetDeclaration>,
    pub(crate) key_definitions: Vec<KeyDefinition>,
    pub(crate) root_template: Option<Template>,
    pub(crate) root_template_modes: Vec<String>,
    pub(crate) matched_templates: Vec<MatchedTemplate>,
    pub(crate) named_templates: Vec<NamedTemplate>,
    pub(crate) global_bindings: Vec<GlobalBinding>,
}

/// ADR-0025 artifact qualification. The existing declaration-driven compiler is
/// not relabeled as a coherent modern or legacy processor by adding this field.
/// The legacy stamp also qualifies the bounded private R0 non-test candidate;
/// modern selection remains test-only. Stamping alone does not promote a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProcessorPolicyStamp {
    DeclarationDrivenBaseline,
    Xslt10Reference,
    #[cfg(test)]
    ModernReference,
}

/// Private completed-artifact confinement. Reference stages remain distinct
/// from the baseline even when they select the same modern edition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StylesheetPreprocessingStamp {
    ModernBaseline,
    StrictXslt10Reference,
    #[cfg(test)]
    ModernReference,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AttributeSetDeclaration {
    pub(crate) name: ExpandedName,
    pub(crate) referenced_names: Vec<ExpandedName>,
    pub(crate) dependency_names: Vec<ExpandedName>,
    pub(crate) attributes: Vec<ComputedAttribute>,
    pub(crate) import_precedence: i32,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DecimalFormatDefinition {
    pub(crate) name: Option<ExpandedName>,
    pub(crate) format: DecimalFormat,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KeyDefinition {
    pub(crate) name: ExpandedName,
    pub(crate) match_pattern: MatchPattern,
    pub(crate) use_expression: KeyUseExpression,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum KeyUseExpression {
    LocationPath(LocationPath),
    PathUnion(Vec<LocationPath>),
    LiteralString(String),
    NumberPath(LocationPath),
    Xslt10Concat(Box<Xslt10ConcatExpression>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CharacterMapDefinition {
    pub(crate) name: ExpandedName,
    pub(crate) referenced_map_names: Vec<ExpandedName>,
    pub(crate) entries: Vec<(char, String)>,
    pub(crate) location: SourceLocation,
}

impl StylesheetProgram {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypedModeRequirement {
    pub(crate) name: String,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PrivateInitialMode {
    pub(crate) name: String,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModePolicy {
    pub(crate) name: Option<String>,
    pub(crate) on_no_match: Option<OnNoMatchPolicy>,
    pub(crate) on_multiple_match: Option<OnMultipleMatchPolicy>,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OnMultipleMatchPolicy {
    Fail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OnNoMatchPolicy {
    DeepSkip,
    Fail,
    ShallowCopy,
    ShallowSkip,
    TextOnlyCopy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SourceWhitespacePolicy {
    Preserve,
    PreserveAllDeclared,
    PreserveExpandedNames(Vec<ExpandedName>),
    StripAllElementWhitespace,
    StripExpandedNames(Vec<ExpandedName>),
    Mixed {
        strip_all: bool,
        stripped_names: Vec<ExpandedName>,
        preserved_names: Vec<ExpandedName>,
        stripped_namespaces: Vec<String>,
        preserved_namespaces: Vec<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GlobalBindingKind {
    Variable,
    Parameter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GlobalBinding {
    #[cfg(test)]
    pub(crate) declaration_reference: SourceLocation,
    pub(crate) kind: GlobalBindingKind,
    pub(crate) name: String,
    pub(crate) required: bool,
    pub(crate) default: GlobalBindingDefault,
    pub(crate) import_precedence: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GlobalBindingDefault {
    SharedConstructor {
        body: Box<[Instruction]>,
        location: SourceLocation,
    },
    EmptySequence,
    Text(String),
    Atomic(AtomicValue),
    Integer(i64),
    DoubleDivision {
        numerator: LocationPath,
        denominator: LocationPath,
    },
    CountLocationPath(LocationPath),
    LocationPath(LocationPath),
    Xslt10NumberLocationPath(LocationPath),
    SourceNodeIdentity(LocationPath),
    Xslt10LiteralDocument(DocumentRootReference),
    Xslt10LiteralDocumentPath {
        reference: DocumentRootReference,
        path: LocationPath,
    },
    Variable(String),
    SourceVariablePath {
        variable: String,
        path: LocationPath,
    },
    Xslt10Concat(Box<Xslt10ConcatExpression>),
    TemporaryTree(Vec<ConstructedNode>),
    TemporaryText(String),
    Xslt10TemporarySourceString(LocationPath),
    Xslt10TemporarySourceCopy(LocationPath),
    Xslt10TemporaryTextParts(Vec<Xslt10TemporaryTextPart>),
    Xslt10ConditionalText {
        variable: String,
        expected: String,
        when_true: String,
        when_false: String,
    },
    Xslt10ForEachText(LocationPath),
    TemporaryAttribute {
        name: ExpandedName,
        value: String,
    },
    TemporaryComment(String),
    TemporaryProcessingInstruction {
        target: String,
        value: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10TemporaryTextPart {
    Text(String),
    Message(String),
    Variable(String),
    SourcePath(LocationPath),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConstructedElement {
    pub(crate) name: ExpandedName,
    pub(crate) namespaces: Vec<NamespaceBinding>,
    pub(crate) attributes: Vec<ConstructedAttribute>,
    pub(crate) children: Vec<ConstructedNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConstructedAttribute {
    pub(crate) name: ExpandedName,
    pub(crate) value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ConstructedNode {
    Element(ConstructedElement),
    Text(String),
    Comment(String),
    Xslt10SourcePathString(LocationPath),
    Xslt10ForEachText { select: LocationPath, value: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OutputSettings {
    pub(crate) method: Option<String>,
    pub(crate) version: Option<String>,
    pub(crate) html_version: Option<String>,
    pub(crate) encoding: Option<String>,
    pub(crate) media_type: Option<String>,
    pub(crate) doctype_system: Option<String>,
    pub(crate) doctype_public: Option<String>,
    pub(crate) include_content_type: Option<bool>,
    pub(crate) escape_uri_attributes: Option<bool>,
    pub(crate) byte_order_mark: Option<bool>,
    pub(crate) normalization_form: Option<String>,
    pub(crate) character_map: Vec<(char, String)>,
    pub(crate) undeclare_prefixes: Option<bool>,
    pub(crate) standalone: Option<String>,
    pub(crate) cdata_section_elements: Vec<ExpandedName>,
    pub(crate) suppress_indentation_elements: Vec<ExpandedName>,
    pub(crate) omit_xml_declaration: bool,
    pub(crate) indent: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Template {
    pub(crate) parameters: Vec<TemplateParameter>,
    pub(crate) body: Vec<Instruction>,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TemplateParameter {
    pub(crate) name: String,
    pub(crate) tunnel: bool,
    pub(crate) required: bool,
    pub(crate) default: TemplateParameterDefault,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TemplateParameterDefault {
    Text(String),
    Integer(i64),
    SourcePath(LocationPath),
    SourceVariablePath {
        variable: String,
        path: LocationPath,
    },
    Variable(String),
    ContextLocalName,
    Xslt10BinaryNumeric(Box<crate::xpath::binary_numeric_experiment::BinaryNumericExpression>),
    Xslt10SequenceConstructor(Box<[Instruction]>),
    Xslt10TextChoice {
        branches: Vec<Xslt10TextChoiceBranch>,
        otherwise: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10TextChoiceBranch {
    pub(crate) test: BooleanExpression,
    pub(crate) value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MatchedTemplate {
    pub(crate) pattern: MatchPattern,
    pub(crate) import_precedence: i32,
    pub(crate) apply_imports_min_precedence: i32,
    pub(crate) priority: TemplatePriority,
    pub(crate) modes: Vec<String>,
    pub(crate) template: Template,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TemplatePriority {
    negative: bool,
    whole: u128,
    fractional_e18: u64,
}

impl TemplatePriority {
    // The private comparison domain stores an exact bounded decimal without
    // multiplying a large whole part by the fractional scale. This keeps the
    // hot-path value Copy while admitting priorities that exceed i64 after
    // scaling.
    pub(crate) const PATH_DEFAULT: Self = Self {
        negative: false,
        whole: 0,
        fractional_e18: 500_000_000_000_000_000,
    };
    pub(crate) const EXACT_NAME_DEFAULT: Self = Self {
        negative: false,
        whole: 0,
        fractional_e18: 0,
    };
    pub(crate) const NAMESPACE_WILDCARD_DEFAULT: Self = Self {
        negative: true,
        whole: 0,
        fractional_e18: 250_000_000_000_000_000,
    };
    pub(crate) const ROOT_DEFAULT: Self = Self {
        negative: true,
        whole: 0,
        fractional_e18: 500_000_000_000_000_000,
    };
    pub(crate) const NODE_TEST_DEFAULT: Self = Self::ROOT_DEFAULT;

    pub(crate) fn explicit_decimal_parts(negative: bool, whole: u128, fractional_e18: u64) -> Self {
        Self {
            negative: negative && (whole != 0 || fractional_e18 != 0),
            whole,
            fractional_e18,
        }
    }

    fn magnitude_cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.whole, self.fractional_e18).cmp(&(other.whole, other.fractional_e18))
    }
}

impl PartialOrd for TemplatePriority {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TemplatePriority {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.negative, other.negative) {
            (false, true) => std::cmp::Ordering::Greater,
            (true, false) => std::cmp::Ordering::Less,
            (false, false) => self.magnitude_cmp(other),
            (true, true) => other.magnitude_cmp(self),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NamedTemplate {
    pub(crate) name: String,
    pub(crate) import_precedence: i32,
    pub(crate) parameters: Vec<String>,
    pub(crate) template: Template,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MatchPattern {
    AtomicIntegerGreaterOrEqual(i64),
    Document,
    DocumentElement(Option<ExpandedName>),
    DocumentChildElement(Option<ExpandedName>),
    Element(ExpandedName),
    ElementLocal(String),
    ElementNamespace(String),
    DescendantAnyElement,
    ElementWithAttribute {
        element: ExpandedName,
        attribute: ExpandedName,
    },
    AnyElementWithAttribute(ExpandedName),
    AnyElementWithAttributeValue {
        attribute: ExpandedName,
        value: String,
    },
    AnyElementNumberEquals(i32),
    AnyElementWithAttributeNumberEquals {
        attribute: ExpandedName,
        value: i32,
    },
    AnyElementBooleanPredicate(MatchBooleanPredicate),
    ElementBooleanPredicate {
        element: ExpandedName,
        predicate: MatchBooleanPredicate,
    },
    ElementNodeSetStringEquals {
        element: ExpandedName,
        children: Vec<ExpandedName>,
        attributes: Vec<ExpandedName>,
        value: String,
    },
    NodeStringPredicate {
        node_test: MatchNodeTest,
        predicate: MatchStringPredicate,
    },
    ElementWithAttributeValue {
        element: ExpandedName,
        attribute: ExpandedName,
        value: String,
    },
    ElementWithTwoAttributeValues {
        element: ExpandedName,
        first_attribute: ExpandedName,
        first_value: String,
        second_attribute: ExpandedName,
        second_value: String,
    },
    ElementWithChild {
        element: ExpandedName,
        child: ChildPresenceTest,
    },
    AnyElementWithAttributeVariable {
        attribute: ExpandedName,
        variable: String,
    },
    VariableFilteredElementPath(VariableFilteredElementPath),
    ElementWithSameNamedChild,
    ElementWithSameNamedParent,
    ElementWithSameNamedParentAtPosition(usize),
    ElementAtNamedSiblingBoundary {
        element: ExpandedName,
        boundary: NamedSiblingBoundary,
    },
    ElementAtNamedSiblingWithAttributeValue {
        element: ExpandedName,
        position: usize,
        attribute: ExpandedName,
        value: String,
        attribute_filters_position: bool,
    },
    ElementWithSequentialPredicates {
        element: ExpandedName,
        predicates: Vec<MatchSequencePredicate>,
    },
    DescendantElementPathAtPosition {
        ancestor: ExpandedName,
        positioned: ExpandedName,
        position: usize,
        leaf: ExpandedName,
    },
    DescendantElementAtNamedSiblingBoundary {
        ancestor: ExpandedName,
        element: ExpandedName,
        boundary: NamedSiblingBoundary,
    },
    Xslt10IdLookup(Box<Xslt10IdLookup>),
    Xslt10KeyLookup(Box<Xslt10KeyLookup>),
    QualifiedElementPathAlternatives(Vec<Vec<ExpandedName>>),
    UnionAlternatives(Vec<MatchPattern>),
    Path(LocationPath),
    Attribute(ExpandedName),
    AttributeNamespace(String),
    AttributeNameEquals(String),
    AnyAttribute,
    Comment,
    Text,
    ProcessingInstruction,
    ProcessingInstructionNamed(String),
    AnyNode,
    AnyElement,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MatchBooleanPredicate {
    ContextNumberEquals(i32),
    Position {
        relation: MatchNumericRelation,
        value: usize,
    },
    AttributeEquals {
        attribute: ExpandedName,
        value: String,
    },
    AttributeNumber {
        attribute: ExpandedName,
        relation: MatchNumericRelation,
        value: i32,
    },
    And(Box<MatchBooleanPredicate>, Box<MatchBooleanPredicate>),
    Or(Box<MatchBooleanPredicate>, Box<MatchBooleanPredicate>),
    Not(Box<MatchBooleanPredicate>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MatchSequencePredicate {
    PositionModulo {
        divisor: usize,
        relation: MatchNumericRelation,
        value: usize,
    },
    Position {
        relation: MatchNumericRelation,
        value: usize,
    },
    AttributeModulo {
        attribute: ExpandedName,
        divisor: i32,
        relation: MatchNumericRelation,
        value: i32,
    },
    AttributeNumber {
        attribute: ExpandedName,
        relation: MatchNumericRelation,
        value: i32,
    },
    Last,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MatchNumericRelation {
    Equal,
    Greater,
    Less,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MatchNodeTest {
    Element(ExpandedName),
    Text,
    Comment,
    ProcessingInstruction(Option<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MatchStringPredicate {
    Equals(String),
    NotEquals(String),
    EqualsEither(String, String),
    Contains(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ChildPresenceTest {
    Element(ExpandedName),
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ApplySelection {
    AtomicIntegerRange {
        start: i64,
        end: i64,
    },
    LocationPath(LocationPath),
    QualifiedPath(crate::xpath::path_experiment::qualified_nodes::QualifiedLocationPath),
    LiteralDocumentRoot(DocumentRootReference),
    LiteralDocumentChildren {
        reference: DocumentRootReference,
        name: Option<ExpandedName>,
    },
    LiteralDocumentDescendants {
        reference: DocumentRootReference,
        name: ExpandedName,
    },
    LiteralDocumentPath {
        reference: DocumentRootReference,
        path: LocationPath,
    },
    Xslt10LiteralDocumentVariableFilteredPath {
        reference: DocumentRootReference,
        path: LocationPath,
        attribute: ExpandedName,
        variable: String,
    },
    Xslt10SourceDocumentsDescendants {
        references: LocationPath,
        name: ExpandedName,
    },
    Xslt10SourceDocumentsChildren {
        references: LocationPath,
        base: LocationPath,
    },
    Xslt10SourceDocumentsPath {
        references: LocationPath,
        path: LocationPath,
    },
    Xslt10IdLookup(Box<Xslt10IdLookup>),
    Xslt10KeyLookup(Box<Xslt10KeyLookup>),
    Xslt10MuenchianKeyGroup {
        selection: Xslt10MuenchianSelection,
        first: Box<Xslt10KeyLookup>,
    },
    Xslt10KeyUnion(Vec<Xslt10KeyLookup>),
    Xslt10MixedUnion(Vec<Xslt10ApplyUnionPart>),
    PathUnion(Vec<LocationPath>),
    Xslt10PathUnionPosition {
        alternatives: Vec<LocationPath>,
        position: Xslt10NodePosition,
    },
    VariablePathUnion {
        variable: String,
        alternatives: Vec<LocationPath>,
    },
    SourceVariablePath {
        variable: String,
        path: LocationPath,
    },
    Xslt10VariableNodeSetComparisonPath {
        selection: LocationPath,
        variable: String,
        comparison: LocationPath,
    },
    ChildElement(ExpandedName),
    DescendantElement(ExpandedName),
    ChildNodes(NodeTest),
    Attribute(ExpandedName),
    GlobalTemporaryChildren(String),
    VariableSequence(String),
    Xslt10VariablePosition {
        variable: String,
        position_variable: String,
    },
    Xslt10VariableNodePosition {
        variable: String,
        position: Xslt10NodePosition,
    },
    Xslt10VariableUnionPosition {
        variables: Vec<String>,
        position: Xslt10NodePosition,
    },
    TemporaryPath {
        variable: String,
        steps: Vec<ExpandedName>,
    },
    VariableFilteredElementPath(VariableFilteredElementPath),
    Xslt10ChildrenOfSameNameElementsAsCurrent,
    Xslt10ChildrenOfSameNameElementsAsVariable(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10MuenchianSelection {
    LocationPath(LocationPath),
    KeyLookup(Box<Xslt10KeyLookup>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10ApplyUnionPart {
    Path(LocationPath),
    Id(Box<Xslt10IdLookup>),
    Key(Box<Xslt10KeyLookup>),
    Variable(String),
    LiteralDocumentPath {
        reference: DocumentRootReference,
        path: LocationPath,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Xslt10NodePosition {
    Index(usize),
    Last,
    LastMinus(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VariableFilteredElementPath {
    pub(crate) parent_steps: Vec<ExpandedName>,
    pub(crate) attribute: ExpandedName,
    pub(crate) variable: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeTest {
    Comment,
    ProcessingInstruction,
    AnyNode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ElementConstructorOrigin {
    Literal,
    ComputedStatic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SortDataType {
    Text,
    Number,
    Variable(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SortOrder {
    Ascending,
    Descending,
    Variable(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SortCaseOrder {
    Default,
    UpperFirst,
    LowerFirst,
    Variable(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SortLanguage {
    Codepoint,
    English,
    Spanish,
    French,
    Swedish,
    Turkish,
    Xslt10Concat(Box<Xslt10ConcatExpression>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SortKey {
    pub(crate) select: SortSelect,
    pub(crate) data_type: SortDataType,
    pub(crate) xslt10_numeric_conversion: bool,
    pub(crate) order: SortOrder,
    pub(crate) case_order: SortCaseOrder,
    pub(crate) language: SortLanguage,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SortSelect {
    LocationPath(LocationPath),
    Xslt10Concat(Box<Xslt10ConcatExpression>),
    Xslt10BinaryNumeric(Box<BinaryNumericExpression>),
    Xslt10VariablePositionPath {
        path: LocationPath,
        variable: String,
        explicit_position_comparison: bool,
    },
    Xslt10ChildNameEqualsVariable {
        variable: String,
    },
    Xslt10PathStringLiteralComparison {
        path: LocationPath,
        literal: String,
        equal: bool,
    },
    Xslt10KeyLookup(Box<Xslt10KeyLookup>),
    Xslt10PathSubstring(Box<Xslt10PathSubstring>),
    Xslt10PathSubstringAfter {
        path: LocationPath,
        delimiter: String,
    },
    PathUnion(Vec<LocationPath>),
    Literal(String),
    Variable(String),
    ContextPosition,
    ContextSize,
    ContextNodeName,
    ContextNodeLocalName,
    ContextStringLength,
    CountPath(LocationPath),
    NumberPath(LocationPath),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Instruction {
    LiteralElement {
        origin: ElementConstructorOrigin,
        name: ExpandedName,
        namespaces: Arc<[NamespaceBinding]>,
        attributes: Vec<LiteralAttribute>,
        attribute_set_names: Vec<ExpandedName>,
        computed_attributes: Vec<ComputedAttribute>,
        body: Vec<Instruction>,
        location: SourceLocation,
    },
    ContextNameElement {
        xslt10_compatibility: bool,
        namespace_override: Option<DynamicNamespaceValue>,
        static_namespaces: Arc<[NamespaceBinding]>,
        attribute_set_names: Vec<ExpandedName>,
        computed_attributes: Vec<ComputedAttribute>,
        body: Vec<Instruction>,
        location: SourceLocation,
    },
    DynamicNameElement {
        xslt10_compatibility: bool,
        name: DynamicElementName,
        namespace_override: Option<DynamicNamespaceValue>,
        static_namespaces: Arc<[NamespaceBinding]>,
        attribute_set_names: Vec<ExpandedName>,
        computed_attributes: Vec<ComputedAttribute>,
        body: Vec<Instruction>,
        location: SourceLocation,
    },
    Text {
        value: String,
        disable_output_escaping: bool,
        location: SourceLocation,
    },
    ProcessingInstructionNode {
        target: String,
        value: String,
        location: SourceLocation,
    },
    Xslt10ProcessingInstructionNode {
        target: LiteralAttributeValue,
        body: Box<[Instruction]>,
        location: SourceLocation,
    },
    CommentNode {
        value: String,
        location: SourceLocation,
    },
    Xslt10CommentNode {
        body: Box<[Instruction]>,
        location: SourceLocation,
    },
    Attribute {
        attribute: ComputedAttribute,
        recover_unattached: bool,
        location: SourceLocation,
    },
    ValueOf {
        select: ValueExpression,
        separator: String,
        disable_output_escaping: bool,
        location: SourceLocation,
    },
    Number {
        value: Option<NumberValue>,
        level: NumberLevel,
        count: Option<NumberPattern>,
        from: Option<NumberPattern>,
        format: NumberFormatPlan,
        letter_value: Option<NumberAttributeValuePlan>,
        language: Option<NumberAttributeValuePlan>,
        grouping: Option<Box<NumberGroupingPlan>>,
        xslt10_compatibility: bool,
        location: SourceLocation,
    },
    Xslt10Message {
        terminate: bool,
        body: Vec<Instruction>,
        location: SourceLocation,
    },
    Xslt10DeferredFailure {
        code: &'static str,
        detail: String,
        location: SourceLocation,
    },
    Variable {
        name: String,
        select: Box<CastExpression>,
        location: SourceLocation,
    },
    StaticAtomicVariable {
        name: String,
        value: AtomicValue,
        location: SourceLocation,
    },
    VariableAlias {
        name: String,
        source: String,
        location: SourceLocation,
    },
    ContextPositionVariable {
        name: String,
        offset: usize,
        location: SourceLocation,
    },
    ContextNodeNameVariable {
        name: String,
        location: SourceLocation,
    },
    ContextCountPathVariable {
        name: String,
        select: LocationPath,
        location: SourceLocation,
    },
    Xslt10BinaryNumericVariable {
        name: String,
        select: Box<BinaryNumericExpression>,
        location: SourceLocation,
    },
    Xslt10GeneratedUnionIdentityVariable {
        name: String,
        select: Box<Xslt10GeneratedUnionPosition>,
        location: SourceLocation,
    },
    Xslt10ConcatVariable {
        name: String,
        select: Box<Xslt10ConcatExpression>,
        location: SourceLocation,
    },
    Xslt10KeyVariable {
        name: String,
        select: Box<Xslt10KeyLookup>,
        location: SourceLocation,
    },
    Xslt10LiteralDocumentVariable {
        name: String,
        select: DocumentRootReference,
        path: Option<LocationPath>,
        location: SourceLocation,
    },
    SourceNodeVariable {
        name: String,
        select: LocationPath,
        location: SourceLocation,
    },
    Xslt10SourceNodesAttributeEqualsCurrentName {
        name: String,
        select: LocationPath,
        attribute: String,
        location: SourceLocation,
    },
    SourceVariablePathVariable {
        name: String,
        source: String,
        select: BoundVariablePath,
        location: SourceLocation,
    },
    SourceNodeUnionVariable {
        name: String,
        sources: Vec<String>,
        location: SourceLocation,
    },
    IntegerRangeVariable {
        name: String,
        start: i64,
        end: i64,
        location: SourceLocation,
    },
    TemporaryTreeVariable {
        name: String,
        elements: Vec<ConstructedElement>,
        location: SourceLocation,
    },
    Xslt10TextTreeVariable {
        name: String,
        value: String,
        location: SourceLocation,
    },
    Xslt10ValueOfTreeVariable {
        name: String,
        select: ValueExpression,
        location: SourceLocation,
    },
    Xslt10ForEachTextTreeVariable {
        name: String,
        select: LocationPath,
        location: SourceLocation,
    },
    SequenceTreeVariable {
        name: String,
        body: Vec<Instruction>,
        location: SourceLocation,
    },
    SequenceNodes {
        select: Box<ForDistinctValuesExpression>,
        location: SourceLocation,
    },
    SequenceItems {
        select: Vec<SequenceItemExpression>,
        location: SourceLocation,
    },
    ApplyTemplates {
        select: Option<ApplySelection>,
        sorts: Vec<SortKey>,
        mode: Option<String>,
        arguments: Vec<TemplateArgument>,
        location: SourceLocation,
    },
    ForEachVariable {
        variable: String,
        sorts: Vec<SortKey>,
        body: Vec<Instruction>,
        location: SourceLocation,
    },
    ForEachStaticIntegerRange {
        start: i64,
        end: i64,
        body: Vec<Instruction>,
        location: SourceLocation,
    },
    ForEachNodes {
        select: ApplySelection,
        sorts: Vec<SortKey>,
        body: Vec<Instruction>,
        location: SourceLocation,
    },
    NextMatch {
        arguments: Vec<TemplateArgument>,
        location: SourceLocation,
    },
    ApplyImports {
        arguments: Vec<TemplateArgument>,
        location: SourceLocation,
    },
    CopyOfCurrent {
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
    CopyOfChildElements {
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
    CopyOfAncestorOrSelfElements {
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
    CopyOfLocationPath {
        select: LocationPath,
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
    CopyOfDocument {
        select: DocumentRootReference,
        base: Option<DocumentBaseReference>,
        path: Option<LocationPath>,
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
    CopyOfVariableDocument {
        variable: String,
        static_base: String,
        base: Option<DocumentBaseReference>,
        path: Option<LocationPath>,
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
    CopyOfNestedDocuments {
        references: NestedDocumentReferences,
        path: Option<LocationPath>,
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
    CopyOfSourceDocuments {
        references: LocationPath,
        base: Option<DocumentBaseReference>,
        path: Option<LocationPath>,
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
    CopyOfXslt10KeyLookup {
        select: Box<Xslt10KeyLookup>,
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
    CopyOfPathUnion {
        alternatives: Vec<LocationPath>,
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
    CopyOfXslt10MixedUnion {
        select: ApplySelection,
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
    CopyOfStaticAtomicText {
        value: String,
        location: SourceLocation,
    },
    CopyOfVariable {
        variable: String,
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
    CopyOfAtomicValue {
        select: Box<crate::xpath::binary_numeric_experiment::BinaryNumericExpression>,
        location: SourceLocation,
    },
    If {
        test: BooleanExpression,
        body: Vec<Instruction>,
        location: SourceLocation,
    },
    Choose {
        branches: Vec<ChooseBranch>,
        otherwise: Vec<Instruction>,
        location: SourceLocation,
    },
    CallTemplate {
        name: String,
        arguments: Vec<TemplateArgument>,
        location: SourceLocation,
    },
    Copy {
        attributes: Vec<ComputedAttribute>,
        attribute_set_names: Vec<ExpandedName>,
        body: Vec<Instruction>,
        recover_unattached_attributes: bool,
        location: SourceLocation,
    },
}

/// Private single-owner variable-path plans; runtime owners are never compiled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BoundVariablePath {
    Path(LocationPath),
    FirstFilteredChildren(Vec<BoundVariableChild>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BoundVariableChild {
    pub(crate) path: LocationPath,
    pub(crate) filter: Option<(LocationPath, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DynamicElementName {
    Literal(String),
    Path(LocationPath),
    SourceVariablePath {
        variable: String,
        path: LocationPath,
    },
    FocusPosition {
        prefix: String,
        suffix: String,
    },
    VariableAvt(Vec<DynamicAttributeNamePart>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DynamicNamespaceValue {
    Static(String),
    Path(Box<LocationPath>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NumberValue {
    Literal(String),
    Xslt10Variable(String),
    ContextPosition,
    ContextItem,
    Xslt10FirstNodePath(LocationPath),
    BinaryNumeric(Box<crate::xpath::binary_numeric_experiment::BinaryNumericExpression>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NumberFormat {
    pub(crate) prefix: String,
    pub(crate) tokens: Vec<NumberFormatToken>,
    pub(crate) separators: Vec<String>,
    pub(crate) grouping: Option<NumberGrouping>,
    pub(crate) suffix: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NumberFormatPlan {
    Static(NumberFormat),
    Xslt10Variable(String),
    Variable(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NumberAttributeValuePlan {
    Xslt10Variable(String),
    Xslt10Concat(Xslt10ConcatExpression),
}

pub(crate) fn default_number_format() -> NumberFormat {
    NumberFormat {
        prefix: String::new(),
        tokens: vec![NumberFormatToken {
            minimum_width: 1,
            style: NumberTokenStyle::Decimal,
        }],
        separators: Vec::new(),
        grouping: None,
        suffix: String::new(),
    }
}

pub(crate) fn parse_admitted_number_format(format: &str) -> Option<NumberFormat> {
    // XSLT 1.0 defines `1` as the format token when the format string is
    // empty. Keep the default explicit here so static and dynamic formats use
    // the same standards fallback.
    if format.is_empty() {
        return Some(default_number_format());
    }
    let mut token_ranges = Vec::new();
    let mut token_start = None;
    for (index, character) in format.char_indices() {
        if character.is_alphanumeric() {
            token_start.get_or_insert(index);
        } else if let Some(start) = token_start.take() {
            token_ranges.push((start, index));
        }
    }
    if let Some(start) = token_start {
        token_ranges.push((start, format.len()));
    }
    let Some(&(first_start, _)) = token_ranges.first() else {
        let mut fallback = default_number_format();
        // With no alphanumeric formatting token, XSLT 1.0 supplies token `1`.
        // A nonempty punctuation token is both the prefix and suffix around the
        // resulting number list (for example `*` produces `*1*2*`).
        format.clone_into(&mut fallback.prefix);
        format.clone_into(&mut fallback.suffix);
        return Some(fallback);
    };
    let mut tokens = Vec::with_capacity(token_ranges.len());
    let mut separators = Vec::with_capacity(token_ranges.len().saturating_sub(1));
    for (index, &(start, end)) in token_ranges.iter().enumerate() {
        tokens.push(parse_admitted_number_format_token(&format[start..end]));
        if let Some(&(next_start, _)) = token_ranges.get(index + 1) {
            separators.push(format[end..next_start].to_owned());
        }
    }
    let suffix_start = token_ranges.last()?.1;
    Some(NumberFormat {
        prefix: format[..first_start].to_owned(),
        tokens,
        separators,
        grouping: None,
        suffix: format[suffix_start..].to_owned(),
    })
}

fn parse_admitted_number_format_token(token: &str) -> NumberFormatToken {
    let (style, minimum_width) = match token {
        "A" => (NumberTokenStyle::AlphabeticUpper, 1),
        "a" => (NumberTokenStyle::AlphabeticLower, 1),
        "I" => (NumberTokenStyle::RomanUpper, 1),
        "i" => (NumberTokenStyle::RomanLower, 1),
        "α" => (NumberTokenStyle::GreekAlphabeticLower, 1),
        _ if token.ends_with('1')
            && token[..token.len() - 1]
                .chars()
                .all(|character| character == '0') =>
        {
            (NumberTokenStyle::Decimal, token.len())
        }
        // XSLT 1.0 requires an unsupported numbering sequence token to be
        // treated as the decimal format token `1`. This is deliberately a
        // fallback, not an assertion that FastXSLT implements the token's
        // language-specific numbering sequence.
        _ => (NumberTokenStyle::Decimal, 1),
    };
    NumberFormatToken {
        minimum_width,
        style,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NumberGrouping {
    pub(crate) separator: char,
    pub(crate) size: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NumberGroupingPlan {
    pub(crate) separator: NumberGroupingSeparatorPlan,
    pub(crate) size: NumberGroupingSizePlan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NumberGroupingSeparatorPlan {
    Static(char),
    Xslt10Variable(String),
    Xslt10Concat(Xslt10ConcatExpression),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NumberGroupingSizePlan {
    Static(usize),
    Xslt10Numeric(Box<crate::xpath::binary_numeric_experiment::BinaryNumericExpression>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NumberFormatToken {
    pub(crate) minimum_width: usize,
    pub(crate) style: NumberTokenStyle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NumberTokenStyle {
    Decimal,
    AlphabeticUpper,
    AlphabeticLower,
    RomanUpper,
    RomanLower,
    GreekAlphabeticLower,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NumberPattern {
    Document,
    AnyNode,
    AnyElement,
    AnyAttribute,
    Xslt10IdLookup(Box<Xslt10IdLookup>),
    Xslt10KeyLookup(Box<Xslt10KeyLookup>),
    Element(ExpandedName),
    ElementWithAttributeValue {
        element: ExpandedName,
        attribute: ExpandedName,
        value: String,
    },
    ElementAtSiblingPosition {
        element: ExpandedName,
        predicate: NumberPositionPredicate,
    },
    ChildOf {
        parent: Box<NumberPattern>,
        child: Box<NumberPattern>,
    },
    Alternatives(Vec<NumberPattern>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NumberPositionPredicate {
    Exact(usize),
    Modulo { divisor: usize, remainder: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NumberLevel {
    Single,
    Multiple,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FocusEqualityOperand {
    Position,
    Size,
    CeilingHalfSize,
    Static(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FocusComparison {
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NamespaceScalarKind {
    Name,
    LocalName,
    NamespaceUri,
    Count,
    GeneratedIdentity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10GeneratedUnionPosition {
    pub(crate) selection: Xslt10GeneratedIdentitySelection,
    pub(crate) variable: String,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10GeneratedIdentitySelection {
    SourcePaths(Vec<LocationPath>),
    Qualified(Box<crate::xpath::path_experiment::qualified_nodes::QualifiedLocationPath>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GeneratedSourceIdentity {
    pub(crate) selection: GeneratedSourceSelection,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GeneratedSourceSelection {
    Path(LocationPath),
    Variable(String),
    LiteralDocument {
        reference: DocumentRootReference,
        path: LocationPath,
    },
    ReferencedDocuments {
        references: LocationPath,
        path: LocationPath,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ValueExpression {
    GeneratedSourceIdentity(Box<GeneratedSourceIdentity>),
    LiteralString(String),
    NamespacePathScalar {
        path: crate::xpath::path_experiment::qualified_nodes::QualifiedLocationPath,
        kind: NamespaceScalarKind,
        first_node: bool,
    },
    QualifiedGeneratedIdentityComparison {
        left: crate::xpath::path_experiment::qualified_nodes::QualifiedLocationPath,
        right: crate::xpath::path_experiment::qualified_nodes::QualifiedLocationPath,
        equal: bool,
        first_node: bool,
    },
    Xslt10IdLookup(Box<Xslt10IdLookup>),
    Xslt10CountIdLookup(Box<Xslt10IdLookup>),
    Xslt10NameIdLookup(Box<Xslt10IdLookup>),
    Xslt10LocalNameIdLookup(Box<Xslt10IdLookup>),
    Xslt10NamespaceUriIdLookup(Box<Xslt10IdLookup>),
    Xslt10KeyLookup(Box<Xslt10KeyLookup>),
    Xslt10CountKeyLookup(Box<Xslt10KeyLookup>),
    Xslt10SumKeyLookup(Box<Xslt10KeyLookup>),
    Xslt10FormattedKeySum(Box<Xslt10FormattedKeySum>),
    LocationPath(LocationPath),
    Xslt10FirstNodeLocationPath(LocationPath),
    Xslt10FirstNodePathUnion(Vec<LocationPath>),
    Xslt10LastNodePathUnion(Vec<LocationPath>),
    Xslt10CurrentPredicatePath(LocationPath),
    Xslt10FirstDescendantSameNameAttribute {
        attribute: String,
        value: String,
    },
    Xslt10CountCurrentNode,
    Xslt10CountDescendantsSameNameAsCurrent,
    CountLocationPath(LocationPath),
    Xslt10CountPathUnion(Vec<LocationPath>),
    Xslt10CountSourceDocumentsDescendants {
        references: LocationPath,
        name: ExpandedName,
    },
    CountSourceNodeVariable(String),
    RootPath(LocationPath),
    RootVariable(String),
    GeneratedNodeIdentity(LocationPath),
    Xslt10FirstNodeIdentity(LocationPath),
    Xslt10GeneratedUnionPosition(Box<Xslt10GeneratedUnionPosition>),
    GeneratedRootIdentity(LocationPath),
    GeneratedTemporaryRootIdentity {
        variable: String,
        descendant_local: Option<String>,
    },
    GeneratedDocumentRootIdentity(DocumentRootReference),
    Xslt10LiteralDocumentPath {
        reference: DocumentRootReference,
        path: LocationPath,
        outer_attribute_filter: Option<Xslt10OuterAttributeFilter>,
    },
    NodeIdentityEqual {
        left: LocationPath,
        right: LocationPath,
    },
    Xslt10FirstNodeIdentityEqual {
        left: LocationPath,
        right: LocationPath,
    },
    ContextNodeName,
    NodeNamePath(LocationPath),
    Xslt10FirstNodeNamePath(LocationPath),
    Xslt10NodeNamePathUnionLast(Vec<LocationPath>),
    ContextNodeLocalName,
    NodeLocalNamePath(LocationPath),
    Xslt10FirstNodeLocalNamePath(LocationPath),
    ContextNodeNamespaceUri,
    NodeNamespaceUriPath(LocationPath),
    Xslt10FirstNodeNamespaceUriPath(LocationPath),
    ContextLanguageMatches(String),
    ContextNodeNormalizedString,
    Xslt10NormalizedVariable(String),
    NormalizedStringPath(LocationPath),
    Xslt10FirstNodeNormalizedStringPath(LocationPath),
    StringPath(LocationPath),
    Xslt10FirstNodeStringPath(LocationPath),
    Xslt10FirstNodeStringLengthPath(LocationPath),
    IntegralFunctionPath {
        xslt10: bool,
        function: crate::xpath::constant_numeric_experiment::IntegralFunction,
        path: LocationPath,
    },
    NumberPath(LocationPath),
    Xslt10FirstNodeNumberPath(LocationPath),
    BinaryNumeric(Box<BinaryNumericExpression>),
    ContextNodeStringLength(SourceLocation),
    ContextPosition(SourceLocation),
    ContextSize(SourceLocation),
    ContextFocusEquals {
        left: FocusEqualityOperand,
        right: FocusEqualityOperand,
        location: SourceLocation,
    },
    ContextRequiredOnly(SourceLocation),
    UpperCaseContextString,
    CaseConversion(Box<CaseConversionExpression>),
    Variable(String),
    LiteralVariableConcat {
        literal: String,
        variable: String,
    },
    VariableLiteralConcat {
        variable: String,
        literal: String,
        location: SourceLocation,
    },
    IntegerFor(Box<IntegerForExpression>),
    FocusSumFor(Box<FocusSumForExpression>),
    DecimalSumFor(Box<DecimalSumForExpression>),
    FormatNumber(Box<FormatNumberExpression>),
    Xslt10NumberOfFormatNumber(Box<FormatNumberExpression>),
    Castable(Box<CastableExpression>),
    DeepEqual(Box<DeepEqualBooleanExpression>),
    DefaultCollation(Box<DefaultCollationExpression>),
    DurationComponent(Box<DurationComponentExpression>),
    SequenceCardinality(Box<SequenceCardinalityExpression>),
    EmptyLocationPath(LocationPath),
    VariableEffectiveBooleanValue(String),
    VariableIsEmpty(String),
    VariableIsString(String),
    TemporaryDescendantNames(String),
    TemporaryDescendantIsUntypedElement {
        variable: String,
        name: ExpandedName,
    },
    VariableStringValueEquals {
        variable: String,
        value: String,
    },
    Xslt10VariableBooleanAnd {
        left: String,
        right: String,
    },
    Xslt10VariableString(String),
    Xslt10VariableStringLength(String),
    Xslt10VariableStringLengthTimes {
        variable: String,
        factor: usize,
    },
    Xslt10VariableNumber(String),
    VariableNumber {
        variable: String,
        location: SourceLocation,
    },
    Xslt10VariableDivisionString {
        numerator: String,
        denominator: String,
    },
    Xslt10VariableNodePosition {
        variable: String,
        position: Xslt10NodePosition,
    },
    Xslt10VariablePositionPath {
        path: LocationPath,
        variable: String,
        explicit_position_comparison: bool,
    },
    Xslt10DescendantChildVariablePositionPath {
        path: LocationPath,
        variable: String,
    },
    Xslt10GroupedPositionPath {
        selection: LocationPath,
        position: Xslt10PositionOperand,
        suffix: LocationPath,
    },
    Xslt10VariablePath {
        variable: String,
        path: LocationPath,
    },
    Xslt10VariableStringFunction(Box<Xslt10VariableStringFunction>),
    Xslt10PathStringFunction(Box<Xslt10PathStringFunction>),
    Xslt10SumPath(LocationPath),
    Xslt10VariableSum(String),
    Xslt10PathSubstring(Box<Xslt10PathSubstring>),
    Xslt10VariableSubstring(Box<Xslt10VariableSubstring>),
    Xslt10ComposedString(Box<Xslt10ComposedString>),
    Xslt10PathTranslate(Box<Xslt10PathTranslate>),
    Xslt10NormalizedVariableTranslate(Box<Xslt10NormalizedVariableTranslate>),
    Xslt10ComposedPathTranslate(Box<Xslt10ComposedPathTranslate>),
    Xslt10Concat(Box<Xslt10ConcatExpression>),
    Xslt10VariableBooleanComparison {
        variable: String,
        value: bool,
        equal: bool,
    },
    Xslt10VariableStringComparison {
        variable: String,
        value: String,
        equal: bool,
        negate: bool,
    },
    Xslt10VariableStringVariablesComparison {
        left: String,
        right: String,
        equal: bool,
    },
    Xslt10VariableContains {
        haystack: String,
        needle: String,
    },
    Xslt10ConcatContains {
        haystack: Box<Xslt10ConcatExpression>,
        needle: Box<Xslt10ConcatExpression>,
    },
    Xslt10SourcePathStringComparison {
        left: LocationPath,
        right: Box<LocationPath>,
        equal: bool,
    },
    Xslt10VariableNumberComparison {
        variable: String,
        value: i32,
        equal: bool,
        negate: bool,
    },
    Xslt10NumberPathComparison {
        path: LocationPath,
        value: String,
        equal: bool,
    },
    SourceFreeScalar(Box<ScalarExpression>),
    DocumentBoolean(Box<DocumentBooleanExpression>),
    EncodeForUri(Box<EncodeForUriExpression>),
    EscapeHtmlUri(Box<EscapeHtmlUriExpression>),
    IriToUri(Box<IriToUriExpression>),
    StringLength(Box<StringLengthExpression>),
    ConditionalInteger(Box<ConditionalIntegerExpression>),
    ConditionalPath(Box<ConditionalPathExpression>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Xslt10PositionOperand {
    Variable(String),
    Literal(String),
}

/// A terminal node-set equality filter with its outer source scalarized before lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10OuterAttributeFilter {
    pub(crate) candidate: ExpandedName,
    pub(crate) outer: ExpandedName,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10FormattedKeySum {
    pub(crate) lookup: Xslt10KeyLookup,
    pub(crate) string_coercion: bool,
    pub(crate) translation: Option<(String, String)>,
    pub(crate) format: Box<FormatNumberExpression>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10KeyLookup {
    pub(crate) name: Xslt10KeyName,
    pub(crate) value: Xslt10KeyValue,
    pub(crate) predicate: Option<Xslt10KeyNodePredicate>,
    pub(crate) tail: Option<LocationPath>,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10IdLookup {
    pub(crate) argument: Xslt10IdArgument,
    pub(crate) relative_path: Option<LocationPath>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10IdArgument {
    Literal(String),
    Variable(String),
    Path(LocationPath),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10KeyName {
    Static(ExpandedName),
    Variable {
        name: String,
        static_namespaces: Arc<[NamespaceBinding]>,
    },
    Concat {
        expression: Xslt10ConcatExpression,
        static_namespaces: Arc<[NamespaceBinding]>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10KeyValue {
    Static(String),
    Variable(String),
    ContextPath(LocationPath),
    Concat(Box<Xslt10ConcatExpression>),
    NestedLookup(Box<Xslt10KeyLookup>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10KeyNodePredicate {
    Position(usize),
    Last,
    AttributeEquals { name: ExpandedName, value: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Xslt10PathStringFunctionKind {
    Contains,
    StartsWith,
    SubstringBefore,
    SubstringAfter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10PathStringFunction {
    pub(crate) kind: Xslt10PathStringFunctionKind,
    pub(crate) path: LocationPath,
    pub(crate) operand: Xslt10StringOperand,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10VariableStringFunction {
    pub(crate) kind: Xslt10PathStringFunctionKind,
    pub(crate) variable: String,
    pub(crate) operand: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10StringOperand {
    Literal(String),
    Path(LocationPath),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10PathSubstring {
    pub(crate) path: LocationPath,
    pub(crate) start_bits: u64,
    pub(crate) length_bits: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10ComposedString {
    Path(LocationPath),
    After {
        source: Box<Self>,
        delimiter: String,
    },
    Substring {
        source: Box<Self>,
        start: Box<Xslt10StringBound>,
        length: Option<Box<Xslt10StringBound>>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10StringBound {
    Literal(u64),
    Length(Box<Xslt10ComposedString>),
    Boolean(Box<BooleanExpression>),
    Multiply(Box<Self>, Box<Self>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10VariableSubstring {
    pub(crate) variable: String,
    pub(crate) start_bits: u64,
    pub(crate) length_bits: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10PathTranslate {
    pub(crate) path: LocationPath,
    pub(crate) search: String,
    pub(crate) replacement: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10ContextTranslateStartsWith {
    pub(crate) search: String,
    pub(crate) replacement: String,
    pub(crate) prefix: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10AncestorFilter {
    pub(crate) position: Option<usize>,
    pub(crate) attribute: String,
    pub(crate) value: Option<String>,
    pub(crate) require_absent_text_child: bool,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10NormalizedVariableTranslate {
    pub(crate) variable: String,
    pub(crate) search: String,
    pub(crate) replacement: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10ComposedPathTranslate {
    pub(crate) path: LocationPath,
    pub(crate) search: Xslt10TranslateOperand,
    pub(crate) replacement: Xslt10TranslateOperand,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10TranslateOperand {
    Literal(String),
    Concat(Xslt10ConcatExpression),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10ConcatExpression {
    pub(crate) parts: Vec<Xslt10ConcatPart>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10AvtExpression {
    pub(crate) parts: Vec<Xslt10AvtPart>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10AvtPart {
    Text(String),
    Path(LocationPath),
    PathUnion(Vec<LocationPath>),
    Numeric(crate::xpath::binary_numeric_experiment::BinaryNumericExpression),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Xslt10ConcatPart {
    CurrentVariableLookup(Box<CurrentVariableLookup>),
    Literal(String),
    Variable(String),
    VariablePosition {
        variable: String,
        position_variable: String,
    },
    Path(LocationPath),
    PathSubstring(Box<Xslt10PathSubstring>),
    ComposedString(Box<Xslt10ComposedString>),
    SumPath(LocationPath),
    GeneratedNodeIdentity(LocationPath),
    QualifiedGeneratedIdentity(
        crate::xpath::path_experiment::qualified_nodes::QualifiedLocationPath,
    ),
}

/// Attribute equality against the expression's outer current node, followed
/// by an attribute selection in the retained variable's effective document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CurrentVariableLookup {
    pub(crate) variable: String,
    pub(crate) candidates: LocationPath,
    pub(crate) candidate_attribute: LocationPath,
    pub(crate) outer_attribute: LocationPath,
    pub(crate) result_attribute: LocationPath,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConditionalIntegerExpression {
    pub(crate) condition: ConditionalIntegerCondition,
    pub(crate) when_true: ConditionalIntegerBranch,
    pub(crate) when_false: ConditionalIntegerBranch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ConditionalIntegerCondition {
    Constant(bool),
    Contains {
        path: Box<LocationPath>,
        needle: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ConditionalIntegerBranch {
    Integer(i64),
    Conditional(Box<ConditionalIntegerExpression>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConditionalPathExpression {
    pub(crate) condition: IntegerPathComparison,
    pub(crate) when_true: ConditionalPathBranch,
    pub(crate) when_false: ConditionalPathBranch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IntegerPathComparison {
    pub(crate) left: LocationPath,
    pub(crate) right: LocationPath,
    pub(crate) operator: IntegerComparisonOperator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IntegerComparisonOperator {
    Equal,
    GreaterThan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ConditionalPathBranch {
    Path(LocationPath),
    Division {
        numerator: LocationPath,
        denominator: LocationPath,
    },
    Conditional(Box<ConditionalPathExpression>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SequenceItemExpression {
    ChildElements,
    Variable(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EqualityTest {
    pub(crate) variable: String,
    pub(crate) integer: i64,
    pub(crate) xslt10_compatibility: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StringComparison {
    Codepoint,
    HtmlAsciiCaseInsensitive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BooleanExpression {
    // Reached expression failure, distinct from an instruction-level failure.
    // Lowering must prove timing at the call boundary. Production currently
    // admits only constant numeric-to-QName failures under XPath 1.0 semantics;
    // selected-processor arity/error-timing integration remains test-only.
    Xslt10DeferredFailure {
        code: &'static str,
        detail: String,
        location: SourceLocation,
    },
    GeneratedSourceIdentityComparison {
        left: Box<GeneratedSourceIdentity>,
        right: Box<GeneratedSourceIdentity>,
        equal: bool,
    },
    Xslt10PathStringPredicate(Box<Xslt10PathStringFunction>),
    VariableEqualsInteger(EqualityTest),
    VariableEqualsEmptySequence(String),
    VariableEffectiveBooleanValue(String),
    VariableStringEquals {
        left: String,
        right: String,
        comparison: StringComparison,
        xslt10_compatibility: bool,
        explicit_string: [bool; 2],
    },
    Xslt10VariableStringLiteralEquals {
        variable: String,
        literal: String,
        equal: bool,
    },
    Xslt10VariableStringLengthComparison {
        string_variable: String,
        operator: FocusComparison,
        numeric_variable: String,
    },
    Xslt10VariableStringLength(String),
    Xslt10VariableNumericComparison {
        left: String,
        operator: FocusComparison,
        right: String,
    },
    Xslt10VariableNumericLiteralComparison {
        variable: String,
        operator: FocusComparison,
        value_bits: u64,
    },
    Xslt10VariableLessThanNodeCount {
        numeric_variable: String,
        nodes_variable: String,
    },
    Xslt10SourcePathStringComparison {
        left: LocationPath,
        right: Box<LocationPath>,
        equal: bool,
    },
    Xslt10ChildAttributeVariableEquals {
        child: ExpandedName,
        attribute: ExpandedName,
        variable: String,
    },
    ChildAttributeVariableStringEquals {
        child: ExpandedName,
        attribute: ExpandedName,
        variable: String,
    },
    Xslt10ContextNodeSetEqualsVariable {
        variable: String,
        location: SourceLocation,
    },
    Xslt10AncestorFilter(Box<Xslt10AncestorFilter>),
    Xslt10KeyLookupEffectiveBooleanValue(Box<Xslt10KeyLookup>),
    Xslt10DescendantOrFollowingSameNameAsCurrent,
    Xslt10PriorDescendantSameNameAsCurrent(String),
    Xslt10PriorDescendantSameNameAsVariable {
        position_variable: String,
        name_variable: String,
    },
    Xslt10PriorChildOfVariableNamedElementsSameNameAsCurrent {
        parent_name_variable: String,
        position_variable: String,
    },
    Xslt10ContextTranslateStartsWith(Xslt10ContextTranslateStartsWith),
    ConditionalInteger(Box<ConditionalIntegerExpression>),
    NodeExists(LocationPath),
    NodeStringEquals {
        path: LocationPath,
        value: String,
    },
    NodeNumericLessThan {
        path: LocationPath,
        value_bits: u64,
    },
    CountPathEquals {
        path: LocationPath,
        expected: usize,
    },
    UnqualifiedNodeNameEquals {
        path: LocationPath,
        local: String,
        comparison: StringComparison,
    },
    ContextNodeNameEquals {
        lexical: String,
        comparison: StringComparison,
    },
    ContextStringEquals(String),
    ContextStringContains {
        value: String,
        location: SourceLocation,
    },
    Xslt10ConcatContains {
        haystack: Box<Xslt10ConcatExpression>,
        needle: Box<Xslt10ConcatExpression>,
    },
    Xslt10ContextNumberIsNaN,
    ContextStringLengthEquals(usize),
    ContextPositionNotEqualSize(SourceLocation),
    ContextFocusEquals {
        left: FocusEqualityOperand,
        right: FocusEqualityOperand,
        location: SourceLocation,
    },
    ContextFocusCompares {
        left: FocusEqualityOperand,
        operator: FocusComparison,
        right: FocusEqualityOperand,
        location: SourceLocation,
    },
    ContextPositionModuloEquals {
        divisor: usize,
        remainder: usize,
        location: SourceLocation,
    },
    Xslt10ContextPositionModuloVariable {
        divisor: String,
        location: SourceLocation,
    },
    ContextLanguageMatches(String),
    Or {
        left: Box<BooleanExpression>,
        right: Box<BooleanExpression>,
    },
    And {
        left: Box<BooleanExpression>,
        right: Box<BooleanExpression>,
    },
    Not(Box<BooleanExpression>),
    NodeIdentityEqual {
        left: LocationPath,
        right: LocationPath,
    },
    Xslt10FirstNodeIdentityEqual {
        left: LocationPath,
        right: LocationPath,
    },
    RootIdentityEqualsVariable {
        path: LocationPath,
        variable: String,
    },
    TemporaryRootIdentityEqual {
        variable: String,
        descendant_local: String,
    },
    DocumentRootIdentityEqual {
        left: DocumentRootReference,
        right: DocumentRootReference,
    },
    Constant(bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DocumentRootReference {
    pub(crate) base: String,
    pub(crate) reference: String,
    pub(crate) descendant_name: Option<ExpandedName>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DocumentBaseReference {
    SourcePath(LocationPath),
    LiteralDocument(DocumentRootReference),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NestedDocumentReferences {
    Literal {
        reference: DocumentRootReference,
        path: Option<LocationPath>,
    },
    Source {
        references: LocationPath,
        path: Option<LocationPath>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ChooseBranch {
    #[cfg(test)]
    pub(crate) condition_reference: SourceLocation,
    pub(crate) test: BooleanExpression,
    pub(crate) body: Vec<Instruction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TemplateArgument {
    pub(crate) name: String,
    pub(crate) value: TemplateArgumentValue,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10ContentArgument {
    pub(crate) bindings: Vec<Xslt10ContentTextBinding>,
    pub(crate) value: Box<ValueExpression>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Xslt10ContentTextBinding {
    pub(crate) name: String,
    pub(crate) value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TemplateArgumentValue {
    EmptySequence,
    ConstructedString(Vec<ConstructedNode>),
    Text(String),
    Integer(i64),
    Boolean(bool),
    ContextPosition,
    ContextSize,
    ContextNodeName,
    ContextNodeStringLength(SourceLocation),
    CurrentSourceNode,
    Variable(String),
    Xslt10VariableString(String),
    Xslt10Concat(Box<Xslt10ConcatExpression>),
    SourceVariablePath {
        variable: String,
        path: LocationPath,
    },
    BinaryNumeric(Box<BinaryNumericExpression>),
    SourcePath(LocationPath),
    NamespaceCount(crate::xpath::path_experiment::qualified_nodes::QualifiedLocationPath),
    Xslt10CountPathUnion(Vec<LocationPath>),
    Xslt10SumPath(LocationPath),
    Xslt10Content(Box<Xslt10ContentArgument>),
    ForEachPathStringContent(LocationPath),
    Xslt10ConstructedContent(Vec<ConstructedNode>),
    Xslt10SequenceConstructor(Box<[Instruction]>),
    SourcePathStringComparison {
        left: LocationPath,
        right: Box<LocationPath>,
        equal: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LiteralAttribute {
    pub(crate) name: ExpandedName,
    pub(crate) value: LiteralAttributeValue,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ComputedAttribute {
    pub(crate) name: ExpandedName,
    pub(crate) dynamic_name: Option<DynamicAttributeName>,
    pub(crate) value: LiteralAttributeValue,
    pub(crate) recover_duplicate: bool,
    pub(crate) location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DynamicAttributeName {
    Path {
        path: LocationPath,
        namespace_override: Option<DynamicNamespaceValue>,
        static_namespaces: Arc<[NamespaceBinding]>,
    },
    SourceVariablePath {
        variable: String,
        path: LocationPath,
        namespace_override: Option<DynamicNamespaceValue>,
        static_namespaces: Arc<[NamespaceBinding]>,
    },
    ContextName {
        namespace_override: Option<DynamicNamespaceValue>,
        static_namespaces: Arc<[NamespaceBinding]>,
    },
    Literal {
        value: String,
        namespace_override: Option<DynamicNamespaceValue>,
        static_namespaces: Arc<[NamespaceBinding]>,
    },
    VariableAvt {
        parts: Vec<DynamicAttributeNamePart>,
        namespace_override: Option<DynamicNamespaceValue>,
        static_namespaces: Arc<[NamespaceBinding]>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DynamicAttributeNamePart {
    Text(String),
    Variable(String),
    Position,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LiteralAttributeValue {
    Text(String),
    Number(Box<Instruction>),
    Variable(String),
    GlobalVariable(String),
    CountSourceNodeVariable(String),
    CountSourcePath(LocationPath),
    CountSourcePathUnion(Vec<LocationPath>),
    Xslt10LocalSourcePathCount(LocationPath),
    ContextNormalizedStringLength,
    Xslt10ForEachPathStringValue(LocationPath),
    Xslt10CopyOfPathAttributeValue(LocationPath),
    Xslt10SequenceConstructor(Box<[Instruction]>),
    Xslt10Concat(Box<Xslt10ConcatExpression>),
    Xslt10MultiPathAvt(Xslt10AvtExpression),
    Xslt10PathStringLiteralComparison {
        path: LocationPath,
        value: String,
        equal: bool,
    },
    Xslt10TextAndPath {
        prefix: String,
        path: LocationPath,
        suffix: String,
    },
    Xslt10TextAndNormalizedPath {
        prefix: String,
        path: LocationPath,
        suffix: String,
    },
    Xslt10TextAndGeneratedKeyIdentity {
        prefix: String,
        lookup: Box<Xslt10KeyLookup>,
        suffix: String,
    },
    TextAndContextIdentity {
        prefix: String,
        suffix: String,
    },
    Xslt10TextAndAttributeIntegerOffset {
        prefix: String,
        name: ExpandedName,
        offset: i64,
        suffix: String,
    },
    Xslt10TextAndSourceAttributeConcat {
        prefix: String,
        left: ExpandedName,
        right: ExpandedName,
        suffix: String,
    },
    Xslt10TextAndSourceAttributeStartsWith {
        prefix: String,
        value: ExpandedName,
        prefix_attribute: ExpandedName,
        suffix: String,
    },
    Xslt10TextAndLiteralVariableConcat {
        prefix: String,
        literal: String,
        variable: String,
        suffix: String,
    },
    Xslt10VariableAndPath {
        variable: String,
        separator: String,
        path: LocationPath,
    },
    SourceAttribute(ExpandedName),
    ContextPosition,
    ContextSize,
    ContextLocalName,
    ContextLexicalName,
    Xslt10ContextNamespaceCount(
        crate::xpath::path_experiment::qualified_nodes::QualifiedLocationPath,
    ),
    ContextStringValue,
    ContextIntegerIncrement(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NamedSiblingBoundary {
    Exact(usize),
    NotExact(usize),
    Before(usize),
    BeforeLast,
    Last,
}
