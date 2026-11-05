use std::{mem::size_of, sync::Arc};

use super::{
    ApplySelection, AtomicValue, AttributeSetDeclaration, BooleanExpression, CastExpression,
    CastableExpression, CharacterMapDefinition, ChildPresenceTest, ChooseBranch, ComputedAttribute,
    ConditionalIntegerBranch, ConditionalIntegerCondition, ConditionalIntegerExpression,
    ConditionalPathBranch, ConditionalPathExpression, ConstructedAttribute, ConstructedElement,
    ConstructedNode, DecimalFormatDefinition, DecimalSumForExpression, DeepEqualBooleanExpression,
    DocumentBaseReference, ExpandedName, FocusSumForExpression, ForDistinctValuesExpression,
    FormatNumberExpression, GlobalBinding, GlobalBindingDefault, Instruction, IntegerForExpression,
    KeyDefinition, KeyUseExpression, LiteralAttribute, LiteralAttributeValue, LocationPath,
    MatchNodeTest, MatchPattern, MatchSequencePredicate, MatchStringPredicate, MatchedTemplate,
    NamedTemplate, NamespaceBinding, OutputSettings, SequenceItemExpression, SortKey, SortSelect,
    SourceLocation, SourceWhitespacePolicy, StylesheetProgram, Template, TemplateArgument,
    TemplateArgumentValue, TemplateParameter, TemplateParameterDefault, ValueExpression,
    VariableFilteredElementPath, Xslt10ApplyUnionPart, Xslt10AvtPart, Xslt10ConcatExpression,
    Xslt10ConcatPart, Xslt10IdArgument, Xslt10IdLookup, Xslt10KeyLookup, Xslt10KeyName,
    Xslt10KeyValue, Xslt10MuenchianSelection, Xslt10TemporaryTextPart,
};

fn generated_identity_selection_owned(
    selection: &super::Xslt10GeneratedIdentitySelection,
) -> usize {
    match selection {
        super::Xslt10GeneratedIdentitySelection::SourcePaths(paths) => {
            vec_owned(paths, LocationPath::known_owned_capacity_bytes)
        }
        super::Xslt10GeneratedIdentitySelection::Qualified(path) => {
            size_of_val(path.as_ref()) + path.known_owned_capacity_bytes()
        }
    }
}

fn generated_source_identity_owned(value: &super::GeneratedSourceIdentity) -> usize {
    use super::GeneratedSourceSelection as Selection;
    size_of_val(value)
        + location_owned(&value.location)
        + match &value.selection {
            Selection::Path(path) => path.known_owned_capacity_bytes(),
            Selection::Variable(name) => name.capacity(),
            Selection::LiteralDocument { reference, path } => {
                document_root_reference_owned(reference) + path.known_owned_capacity_bytes()
            }
            Selection::ReferencedDocuments { references, path } => {
                path_pair_owned(references, path)
            }
        }
}

impl StylesheetProgram {
    pub(crate) fn known_owned_capacity_bytes(&self) -> usize {
        self.declared_version.capacity()
            + option_string_owned(self.default_initial_mode.as_ref())
            + source_whitespace_owned(&self.source_whitespace)
            + vec_owned(&self.typed_mode_requirements, |item| {
                item.name.capacity() + location_owned(&item.location)
            })
            + vec_owned(&self.private_initial_modes, |item| {
                item.name.capacity() + location_owned(&item.location)
            })
            + vec_owned(&self.mode_policies, |item| {
                option_string_owned(item.name.as_ref()) + location_owned(&item.location)
            })
            + output_owned(&self.output)
            + vec_owned(&self.output_specified_properties, String::capacity)
            + vec_owned(&self.output_same_precedence_properties, String::capacity)
            + vec_owned(&self.character_maps, character_map_owned)
            + vec_owned(&self.decimal_formats, decimal_format_owned)
            + vec_owned(&self.output_character_map_names, name_owned)
            + vec_owned(
                &self.attribute_set_declarations,
                attribute_set_declaration_owned,
            )
            + vec_owned(&self.key_definitions, key_definition_owned)
            + self
                .output_character_map_location
                .as_ref()
                .map_or(0, location_owned)
            + self.root_template.as_ref().map_or(0, template_owned)
            + vec_owned(&self.root_template_modes, String::capacity)
            + vec_owned(&self.matched_templates, matched_template_owned)
            + vec_owned(&self.named_templates, named_template_owned)
            + vec_owned(&self.global_bindings, global_binding_owned)
    }
}

fn source_whitespace_owned(value: &SourceWhitespacePolicy) -> usize {
    match value {
        SourceWhitespacePolicy::Preserve
        | SourceWhitespacePolicy::PreserveAllDeclared
        | SourceWhitespacePolicy::StripAllElementWhitespace => 0,
        SourceWhitespacePolicy::PreserveExpandedNames(names)
        | SourceWhitespacePolicy::StripExpandedNames(names) => vec_owned(names, name_owned),
        SourceWhitespacePolicy::Mixed {
            stripped_names,
            preserved_names,
            stripped_namespaces,
            preserved_namespaces,
            ..
        } => {
            vec_owned(stripped_names, name_owned)
                + vec_owned(preserved_names, name_owned)
                + vec_owned(stripped_namespaces, String::capacity)
                + vec_owned(preserved_namespaces, String::capacity)
        }
    }
}

fn attribute_set_declaration_owned(value: &AttributeSetDeclaration) -> usize {
    name_owned(&value.name)
        + vec_owned(&value.referenced_names, name_owned)
        + vec_owned(&value.dependency_names, name_owned)
        + vec_owned(&value.attributes, computed_attribute_owned)
        + location_owned(&value.location)
}

fn decimal_format_owned(value: &DecimalFormatDefinition) -> usize {
    value.name.as_ref().map_or(0, name_owned)
        + value.format.infinity.capacity()
        + value.format.nan.capacity()
        + location_owned(&value.location)
}

fn key_definition_owned(value: &KeyDefinition) -> usize {
    name_owned(&value.name)
        + match_pattern_owned(&value.match_pattern)
        + match &value.use_expression {
            KeyUseExpression::LocationPath(path) | KeyUseExpression::NumberPath(path) => {
                path.known_owned_capacity_bytes()
            }
            KeyUseExpression::PathUnion(alternatives) => {
                vec_owned(alternatives, LocationPath::known_owned_capacity_bytes)
            }
            KeyUseExpression::LiteralString(value) => value.capacity(),
            KeyUseExpression::Xslt10Concat(expression) => {
                size_of_val(expression.as_ref()) + xslt10_concat_owned(expression)
            }
        }
        + location_owned(&value.location)
}

fn character_map_owned(value: &CharacterMapDefinition) -> usize {
    name_owned(&value.name)
        + vec_owned(&value.referenced_map_names, name_owned)
        + vec_owned(&value.entries, |(_, replacement)| replacement.capacity())
        + location_owned(&value.location)
}

fn vec_owned<T>(values: &Vec<T>, nested: impl Fn(&T) -> usize) -> usize {
    values.capacity() * size_of::<T>() + values.iter().map(nested).sum::<usize>()
}

fn option_string_owned(value: Option<&String>) -> usize {
    value.map_or(0, String::capacity)
}

fn location_owned(value: &SourceLocation) -> usize {
    value.resource.capacity()
}

fn name_owned(value: &ExpandedName) -> usize {
    value.local.capacity() + option_string_owned(value.namespace.as_ref())
}

fn namespace_owned(value: &NamespaceBinding) -> usize {
    option_string_owned(value.prefix.as_ref()) + value.namespace.capacity()
}

fn output_owned(value: &OutputSettings) -> usize {
    [
        &value.method,
        &value.version,
        &value.html_version,
        &value.encoding,
        &value.media_type,
        &value.doctype_system,
        &value.doctype_public,
        &value.normalization_form,
        &value.standalone,
    ]
    .into_iter()
    .map(|value| option_string_owned(value.as_ref()))
    .sum::<usize>()
        + vec_owned(&value.cdata_section_elements, name_owned)
        + vec_owned(&value.character_map, |(_, replacement)| {
            replacement.capacity()
        })
}

fn template_owned(value: &Template) -> usize {
    vec_owned(&value.parameters, template_parameter_owned)
        + vec_owned(&value.body, instruction_owned)
        + location_owned(&value.location)
}

fn template_parameter_owned(value: &TemplateParameter) -> usize {
    value.name.capacity()
        + match &value.default {
            TemplateParameterDefault::Text(text) | TemplateParameterDefault::Variable(text) => {
                text.capacity()
            }
            TemplateParameterDefault::Integer(_) | TemplateParameterDefault::ContextLocalName => 0,
            TemplateParameterDefault::SourcePath(path) => path.known_owned_capacity_bytes(),
            TemplateParameterDefault::SourceVariablePath { variable, path } => {
                variable.capacity() + path.known_owned_capacity_bytes()
            }
            TemplateParameterDefault::Xslt10BinaryNumeric(expression) => {
                expression.known_owned_capacity_bytes()
            }
            TemplateParameterDefault::Xslt10SequenceConstructor(instructions) => {
                size_of_val(instructions.as_ref())
                    + instructions.iter().map(instruction_owned).sum::<usize>()
            }
            TemplateParameterDefault::Xslt10TextChoice {
                branches,
                otherwise,
            } => {
                vec_owned(branches, |branch| {
                    boolean_expression_owned(&branch.test) + branch.value.capacity()
                }) + otherwise.capacity()
            }
        }
}

fn matched_template_owned(value: &MatchedTemplate) -> usize {
    match_pattern_owned(&value.pattern)
        + vec_owned(&value.modes, String::capacity)
        + template_owned(&value.template)
}

fn named_template_owned(value: &NamedTemplate) -> usize {
    value.name.capacity()
        + vec_owned(&value.parameters, String::capacity)
        + template_owned(&value.template)
}

fn global_binding_owned(value: &GlobalBinding) -> usize {
    value.name.capacity()
        + match &value.default {
            GlobalBindingDefault::SharedConstructor { body, location } => {
                size_of_val(body.as_ref())
                    + body.iter().map(instruction_owned).sum::<usize>()
                    + location_owned(location)
            }
            GlobalBindingDefault::Text(text) | GlobalBindingDefault::Variable(text) => {
                text.capacity()
            }
            GlobalBindingDefault::SourceVariablePath { variable, path } => {
                variable.capacity() + path.known_owned_capacity_bytes()
            }
            GlobalBindingDefault::Xslt10Concat(expression) => xslt10_concat_owned(expression),
            GlobalBindingDefault::Atomic(value) => value.known_owned_capacity_bytes(),
            GlobalBindingDefault::EmptySequence | GlobalBindingDefault::Integer(_) => 0,
            GlobalBindingDefault::DoubleDivision {
                numerator,
                denominator,
            } => numerator.known_owned_capacity_bytes() + denominator.known_owned_capacity_bytes(),
            GlobalBindingDefault::CountLocationPath(path)
            | GlobalBindingDefault::LocationPath(path)
            | GlobalBindingDefault::Xslt10NumberLocationPath(path)
            | GlobalBindingDefault::SourceNodeIdentity(path)
            | GlobalBindingDefault::Xslt10TemporarySourceCopy(path)
            | GlobalBindingDefault::Xslt10ForEachText(path) => path.known_owned_capacity_bytes(),
            GlobalBindingDefault::Xslt10LiteralDocument(reference) => {
                document_root_reference_owned(reference)
            }
            GlobalBindingDefault::Xslt10LiteralDocumentPath { reference, path } => {
                document_root_reference_owned(reference) + path.known_owned_capacity_bytes()
            }
            GlobalBindingDefault::TemporaryTree(nodes) => vec_owned(nodes, constructed_node_owned),
            GlobalBindingDefault::TemporaryText(value)
            | GlobalBindingDefault::TemporaryComment(value) => value.capacity(),
            GlobalBindingDefault::Xslt10TemporarySourceString(path) => {
                path.known_owned_capacity_bytes()
            }
            GlobalBindingDefault::Xslt10TemporaryTextParts(parts) => {
                vec_owned(parts, |part| match part {
                    Xslt10TemporaryTextPart::Text(value)
                    | Xslt10TemporaryTextPart::Message(value)
                    | Xslt10TemporaryTextPart::Variable(value) => value.capacity(),
                    Xslt10TemporaryTextPart::SourcePath(path) => path.known_owned_capacity_bytes(),
                })
            }
            GlobalBindingDefault::Xslt10ConditionalText {
                variable,
                expected,
                when_true,
                when_false,
            } => {
                variable.capacity()
                    + expected.capacity()
                    + when_true.capacity()
                    + when_false.capacity()
            }
            GlobalBindingDefault::TemporaryAttribute { name, value } => {
                name_owned(name) + value.capacity()
            }
            GlobalBindingDefault::TemporaryProcessingInstruction { target, value } => {
                target.capacity() + value.capacity()
            }
        }
}

fn constructed_element_owned(value: &ConstructedElement) -> usize {
    name_owned(&value.name)
        + vec_owned(&value.namespaces, namespace_owned)
        + vec_owned(&value.attributes, constructed_attribute_owned)
        + vec_owned(&value.children, constructed_node_owned)
}

fn constructed_attribute_owned(value: &ConstructedAttribute) -> usize {
    name_owned(&value.name) + value.value.capacity()
}

fn constructed_node_owned(value: &ConstructedNode) -> usize {
    match value {
        ConstructedNode::Element(element) => constructed_element_owned(element),
        ConstructedNode::Text(text) | ConstructedNode::Comment(text) => text.capacity(),
        ConstructedNode::Xslt10SourcePathString(path) => path.known_owned_capacity_bytes(),
        ConstructedNode::Xslt10ForEachText { select, value } => {
            select.known_owned_capacity_bytes() + value.capacity()
        }
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "the exhaustive private match-plan retention accounting remains one ownership point"
)]
fn match_pattern_owned(value: &MatchPattern) -> usize {
    match value {
        MatchPattern::AtomicIntegerGreaterOrEqual(_)
        | MatchPattern::Document
        | MatchPattern::DescendantAnyElement
        | MatchPattern::ElementWithSameNamedChild
        | MatchPattern::ElementWithSameNamedParent
        | MatchPattern::ElementWithSameNamedParentAtPosition(_)
        | MatchPattern::Comment
        | MatchPattern::Text
        | MatchPattern::ProcessingInstruction
        | MatchPattern::AnyNode
        | MatchPattern::AnyElement
        | MatchPattern::AnyAttribute
        | MatchPattern::AnyElementNumberEquals(_) => 0,
        MatchPattern::DocumentElement(name) | MatchPattern::DocumentChildElement(name) => {
            name.as_ref().map_or(0, name_owned)
        }
        MatchPattern::Element(name) | MatchPattern::Attribute(name) => name_owned(name),
        MatchPattern::ProcessingInstructionNamed(target) => target.capacity(),
        MatchPattern::ElementLocal(value)
        | MatchPattern::ElementNamespace(value)
        | MatchPattern::AttributeNamespace(value)
        | MatchPattern::AttributeNameEquals(value) => value.capacity(),
        MatchPattern::ElementWithAttribute { element, attribute } => {
            name_owned(element) + name_owned(attribute)
        }
        MatchPattern::AnyElementWithAttribute(attribute) => name_owned(attribute),
        MatchPattern::AnyElementWithAttributeValue { attribute, value } => {
            name_owned(attribute) + value.capacity()
        }
        MatchPattern::AnyElementWithAttributeNumberEquals { attribute, .. } => {
            name_owned(attribute)
        }
        MatchPattern::AnyElementBooleanPredicate(predicate) => {
            match_boolean_predicate_owned(predicate)
        }
        MatchPattern::ElementBooleanPredicate { element, predicate } => {
            name_owned(element) + match_boolean_predicate_owned(predicate)
        }
        MatchPattern::ElementNodeSetStringEquals {
            element,
            children,
            attributes,
            value,
        } => {
            name_owned(element)
                + vec_owned(children, name_owned)
                + vec_owned(attributes, name_owned)
                + value.capacity()
        }
        MatchPattern::NodeStringPredicate {
            node_test,
            predicate,
        } => {
            match_string_predicate_owned(predicate)
                + match node_test {
                    MatchNodeTest::Element(name) => name_owned(name),
                    MatchNodeTest::ProcessingInstruction(target) => {
                        target.as_ref().map_or(0, String::capacity)
                    }
                    MatchNodeTest::Text | MatchNodeTest::Comment => 0,
                }
        }
        MatchPattern::ElementWithAttributeValue {
            element,
            attribute,
            value,
        }
        | MatchPattern::ElementAtNamedSiblingWithAttributeValue {
            element,
            attribute,
            value,
            ..
        } => name_owned(element) + name_owned(attribute) + value.capacity(),
        MatchPattern::ElementWithTwoAttributeValues {
            element,
            first_attribute,
            first_value,
            second_attribute,
            second_value,
        } => {
            name_owned(element)
                + name_owned(first_attribute)
                + first_value.capacity()
                + name_owned(second_attribute)
                + second_value.capacity()
        }
        MatchPattern::ElementWithChild { element, child } => {
            name_owned(element)
                + match child {
                    ChildPresenceTest::Element(name) => name_owned(name),
                    ChildPresenceTest::Text => 0,
                }
        }
        MatchPattern::AnyElementWithAttributeVariable {
            attribute,
            variable,
        } => name_owned(attribute) + variable.capacity(),
        MatchPattern::VariableFilteredElementPath(path) => variable_filtered_path_owned(path),
        MatchPattern::ElementAtNamedSiblingBoundary { element, .. } => name_owned(element),
        MatchPattern::ElementWithSequentialPredicates {
            element,
            predicates,
        } => {
            name_owned(element) + match_sequence_predicates_owned(predicates, predicates.capacity())
        }
        MatchPattern::DescendantElementPathAtPosition {
            ancestor,
            positioned,
            leaf,
            ..
        } => name_owned(ancestor) + name_owned(positioned) + name_owned(leaf),
        MatchPattern::DescendantElementAtNamedSiblingBoundary {
            ancestor, element, ..
        } => name_owned(ancestor) + name_owned(element),
        MatchPattern::Xslt10IdLookup(lookup) => {
            size_of_val(lookup.as_ref()) + xslt10_id_lookup_owned(lookup)
        }
        MatchPattern::Xslt10KeyLookup(lookup) => {
            size_of_val(lookup.as_ref()) + xslt10_key_lookup_owned(lookup)
        }
        MatchPattern::QualifiedElementPathAlternatives(paths) => {
            vec_owned(paths, |path| vec_owned(path, name_owned))
        }
        MatchPattern::UnionAlternatives(patterns) => vec_owned(patterns, match_pattern_owned),
        MatchPattern::Path(path) => path.known_owned_capacity_bytes(),
    }
}

fn match_boolean_predicate_owned(
    value: &crate::xslt::golden_semantics_experiment::MatchBooleanPredicate,
) -> usize {
    use crate::xslt::golden_semantics_experiment::MatchBooleanPredicate;
    match value {
        MatchBooleanPredicate::ContextNumberEquals(_) | MatchBooleanPredicate::Position { .. } => 0,
        MatchBooleanPredicate::AttributeEquals { attribute, value } => {
            name_owned(attribute) + value.capacity()
        }
        MatchBooleanPredicate::AttributeNumber { attribute, .. } => name_owned(attribute),
        MatchBooleanPredicate::And(left, right) | MatchBooleanPredicate::Or(left, right) => {
            size_of_val(left.as_ref())
                + match_boolean_predicate_owned(left)
                + size_of_val(right.as_ref())
                + match_boolean_predicate_owned(right)
        }
        MatchBooleanPredicate::Not(inner) => {
            size_of_val(inner.as_ref()) + match_boolean_predicate_owned(inner)
        }
    }
}

fn match_sequence_predicates_owned(
    values: &[MatchSequencePredicate],
    reserved_slots: usize,
) -> usize {
    reserved_slots * size_of::<MatchSequencePredicate>()
        + values
            .iter()
            .map(|predicate| match predicate {
                MatchSequencePredicate::AttributeModulo { attribute, .. }
                | MatchSequencePredicate::AttributeNumber { attribute, .. } => {
                    name_owned(attribute)
                }
                _ => 0,
            })
            .sum::<usize>()
}

fn match_string_predicate_owned(value: &MatchStringPredicate) -> usize {
    match value {
        MatchStringPredicate::Equals(value)
        | MatchStringPredicate::NotEquals(value)
        | MatchStringPredicate::Contains(value) => value.capacity(),
        MatchStringPredicate::EqualsEither(left, right) => left.capacity() + right.capacity(),
    }
}

fn variable_filtered_path_owned(value: &VariableFilteredElementPath) -> usize {
    vec_owned(&value.parent_steps, name_owned)
        + name_owned(&value.attribute)
        + value.variable.capacity()
}

fn literal_document_variable_filter_owned(
    reference: &crate::xslt::golden_semantics_experiment::DocumentRootReference,
    path: &LocationPath,
    attribute: &crate::xml::quick_xml_experiment::ExpandedName,
    variable_capacity: usize,
) -> usize {
    document_root_reference_owned(reference)
        + path.known_owned_capacity_bytes()
        + name_owned(attribute)
        + variable_capacity
}

#[allow(
    clippy::too_many_lines,
    reason = "the exhaustive private apply-selection retention accounting remains one semantic ownership point"
)]
fn apply_selection_owned(value: &ApplySelection) -> usize {
    match value {
        ApplySelection::LocationPath(path) => path.known_owned_capacity_bytes(),
        ApplySelection::QualifiedPath(path) => path.known_owned_capacity_bytes(),
        ApplySelection::LiteralDocumentRoot(reference) => document_root_reference_owned(reference),
        ApplySelection::LiteralDocumentChildren { reference, name } => {
            document_root_reference_owned(reference) + name.as_ref().map_or(0, name_owned)
        }
        ApplySelection::LiteralDocumentDescendants { reference, name } => {
            document_root_reference_owned(reference) + name_owned(name)
        }
        ApplySelection::LiteralDocumentPath { reference, path } => {
            document_root_reference_owned(reference) + path.known_owned_capacity_bytes()
        }
        ApplySelection::Xslt10LiteralDocumentVariableFilteredPath {
            reference,
            path,
            attribute,
            variable,
        } => {
            literal_document_variable_filter_owned(reference, path, attribute, variable.capacity())
        }
        ApplySelection::Xslt10SourceDocumentsDescendants { references, name } => {
            references.known_owned_capacity_bytes() + name_owned(name)
        }
        ApplySelection::Xslt10SourceDocumentsChildren { references, base } => references
            .known_owned_capacity_bytes()
            .checked_add(base.known_owned_capacity_bytes())
            .expect("live source-document child selection capacity is representable"),
        ApplySelection::Xslt10SourceDocumentsPath { references, path } => references
            .known_owned_capacity_bytes()
            .checked_add(path.known_owned_capacity_bytes())
            .expect("live source-document path selection capacity is representable"),
        ApplySelection::Xslt10IdLookup(lookup) => xslt10_id_lookup_owned(lookup),
        ApplySelection::Xslt10KeyLookup(lookup) => xslt10_key_lookup_owned(lookup),
        ApplySelection::Xslt10MuenchianKeyGroup { selection, first } => {
            (match selection {
                Xslt10MuenchianSelection::LocationPath(path) => path.known_owned_capacity_bytes(),
                Xslt10MuenchianSelection::KeyLookup(lookup) => {
                    size_of_val(lookup.as_ref()) + xslt10_key_lookup_owned(lookup)
                }
            }) + size_of_val(first.as_ref())
                + xslt10_key_lookup_owned(first)
        }
        ApplySelection::Xslt10KeyUnion(lookups) => vec_owned(lookups, xslt10_key_lookup_owned),
        ApplySelection::Xslt10MixedUnion(alternatives) => {
            vec_owned(alternatives, |alternative| match alternative {
                Xslt10ApplyUnionPart::Path(path) => path.known_owned_capacity_bytes(),
                Xslt10ApplyUnionPart::Id(lookup) => xslt10_id_lookup_owned(lookup),
                Xslt10ApplyUnionPart::Key(lookup) => xslt10_key_lookup_owned(lookup),
                Xslt10ApplyUnionPart::Variable(name) => name.capacity(),
                Xslt10ApplyUnionPart::LiteralDocumentPath { reference, path } => {
                    document_root_reference_owned(reference) + path.known_owned_capacity_bytes()
                }
            })
        }
        ApplySelection::PathUnion(alternatives)
        | ApplySelection::Xslt10PathUnionPosition { alternatives, .. } => vec_owned(
            alternatives,
            crate::xpath::path_experiment::LocationPath::known_owned_capacity_bytes,
        ),
        ApplySelection::VariablePathUnion {
            variable,
            alternatives,
        } => {
            variable.capacity()
                + vec_owned(
                    alternatives,
                    crate::xpath::path_experiment::LocationPath::known_owned_capacity_bytes,
                )
        }
        ApplySelection::SourceVariablePath { variable, path } => {
            variable.capacity() + path.known_owned_capacity_bytes()
        }
        ApplySelection::Xslt10VariableNodeSetComparisonPath {
            selection,
            variable,
            comparison,
        } => {
            selection.known_owned_capacity_bytes()
                + variable.capacity()
                + comparison.known_owned_capacity_bytes()
        }
        ApplySelection::ChildElement(name)
        | ApplySelection::DescendantElement(name)
        | ApplySelection::Attribute(name) => name_owned(name),
        ApplySelection::AtomicIntegerRange { .. }
        | ApplySelection::ChildNodes(_)
        | ApplySelection::Xslt10ChildrenOfSameNameElementsAsCurrent => 0,
        ApplySelection::Xslt10ChildrenOfSameNameElementsAsVariable(variable)
        | ApplySelection::Xslt10VariableNodePosition { variable, .. } => variable.capacity(),
        ApplySelection::GlobalTemporaryChildren(name) | ApplySelection::VariableSequence(name) => {
            name.capacity()
        }
        ApplySelection::Xslt10VariablePosition {
            variable,
            position_variable,
        } => variable.capacity() + position_variable.capacity(),
        ApplySelection::Xslt10VariableUnionPosition { variables, .. } => {
            vec_owned(variables, String::capacity)
        }
        ApplySelection::TemporaryPath { variable, steps } => {
            variable.capacity() + vec_owned(steps, name_owned)
        }
        ApplySelection::VariableFilteredElementPath(path) => variable_filtered_path_owned(path),
    }
}

fn xslt10_key_lookup_owned(lookup: &Xslt10KeyLookup) -> usize {
    (match &lookup.name {
        Xslt10KeyName::Static(name) => name_owned(name),
        Xslt10KeyName::Variable {
            name,
            static_namespaces,
        } => name.capacity() + arc_slice_owned(static_namespaces, namespace_owned),
        Xslt10KeyName::Concat {
            expression,
            static_namespaces,
        } => xslt10_concat_owned(expression) + arc_slice_owned(static_namespaces, namespace_owned),
    }) + match &lookup.value {
        Xslt10KeyValue::Static(value) | Xslt10KeyValue::Variable(value) => value.capacity(),
        Xslt10KeyValue::ContextPath(path) => path.known_owned_capacity_bytes(),
        Xslt10KeyValue::Concat(expression) => {
            size_of_val(expression.as_ref()) + xslt10_concat_owned(expression)
        }
        Xslt10KeyValue::NestedLookup(lookup) => xslt10_key_lookup_owned(lookup),
    } + lookup
        .predicate
        .as_ref()
        .map_or(0, |predicate| match predicate {
            crate::xslt::golden_semantics_experiment::Xslt10KeyNodePredicate::Position(_)
            | crate::xslt::golden_semantics_experiment::Xslt10KeyNodePredicate::Last => 0,
            crate::xslt::golden_semantics_experiment::Xslt10KeyNodePredicate::AttributeEquals {
                name,
                value,
            } => name_owned(name) + value.capacity(),
        })
        + lookup
            .tail
            .as_ref()
            .map_or(0, LocationPath::known_owned_capacity_bytes)
        + location_owned(&lookup.location)
}

fn xslt10_id_lookup_owned(lookup: &Xslt10IdLookup) -> usize {
    (match &lookup.argument {
        Xslt10IdArgument::Literal(value) | Xslt10IdArgument::Variable(value) => value.capacity(),
        Xslt10IdArgument::Path(path) => path.known_owned_capacity_bytes(),
    }) + lookup
        .relative_path
        .as_ref()
        .map_or(0, LocationPath::known_owned_capacity_bytes)
}

#[expect(
    clippy::too_many_lines,
    reason = "the exhaustive instruction ownership dispatcher is one cohesive accounting boundary"
)]
fn instruction_owned(value: &Instruction) -> usize {
    match value {
        Instruction::LiteralElement { .. }
        | Instruction::ContextNameElement { .. }
        | Instruction::DynamicNameElement { .. } => element_instruction_owned(value),
        Instruction::Text {
            value, location, ..
        }
        | Instruction::CommentNode { value, location } => {
            value.capacity() + location_owned(location)
        }
        Instruction::Xslt10CommentNode { body, location } => {
            size_of_val(body.as_ref())
                + body.iter().map(instruction_owned).sum::<usize>()
                + location_owned(location)
        }
        Instruction::ProcessingInstructionNode {
            target,
            value,
            location,
        } => target.capacity() + value.capacity() + location_owned(location),
        Instruction::Xslt10ProcessingInstructionNode {
            target,
            body,
            location,
        } => {
            literal_attribute_value_owned(target)
                + size_of_val(body.as_ref())
                + body.iter().map(instruction_owned).sum::<usize>()
                + location_owned(location)
        }
        Instruction::Attribute {
            attribute,
            location,
            ..
        } => computed_attribute_owned(attribute) + location_owned(location),
        Instruction::ValueOf {
            select,
            separator,
            location,
            ..
        } => value_expression_owned(select) + separator.capacity() + location_owned(location),
        instruction @ Instruction::Number { .. } => number_instruction_owned(instruction),
        Instruction::Xslt10Message { body, location, .. } => {
            vec_owned(body, instruction_owned) + location_owned(location)
        }
        Instruction::Xslt10DeferredFailure {
            code,
            detail,
            location,
        } => {
            let _ = code;
            detail.capacity() + location_owned(location)
        }
        Instruction::Variable {
            name,
            select,
            location,
        } => local_atomic_variable_owned(name, select, location),
        instruction @ (Instruction::StaticAtomicVariable { .. }
        | Instruction::VariableAlias { .. }) => scalar_binding_owned(instruction),
        Instruction::ContextPositionVariable { name, location, .. }
        | Instruction::ContextNodeNameVariable { name, location }
        | Instruction::IntegerRangeVariable { name, location, .. } => {
            name.capacity() + location_owned(location)
        }
        instruction @ (Instruction::ContextCountPathVariable { .. }
        | Instruction::Xslt10BinaryNumericVariable { .. }) => {
            context_derived_variable_owned(instruction)
        }
        Instruction::Xslt10GeneratedUnionIdentityVariable {
            name,
            select,
            location,
        } => {
            name.capacity()
                + size_of_val(select.as_ref())
                + generated_identity_selection_owned(&select.selection)
                + select.variable.capacity()
                + location_owned(&select.location)
                + location_owned(location)
        }
        Instruction::Xslt10ConcatVariable {
            name,
            select,
            location,
        } => {
            name.capacity()
                + size_of_val(select.as_ref())
                + xslt10_concat_owned(select)
                + location_owned(location)
        }
        Instruction::Xslt10KeyVariable {
            name,
            select,
            location,
        } => name.capacity() + xslt10_key_lookup_owned(select) + location_owned(location),
        Instruction::Xslt10LiteralDocumentVariable {
            name,
            select,
            path,
            location,
        } => {
            name.capacity()
                + document_root_reference_owned(select)
                + path
                    .as_ref()
                    .map_or(0, LocationPath::known_owned_capacity_bytes)
                + location_owned(location)
        }
        instruction @ (Instruction::SourceNodeVariable { .. }
        | Instruction::Xslt10SourceNodesAttributeEqualsCurrentName { .. }
        | Instruction::SourceVariablePathVariable { .. }
        | Instruction::Xslt10ForEachTextTreeVariable { .. }) => path_binding_owned(instruction),
        instruction @ Instruction::SourceNodeUnionVariable { .. } => {
            source_node_union_owned(instruction)
        }
        instruction @ Instruction::TemporaryTreeVariable { .. } => {
            temporary_tree_variable_owned(instruction)
        }
        instruction @ Instruction::Xslt10TextTreeVariable { .. } => {
            xslt10_text_tree_variable_owned(instruction)
        }
        instruction @ Instruction::Xslt10ValueOfTreeVariable { .. } => {
            xslt10_value_of_tree_variable_owned(instruction)
        }
        Instruction::SequenceTreeVariable {
            name,
            body,
            location,
        } => name.capacity() + vec_owned(body, instruction_owned) + location_owned(location),
        Instruction::SequenceNodes { select, location } => sequence_nodes_owned(select, location),
        Instruction::SequenceItems { select, location } => {
            vec_owned(select, sequence_item_owned) + location_owned(location)
        }
        instruction @ Instruction::ApplyTemplates { .. } => {
            apply_templates_instruction_owned(instruction)
        }
        Instruction::ForEachVariable { .. }
        | Instruction::ForEachStaticIntegerRange { .. }
        | Instruction::ForEachNodes { .. } => for_each_owned(value),
        Instruction::NextMatch {
            arguments,
            location,
        }
        | Instruction::ApplyImports {
            arguments,
            location,
        } => vec_owned(arguments, template_argument_owned) + location_owned(location),
        instruction @ (Instruction::CopyOfCurrent { .. }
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
        | Instruction::CopyOfStaticAtomicText { .. }
        | Instruction::CopyOfVariable { .. }
        | Instruction::CopyOfAtomicValue { .. }) => copy_of_owned(instruction),
        Instruction::If {
            test,
            body,
            location,
        } => conditional_owned(test, body, location),
        Instruction::Choose {
            branches,
            otherwise,
            location,
        } => choose_owned(branches, otherwise, location),
        Instruction::CallTemplate {
            name,
            arguments,
            location,
        } => call_template_owned(name, arguments, location),
        Instruction::Copy {
            attributes,
            attribute_set_names,
            body,
            location,
            ..
        } => copy_owned(attributes, body, location) + vec_owned(attribute_set_names, name_owned),
    }
}

fn source_node_union_owned(value: &Instruction) -> usize {
    let Instruction::SourceNodeUnionVariable {
        name,
        sources,
        location,
    } = value
    else {
        unreachable!("source-node-union retention requires its binding instruction")
    };
    name.capacity() + vec_owned(sources, String::capacity) + location_owned(location)
}

fn element_instruction_owned(value: &Instruction) -> usize {
    match value {
        Instruction::LiteralElement { .. } => literal_element_instruction_owned(value),
        Instruction::ContextNameElement { .. } => context_name_element_owned(value),
        Instruction::DynamicNameElement { .. } => dynamic_name_element_owned(value),
        _ => unreachable!("element retention requires an element instruction"),
    }
}

fn dynamic_name_element_owned(value: &Instruction) -> usize {
    let Instruction::DynamicNameElement {
        xslt10_compatibility: _,
        name,
        namespace_override,
        static_namespaces,
        attribute_set_names,
        computed_attributes,
        body,
        location,
    } = value
    else {
        unreachable!("dynamic-name retention requires its element instruction")
    };
    dynamic_element_name_owned(name)
        + namespace_override
            .as_ref()
            .map_or(0, dynamic_element_namespace_owned)
        + arc_slice_owned(static_namespaces, namespace_owned)
        + vec_owned(attribute_set_names, name_owned)
        + vec_owned(computed_attributes, computed_attribute_owned)
        + vec_owned(body, instruction_owned)
        + location_owned(location)
}

fn dynamic_element_name_owned(
    name: &crate::xslt::golden_semantics_experiment::DynamicElementName,
) -> usize {
    use crate::xslt::golden_semantics_experiment::DynamicElementName;
    match name {
        DynamicElementName::Literal(value) => value.capacity(),
        DynamicElementName::Path(path) => path.known_owned_capacity_bytes(),
        DynamicElementName::SourceVariablePath { variable, path } => {
            variable.capacity() + path.known_owned_capacity_bytes()
        }
        DynamicElementName::FocusPosition { prefix, suffix } => {
            prefix.capacity() + suffix.capacity()
        }
        DynamicElementName::VariableAvt(parts) => vec_owned(parts, |part| match part {
            crate::xslt::golden_semantics_experiment::DynamicAttributeNamePart::Text(value)
            | crate::xslt::golden_semantics_experiment::DynamicAttributeNamePart::Variable(value) => {
                value.capacity()
            }
            crate::xslt::golden_semantics_experiment::DynamicAttributeNamePart::Position => 0,
        }),
    }
}

fn dynamic_element_namespace_owned(
    namespace: &crate::xslt::golden_semantics_experiment::DynamicNamespaceValue,
) -> usize {
    use crate::xslt::golden_semantics_experiment::DynamicNamespaceValue;
    match namespace {
        DynamicNamespaceValue::Static(value) => value.capacity(),
        DynamicNamespaceValue::Path(path) => {
            size_of_val(path.as_ref()) + path.known_owned_capacity_bytes()
        }
    }
}

fn context_name_element_owned(value: &Instruction) -> usize {
    let Instruction::ContextNameElement {
        xslt10_compatibility: _,
        namespace_override,
        static_namespaces,
        attribute_set_names,
        computed_attributes,
        body,
        location,
    } = value
    else {
        unreachable!("context-name retention requires a context-name element instruction")
    };
    namespace_override
        .as_ref()
        .map_or(0, dynamic_element_namespace_owned)
        + arc_slice_owned(static_namespaces, namespace_owned)
        + vec_owned(attribute_set_names, name_owned)
        + vec_owned(computed_attributes, computed_attribute_owned)
        + vec_owned(body, instruction_owned)
        + location_owned(location)
}

fn sequence_nodes_owned(select: &ForDistinctValuesExpression, location: &SourceLocation) -> usize {
    size_of::<ForDistinctValuesExpression>()
        + select.known_owned_capacity_bytes()
        + location_owned(location)
}

fn context_derived_variable_owned(value: &Instruction) -> usize {
    match value {
        Instruction::ContextCountPathVariable {
            name,
            select,
            location,
        } => name.capacity() + select.known_owned_capacity_bytes() + location_owned(location),
        Instruction::Xslt10BinaryNumericVariable {
            name,
            select,
            location,
        } => {
            name.capacity()
                + size_of::<crate::xpath::binary_numeric_experiment::BinaryNumericExpression>()
                + select.known_owned_capacity_bytes()
                + location_owned(location)
        }
        _ => unreachable!("context-derived accounting receives one context-derived binding"),
    }
}

fn path_binding_owned(instruction: &Instruction) -> usize {
    match instruction {
        Instruction::SourceNodeVariable {
            name,
            select,
            location,
        }
        | Instruction::Xslt10ForEachTextTreeVariable {
            name,
            select,
            location,
        } => name.capacity() + select.known_owned_capacity_bytes() + location_owned(location),
        Instruction::Xslt10SourceNodesAttributeEqualsCurrentName {
            name,
            select,
            attribute,
            location,
        } => {
            name.capacity()
                + select.known_owned_capacity_bytes()
                + attribute.capacity()
                + location_owned(location)
        }
        Instruction::SourceVariablePathVariable {
            name,
            source,
            select,
            location,
        } => name.capacity() + source.capacity() + match select {
            crate::xslt::golden_semantics_experiment::BoundVariablePath::Path(path) => {
                path.known_owned_capacity_bytes()
            }
            crate::xslt::golden_semantics_experiment::BoundVariablePath::FirstFilteredChildren(
                steps,
            ) => {
                steps.capacity()
                    * size_of::<crate::xslt::golden_semantics_experiment::BoundVariableChild>()
                    + steps
                        .iter()
                        .map(|step| {
                            step.path.known_owned_capacity_bytes()
                                + step.filter.as_ref().map_or(0, |(path, variable)| {
                                    path.known_owned_capacity_bytes() + variable.capacity()
                                })
                        })
                        .sum::<usize>()
            }
        } + location_owned(location),
        _ => unreachable!("path-binding accounting receives one path binding"),
    }
}

fn xslt10_value_of_tree_variable_owned(instruction: &Instruction) -> usize {
    let Instruction::Xslt10ValueOfTreeVariable {
        name,
        select,
        location,
    } = instruction
    else {
        unreachable!("XSLT 1.0 value-of tree accounting receives one matching binding")
    };
    name.capacity() + value_expression_owned(select) + location_owned(location)
}

fn xslt10_text_tree_variable_owned(instruction: &Instruction) -> usize {
    let Instruction::Xslt10TextTreeVariable {
        name,
        value,
        location,
    } = instruction
    else {
        unreachable!("text-tree accounting receives one text-tree binding")
    };
    name.capacity() + value.capacity() + location_owned(location)
}

fn temporary_tree_variable_owned(instruction: &Instruction) -> usize {
    let Instruction::TemporaryTreeVariable {
        name,
        elements,
        location,
    } = instruction
    else {
        unreachable!("temporary-tree accounting receives one temporary-tree binding")
    };
    name.capacity() + vec_owned(elements, constructed_element_owned) + location_owned(location)
}

fn scalar_binding_owned(value: &Instruction) -> usize {
    match value {
        Instruction::StaticAtomicVariable {
            name,
            value,
            location,
        } => static_atomic_variable_owned(name, value, location),
        Instruction::VariableAlias {
            name,
            source,
            location,
        } => name.capacity() + source.capacity() + location_owned(location),
        _ => unreachable!("scalar binding accounting receives one scalar binding"),
    }
}

fn static_atomic_variable_owned(
    name: &String,
    value: &AtomicValue,
    location: &SourceLocation,
) -> usize {
    name.capacity() + value.known_owned_capacity_bytes() + location_owned(location)
}

fn local_atomic_variable_owned(
    name: &String,
    select: &CastExpression,
    location: &SourceLocation,
) -> usize {
    name.capacity()
        + size_of::<CastExpression>()
        + select.known_owned_capacity_bytes()
        + location_owned(location)
}

fn number_value_owned(value: Option<&super::NumberValue>) -> usize {
    value.map_or(0, |value| match value {
        super::NumberValue::Literal(value) | super::NumberValue::Xslt10Variable(value) => {
            value.capacity()
        }
        super::NumberValue::ContextPosition | super::NumberValue::ContextItem => 0,
        super::NumberValue::Xslt10FirstNodePath(path) => path.known_owned_capacity_bytes(),
        super::NumberValue::BinaryNumeric(expression) => expression.known_owned_capacity_bytes(),
    })
}

fn number_instruction_owned(instruction: &Instruction) -> usize {
    let Instruction::Number {
        value,
        level: _,
        count,
        from,
        format,
        letter_value,
        language,
        grouping,
        xslt10_compatibility: _,
        location,
    } = instruction
    else {
        unreachable!("number accounting receives only number instructions")
    };
    number_value_owned(value.as_ref())
        + count.as_ref().map_or(0, number_pattern_owned)
        + from.as_ref().map_or(0, number_pattern_owned)
        + match format {
            super::NumberFormatPlan::Static(format) => {
                format.prefix.capacity()
                    + vec_owned(&format.tokens, |_| 0)
                    + vec_owned(&format.separators, String::capacity)
                    + format.suffix.capacity()
            }
            super::NumberFormatPlan::Xslt10Variable(variable)
            | super::NumberFormatPlan::Variable(variable) => variable.capacity(),
        }
        + letter_value
            .as_ref()
            .map_or(0, number_attribute_value_owned)
        + language.as_ref().map_or(0, number_attribute_value_owned)
        + grouping.as_ref().map_or(0, |grouping| {
            let separator = match &grouping.separator {
                super::NumberGroupingSeparatorPlan::Static(_) => 0,
                super::NumberGroupingSeparatorPlan::Xslt10Variable(value) => value.capacity(),
                super::NumberGroupingSeparatorPlan::Xslt10Concat(expression) => {
                    xslt10_concat_owned(expression)
                }
            };
            let size = match &grouping.size {
                super::NumberGroupingSizePlan::Static(_) => 0,
                super::NumberGroupingSizePlan::Xslt10Numeric(expression) => {
                    expression.known_owned_capacity_bytes()
                }
            };
            separator + size
        })
        + location_owned(location)
}

fn number_attribute_value_owned(plan: &super::NumberAttributeValuePlan) -> usize {
    match plan {
        super::NumberAttributeValuePlan::Xslt10Variable(variable) => variable.capacity(),
        super::NumberAttributeValuePlan::Xslt10Concat(expression) => {
            xslt10_concat_owned(expression)
        }
    }
}

fn number_pattern_owned(pattern: &super::NumberPattern) -> usize {
    match pattern {
        super::NumberPattern::Element(name) => name_owned(name),
        super::NumberPattern::ElementWithAttributeValue {
            element,
            attribute,
            value,
        } => name_owned(element) + name_owned(attribute) + value.capacity(),
        super::NumberPattern::ElementAtSiblingPosition { element, .. } => name_owned(element),
        super::NumberPattern::Xslt10IdLookup(lookup) => {
            size_of_val(lookup.as_ref()) + xslt10_id_lookup_owned(lookup)
        }
        super::NumberPattern::Xslt10KeyLookup(lookup) => {
            size_of_val(lookup.as_ref()) + xslt10_key_lookup_owned(lookup)
        }
        super::NumberPattern::ChildOf { parent, child } => {
            size_of::<super::NumberPattern>()
                + number_pattern_owned(parent)
                + size_of::<super::NumberPattern>()
                + number_pattern_owned(child)
        }
        super::NumberPattern::Alternatives(alternatives) => {
            vec_owned(alternatives, number_pattern_owned)
        }
        super::NumberPattern::Document
        | super::NumberPattern::AnyNode
        | super::NumberPattern::AnyElement
        | super::NumberPattern::AnyAttribute => 0,
    }
}

fn apply_templates_instruction_owned(instruction: &Instruction) -> usize {
    let Instruction::ApplyTemplates {
        select,
        sorts,
        mode,
        arguments,
        location,
    } = instruction
    else {
        unreachable!("apply-templates accounting receives only apply-templates instructions")
    };
    apply_templates_owned(select.as_ref(), mode.as_ref(), arguments, location)
        + vec_owned(sorts, sort_key_owned)
}

fn copy_of_owned(instruction: &Instruction) -> usize {
    match instruction {
        Instruction::CopyOfCurrent { location, .. }
        | Instruction::CopyOfChildElements { location, .. }
        | Instruction::CopyOfAncestorOrSelfElements { location, .. } => location_owned(location),
        Instruction::CopyOfLocationPath {
            select, location, ..
        } => select.known_owned_capacity_bytes() + location_owned(location),
        Instruction::CopyOfDocument {
            select,
            base,
            path,
            location,
            ..
        } => {
            select.base.capacity()
                + select.reference.capacity()
                + select.descendant_name.as_ref().map_or(0, name_owned)
                + base.as_ref().map_or(0, document_base_owned)
                + path.as_ref().map_or(
                    0,
                    crate::xpath::path_experiment::LocationPath::known_owned_capacity_bytes,
                )
                + location_owned(location)
        }
        Instruction::CopyOfVariableDocument {
            variable,
            static_base,
            base,
            path,
            location,
            ..
        } => {
            variable.capacity()
                + static_base.capacity()
                + base.as_ref().map_or(0, document_base_owned)
                + path.as_ref().map_or(
                    0,
                    crate::xpath::path_experiment::LocationPath::known_owned_capacity_bytes,
                )
                + location_owned(location)
        }
        Instruction::CopyOfNestedDocuments {
            references,
            path,
            location,
            ..
        } => {
            nested_document_references_owned(references)
                + path.as_ref().map_or(
                    0,
                    crate::xpath::path_experiment::LocationPath::known_owned_capacity_bytes,
                )
                + location_owned(location)
        }
        Instruction::CopyOfSourceDocuments {
            references,
            base,
            path,
            location,
            ..
        } => {
            references.known_owned_capacity_bytes()
                + base.as_ref().map_or(0, document_base_owned)
                + path.as_ref().map_or(
                    0,
                    crate::xpath::path_experiment::LocationPath::known_owned_capacity_bytes,
                )
                + location_owned(location)
        }
        Instruction::CopyOfXslt10KeyLookup {
            select, location, ..
        } => xslt10_key_lookup_owned(select) + location_owned(location),
        Instruction::CopyOfPathUnion {
            alternatives,
            location,
            ..
        } => {
            vec_owned(
                alternatives,
                crate::xpath::path_experiment::LocationPath::known_owned_capacity_bytes,
            ) + location_owned(location)
        }
        Instruction::CopyOfXslt10MixedUnion {
            select, location, ..
        } => apply_selection_owned(select) + location_owned(location),
        Instruction::CopyOfStaticAtomicText { value, location } => {
            value.capacity() + location_owned(location)
        }
        Instruction::CopyOfVariable {
            variable, location, ..
        } => variable.capacity() + location_owned(location),
        Instruction::CopyOfAtomicValue { select, location } => {
            select.known_owned_capacity_bytes() + location_owned(location)
        }
        _ => unreachable!("copy-of retention receives one copy-of instruction"),
    }
}

fn nested_document_references_owned(
    references: &crate::xslt::golden_semantics_experiment::NestedDocumentReferences,
) -> usize {
    use crate::xslt::golden_semantics_experiment::NestedDocumentReferences;
    match references {
        NestedDocumentReferences::Literal { reference, path } => {
            document_root_reference_owned(reference)
                + path.as_ref().map_or(
                    0,
                    crate::xpath::path_experiment::LocationPath::known_owned_capacity_bytes,
                )
        }
        NestedDocumentReferences::Source { references, path } => {
            references.known_owned_capacity_bytes()
                + path.as_ref().map_or(
                    0,
                    crate::xpath::path_experiment::LocationPath::known_owned_capacity_bytes,
                )
        }
    }
}

fn document_base_owned(base: &DocumentBaseReference) -> usize {
    match base {
        DocumentBaseReference::SourcePath(path) => path.known_owned_capacity_bytes(),
        DocumentBaseReference::LiteralDocument(reference) => {
            reference.base.capacity()
                + reference.reference.capacity()
                + reference.descendant_name.as_ref().map_or(0, name_owned)
        }
    }
}

fn literal_element_instruction_owned(value: &Instruction) -> usize {
    let Instruction::LiteralElement {
        origin: _,
        name,
        namespaces,
        attributes,
        attribute_set_names,
        computed_attributes,
        body,
        location,
    } = value
    else {
        unreachable!("literal-element retention requires a literal-element instruction")
    };
    literal_element_owned(
        name,
        namespaces,
        attributes,
        computed_attributes,
        body,
        location,
    ) + vec_owned(attribute_set_names, name_owned)
}

fn for_each_owned(value: &Instruction) -> usize {
    match value {
        Instruction::ForEachVariable {
            variable,
            sorts,
            body,
            location,
        } => {
            variable.capacity()
                + vec_owned(sorts, sort_key_owned)
                + vec_owned(body, instruction_owned)
                + location_owned(location)
        }
        Instruction::ForEachStaticIntegerRange { body, location, .. } => {
            vec_owned(body, instruction_owned) + location_owned(location)
        }
        Instruction::ForEachNodes {
            select,
            sorts,
            body,
            location,
        } => {
            apply_selection_owned(select)
                + vec_owned(sorts, sort_key_owned)
                + vec_owned(body, instruction_owned)
                + location_owned(location)
        }
        _ => unreachable!("for-each accounting receives only for-each instructions"),
    }
}

fn sort_key_owned(sort: &SortKey) -> usize {
    let select = match &sort.select {
        SortSelect::Xslt10Concat(expression) => {
            size_of_val(expression.as_ref()) + xslt10_concat_owned(expression)
        }
        SortSelect::LocationPath(path)
        | SortSelect::CountPath(path)
        | SortSelect::NumberPath(path) => path.known_owned_capacity_bytes(),
        SortSelect::Xslt10BinaryNumeric(expression) => {
            size_of_val(expression.as_ref()) + expression.known_owned_capacity_bytes()
        }
        SortSelect::Xslt10VariablePositionPath { path, variable, .. } => {
            path.known_owned_capacity_bytes() + variable.capacity()
        }
        SortSelect::Xslt10ChildNameEqualsVariable { variable } => variable.capacity(),
        SortSelect::Xslt10PathStringLiteralComparison { path, literal, .. } => path
            .known_owned_capacity_bytes()
            .checked_add(literal.capacity())
            .expect("live sort comparison capacity is representable"),
        SortSelect::Xslt10KeyLookup(lookup) => xslt10_key_lookup_owned(lookup),
        SortSelect::Xslt10PathSubstring(expression) => {
            size_of_val(expression.as_ref()) + expression.path.known_owned_capacity_bytes()
        }
        SortSelect::Xslt10PathSubstringAfter { path, delimiter } => path
            .known_owned_capacity_bytes()
            .checked_add(delimiter.capacity())
            .expect("live substring-after sort capacity is representable"),
        SortSelect::PathUnion(alternatives) => vec_owned(
            alternatives,
            crate::xpath::path_experiment::LocationPath::known_owned_capacity_bytes,
        ),
        SortSelect::Literal(value) | SortSelect::Variable(value) => value.capacity(),
        SortSelect::ContextPosition
        | SortSelect::ContextSize
        | SortSelect::ContextNodeName
        | SortSelect::ContextNodeLocalName
        | SortSelect::ContextStringLength => 0,
    };
    let data_type = match &sort.data_type {
        crate::xslt::golden_semantics_experiment::SortDataType::Variable(name) => name.capacity(),
        crate::xslt::golden_semantics_experiment::SortDataType::Text
        | crate::xslt::golden_semantics_experiment::SortDataType::Number => 0,
    };
    let order = match &sort.order {
        crate::xslt::golden_semantics_experiment::SortOrder::Variable(name) => name.capacity(),
        crate::xslt::golden_semantics_experiment::SortOrder::Ascending
        | crate::xslt::golden_semantics_experiment::SortOrder::Descending => 0,
    };
    select + data_type + order + location_owned(&sort.location)
}

fn apply_templates_owned(
    select: Option<&ApplySelection>,
    mode: Option<&String>,
    arguments: &Vec<TemplateArgument>,
    location: &SourceLocation,
) -> usize {
    select.map_or(0, apply_selection_owned)
        + option_string_owned(mode)
        + vec_owned(arguments, template_argument_owned)
        + location_owned(location)
}

fn conditional_owned(
    test: &BooleanExpression,
    body: &Vec<Instruction>,
    location: &SourceLocation,
) -> usize {
    boolean_expression_owned(test) + vec_owned(body, instruction_owned) + location_owned(location)
}

fn choose_owned(
    branches: &Vec<ChooseBranch>,
    otherwise: &Vec<Instruction>,
    location: &SourceLocation,
) -> usize {
    vec_owned(branches, choose_branch_owned)
        + vec_owned(otherwise, instruction_owned)
        + location_owned(location)
}

fn call_template_owned(
    name: &String,
    arguments: &Vec<TemplateArgument>,
    location: &SourceLocation,
) -> usize {
    name.capacity() + vec_owned(arguments, template_argument_owned) + location_owned(location)
}

fn copy_owned(
    attributes: &Vec<ComputedAttribute>,
    body: &Vec<Instruction>,
    location: &SourceLocation,
) -> usize {
    vec_owned(attributes, computed_attribute_owned)
        + vec_owned(body, instruction_owned)
        + location_owned(location)
}

fn literal_element_owned(
    name: &ExpandedName,
    namespaces: &Arc<[NamespaceBinding]>,
    attributes: &Vec<LiteralAttribute>,
    computed_attributes: &Vec<ComputedAttribute>,
    body: &Vec<Instruction>,
    location: &SourceLocation,
) -> usize {
    name_owned(name)
        + arc_slice_owned(namespaces, namespace_owned)
        + vec_owned(attributes, literal_attribute_owned)
        + vec_owned(computed_attributes, computed_attribute_owned)
        + vec_owned(body, instruction_owned)
        + location_owned(location)
}

fn arc_slice_owned<T>(values: &Arc<[T]>, nested: impl Fn(&T) -> usize) -> usize {
    2 * size_of::<usize>()
        + values.len() * size_of::<T>()
        + values.iter().map(nested).sum::<usize>()
}

#[expect(
    clippy::too_many_lines,
    reason = "the exhaustive prepared-value ownership accounting is one cohesive responsibility"
)]
fn value_expression_owned(value: &ValueExpression) -> usize {
    match value {
        ValueExpression::LiteralString(value) => value.capacity(),
        ValueExpression::NamespacePathScalar { path, .. } => path.known_owned_capacity_bytes(),
        ValueExpression::QualifiedGeneratedIdentityComparison { left, right, .. } => {
            left.known_owned_capacity_bytes() + right.known_owned_capacity_bytes()
        }
        ValueExpression::Xslt10KeyLookup(lookup)
        | ValueExpression::Xslt10CountKeyLookup(lookup)
        | ValueExpression::Xslt10SumKeyLookup(lookup) => xslt10_key_lookup_owned(lookup),
        ValueExpression::LocationPath(path)
        | ValueExpression::Xslt10FirstNodeLocationPath(path)
        | ValueExpression::Xslt10CurrentPredicatePath(path)
        | ValueExpression::CountLocationPath(path)
        | ValueExpression::RootPath(path)
        | ValueExpression::NodeNamePath(path)
        | ValueExpression::Xslt10FirstNodeNamePath(path)
        | ValueExpression::NodeLocalNamePath(path)
        | ValueExpression::Xslt10FirstNodeLocalNamePath(path)
        | ValueExpression::NodeNamespaceUriPath(path)
        | ValueExpression::Xslt10FirstNodeNamespaceUriPath(path)
        | ValueExpression::NormalizedStringPath(path)
        | ValueExpression::Xslt10FirstNodeNormalizedStringPath(path)
        | ValueExpression::StringPath(path)
        | ValueExpression::Xslt10FirstNodeStringPath(path)
        | ValueExpression::Xslt10FirstNodeStringLengthPath(path)
        | ValueExpression::GeneratedNodeIdentity(path)
        | ValueExpression::Xslt10FirstNodeIdentity(path)
        | ValueExpression::GeneratedRootIdentity(path)
        | ValueExpression::EmptyLocationPath(path)
        | ValueExpression::NumberPath(path)
        | ValueExpression::Xslt10FirstNodeNumberPath(path)
        | ValueExpression::Xslt10SumPath(path)
        | ValueExpression::IntegralFunctionPath { path, .. } => path.known_owned_capacity_bytes(),
        ValueExpression::Xslt10FirstNodePathUnion(alternatives)
        | ValueExpression::Xslt10LastNodePathUnion(alternatives)
        | ValueExpression::Xslt10NodeNamePathUnionLast(alternatives)
        | ValueExpression::Xslt10CountPathUnion(alternatives) => {
            vec_owned(alternatives, LocationPath::known_owned_capacity_bytes)
        }
        ValueExpression::Xslt10CountSourceDocumentsDescendants { references, name } => references
            .known_owned_capacity_bytes()
            .checked_add(name.namespace.as_ref().map_or(0, String::capacity))
            .and_then(|capacity| capacity.checked_add(name.local.capacity()))
            .expect("live source-document count capacity is representable"),
        ValueExpression::BinaryNumeric(expression) => {
            size_of_val(expression.as_ref()) + expression.known_owned_capacity_bytes()
        }
        ValueExpression::Xslt10IdLookup(lookup)
        | ValueExpression::Xslt10CountIdLookup(lookup)
        | ValueExpression::Xslt10NameIdLookup(lookup)
        | ValueExpression::Xslt10LocalNameIdLookup(lookup)
        | ValueExpression::Xslt10NamespaceUriIdLookup(lookup) => xslt10_id_lookup_owned(lookup),
        ValueExpression::ContextNodeName
        | ValueExpression::ContextNodeLocalName
        | ValueExpression::ContextNodeNamespaceUri
        | ValueExpression::ContextNodeNormalizedString
        | ValueExpression::Xslt10CountCurrentNode
        | ValueExpression::Xslt10CountDescendantsSameNameAsCurrent
        | ValueExpression::UpperCaseContextString => 0,
        ValueExpression::ContextLanguageMatches(language) => language.capacity(),
        ValueExpression::Xslt10FirstDescendantSameNameAttribute { attribute, value } => {
            attribute.capacity() + value.capacity()
        }
        ValueExpression::ContextNodeStringLength(location)
        | ValueExpression::ContextPosition(location)
        | ValueExpression::ContextSize(location)
        | ValueExpression::ContextRequiredOnly(location)
        | ValueExpression::ContextFocusEquals { location, .. } => location.resource.capacity(),
        ValueExpression::CaseConversion(expression) => {
            size_of_val(expression.as_ref()) + expression.known_owned_capacity_bytes()
        }
        ValueExpression::Variable(name)
        | ValueExpression::RootVariable(name)
        | ValueExpression::VariableEffectiveBooleanValue(name)
        | ValueExpression::VariableIsEmpty(name)
        | ValueExpression::VariableIsString(name)
        | ValueExpression::TemporaryDescendantNames(name)
        | ValueExpression::CountSourceNodeVariable(name)
        | ValueExpression::Xslt10NormalizedVariable(name)
        | ValueExpression::Xslt10VariableString(name)
        | ValueExpression::Xslt10VariableStringLength(name)
        | ValueExpression::Xslt10VariableNumber(name)
        | ValueExpression::Xslt10VariableSum(name) => name.capacity(),
        ValueExpression::VariableNumber { variable, location } => {
            variable.capacity() + location_owned(location)
        }
        ValueExpression::TemporaryDescendantIsUntypedElement { variable, name } => {
            variable.capacity()
                + name.namespace.as_ref().map_or(0, String::capacity)
                + name.local.capacity()
        }
        ValueExpression::VariableStringValueEquals { variable, value } => {
            variable.capacity() + value.capacity()
        }
        ValueExpression::Xslt10VariableDivisionString {
            numerator,
            denominator,
        } => numerator.capacity() + denominator.capacity(),
        ValueExpression::Xslt10VariableStringLengthTimes { variable, .. }
        | ValueExpression::Xslt10VariableBooleanComparison { variable, .. }
        | ValueExpression::Xslt10VariableNumberComparison { variable, .. }
        | ValueExpression::Xslt10VariableNodePosition { variable, .. } => variable.capacity(),
        ValueExpression::Xslt10VariablePositionPath { path, variable, .. }
        | ValueExpression::Xslt10DescendantChildVariablePositionPath { path, variable } => {
            path.known_owned_capacity_bytes() + variable.capacity()
        }
        ValueExpression::Xslt10GroupedPositionPath {
            selection,
            position,
            suffix,
        } => {
            use super::Xslt10PositionOperand;
            let capacity = match position {
                Xslt10PositionOperand::Variable(value) | Xslt10PositionOperand::Literal(value) => {
                    value.capacity()
                }
            };
            selection.known_owned_capacity_bytes() + capacity + suffix.known_owned_capacity_bytes()
        }
        ValueExpression::Xslt10GeneratedUnionPosition(select) => {
            size_of_val(select.as_ref())
                + generated_identity_selection_owned(&select.selection)
                + select.variable.capacity()
                + location_owned(&select.location)
        }
        ValueExpression::Xslt10VariablePath { variable, path } => {
            variable.capacity() + path.known_owned_capacity_bytes()
        }
        ValueExpression::Xslt10VariableStringComparison {
            variable, value, ..
        } => variable.capacity() + value.capacity(),
        ValueExpression::Xslt10NumberPathComparison { path, value, .. } => {
            path.known_owned_capacity_bytes() + value.capacity()
        }
        ValueExpression::Xslt10VariableBooleanAnd { left, right }
        | ValueExpression::Xslt10VariableStringVariablesComparison { left, right, .. } => {
            left.capacity() + right.capacity()
        }
        ValueExpression::Xslt10VariableContains { haystack, needle } => {
            haystack.capacity() + needle.capacity()
        }
        ValueExpression::Xslt10ConcatContains { haystack, needle } => {
            concat_pair_owned(haystack, needle)
        }
        ValueExpression::Xslt10SourcePathStringComparison { left, right, .. } => {
            path_pair_owned(left, right) + size_of_val(right.as_ref())
        }
        ValueExpression::Xslt10PathStringFunction(expression) => {
            size_of_val(expression.as_ref())
                + expression.path.known_owned_capacity_bytes()
                + match &expression.operand {
                    crate::xslt::golden_semantics_experiment::Xslt10StringOperand::Literal(
                        value,
                    ) => value.capacity(),
                    crate::xslt::golden_semantics_experiment::Xslt10StringOperand::Path(path) => {
                        path.known_owned_capacity_bytes()
                    }
                }
        }
        ValueExpression::Xslt10VariableStringFunction(expression) => {
            size_of_val(expression.as_ref())
                + expression.variable.capacity()
                + expression.operand.capacity()
        }
        ValueExpression::Xslt10PathSubstring(expression) => {
            size_of_val(expression.as_ref()) + expression.path.known_owned_capacity_bytes()
        }
        ValueExpression::Xslt10ComposedString(expression) => {
            size_of_val(expression.as_ref()) + composed_string_owned(expression)
        }
        ValueExpression::Xslt10VariableSubstring(expression) => {
            size_of_val(expression.as_ref()) + expression.variable.capacity()
        }
        ValueExpression::Xslt10PathTranslate(expression) => {
            size_of_val(expression.as_ref())
                + expression.path.known_owned_capacity_bytes()
                + expression.search.capacity()
                + expression.replacement.capacity()
        }
        ValueExpression::Xslt10NormalizedVariableTranslate(expression) => {
            size_of_val(expression.as_ref())
                + expression.variable.capacity()
                + expression.search.capacity()
                + expression.replacement.capacity()
        }
        ValueExpression::Xslt10ComposedPathTranslate(expression) => {
            size_of_val(expression.as_ref())
                + expression.path.known_owned_capacity_bytes()
                + xslt10_translate_operand_owned(&expression.search)
                + xslt10_translate_operand_owned(&expression.replacement)
        }
        ValueExpression::Xslt10Concat(expression) => {
            size_of_val(expression.as_ref()) + xslt10_concat_owned(expression)
        }
        ValueExpression::LiteralVariableConcat { literal, variable } => {
            literal.capacity() + variable.capacity()
        }
        ValueExpression::VariableLiteralConcat {
            variable,
            literal,
            location,
        } => variable.capacity() + literal.capacity() + location_owned(location),
        ValueExpression::GeneratedTemporaryRootIdentity {
            variable,
            descendant_local,
        } => variable.capacity() + descendant_local.as_ref().map_or(0, String::capacity),
        ValueExpression::GeneratedSourceIdentity(value) => generated_source_identity_owned(value),
        ValueExpression::GeneratedDocumentRootIdentity(reference) => {
            document_root_reference_owned(reference)
        }
        ValueExpression::Xslt10LiteralDocumentPath {
            reference,
            path,
            outer_attribute_filter,
        } => {
            document_root_reference_owned(reference)
                + path.known_owned_capacity_bytes()
                + outer_attribute_filter.as_ref().map_or(0, |filter| {
                    name_owned(&filter.candidate) + name_owned(&filter.outer)
                })
        }
        ValueExpression::NodeIdentityEqual { left, right }
        | ValueExpression::Xslt10FirstNodeIdentityEqual { left, right } => {
            path_pair_owned(left, right)
        }
        ValueExpression::IntegerFor(expression) => {
            size_of::<IntegerForExpression>() + expression.known_owned_capacity_bytes()
        }
        ValueExpression::FocusSumFor(expression) => {
            size_of::<FocusSumForExpression>() + expression.known_owned_capacity_bytes()
        }
        ValueExpression::DecimalSumFor(expression) => {
            size_of::<DecimalSumForExpression>() + expression.known_owned_capacity_bytes()
        }
        ValueExpression::FormatNumber(expression)
        | ValueExpression::Xslt10NumberOfFormatNumber(expression) => {
            size_of::<FormatNumberExpression>() + expression.known_owned_capacity_bytes()
        }
        ValueExpression::Xslt10FormattedKeySum(value) => {
            size_of_val(value.as_ref())
                + xslt10_key_lookup_owned(&value.lookup)
                + value
                    .translation
                    .as_ref()
                    .map_or(0, |(search, replacement)| {
                        search.capacity() + replacement.capacity()
                    })
                + size_of::<FormatNumberExpression>()
                + value.format.known_owned_capacity_bytes()
        }
        ValueExpression::Castable(expression) => {
            size_of::<CastableExpression>() + expression.known_owned_capacity_bytes()
        }
        ValueExpression::DeepEqual(expression) => {
            size_of::<DeepEqualBooleanExpression>() + expression.known_owned_capacity_bytes()
        }
        ValueExpression::DefaultCollation(expression) => {
            size_of_val(expression.as_ref()) + match expression.as_ref() {
                crate::xpath::default_collation_experiment::DefaultCollationExpression::Equals(
                    expected,
                ) => expected.capacity(),
                crate::xpath::default_collation_experiment::DefaultCollationExpression::Value
                | crate::xpath::default_collation_experiment::DefaultCollationExpression::Count
                | crate::xpath::default_collation_experiment::DefaultCollationExpression::Boolean => {
                    0
                }
            }
        }
        ValueExpression::DurationComponent(expression) => {
            size_of_val(expression.as_ref()) + expression.known_owned_capacity_bytes()
        }
        ValueExpression::SequenceCardinality(expression) => {
            size_of_val(expression.as_ref()) + expression.known_owned_capacity_bytes()
        }
        ValueExpression::SourceFreeScalar(expression) => {
            size_of_val(expression.as_ref()) + expression.known_owned_capacity_bytes()
        }
        ValueExpression::DocumentBoolean(expression) => {
            size_of_val(expression.as_ref()) + expression.known_owned_capacity_bytes()
        }
        ValueExpression::EncodeForUri(expression) => {
            size_of_val(expression.as_ref()) + expression.known_owned_capacity_bytes()
        }
        ValueExpression::EscapeHtmlUri(expression) => {
            size_of_val(expression.as_ref()) + expression.known_owned_capacity_bytes()
        }
        ValueExpression::IriToUri(expression) => {
            size_of_val(expression.as_ref()) + expression.known_owned_capacity_bytes()
        }
        ValueExpression::StringLength(expression) => {
            size_of_val(expression.as_ref()) + expression.known_owned_capacity_bytes()
        }
        ValueExpression::ConditionalInteger(expression) => conditional_integer_owned(expression),
        ValueExpression::ConditionalPath(expression) => conditional_path_owned(expression),
    }
}

fn xslt10_translate_operand_owned(
    operand: &crate::xslt::golden_semantics_experiment::Xslt10TranslateOperand,
) -> usize {
    match operand {
        crate::xslt::golden_semantics_experiment::Xslt10TranslateOperand::Literal(value) => {
            value.capacity()
        }
        crate::xslt::golden_semantics_experiment::Xslt10TranslateOperand::Concat(expression) => {
            xslt10_concat_owned(expression)
        }
    }
}

fn sequence_item_owned(value: &SequenceItemExpression) -> usize {
    match value {
        SequenceItemExpression::ChildElements => 0,
        SequenceItemExpression::Variable(name) => name.capacity(),
    }
}

fn boolean_expression_owned(value: &BooleanExpression) -> usize {
    match value {
        BooleanExpression::GeneratedSourceIdentityComparison { left, right, .. } => generated_source_identity_owned(left) + generated_source_identity_owned(right),
        BooleanExpression::Xslt10PathStringPredicate(value) => size_of_val(value.as_ref()) + path_string_function_owned(value),
        BooleanExpression::VariableEqualsInteger(test) => test.variable.capacity(),
        BooleanExpression::VariableEqualsEmptySequence(variable)
        | BooleanExpression::VariableEffectiveBooleanValue(variable)
        | BooleanExpression::Xslt10VariableStringLength(variable)
        | BooleanExpression::Xslt10VariableNumericLiteralComparison { variable, .. } => {
            variable.capacity()
        }
        name_expression @ (BooleanExpression::Xslt10PriorDescendantSameNameAsCurrent(_)
        | BooleanExpression::Xslt10PriorDescendantSameNameAsVariable { .. }
        | BooleanExpression::Xslt10PriorChildOfVariableNamedElementsSameNameAsCurrent { .. }) => {
            xslt10_name_boolean_owned(name_expression)
        }
        BooleanExpression::VariableStringEquals {
            left,
            right,
            ..
        }
        | BooleanExpression::Xslt10VariableNumericComparison {
            left,
            right,
            operator: _,
        } => left.capacity() + right.capacity(),
        BooleanExpression::Xslt10VariableLessThanNodeCount {
            numeric_variable,
            nodes_variable,
        } => numeric_variable.capacity() + nodes_variable.capacity(),
        BooleanExpression::Xslt10VariableStringLiteralEquals {
            variable,
            literal,
            equal: _,
        } => variable.capacity() + literal.capacity(),
        BooleanExpression::Xslt10VariableStringLengthComparison {
            string_variable,
            numeric_variable,
            operator: _,
        } => string_variable.capacity() + numeric_variable.capacity(),
        BooleanExpression::Xslt10SourcePathStringComparison { left, right, .. } => {
            path_pair_owned(left, right) + size_of_val(right.as_ref())
        }
        child_attribute @ (BooleanExpression::Xslt10ChildAttributeVariableEquals { .. }
        | BooleanExpression::ChildAttributeVariableStringEquals { .. }) => {
            child_attribute_variable_owned(child_attribute)
        }
        string @ (BooleanExpression::Xslt10ContextNodeSetEqualsVariable { .. }
        | BooleanExpression::ContextStringContains { .. }
        | BooleanExpression::Xslt10DeferredFailure { .. }
        | BooleanExpression::Xslt10ContextPositionModuloVariable { .. }
        | BooleanExpression::Xslt10ConcatContains { .. }) => boolean_string_owned(string),
        BooleanExpression::Xslt10AncestorFilter(filter) => {
            size_of_val(filter.as_ref())
                + filter.attribute.capacity()
                + filter.value.as_ref().map_or(0, String::capacity)
                + location_owned(&filter.location)
        }
        BooleanExpression::Xslt10KeyLookupEffectiveBooleanValue(lookup) => {
            xslt10_key_lookup_owned(lookup) + size_of_val(lookup.as_ref())
        }
        BooleanExpression::Xslt10ContextTranslateStartsWith(expression) => {
            expression.search.capacity()
                + expression.replacement.capacity()
                + expression.prefix.capacity()
        }
        BooleanExpression::ConditionalInteger(expression) => conditional_integer_owned(expression),
        BooleanExpression::NodeExists(path)
        | BooleanExpression::NodeNumericLessThan { path, .. }
        | BooleanExpression::CountPathEquals { path, .. } => path.known_owned_capacity_bytes(),
        BooleanExpression::NodeStringEquals { path, value } => {
            path.known_owned_capacity_bytes() + value.capacity()
        }
        BooleanExpression::UnqualifiedNodeNameEquals {
            path,
            local,
            comparison: _,
        } => path.known_owned_capacity_bytes() + local.capacity(),
        BooleanExpression::ContextNodeNameEquals { lexical, .. } => lexical.capacity(),
        BooleanExpression::ContextStringEquals(value)
        | BooleanExpression::ContextLanguageMatches(value) => value.capacity(),
        BooleanExpression::ContextPositionNotEqualSize(location)
        | BooleanExpression::ContextFocusEquals { location, .. }
        | BooleanExpression::ContextFocusCompares { location, .. }
        | BooleanExpression::ContextPositionModuloEquals { location, .. } => {
            location_owned(location)
        }
        BooleanExpression::Or { left, right } | BooleanExpression::And { left, right } => {
            boolean_expression_owned(left) + boolean_expression_owned(right)
        }
        BooleanExpression::Not(expression) => boolean_expression_owned(expression),
        identity @ (BooleanExpression::NodeIdentityEqual { .. }
        | BooleanExpression::Xslt10FirstNodeIdentityEqual { .. }
        | BooleanExpression::RootIdentityEqualsVariable { .. }
        | BooleanExpression::TemporaryRootIdentityEqual { .. }
        | BooleanExpression::DocumentRootIdentityEqual { .. }) => identity_boolean_owned(identity),
        BooleanExpression::Xslt10DescendantOrFollowingSameNameAsCurrent
        | BooleanExpression::Xslt10ContextNumberIsNaN
        | BooleanExpression::ContextStringLengthEquals(_)
        | BooleanExpression::Constant(_) => 0,
    }
}

fn concat_pair_owned(haystack: &Xslt10ConcatExpression, needle: &Xslt10ConcatExpression) -> usize {
    size_of_val(haystack)
        + xslt10_concat_owned(haystack)
        + size_of_val(needle)
        + xslt10_concat_owned(needle)
}

fn path_string_function_owned(
    value: &crate::xslt::golden_semantics_experiment::Xslt10PathStringFunction,
) -> usize {
    value.path.known_owned_capacity_bytes()
        + match &value.operand {
            crate::xslt::golden_semantics_experiment::Xslt10StringOperand::Literal(value) => {
                value.capacity()
            }
            crate::xslt::golden_semantics_experiment::Xslt10StringOperand::Path(path) => {
                path.known_owned_capacity_bytes()
            }
        }
}

fn boolean_string_owned(value: &BooleanExpression) -> usize {
    match value {
        BooleanExpression::Xslt10DeferredFailure {
            detail: variable,
            location,
            ..
        }
        | BooleanExpression::Xslt10ContextPositionModuloVariable {
            divisor: variable,
            location,
        }
        | BooleanExpression::Xslt10ContextNodeSetEqualsVariable { variable, location }
        | BooleanExpression::ContextStringContains {
            value: variable,
            location,
        } => variable.capacity() + location_owned(location),
        BooleanExpression::Xslt10ConcatContains { haystack, needle } => {
            concat_pair_owned(haystack, needle)
        }
        _ => unreachable!("boolean string accounting receives only its typed string variants"),
    }
}

fn child_attribute_variable_owned(value: &BooleanExpression) -> usize {
    match value {
        BooleanExpression::Xslt10ChildAttributeVariableEquals {
            child,
            attribute,
            variable,
        }
        | BooleanExpression::ChildAttributeVariableStringEquals {
            child,
            attribute,
            variable,
        } => name_owned(child) + name_owned(attribute) + variable.capacity(),
        _ => unreachable!("child-attribute accounting receives only its two typed variants"),
    }
}

fn xslt10_name_boolean_owned(value: &BooleanExpression) -> usize {
    match value {
        BooleanExpression::Xslt10PriorDescendantSameNameAsCurrent(variable) => variable.capacity(),
        BooleanExpression::Xslt10PriorDescendantSameNameAsVariable {
            position_variable,
            name_variable,
        } => position_variable.capacity() + name_variable.capacity(),
        BooleanExpression::Xslt10PriorChildOfVariableNamedElementsSameNameAsCurrent {
            parent_name_variable,
            position_variable,
        } => parent_name_variable.capacity() + position_variable.capacity(),
        _ => unreachable!("name retention dispatch accepts only XSLT 1.0 name expressions"),
    }
}

fn identity_boolean_owned(value: &BooleanExpression) -> usize {
    match value {
        BooleanExpression::NodeIdentityEqual { left, right }
        | BooleanExpression::Xslt10FirstNodeIdentityEqual { left, right } => {
            path_pair_owned(left, right)
        }
        BooleanExpression::RootIdentityEqualsVariable { path, variable } => {
            path.known_owned_capacity_bytes() + variable.capacity()
        }
        BooleanExpression::TemporaryRootIdentityEqual {
            variable,
            descendant_local,
        } => variable.capacity() + descendant_local.capacity(),
        BooleanExpression::DocumentRootIdentityEqual { left, right } => {
            document_pair_owned(left, right)
        }
        _ => unreachable!("identity retention dispatch accepts only identity expressions"),
    }
}

fn document_pair_owned(
    left: &crate::xslt::golden_semantics_experiment::DocumentRootReference,
    right: &crate::xslt::golden_semantics_experiment::DocumentRootReference,
) -> usize {
    document_root_reference_owned(left) + document_root_reference_owned(right)
}

fn document_root_reference_owned(
    reference: &crate::xslt::golden_semantics_experiment::DocumentRootReference,
) -> usize {
    reference.base.capacity()
        + reference.reference.capacity()
        + reference.descendant_name.as_ref().map_or(0, name_owned)
}

fn path_pair_owned(
    left: &crate::xpath::path_experiment::LocationPath,
    right: &crate::xpath::path_experiment::LocationPath,
) -> usize {
    left.known_owned_capacity_bytes() + right.known_owned_capacity_bytes()
}

fn conditional_integer_owned(value: &ConditionalIntegerExpression) -> usize {
    let condition = match &value.condition {
        ConditionalIntegerCondition::Constant(_) => 0,
        ConditionalIntegerCondition::Contains { path, needle } => {
            path.known_owned_capacity_bytes() + needle.capacity()
        }
    };
    condition
        + conditional_integer_branch_owned(&value.when_true)
        + conditional_integer_branch_owned(&value.when_false)
}

fn conditional_integer_branch_owned(value: &ConditionalIntegerBranch) -> usize {
    match value {
        ConditionalIntegerBranch::Integer(_) => 0,
        ConditionalIntegerBranch::Conditional(expression) => conditional_integer_owned(expression),
    }
}

fn conditional_path_owned(value: &ConditionalPathExpression) -> usize {
    value.condition.left.known_owned_capacity_bytes()
        + value.condition.right.known_owned_capacity_bytes()
        + conditional_path_branch_owned(&value.when_true)
        + conditional_path_branch_owned(&value.when_false)
}

fn conditional_path_branch_owned(value: &ConditionalPathBranch) -> usize {
    match value {
        ConditionalPathBranch::Path(path) => path.known_owned_capacity_bytes(),
        ConditionalPathBranch::Division {
            numerator,
            denominator,
        } => numerator.known_owned_capacity_bytes() + denominator.known_owned_capacity_bytes(),
        ConditionalPathBranch::Conditional(expression) => conditional_path_owned(expression),
    }
}

fn choose_branch_owned(value: &ChooseBranch) -> usize {
    boolean_expression_owned(&value.test) + vec_owned(&value.body, instruction_owned)
}

fn template_argument_owned(value: &TemplateArgument) -> usize {
    value.name.capacity()
        + match &value.value {
            TemplateArgumentValue::Text(text)
            | TemplateArgumentValue::Variable(text)
            | TemplateArgumentValue::Xslt10VariableString(text) => text.capacity(),
            TemplateArgumentValue::Xslt10Concat(expression) => {
                size_of_val(expression.as_ref()) + xslt10_concat_owned(expression)
            }
            TemplateArgumentValue::SourceVariablePath { variable, path } => {
                variable.capacity() + path.known_owned_capacity_bytes()
            }
            TemplateArgumentValue::BinaryNumeric(expression) => {
                size_of::<crate::xpath::binary_numeric_experiment::BinaryNumericExpression>()
                    + expression.known_owned_capacity_bytes()
            }
            TemplateArgumentValue::EmptySequence
            | TemplateArgumentValue::Integer(_)
            | TemplateArgumentValue::Boolean(_)
            | TemplateArgumentValue::ContextPosition
            | TemplateArgumentValue::ContextSize
            | TemplateArgumentValue::ContextNodeName
            | TemplateArgumentValue::CurrentSourceNode => 0,
            TemplateArgumentValue::ContextNodeStringLength(location) => location_owned(location),
            TemplateArgumentValue::SourcePath(path)
            | TemplateArgumentValue::Xslt10SumPath(path)
            | TemplateArgumentValue::ForEachPathStringContent(path) => {
                path.known_owned_capacity_bytes()
            }
            TemplateArgumentValue::Xslt10CountPathUnion(alternatives) => vec_owned(
                alternatives,
                crate::xpath::path_experiment::LocationPath::known_owned_capacity_bytes,
            ),
            TemplateArgumentValue::NamespaceCount(path) => path.known_owned_capacity_bytes(),
            TemplateArgumentValue::Xslt10Content(content) => {
                size_of_val(content.as_ref())
                    + vec_owned(&content.bindings, |binding| {
                        binding.name.capacity() + binding.value.capacity()
                    })
                    + size_of_val(content.value.as_ref())
                    + value_expression_owned(&content.value)
            }
            TemplateArgumentValue::ConstructedString(nodes)
            | TemplateArgumentValue::Xslt10ConstructedContent(nodes) => {
                vec_owned(nodes, constructed_node_owned)
            }
            TemplateArgumentValue::Xslt10SequenceConstructor(instructions) => {
                size_of_val(instructions.as_ref())
                    + instructions.iter().map(instruction_owned).sum::<usize>()
            }
            TemplateArgumentValue::SourcePathStringComparison { left, right, .. } => {
                path_pair_owned(left, right) + size_of_val(right.as_ref())
            }
        }
        + location_owned(&value.location)
}

fn literal_attribute_owned(value: &LiteralAttribute) -> usize {
    name_owned(&value.name)
        + literal_attribute_value_owned(&value.value)
        + location_owned(&value.location)
}

fn computed_attribute_owned(value: &ComputedAttribute) -> usize {
    name_owned(&value.name)
        + value.dynamic_name.as_ref().map_or(0, |name| {
            match name {
            crate::xslt::golden_semantics_experiment::DynamicAttributeName::Path {
                path,
                namespace_override,
                static_namespaces,
            } => {
                path.known_owned_capacity_bytes()
                    + namespace_override
                        .as_ref()
                        .map_or(0, dynamic_element_namespace_owned)
                    + arc_slice_owned(static_namespaces, namespace_owned)
            }
            crate::xslt::golden_semantics_experiment::DynamicAttributeName::SourceVariablePath {
                variable,
                path,
                namespace_override,
                static_namespaces,
            } => {
                variable.capacity()
                    + path.known_owned_capacity_bytes()
                    + namespace_override
                        .as_ref()
                        .map_or(0, dynamic_element_namespace_owned)
                    + arc_slice_owned(static_namespaces, namespace_owned)
            }
            crate::xslt::golden_semantics_experiment::DynamicAttributeName::ContextName {
                namespace_override,
                static_namespaces,
            } => {
                namespace_override
                    .as_ref()
                    .map_or(0, dynamic_element_namespace_owned)
                    + arc_slice_owned(static_namespaces, namespace_owned)
            }
            crate::xslt::golden_semantics_experiment::DynamicAttributeName::Literal {
                value,
                namespace_override,
                static_namespaces,
            } => {
                value.capacity()
                    + namespace_override
                        .as_ref()
                        .map_or(0, dynamic_element_namespace_owned)
                    + arc_slice_owned(static_namespaces, namespace_owned)
            }
            crate::xslt::golden_semantics_experiment::DynamicAttributeName::VariableAvt {
                parts,
                namespace_override,
                static_namespaces,
            } => {
                parts
                    .iter()
                    .map(|part| {
                        match part {
                crate::xslt::golden_semantics_experiment::DynamicAttributeNamePart::Text(value)
                | crate::xslt::golden_semantics_experiment::DynamicAttributeNamePart::Variable(
                    value,
                ) => value.capacity(),
                crate::xslt::golden_semantics_experiment::DynamicAttributeNamePart::Position => 0,
            }
                    })
                    .sum::<usize>()
                    + namespace_override
                        .as_ref()
                        .map_or(0, dynamic_element_namespace_owned)
                    + arc_slice_owned(static_namespaces, namespace_owned)
            }
        }
        })
        + literal_attribute_value_owned(&value.value)
        + location_owned(&value.location)
}

fn literal_attribute_value_owned(value: &LiteralAttributeValue) -> usize {
    match value {
        LiteralAttributeValue::Text(text)
        | LiteralAttributeValue::Variable(text)
        | LiteralAttributeValue::GlobalVariable(text)
        | LiteralAttributeValue::CountSourceNodeVariable(text) => text.capacity(),
        LiteralAttributeValue::Number(instruction) => {
            size_of_val(instruction.as_ref()) + number_instruction_owned(instruction)
        }
        LiteralAttributeValue::CountSourcePath(path)
        | LiteralAttributeValue::Xslt10LocalSourcePathCount(path)
        | LiteralAttributeValue::Xslt10ForEachPathStringValue(path)
        | LiteralAttributeValue::Xslt10CopyOfPathAttributeValue(path) => {
            path.known_owned_capacity_bytes()
        }
        LiteralAttributeValue::CountSourcePathUnion(alternatives) => {
            vec_owned(alternatives, LocationPath::known_owned_capacity_bytes)
        }
        LiteralAttributeValue::Xslt10SequenceConstructor(instructions) => {
            size_of_val(instructions.as_ref())
                + instructions.iter().map(instruction_owned).sum::<usize>()
        }
        LiteralAttributeValue::Xslt10Concat(expression) => {
            size_of_val(expression.as_ref()) + xslt10_concat_owned(expression)
        }
        LiteralAttributeValue::Xslt10MultiPathAvt(expression) => {
            vec_owned(&expression.parts, |part| match part {
                Xslt10AvtPart::Text(value) => value.capacity(),
                Xslt10AvtPart::Path(path) => path.known_owned_capacity_bytes(),
                Xslt10AvtPart::PathUnion(alternatives) => {
                    vec_owned(alternatives, LocationPath::known_owned_capacity_bytes)
                }
                Xslt10AvtPart::Numeric(expression) => expression.known_owned_capacity_bytes(),
            })
        }
        LiteralAttributeValue::Xslt10PathStringLiteralComparison { path, value, .. } => {
            path.known_owned_capacity_bytes() + value.capacity()
        }
        LiteralAttributeValue::Xslt10TextAndPath {
            prefix,
            path,
            suffix,
        }
        | LiteralAttributeValue::Xslt10TextAndNormalizedPath {
            prefix,
            path,
            suffix,
        } => prefix.capacity() + path.known_owned_capacity_bytes() + suffix.capacity(),
        LiteralAttributeValue::Xslt10TextAndGeneratedKeyIdentity {
            prefix,
            lookup,
            suffix,
        } => prefix.capacity() + xslt10_key_lookup_owned(lookup) + suffix.capacity(),
        LiteralAttributeValue::TextAndContextIdentity { prefix, suffix } => {
            prefix.capacity() + suffix.capacity()
        }
        LiteralAttributeValue::Xslt10TextAndAttributeIntegerOffset {
            prefix,
            name,
            suffix,
            ..
        } => prefix.capacity() + name_owned(name) + suffix.capacity(),
        LiteralAttributeValue::Xslt10TextAndSourceAttributeConcat {
            prefix,
            left,
            right,
            suffix,
        } => prefix.capacity() + name_owned(left) + name_owned(right) + suffix.capacity(),
        LiteralAttributeValue::Xslt10TextAndSourceAttributeStartsWith {
            prefix,
            value,
            prefix_attribute,
            suffix,
        } => {
            prefix.capacity() + name_owned(value) + name_owned(prefix_attribute) + suffix.capacity()
        }
        LiteralAttributeValue::Xslt10TextAndLiteralVariableConcat {
            prefix,
            literal,
            variable,
            suffix,
        } => prefix.capacity() + literal.capacity() + variable.capacity() + suffix.capacity(),
        LiteralAttributeValue::Xslt10VariableAndPath {
            variable,
            separator,
            path,
        } => variable.capacity() + separator.capacity() + path.known_owned_capacity_bytes(),
        LiteralAttributeValue::SourceAttribute(name) => name_owned(name),
        LiteralAttributeValue::ContextPosition
        | LiteralAttributeValue::ContextSize
        | LiteralAttributeValue::ContextLocalName
        | LiteralAttributeValue::ContextLexicalName
        | LiteralAttributeValue::ContextStringValue
        | LiteralAttributeValue::ContextNormalizedStringLength
        | LiteralAttributeValue::ContextIntegerIncrement(_) => 0,
        LiteralAttributeValue::Xslt10ContextNamespaceCount(path) => {
            path.known_owned_capacity_bytes()
        }
    }
}

fn xslt10_concat_owned(
    expression: &crate::xslt::golden_semantics_experiment::Xslt10ConcatExpression,
) -> usize {
    vec_owned(&expression.parts, |part| match part {
        Xslt10ConcatPart::CurrentVariableLookup(value) => {
            size_of_val(value.as_ref())
                + value.variable.capacity()
                + value.candidates.known_owned_capacity_bytes()
                + value.candidate_attribute.known_owned_capacity_bytes()
                + value.outer_attribute.known_owned_capacity_bytes()
                + value.result_attribute.known_owned_capacity_bytes()
        }
        Xslt10ConcatPart::Literal(value) | Xslt10ConcatPart::Variable(value) => value.capacity(),
        Xslt10ConcatPart::VariablePosition {
            variable,
            position_variable,
        } => variable.capacity() + position_variable.capacity(),
        Xslt10ConcatPart::Path(path)
        | Xslt10ConcatPart::SumPath(path)
        | Xslt10ConcatPart::GeneratedNodeIdentity(path) => path.known_owned_capacity_bytes(),
        Xslt10ConcatPart::QualifiedGeneratedIdentity(path) => path.known_owned_capacity_bytes(),
        Xslt10ConcatPart::PathSubstring(expression) => {
            size_of_val(expression.as_ref()) + expression.path.known_owned_capacity_bytes()
        }
        Xslt10ConcatPart::ComposedString(expression) => {
            size_of_val(expression.as_ref()) + composed_string_owned(expression)
        }
    })
}

fn composed_string_owned(
    value: &crate::xslt::golden_semantics_experiment::Xslt10ComposedString,
) -> usize {
    use crate::xslt::golden_semantics_experiment::Xslt10ComposedString;
    match value {
        Xslt10ComposedString::Path(path) => path.known_owned_capacity_bytes(),
        Xslt10ComposedString::After { source, delimiter } => {
            size_of_val(source.as_ref()) + composed_string_owned(source) + delimiter.capacity()
        }
        Xslt10ComposedString::Substring {
            source,
            start,
            length,
        } => {
            size_of_val(source.as_ref())
                + composed_string_owned(source)
                + size_of_val(start.as_ref())
                + string_bound_owned(start)
                + length.as_ref().map_or(0, |value| {
                    size_of_val(value.as_ref()) + string_bound_owned(value)
                })
        }
    }
}

fn string_bound_owned(
    value: &crate::xslt::golden_semantics_experiment::Xslt10StringBound,
) -> usize {
    use crate::xslt::golden_semantics_experiment::Xslt10StringBound;
    match value {
        Xslt10StringBound::Literal(_) => 0,
        Xslt10StringBound::Length(value) => {
            size_of_val(value.as_ref()) + composed_string_owned(value)
        }
        Xslt10StringBound::Boolean(value) => {
            size_of_val(value.as_ref()) + boolean_expression_owned(value)
        }
        Xslt10StringBound::Multiply(left, right) => {
            size_of_val(left.as_ref())
                + string_bound_owned(left)
                + size_of_val(right.as_ref())
                + string_bound_owned(right)
        }
    }
}
