use std::collections::BTreeMap;

use crate::xdm::atomic_value_experiment::{AtomicValue, BuiltinAtomicType};
use crate::xdm::owned_tree_experiment::{
    Document, NodeId, NodeKind, SourceLocation, is_xml_whitespace_only,
};
use crate::xml::quick_xml_experiment::ExpandedName;
use crate::xpath::path_experiment::{PathFailure, parse_location_path};
use crate::xslt::golden_semantics_experiment::{
    BooleanExpression, CharacterMapDefinition, ConstructedAttribute, ConstructedElement,
    ConstructedNode, GlobalBinding, GlobalBindingDefault, GlobalBindingKind, Instruction,
    KeyDefinition, KeyUseExpression, LiteralAttributeValue, MatchPattern, MatchedTemplate,
    NamedTemplate, STANDARD_INITIAL_TEMPLATE_NAME, SourceWhitespacePolicy, StylesheetProgram,
    Template, TemplateParameter, TemplateParameterDefault, TemplatePriority, ValueExpression,
    Xslt10TextChoiceBranch,
};

#[path = "attribute_set_linker.rs"]
mod attribute_set_linker;
#[path = "decimal_format_compiler.rs"]
mod decimal_format_compiler;
#[path = "instruction_compiler.rs"]
mod instruction_compiler;
#[path = "match_boolean_predicate_compiler.rs"]
mod match_boolean_predicate_compiler;
#[path = "match_sequence_predicate_compiler.rs"]
mod match_sequence_predicate_compiler;
#[path = "mode_declaration_compiler.rs"]
mod mode_declaration_compiler;
#[path = "namespace_alias_compiler.rs"]
mod namespace_alias_compiler;
#[path = "output_compiler.rs"]
mod output_compiler;
#[path = "stylesheet_module_compiler.rs"]
mod stylesheet_module_compiler;
#[path = "stylesheet_preprocessing.rs"]
pub(crate) mod stylesheet_preprocessing;
#[path = "stylesheet_validation.rs"]
mod stylesheet_validation;
#[path = "template_declaration_compiler.rs"]
mod template_declaration_compiler;
#[path = "template_pattern_compiler.rs"]
mod template_pattern_compiler;
#[path = "variable_filtered_path_compiler.rs"]
mod variable_filtered_path_compiler;
#[path = "xslt10_global_constructor_compiler.rs"]
mod xslt10_global_constructor_compiler;

#[cfg(test)]
#[path = "global_constructor_reference.rs"]
pub(crate) mod global_constructor_reference;

pub(crate) use instruction_compiler::compile_selected_legacy_import_module;
pub(crate) use instruction_compiler::compile_selected_legacy_include_module;
pub(crate) use instruction_compiler::compile_selected_legacy_mixed_module;
#[cfg(test)]
pub(crate) use instruction_compiler::compile_selected_legacy_resolved_chain_for_test;
pub(crate) use instruction_compiler::compile_selected_legacy_resolved_pair;
pub(crate) use stylesheet_module_compiler::{
    StylesheetDependencyKind, compile_stylesheet_with_import_and_include,
    compile_stylesheet_with_imported_and_included_programs_at,
    compile_stylesheet_with_imported_programs_at, compile_stylesheet_with_imports,
    compile_stylesheet_with_included_programs_at,
    compile_stylesheet_with_single_imported_program_at, compile_stylesheet_with_single_include,
    compile_stylesheet_with_single_include_program_at,
    compile_stylesheet_with_two_included_programs_at, discovered_stylesheet_dependencies_at,
    validate_import_order_at,
};
#[cfg(test)]
pub(crate) use stylesheet_module_compiler::{
    compile_stylesheet_with_imported_and_included_programs_at_in_context,
    compile_stylesheet_with_imported_programs_at_in_context,
    compile_stylesheet_with_imports_in_context,
    compile_stylesheet_with_included_programs_at_in_context,
    compile_stylesheet_with_single_imported_program_at_in_context,
};
use stylesheet_validation::validate_named_template_references;
use template_declaration_compiler::compile_top_level_template;
use template_pattern_compiler::compile_match_pattern;

use instruction_compiler::{
    compile_comment, compile_literal_result_attributes, compile_processing_instruction,
    compile_sequence_excluding_with_bindings, compile_text, literal_result_namespaces,
    parse_template_modes, validate_exclude_result_prefixes, validate_extension_element_prefixes,
};
use mode_declaration_compiler::{
    validate_mode_declaration as validate_mode, validate_same_precedence_mode_declaration_conflicts,
};
pub(super) use output_compiler::default_output_settings;
pub(crate) use output_compiler::selected_legacy_output_limitation;
use output_compiler::{compile_output, merge_output};

pub(super) const XSLT_NAMESPACE: &str = "http://www.w3.org/1999/XSL/Transform";
const XML_SCHEMA_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CompileCategory {
    Invalid,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CompileFailure {
    pub(crate) code: &'static str,
    pub(crate) category: CompileCategory,
    pub(crate) detail: String,
    pub(crate) location: SourceLocation,
}

pub(crate) fn compile_stylesheet(document: &Document) -> Result<StylesheetProgram, CompileFailure> {
    let root = document_element(document)?;
    compile_stylesheet_at(document, root)
}

/// AR-0030 body-lowering probe only. This is not global declaration admission,
/// module linking, or a second sequence compiler. The caller supplies the
/// effective stylesheet document selected by its compilation profile.
#[cfg(test)]
pub(crate) fn compile_global_constructor_reference(
    document: &Document,
    declaration: NodeId,
) -> Result<Vec<Instruction>, CompileFailure> {
    instruction_compiler::compile_sequence(document, declaration)
}

pub(crate) fn compile_stylesheet_at(
    document: &Document,
    root: NodeId,
) -> Result<StylesheetProgram, CompileFailure> {
    if !document.name(root).is_some_and(|name| {
        name.namespace.as_deref() == Some(XSLT_NAMESPACE)
            && matches!(name.local.as_str(), "stylesheet" | "transform")
    }) {
        return stylesheet_module_compiler::compile_simplified_stylesheet_at(document, root);
    }
    let mut program = compile_stylesheet_at_excluding_unvalidated(document, root, &[])?;
    finalize_decimal_formats(&mut program)?;
    finalize_attribute_sets(&mut program)?;
    finalize_character_maps(&mut program)?;
    validate_named_template_references(&program)?;
    Ok(program)
}

pub(crate) fn compile_stylesheet_module_at_unlinked(
    document: &Document,
    root: NodeId,
) -> Result<StylesheetProgram, CompileFailure> {
    if document.name(root).is_some_and(|name| {
        name.namespace.as_deref() == Some(XSLT_NAMESPACE)
            && matches!(name.local.as_str(), "stylesheet" | "transform")
    }) {
        compile_stylesheet_at_excluding_unvalidated(document, root, &[])
    } else {
        stylesheet_module_compiler::compile_simplified_stylesheet_at(document, root)
    }
}

pub(super) fn compile_stylesheet_excluding_unvalidated(
    document: &Document,
    excluded_top_level: &[NodeId],
) -> Result<StylesheetProgram, CompileFailure> {
    let root = document_element(document)?;
    compile_stylesheet_at_excluding_unvalidated(document, root, excluded_top_level)
}

pub(super) fn compile_stylesheet_at_excluding_unvalidated(
    document: &Document,
    root: NodeId,
    excluded_top_level: &[NodeId],
) -> Result<StylesheetProgram, CompileFailure> {
    compile_stylesheet_at_excluding_with_template_lowerer(
        document,
        root,
        excluded_top_level,
        &mut compile_template,
    )
}

#[allow(
    clippy::too_many_lines,
    reason = "single-document top-level composition remains one cohesive compiler responsibility"
)]
fn compile_stylesheet_at_excluding_with_template_lowerer(
    document: &Document,
    root: NodeId,
    excluded_top_level: &[NodeId],
    lower_template: &mut impl FnMut(&Document, NodeId) -> Result<Template, CompileFailure>,
) -> Result<StylesheetProgram, CompileFailure> {
    compile_stylesheet_with_validation_and_template_lowerer(
        document,
        root,
        excluded_top_level,
        &mut validate_declared_version,
        lower_template,
    )
}

#[allow(
    clippy::too_many_lines,
    reason = "single-document top-level composition remains one cohesive compiler responsibility"
)]
fn compile_stylesheet_with_validation_and_template_lowerer(
    document: &Document,
    root: NodeId,
    excluded_top_level: &[NodeId],
    validate_version: &mut impl FnMut(&Document, NodeId, &str) -> Result<(), CompileFailure>,
    lower_template: &mut impl FnMut(&Document, NodeId) -> Result<Template, CompileFailure>,
) -> Result<StylesheetProgram, CompileFailure> {
    compile_stylesheet_with_declaration_lowerers(
        document,
        root,
        excluded_top_level,
        validate_version,
        lower_template,
        &mut compile_output,
        &mut compile_named_template,
        &mut compile_global_binding,
    )
}

#[allow(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    reason = "shared single-document declaration composition"
)]
fn compile_stylesheet_with_declaration_lowerers(
    document: &Document,
    root: NodeId,
    excluded_top_level: &[NodeId],
    validate_version: &mut impl FnMut(&Document, NodeId, &str) -> Result<(), CompileFailure>,
    lower_template: &mut impl FnMut(&Document, NodeId) -> Result<Template, CompileFailure>,
    lower_output: &mut impl FnMut(
        &Document,
        NodeId,
        &str,
        bool,
    ) -> Result<output_compiler::OutputDeclaration, CompileFailure>,
    lower_named: &mut impl FnMut(&Document, NodeId, &str) -> Result<NamedTemplate, CompileFailure>,
    lower_global: &mut impl FnMut(
        &Document,
        NodeId,
        GlobalBindingKind,
    ) -> Result<GlobalBinding, CompileFailure>,
) -> Result<StylesheetProgram, CompileFailure> {
    require_stylesheet_root(document, root)?;
    let declared_version = required_attribute(document, root, None, "version")?.to_owned();
    validate_version(document, root, &declared_version)?;
    validate_stylesheet_root_controls(document, root)?;
    let default_initial_mode = optional_attribute(document, root, None, "default-mode")
        .map(str::trim)
        .map(|mode| match mode {
            "#unnamed" => Ok(None),
            mode => instruction_compiler::parse_mode(document, root, mode).map(Some),
        })
        .transpose()?
        .flatten();
    let top_level_children = meaningful_children(document, root)
        .into_iter()
        .filter(|child| !excluded_top_level.contains(child))
        .collect::<Vec<_>>();
    if let Some(child) = top_level_children
        .iter()
        .copied()
        .find(|child| document.kind(*child) != NodeKind::Element)
    {
        return Err(invalid(
            "FXST0008",
            "non-whitespace text is not permitted at stylesheet top level",
            document.location(child),
        ));
    }
    validate_same_precedence_mode_declaration_conflicts(document, &top_level_children)?;

    let mut output = None;
    let mut named_output_names = Vec::new();
    let mut source_whitespace = WhitespacePolicyBuilder::default();
    let mut modes = CompiledModes::default();
    let mut root_template = None;
    let mut root_template_modes = Vec::new();
    let mut matched_templates = Vec::new();
    let mut named_templates = Vec::new();
    let mut global_bindings = Vec::new();
    let mut global_binding_locations = Vec::new();
    let mut character_maps = Vec::new();
    let mut decimal_formats = decimal_format_compiler::DecimalFormats::default();
    let mut namespace_aliases = Vec::new();
    let mut attribute_set_declarations = Vec::new();
    let mut key_definitions = Vec::new();
    for (child_index, child) in top_level_children.iter().copied().enumerate() {
        let Some(name) = document.name(child) else {
            continue;
        };
        match (name.namespace.as_deref(), name.local.as_str()) {
            (Some(XSLT_NAMESPACE), "output") => {
                let allow_superseded_xslt10_extension_method = declared_version == "1.0"
                    && optional_attribute(document, child, None, "name").is_none()
                    && top_level_children[child_index + 1..]
                        .iter()
                        .copied()
                        .any(|later| {
                            is_xslt_element(document, later, "output")
                                && optional_attribute(document, later, None, "name").is_none()
                                && optional_attribute(document, later, None, "method").is_some_and(
                                    |method| {
                                        matches!(method.trim(), "xml" | "html" | "text" | "xhtml")
                                    },
                                )
                        });
                let declaration = lower_output(
                    document,
                    child,
                    &declared_version,
                    allow_superseded_xslt10_extension_method,
                )?;
                if let Some(name) = &declaration.name {
                    if named_output_names.contains(name) {
                        return Err(unsupported(
                            "FXST1055",
                            "merging duplicate named output declarations is outside the private slice",
                            document.location(child),
                        ));
                    }
                    if !declaration.character_map_names.is_empty() {
                        return Err(unsupported(
                            "FXST1056",
                            "character maps on unused named output declarations are outside the private slice",
                            document.location(child),
                        ));
                    }
                    named_output_names.push(name.clone());
                } else {
                    output = Some(match output {
                        Some(existing) => {
                            merge_output(existing, declaration, declared_version == "1.0")?
                        }
                        None => declaration,
                    });
                }
            }
            (Some(XSLT_NAMESPACE), "template") => {
                compile_top_level_template(
                    document,
                    child,
                    &mut root_template,
                    &mut root_template_modes,
                    &mut matched_templates,
                    &mut named_templates,
                    lower_template,
                    lower_named,
                )?;
            }
            (Some(XSLT_NAMESPACE), "mode") => {
                modes.push(validate_mode(document, child, &declared_version)?);
            }
            (Some(XSLT_NAMESPACE), "character-map") => {
                character_maps.push(compile_character_map(document, child)?);
            }
            (Some(XSLT_NAMESPACE), "namespace-alias") => {
                namespace_alias_compiler::compile_declaration(
                    document,
                    child,
                    &mut namespace_aliases,
                )?;
            }
            (Some(XSLT_NAMESPACE), "decimal-format") => {
                decimal_format_compiler::compile_declaration(
                    document,
                    child,
                    &mut decimal_formats,
                )?;
            }
            (Some(XSLT_NAMESPACE), "attribute-set") => {
                attribute_set_declarations.push(
                    instruction_compiler::compile_attribute_set_declaration(document, child)?,
                );
            }
            (Some(XSLT_NAMESPACE), "key") => {
                key_definitions.push(compile_key_definition(document, child)?);
            }
            (Some(XSLT_NAMESPACE), "strip-space") => {
                ensure_only_attributes(document, child, &["elements"], "xsl:strip-space")?;
                ensure_no_meaningful_children(document, child, "xsl:strip-space")?;
                let elements = required_attribute(document, child, None, "elements")?;
                source_whitespace.apply(document, child, elements, true)?;
            }
            (Some(XSLT_NAMESPACE), "preserve-space") => {
                ensure_only_attributes(document, child, &["elements"], "xsl:preserve-space")?;
                ensure_no_meaningful_children(document, child, "xsl:preserve-space")?;
                let elements = required_attribute(document, child, None, "elements")?;
                source_whitespace.apply(document, child, elements, false)?;
            }
            (Some(XSLT_NAMESPACE), "variable" | "param") => {
                let kind = if name.local == "variable" {
                    GlobalBindingKind::Variable
                } else {
                    GlobalBindingKind::Parameter
                };
                let binding = lower_global(document, child, kind)?;
                if global_bindings
                    .iter()
                    .any(|existing: &GlobalBinding| existing.name == binding.name)
                {
                    return Err(invalid(
                        "FXST0022",
                        format!("duplicate global binding: ${}", binding.name),
                        document.location(child),
                    ));
                }
                global_binding_locations.push(document.location(child).clone());
                global_bindings.push(binding);
            }
            (Some(XSLT_NAMESPACE), _)
                if is_xslt10_forward_compatible_version(&declared_version) => {}
            (Some(XSLT_NAMESPACE), local) => {
                return Err(unsupported(
                    "FXST1002",
                    format!("unsupported top-level XSLT declaration: xsl:{local}"),
                    document.location(child),
                ));
            }
            (Some(_), _) => {}
            (None, _) => {
                return Err(invalid(
                    "FXST1003",
                    "a non-XSLT top-level element must have a non-null namespace URI",
                    document.location(child),
                ));
            }
        }
    }
    order_global_dependencies(&mut global_bindings, &global_binding_locations)?;
    let output_character_map_names = output
        .as_ref()
        .map(|declaration| declaration.character_map_names.clone())
        .unwrap_or_default();
    let output_character_map_location = output.as_ref().and_then(|declaration| {
        (!declaration.character_map_names.is_empty()).then(|| declaration.location.clone())
    });
    let output_specified_properties: Vec<String> = output
        .as_ref()
        .map(|declaration| declaration.specified.iter().cloned().collect())
        .unwrap_or_default();

    let output_same_precedence_properties = output_specified_properties.clone();
    let mut program = StylesheetProgram {
        processor: crate::xslt::golden_semantics_experiment::ProcessorPolicyStamp::DeclarationDrivenBaseline,
        preprocessing:
            crate::xslt::golden_semantics_experiment::StylesheetPreprocessingStamp::ModernBaseline,
        declared_version,
        default_initial_mode,
        source_whitespace: source_whitespace.finish(),
        typed_mode_requirements: modes.typed,
        private_initial_modes: modes.private_initial,
        mode_policies: modes.policies,
        output: output.map_or_else(default_output_settings, |declaration| declaration.settings),
        output_specified_properties,
        output_same_precedence_properties,
        character_maps,
        decimal_formats: decimal_formats.into_definitions(),
        output_character_map_names,
        output_character_map_location,
        attribute_set_declarations,
        key_definitions,
        root_template,
        root_template_modes,
        matched_templates,
        named_templates,
        global_bindings,
    };
    namespace_alias_compiler::apply(&mut program, &namespace_aliases);
    Ok(program)
}

#[derive(Default)]
struct WhitespacePolicyBuilder {
    declarations: WhitespaceDeclarationKinds,
    wildcard_strip: Option<bool>,
    stripped_names: Vec<ExpandedName>,
    preserved_names: Vec<ExpandedName>,
    stripped_namespaces: Vec<String>,
    preserved_namespaces: Vec<String>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum WhitespaceDeclarationKinds {
    #[default]
    None,
    Strip,
    Preserve,
    Mixed,
}

impl WhitespacePolicyBuilder {
    fn apply(
        &mut self,
        document: &Document,
        element: NodeId,
        elements: &str,
        strip: bool,
    ) -> Result<(), CompileFailure> {
        self.declarations = match (self.declarations, strip) {
            (WhitespaceDeclarationKinds::None, true) => WhitespaceDeclarationKinds::Strip,
            (WhitespaceDeclarationKinds::None, false) => WhitespaceDeclarationKinds::Preserve,
            (WhitespaceDeclarationKinds::Strip, false)
            | (WhitespaceDeclarationKinds::Preserve, true) => WhitespaceDeclarationKinds::Mixed,
            (existing, _) => existing,
        };
        let tests = compile_whitespace_name_tests(document, element, elements)?;
        for test in tests {
            match test {
                WhitespaceNameTest::Wildcard => self.wildcard_strip = Some(strip),
                WhitespaceNameTest::Namespace(namespace) => {
                    let (selected, displaced) = if strip {
                        (
                            &mut self.stripped_namespaces,
                            &mut self.preserved_namespaces,
                        )
                    } else {
                        (
                            &mut self.preserved_namespaces,
                            &mut self.stripped_namespaces,
                        )
                    };
                    displaced.retain(|candidate| candidate != &namespace);
                    if !selected.contains(&namespace) {
                        selected.push(namespace);
                    }
                }
                WhitespaceNameTest::Exact(name) => {
                    let (selected, displaced) = if strip {
                        (&mut self.stripped_names, &mut self.preserved_names)
                    } else {
                        (&mut self.preserved_names, &mut self.stripped_names)
                    };
                    displaced.retain(|candidate| candidate != &name);
                    if !selected.contains(&name) {
                        selected.push(name);
                    }
                }
            }
        }
        Ok(())
    }

    fn finish(self) -> SourceWhitespacePolicy {
        if self.declarations == WhitespaceDeclarationKinds::Mixed
            || !self.stripped_namespaces.is_empty()
            || !self.preserved_namespaces.is_empty()
        {
            return SourceWhitespacePolicy::Mixed {
                strip_all: self.wildcard_strip == Some(true),
                stripped_names: self.stripped_names,
                preserved_names: self.preserved_names,
                stripped_namespaces: self.stripped_namespaces,
                preserved_namespaces: self.preserved_namespaces,
            };
        }
        if self.declarations == WhitespaceDeclarationKinds::Strip {
            if self.wildcard_strip == Some(true) {
                SourceWhitespacePolicy::StripAllElementWhitespace
            } else {
                SourceWhitespacePolicy::StripExpandedNames(self.stripped_names)
            }
        } else if self.declarations == WhitespaceDeclarationKinds::Preserve {
            if self.wildcard_strip == Some(false) {
                SourceWhitespacePolicy::PreserveAllDeclared
            } else {
                SourceWhitespacePolicy::PreserveExpandedNames(self.preserved_names)
            }
        } else {
            SourceWhitespacePolicy::Preserve
        }
    }
}

enum WhitespaceNameTest {
    Wildcard,
    Namespace(String),
    Exact(ExpandedName),
}

fn compile_whitespace_name_tests(
    document: &Document,
    element: NodeId,
    elements: &str,
) -> Result<Vec<WhitespaceNameTest>, CompileFailure> {
    let mut tests = Vec::new();
    for lexical in elements.split_whitespace() {
        if lexical == "*" {
            tests.push(WhitespaceNameTest::Wildcard);
            continue;
        }
        if let Some(prefix) = lexical.strip_suffix(":*") {
            if !is_ascii_ncname(prefix) {
                return Err(invalid(
                    "XTSE0020",
                    format!("invalid namespace wildcard in xsl:strip-space elements: {lexical}"),
                    document.location(element),
                ));
            }
            let namespace = namespace_for_prefix(document, element, prefix)
                .ok_or_else(|| {
                    invalid(
                        "XTSE0280",
                        format!("unbound prefix in xsl:strip-space elements: {lexical}"),
                        document.location(element),
                    )
                })?
                .to_owned();
            if !tests.iter().any(
                |test| matches!(test, WhitespaceNameTest::Namespace(candidate) if candidate == &namespace),
            ) {
                tests.push(WhitespaceNameTest::Namespace(namespace));
            }
            continue;
        }
        let name = compile_expanded_qname(document, element, lexical, "xsl:strip-space elements")?;
        if !tests
            .iter()
            .any(|test| matches!(test, WhitespaceNameTest::Exact(candidate) if candidate == &name))
        {
            tests.push(WhitespaceNameTest::Exact(name));
        }
    }
    if tests.is_empty() {
        return Err(invalid(
            "XTSE0280",
            "xsl:strip-space elements must contain at least one NameTest",
            document.location(element),
        ));
    }
    Ok(tests)
}

pub(super) fn finalize_decimal_formats(
    program: &mut StylesheetProgram,
) -> Result<(), CompileFailure> {
    let declarations = program.decimal_formats.clone();
    decimal_format_compiler::apply(program, &declarations)
}

pub(crate) fn finalize_attribute_sets(
    program: &mut StylesheetProgram,
) -> Result<(), CompileFailure> {
    attribute_set_linker::link(program)
}

fn compile_key_definition(
    document: &Document,
    element: NodeId,
) -> Result<KeyDefinition, CompileFailure> {
    ensure_only_attributes(document, element, &["name", "match", "use"], "xsl:key")?;
    ensure_no_meaningful_children(document, element, "xsl:key")?;
    let name = compile_expanded_qname(
        document,
        element,
        required_attribute(document, element, None, "name")?,
        "xsl:key name",
    )?;
    let lexical_match = required_attribute(document, element, None, "match")?;
    let (match_pattern, _) = compile_match_pattern(document, element, lexical_match)?;
    let lexical_use = required_attribute(document, element, None, "use")?;
    if contains_xpath_variable_or_key_call(lexical_use) {
        return Err(invalid(
            "XTSE1205",
            "xsl:key use must not contain a variable reference or call key()",
            document.location(element),
        ));
    }
    let use_expression = if let Some(literal) = xpath_string_literal(lexical_use) {
        KeyUseExpression::LiteralString(literal.to_owned())
    } else if let Some(expression) =
        compile_xslt10_key_concat(document, element, lexical_use, document.location(element))?
    {
        KeyUseExpression::Xslt10Concat(expression)
    } else if let Some(alternatives) = instruction_compiler::split_top_level_union(lexical_use) {
        let alternatives = alternatives
            .into_iter()
            .map(str::trim)
            .map(|alternative| {
                crate::xpath::path_experiment::parse_xslt10_location_path(
                    alternative,
                    document.location(element).clone(),
                )
                .map_err(map_path_failure)
            })
            .collect::<Result<Vec<_>, _>>()?;
        KeyUseExpression::PathUnion(alternatives)
    } else if let Some(path) =
        crate::xpath::constant_numeric_experiment::number_function_call(lexical_use)
    {
        KeyUseExpression::NumberPath(
            crate::xpath::path_experiment::parse_xslt10_location_path(
                path,
                document.location(element).clone(),
            )
            .map_err(map_path_failure)?,
        )
    } else {
        KeyUseExpression::LocationPath(
            crate::xpath::path_experiment::parse_xslt10_location_path(
                lexical_use,
                document.location(element).clone(),
            )
            .map_err(map_path_failure)?,
        )
    };
    Ok(KeyDefinition {
        name,
        match_pattern,
        use_expression,
        location: document.location(element).clone(),
    })
}

fn compile_xslt10_key_concat(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<
    Option<Box<crate::xslt::golden_semantics_experiment::Xslt10ConcatExpression>>,
    CompileFailure,
> {
    if !instruction_compiler::uses_xslt10_compatibility(document, element) {
        return Ok(None);
    }
    let Some(expression) = instruction_compiler::value_expression_compiler::compile_xslt10_concat(
        document, element, expression, location,
    )?
    else {
        return Ok(None);
    };
    if !expression.parts.iter().all(|part| {
        matches!(
            part,
            crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::Literal(_)
                | crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::Path(_)
        )
    }) {
        return Ok(None);
    }
    Ok(Some(Box::new(expression)))
}

fn contains_xpath_variable_or_key_call(expression: &str) -> bool {
    let mut quote = None;
    for (offset, character) in expression.char_indices() {
        if matches!(character, '\'' | '"') {
            if quote == Some(character) {
                quote = None;
            } else if quote.is_none() {
                quote = Some(character);
            }
        } else if quote.is_none() && (character == '$' || expression[offset..].starts_with("key("))
        {
            return true;
        }
    }
    false
}

fn compile_character_map(
    document: &Document,
    element: NodeId,
) -> Result<CharacterMapDefinition, CompileFailure> {
    let Some(name) = optional_attribute(document, element, None, "name") else {
        return Err(invalid(
            "XTSE0010",
            "xsl:character-map requires a name attribute",
            document.location(element),
        ));
    };
    let name = compile_expanded_qname(document, element, name, "xsl:character-map name")?;
    ensure_only_attributes(
        document,
        element,
        &["name", "use-character-maps"],
        "xsl:character-map",
    )?;
    let referenced_map_names = optional_attribute(document, element, None, "use-character-maps")
        .map(|value| {
            let names: Vec<_> = value.split_whitespace().collect();
            if names.is_empty() {
                return Err(invalid(
                    "XTSE0020",
                    "xsl:character-map use-character-maps must not be empty",
                    document.location(element),
                ));
            }
            names
                .into_iter()
                .map(|name| {
                    compile_expanded_qname(
                        document,
                        element,
                        name,
                        "xsl:character-map use-character-maps",
                    )
                })
                .collect()
        })
        .transpose()?
        .unwrap_or_default();
    let children = meaningful_children(document, element);
    let mut entries = Vec::new();
    for child in children {
        if !is_xslt_element(document, child, "output-character") {
            return Err(unsupported(
                "FXST1047",
                "character-map children must be xsl:output-character",
                document.location(child),
            ));
        }
        ensure_only_attributes(
            document,
            child,
            &["character", "string"],
            "xsl:output-character",
        )?;
        ensure_no_meaningful_children(document, child, "xsl:output-character")?;
        let lexical = required_attribute(document, child, None, "character")?;
        let mut characters = lexical.chars();
        let character = characters
            .next()
            .filter(|_| characters.next().is_none())
            .ok_or_else(|| {
                invalid(
                    "XTSE0020",
                    "output-character requires exactly one character",
                    document.location(child),
                )
            })?;
        let replacement = required_attribute(document, child, None, "string")?.to_owned();
        entries.push((character, replacement));
    }
    Ok(CharacterMapDefinition {
        name,
        referenced_map_names,
        entries,
        location: document.location(element).clone(),
    })
}

pub(super) fn compile_expanded_qname(
    document: &Document,
    element: NodeId,
    lexical: &str,
    role: &str,
) -> Result<ExpandedName, CompileFailure> {
    let (prefix, local) = lexical
        .split_once(':')
        .map_or((None, lexical), |(prefix, local)| (Some(prefix), local));
    if !is_ascii_ncname(local)
        || prefix.is_some_and(|prefix| !is_ascii_ncname(prefix))
        || local.contains(':')
    {
        return Err(invalid(
            "XTSE0020",
            format!("invalid QName for {role}: {lexical}"),
            document.location(element),
        ));
    }
    let namespace = if let Some(prefix) = prefix {
        namespace_for_prefix(document, element, prefix)
            .ok_or_else(|| {
                invalid(
                    "XTSE0280",
                    format!("unbound prefix in {role}: {lexical}"),
                    document.location(element),
                )
            })?
            .to_owned()
    } else {
        String::new()
    };
    Ok(ExpandedName {
        namespace: (!namespace.is_empty()).then_some(namespace),
        local: local.to_owned(),
    })
}

fn namespace_for_prefix<'a>(
    document: &'a Document,
    element: NodeId,
    prefix: &str,
) -> Option<&'a str> {
    let mut current = Some(element);
    while let Some(node) = current {
        if let Some(binding) = document
            .namespace_declarations(node)
            .iter()
            .find(|binding| binding.prefix.as_deref() == Some(prefix))
        {
            return Some(binding.namespace.as_str());
        }
        current = document.parent(node);
    }
    None
}

fn resolved_character_map(
    map: &CharacterMapDefinition,
    maps: &[CharacterMapDefinition],
) -> Result<Vec<(char, String)>, CompileFailure> {
    let mut resolved = BTreeMap::new();
    for reference in &map.referenced_map_names {
        let referenced = maps
            .iter()
            .find(|candidate| &candidate.name == reference)
            .ok_or_else(|| invalid("XTSE1590", "unknown character map", &map.location))?;
        if !referenced.referenced_map_names.is_empty() {
            return Err(unsupported(
                "FXST1047",
                "character-map composition chains remain outside the first composition slice",
                &map.location,
            ));
        }
        merge_character_map_entries(&mut resolved, &referenced.entries);
    }
    merge_character_map_entries(&mut resolved, &map.entries);
    Ok(resolved.into_iter().collect())
}

pub(super) fn finalize_character_maps(
    program: &mut StylesheetProgram,
) -> Result<(), CompileFailure> {
    let mut output_character_map = BTreeMap::new();
    for name in &program.output_character_map_names {
        let map = program
            .character_maps
            .iter()
            .find(|map| map.name == *name)
            .ok_or_else(|| {
                invalid(
                    "XTSE1590",
                    "unknown character map",
                    program
                        .output_character_map_location
                        .as_ref()
                        .expect("character-map output reference retains its location"),
                )
            })?;
        let resolved = resolved_character_map(map, &program.character_maps)?;
        merge_character_map_entries(&mut output_character_map, &resolved);
    }
    program.output.character_map = output_character_map.into_iter().collect();
    Ok(())
}

fn merge_character_map_entries(target: &mut BTreeMap<char, String>, entries: &[(char, String)]) {
    for (character, replacement) in entries {
        target.insert(*character, replacement.clone());
    }
}

fn order_global_dependencies(
    bindings: &mut Vec<GlobalBinding>,
    locations: &[SourceLocation],
) -> Result<(), CompileFailure> {
    debug_assert_eq!(bindings.len(), locations.len());
    let mut pending: Vec<_> = std::mem::take(bindings)
        .into_iter()
        .zip(locations.iter().cloned())
        .collect();
    let mut ordered = Vec::with_capacity(pending.len());

    while !pending.is_empty() {
        let ready = pending.iter().position(|(binding, _)| {
            global_dependencies(&binding.default).all(|dependency| {
                !pending
                    .iter()
                    .any(|(candidate, _)| candidate.name == dependency)
            })
        });
        let Some(ready) = ready else {
            let (binding, location) = &pending[0];
            let dependency = global_dependencies(&binding.default)
                .find(|dependency| {
                    pending
                        .iter()
                        .any(|(candidate, _)| candidate.name == **dependency)
                })
                .expect("an unresolved dependency cycle retains one pending dependency");
            return Err(invalid(
                "XTDE0640",
                format!(
                    "circular global dependency includes ${} -> ${dependency}",
                    binding.name
                ),
                location,
            ));
        };
        let (binding, _) = pending.remove(ready);
        ordered.push(binding);
    }
    *bindings = ordered;
    Ok(())
}

pub(super) fn order_merged_global_dependencies(
    bindings: &mut Vec<GlobalBinding>,
    location: &SourceLocation,
) -> Result<(), CompileFailure> {
    let mut pending = std::mem::take(bindings);
    let mut ordered = Vec::with_capacity(pending.len());
    while !pending.is_empty() {
        let ready = pending.iter().position(|binding| {
            global_dependencies(&binding.default)
                .all(|dependency| !pending.iter().any(|candidate| candidate.name == dependency))
        });
        let Some(ready) = ready else {
            let binding = &pending[0];
            let dependency = global_dependencies(&binding.default)
                .find(|dependency| {
                    pending
                        .iter()
                        .any(|candidate| candidate.name == **dependency)
                })
                .expect("an unresolved merged cycle retains one pending dependency");
            return Err(invalid(
                "XTDE0640",
                format!(
                    "circular merged global dependency includes ${} -> ${dependency}",
                    binding.name
                ),
                location,
            ));
        };
        ordered.push(pending.remove(ready));
    }
    *bindings = ordered;
    Ok(())
}

fn global_dependencies(default: &GlobalBindingDefault) -> impl Iterator<Item = &str> {
    use crate::xslt::golden_semantics_experiment::Xslt10TemporaryTextPart;

    let mut dependencies = Vec::new();
    match default {
        GlobalBindingDefault::Variable(name) => dependencies.push(name.as_str()),
        GlobalBindingDefault::SourceVariablePath { variable, .. }
        | GlobalBindingDefault::Xslt10ConditionalText { variable, .. } => {
            dependencies.push(variable.as_str());
        }
        GlobalBindingDefault::Xslt10Concat(expression) => {
            dependencies.extend(expression.parts.iter().filter_map(|part| match part {
                crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::Variable(name) => {
                    Some(name.as_str())
                }
                crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::Literal(_)
                | crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::VariablePosition {
                    ..
                }
                | crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::Path(_)
                | crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::GeneratedNodeIdentity(_)
                | crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::QualifiedGeneratedIdentity(_)
                | crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::PathSubstring(_)
                | crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::ComposedString(_)
                | crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::SumPath(_)
                | crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::CurrentVariableLookup(_) => None,
            }));
        }
        GlobalBindingDefault::Xslt10TemporaryTextParts(parts) => {
            dependencies.extend(parts.iter().filter_map(|part| match part {
                Xslt10TemporaryTextPart::Variable(name) => Some(name.as_str()),
                Xslt10TemporaryTextPart::Text(_)
                | Xslt10TemporaryTextPart::Message(_)
                | Xslt10TemporaryTextPart::SourcePath(_) => None,
            }));
        }
        _ => {}
    }
    dependencies.into_iter()
}

#[derive(Default)]
struct CompiledModes {
    typed: Vec<crate::xslt::golden_semantics_experiment::TypedModeRequirement>,
    private_initial: Vec<crate::xslt::golden_semantics_experiment::PrivateInitialMode>,
    policies: Vec<crate::xslt::golden_semantics_experiment::ModePolicy>,
}

impl CompiledModes {
    fn push(&mut self, declaration: mode_declaration_compiler::CompiledModeDeclaration) {
        self.typed.extend(declaration.typed_requirement);
        self.private_initial
            .extend(declaration.private_initial_mode);
        self.policies.extend(declaration.policy);
    }
}

pub(super) fn require_stylesheet_root(
    document: &Document,
    root: NodeId,
) -> Result<(), CompileFailure> {
    if document.name(root).is_some_and(|name| {
        name.namespace.as_deref() == Some(XSLT_NAMESPACE)
            && matches!(name.local.as_str(), "stylesheet" | "transform")
    }) {
        Ok(())
    } else {
        Err(invalid(
            "FXST0009",
            "expected xsl:stylesheet or its xsl:transform synonym",
            document.location(root),
        ))
    }
}

pub(super) fn validate_declared_version(
    document: &Document,
    root: NodeId,
    value: &str,
) -> Result<(), CompileFailure> {
    let value = value.trim().strip_prefix('+').unwrap_or(value.trim());
    let mut point_seen = false;
    let mut digit_seen = false;
    let mut nonzero_seen = false;
    for character in value.chars() {
        if character == '.' && !point_seen {
            point_seen = true;
        } else if character.is_ascii_digit() {
            digit_seen = true;
            nonzero_seen |= character != '0';
        } else {
            return Err(invalid(
                "XTSE0110",
                "stylesheet version must be a positive decimal",
                document.location(root),
            ));
        }
    }
    if digit_seen && nonzero_seen {
        Ok(())
    } else {
        Err(invalid(
            "XTSE0110",
            "stylesheet version must be a positive decimal",
            document.location(root),
        ))
    }
}

pub(super) fn is_xslt10_forward_compatible_version(declared_version: &str) -> bool {
    declared_version
        .trim()
        .parse::<f64>()
        .is_ok_and(|version| version > 1.0 && version < 2.0)
}

fn validate_stylesheet_root_controls(
    document: &Document,
    root: NodeId,
) -> Result<(), CompileFailure> {
    if let Some(attribute) = document.attributes(root).iter().copied().find(|attribute| {
        document
            .name(*attribute)
            .is_some_and(|name| name.namespace.as_deref() == Some(XSLT_NAMESPACE))
    }) {
        let name = document
            .name(attribute)
            .expect("attribute nodes have expanded names");
        return Err(invalid(
            "XTSE0090",
            format!(
                "attribute xsl:{} is not permitted on xsl:stylesheet",
                name.local
            ),
            document.location(attribute),
        ));
    }
    validate_exclude_result_prefixes(document, root)?;
    validate_extension_element_prefixes(document, root)?;
    if optional_attribute(document, root, None, "mode").is_some() {
        return Err(invalid(
            "XTSE0090",
            "mode is not permitted on xsl:stylesheet",
            document.location(root),
        ));
    }
    Ok(())
}

fn compile_global_binding(
    document: &Document,
    element: NodeId,
    kind: GlobalBindingKind,
) -> Result<GlobalBinding, CompileFailure> {
    compile_global_binding_with(
        document,
        element,
        kind,
        global_constructor_admission::compile_default,
    )
}

#[path = "global_constructor_admission.rs"]
mod global_constructor_admission;

fn compile_global_binding_with(
    document: &Document,
    element: NodeId,
    kind: GlobalBindingKind,
    compile_default: impl FnOnce(
        &Document,
        NodeId,
        &str,
    ) -> Result<GlobalBindingDefault, CompileFailure>,
) -> Result<GlobalBinding, CompileFailure> {
    let label = match kind {
        GlobalBindingKind::Variable => "xsl:variable",
        GlobalBindingKind::Parameter => "xsl:param",
    };
    let allowed_attributes = match kind {
        GlobalBindingKind::Variable => &["name", "select", "as"][..],
        GlobalBindingKind::Parameter => &["name", "select", "required"][..],
    };
    ensure_only_attributes(document, element, allowed_attributes, label)?;
    let lexical_name = required_attribute(document, element, None, "name")?;
    let name = normalize_variable_qname(document, element, lexical_name).map_err(|_| {
        invalid(
            "FXST0023",
            format!("invalid global binding name: ${lexical_name}"),
            document.location(element),
        )
    })?;
    let required = match optional_attribute(document, element, None, "required") {
        None | Some("no") => false,
        Some("yes") => true,
        Some(value) => {
            return Err(invalid(
                "FXST0025",
                format!("invalid xsl:param required value: {value}"),
                document.location(element),
            ));
        }
    };
    if required
        && (optional_attribute(document, element, None, "select").is_some()
            || !is_xml_whitespace_only(&document.string_value(element)))
    {
        return Err(invalid(
            "FXST0026",
            "a required global parameter cannot declare a default value",
            document.location(element),
        ));
    }
    let default = compile_default(document, element, label)?;
    Ok(GlobalBinding {
        #[cfg(test)]
        declaration_reference: document.location(element).clone(),
        kind,
        name,
        required,
        default,
        import_precedence: 0,
    })
}

fn compile_global_default(
    document: &Document,
    element: NodeId,
    label: &str,
) -> Result<GlobalBindingDefault, CompileFailure> {
    let declared_type = optional_attribute(document, element, None, "as");
    if let Some(select) = optional_attribute(document, element, None, "select") {
        if let Some(declared_type) = declared_type {
            ensure_no_meaningful_children(document, element, label)?;
            return compile_typed_atomic_global(document, element, declared_type, select, true);
        }
        ensure_no_meaningful_children(document, element, label)?;
        if let Some(division) = compile_double_division_global(document, element, select)? {
            Ok(division)
        } else if let Some(atomic) = compile_atomic_constructor_global(document, element, select)? {
            Ok(atomic)
        } else if let Some((variable, path)) =
            compile_xslt10_source_variable_path_global(document, element, select)?
        {
            Ok(GlobalBindingDefault::SourceVariablePath { variable, path })
        } else if let Some(concat) = compile_xslt10_global_concat(document, element, select)? {
            Ok(concat)
        } else if let Some(variable) = compile_variable_global(select, document.location(element))?
        {
            Ok(variable)
        } else if let Some(value) = select
            .strip_prefix('\'')
            .and_then(|value| value.strip_suffix('\''))
        {
            Ok(GlobalBindingDefault::Text(value.to_owned()))
        } else if let Some(value) =
            crate::xpath::static_string_experiment::fold_string_with_compatibility(
                select,
                instruction_compiler::uses_xslt10_compatibility(document, element),
            )
        {
            Ok(GlobalBindingDefault::Text(value))
        } else if let Ok(value) = select.parse::<i64>() {
            Ok(GlobalBindingDefault::Integer(value))
        } else if let Some(boolean) = compile_untyped_boolean_global(select) {
            Ok(boolean)
        } else if let Some(value) = instruction_compiler::fold_static_atomic_arithmetic(
            select,
            instruction_compiler::uses_xslt10_compatibility(document, element),
        ) {
            Ok(GlobalBindingDefault::Atomic(value))
        } else if let Some(count) = compile_count_global(select, document.location(element))? {
            Ok(count)
        } else if let Some(number) = compile_xslt10_number_path_global(document, element, select)? {
            Ok(number)
        } else if let Some(value) =
            compile_xslt10_literal_document_global(document, element, select)?
        {
            Ok(value)
        } else if let Some(path) = select
            .strip_prefix("generate-id(")
            .and_then(|path| path.strip_suffix(')'))
        {
            Ok(GlobalBindingDefault::SourceNodeIdentity(
                parse_location_path(path.trim(), document.location(element).clone())
                    .map_err(map_path_failure)?,
            ))
        } else if select.trim_start().starts_with("QName(") {
            Err(unsupported(
                "FXXP1011",
                "QName construction is outside the admitted global expression slice",
                document.location(element),
            ))
        } else {
            Ok(GlobalBindingDefault::LocationPath(
                parse_location_path(select, document.location(element).clone())
                    .map_err(map_path_failure)?,
            ))
        }
    } else if document
        .children(element)
        .iter()
        .any(|node| document.kind(*node) == NodeKind::Element)
    {
        compile_content_global_default(document, element, declared_type)
    } else {
        if let Some(declared_type) = declared_type {
            return compile_typed_atomic_global(
                document,
                element,
                declared_type,
                document.string_value(element).as_str(),
                false,
            );
        }
        let value = text_only_global_constructor_value(document, element)?;
        if document.children(element).is_empty() {
            Ok(GlobalBindingDefault::Text(value))
        } else {
            Ok(GlobalBindingDefault::TemporaryText(value))
        }
    }
}

fn compile_xslt10_literal_document_global(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    if !instruction_compiler::uses_xslt10_compatibility(document, element) {
        return Ok(None);
    }
    compile_literal_document_global(document, element, expression)
}

fn compile_literal_document_global(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    let Some((reference, None, tail)) =
        instruction_compiler::parse_literal_document_call(expression.trim())
    else {
        return Ok(None);
    };
    if !tail.trim().is_empty() && !tail.starts_with('/') {
        return Ok(None);
    }
    let reference = crate::xslt::golden_semantics_experiment::DocumentRootReference {
        base: document.location(element).resource.clone(),
        reference: reference.to_owned(),
        descendant_name: None,
    };
    Ok(Some(if tail.trim().is_empty() {
        GlobalBindingDefault::Xslt10LiteralDocument(reference)
    } else {
        GlobalBindingDefault::Xslt10LiteralDocumentPath {
            reference,
            path: instruction_compiler::parse_copy_of_literal_document_path(
                document, element, tail,
            )?,
        }
    }))
}

fn compile_xslt10_global_concat(
    document: &Document,
    element: NodeId,
    select: &str,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    if !instruction_compiler::uses_xslt10_compatibility(document, element) {
        return Ok(None);
    }
    let Some(expression) = instruction_compiler::value_expression_compiler::compile_xslt10_concat(
        document,
        element,
        select,
        document.location(element),
    )?
    else {
        return Ok(None);
    };
    if !expression.parts.iter().all(|part| {
        matches!(
            part,
            crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::Literal(_)
                | crate::xslt::golden_semantics_experiment::Xslt10ConcatPart::Variable(_)
        )
    }) {
        return Ok(None);
    }
    Ok(Some(GlobalBindingDefault::Xslt10Concat(Box::new(
        expression,
    ))))
}

fn text_only_global_constructor_value(
    document: &Document,
    element: NodeId,
) -> Result<String, CompileFailure> {
    Ok(
        stylesheet_preprocessing::constructor_children(document, element)?
            .into_iter()
            .filter(|child| document.kind(*child) == NodeKind::Text)
            .map(|child| document.value(child).unwrap_or_default())
            .collect(),
    )
}

fn compile_xslt10_source_variable_path_global(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<(String, crate::xpath::path_experiment::LocationPath)>, CompileFailure> {
    let is_xslt10 = document.parent(element).is_some_and(|stylesheet| {
        optional_attribute(document, stylesheet, None, "version") == Some("1.0")
    });
    if !is_xslt10 {
        return Ok(None);
    }
    instruction_compiler::compile_xslt10_global_variable_path(
        document,
        element,
        expression,
        document.location(element),
    )
}

fn compile_xslt10_number_path_global(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    let is_xslt10 = document.parent(element).is_some_and(|stylesheet| {
        optional_attribute(document, stylesheet, None, "version") == Some("1.0")
    });
    if !is_xslt10 {
        return Ok(None);
    }
    let Some(argument) =
        crate::xpath::constant_numeric_experiment::number_function_call(expression)
    else {
        return Ok(None);
    };
    let argument = if argument.is_empty() { "." } else { argument };
    parse_location_path(argument, document.location(element).clone())
        .map(GlobalBindingDefault::Xslt10NumberLocationPath)
        .map(Some)
        .map_err(map_path_failure)
}

fn compile_content_global_default(
    document: &Document,
    element: NodeId,
    declared_type: Option<&str>,
) -> Result<GlobalBindingDefault, CompileFailure> {
    if declared_type.is_none()
        && let Some(select) =
            instruction_compiler::compile_xslt10_for_each_text_path(document, element)?
    {
        return Ok(GlobalBindingDefault::Xslt10ForEachText(select));
    }
    if let Some(text) = compile_xslt10_static_text_global(document, element, declared_type)? {
        return Ok(text);
    }
    if let Some(parts) =
        compile_xslt10_named_template_text_global(document, element, declared_type)?
    {
        return Ok(parts);
    }
    if let Some(tree) = xslt10_global_constructor_compiler::compile_static_local_tree(
        document,
        element,
        declared_type,
    )? {
        return Ok(tree);
    }
    if let Some(parts) = compile_xslt10_temporary_text_parts(document, element, declared_type)? {
        return Ok(parts);
    }
    if let Some(conditional) = compile_xslt10_conditional_text(document, element, declared_type)? {
        return Ok(conditional);
    }
    if let Some(temporary) = compile_parentless_temporary_node(document, element, declared_type)? {
        return Ok(temporary);
    }
    if let Some(tree) = xslt10_global_constructor_compiler::compile_source_value_tree(
        document,
        element,
        declared_type,
    )? {
        return Ok(tree);
    }
    let nodes = compile_constructed_nodes(document, element)?;
    if declared_type.is_some_and(|declared| declared != "element()")
        || declared_type == Some("element()")
            && !matches!(nodes.as_slice(), [ConstructedNode::Element(_)])
    {
        return Err(unsupported(
            "FXST1016",
            "the private typed global-variable slice requires one static node constructor matching its declared type",
            document.location(element),
        ));
    }
    Ok(GlobalBindingDefault::TemporaryTree(nodes))
}

fn compile_xslt10_static_text_global(
    document: &Document,
    element: NodeId,
    declared_type: Option<&str>,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    if declared_type.is_some() {
        return Ok(None);
    }
    instruction_compiler::compile_xslt10_static_text_tree(document, element)
        .map(|value| value.map(GlobalBindingDefault::TemporaryText))
}

fn compile_xslt10_named_template_text_global(
    document: &Document,
    element: NodeId,
    declared_type: Option<&str>,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    use crate::xslt::golden_semantics_experiment::Xslt10TemporaryTextPart;

    let Some(stylesheet) = document.parent(element) else {
        return Ok(None);
    };
    if declared_type.is_some()
        || optional_attribute(document, stylesheet, None, "version") != Some("1.0")
    {
        return Ok(None);
    }
    let children = stylesheet_preprocessing::constructor_children(document, element)?;
    let [call] = children.as_slice() else {
        return Ok(None);
    };
    if !is_xslt_element(document, *call, "call-template") {
        return Ok(None);
    }
    ensure_only_attributes(document, *call, &["name"], "xsl:call-template")?;
    ensure_no_meaningful_children(document, *call, "xsl:call-template")?;
    let called_name = normalize_named_template_name(
        document,
        *call,
        required_attribute(document, *call, None, "name")?,
    )?;
    let mut called_template = None;
    for candidate in document.children(stylesheet) {
        if !is_xslt_element(document, *candidate, "template") {
            continue;
        }
        let Some(name) = optional_attribute(document, *candidate, None, "name") else {
            continue;
        };
        if normalize_named_template_name(document, *candidate, name)? == called_name {
            called_template = Some(*candidate);
            break;
        }
    }
    let Some(called_template) = called_template else {
        return Ok(None);
    };
    let template_children =
        stylesheet_preprocessing::constructor_children(document, called_template)?;
    let [value_of] = template_children.as_slice() else {
        return Ok(None);
    };
    if !is_xslt_element(document, *value_of, "value-of") {
        return Ok(None);
    }
    ensure_only_attributes(document, *value_of, &["select"], "xsl:value-of")?;
    ensure_no_meaningful_children(document, *value_of, "xsl:value-of")?;
    let select = required_attribute(document, *value_of, None, "select")?.trim();
    let Some(variable) = select.strip_prefix('$') else {
        return Ok(None);
    };
    // A leading '$' does not make the entire expression a bare variable.
    // Decline this optimization; the shared expression compiler owns validity.
    let Ok(variable) = normalize_variable_qname(document, *value_of, variable) else {
        return Ok(None);
    };
    Ok(Some(GlobalBindingDefault::Xslt10TemporaryTextParts(vec![
        Xslt10TemporaryTextPart::Variable(variable),
    ])))
}

fn compile_xslt10_temporary_text_parts(
    document: &Document,
    element: NodeId,
    declared_type: Option<&str>,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    use crate::xslt::golden_semantics_experiment::Xslt10TemporaryTextPart;

    if declared_type.is_some()
        || !document.parent(element).is_some_and(|stylesheet| {
            optional_attribute(document, stylesheet, None, "version") == Some("1.0")
        })
    {
        return Ok(None);
    }
    let children = stylesheet_preprocessing::constructor_children(document, element)?;
    if children.is_empty()
        || !children
            .iter()
            .any(|child| is_xslt_element(document, *child, "value-of"))
        || !children.iter().all(|child| {
            document.kind(*child) == NodeKind::Text
                || is_xslt_element(document, *child, "value-of")
                || is_xslt_element(document, *child, "variable")
                || is_xslt_element(document, *child, "text")
                || is_xslt_element(document, *child, "message")
        })
    {
        return Ok(None);
    }
    let mut locals = BTreeMap::new();
    let mut parts = Vec::with_capacity(children.len());
    for child in children {
        if document.kind(child) == NodeKind::Text {
            parts.push(Xslt10TemporaryTextPart::Text(
                document.value(child).unwrap_or_default().to_owned(),
            ));
            continue;
        }
        if is_xslt_element(document, child, "text") {
            parts.push(Xslt10TemporaryTextPart::Text(
                instruction_compiler::compile_text_value(document, child)?,
            ));
            continue;
        }
        if is_xslt_element(document, child, "message") {
            let Some(value) = compile_xslt10_static_global_message(document, child)? else {
                return Ok(None);
            };
            parts.push(Xslt10TemporaryTextPart::Message(value));
            continue;
        }
        if is_xslt_element(document, child, "variable") {
            let Some((name, value)) =
                xslt10_global_constructor_compiler::compile_static_local(document, child)?
            else {
                return Ok(None);
            };
            if locals.insert(name.clone(), value).is_some() {
                return Err(invalid(
                    "FXST0017",
                    format!("duplicate local variable binding: ${name}"),
                    document.location(child),
                ));
            }
            continue;
        }
        ensure_only_attributes(document, child, &["select"], "xsl:value-of")?;
        ensure_no_meaningful_children(document, child, "xsl:value-of")?;
        let select = required_attribute(document, child, None, "select")?.trim();
        if let Some(value) = xpath_string_literal(select) {
            parts.push(Xslt10TemporaryTextPart::Text(value.to_owned()));
        } else if let Some(variable) = select.strip_prefix('$') {
            let Ok(variable) = normalize_variable_qname(document, child, variable) else {
                return Ok(None);
            };
            if let Some(value) = locals.get(&variable) {
                parts.push(Xslt10TemporaryTextPart::Text(value.clone()));
            } else {
                parts.push(Xslt10TemporaryTextPart::Variable(variable));
            }
        } else if let Ok(path) = parse_location_path(select, document.location(child).clone()) {
            parts.push(Xslt10TemporaryTextPart::SourcePath(path));
        } else {
            return Ok(None);
        }
    }
    Ok(Some(GlobalBindingDefault::Xslt10TemporaryTextParts(parts)))
}

fn compile_xslt10_static_global_message(
    document: &Document,
    element: NodeId,
) -> Result<Option<String>, CompileFailure> {
    ensure_only_attributes(document, element, &["terminate"], "xsl:message")?;
    if !matches!(
        optional_attribute(document, element, None, "terminate"),
        None | Some("no")
    ) {
        return Ok(None);
    }
    let instructions = instruction_compiler::compile_sequence(document, element)?;
    let mut value = String::new();
    for instruction in instructions {
        let Instruction::Text { value: part, .. } = instruction else {
            return Ok(None);
        };
        value.push_str(&part);
    }
    Ok(Some(value))
}

fn compile_xslt10_conditional_text(
    document: &Document,
    element: NodeId,
    declared_type: Option<&str>,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    if declared_type.is_some() {
        return Ok(None);
    }
    let children = stylesheet_preprocessing::constructor_children(document, element)?;
    let [choose] = children.as_slice() else {
        return Ok(None);
    };
    if !is_xslt_element(document, *choose, "choose") {
        return Ok(None);
    }
    ensure_only_attributes(document, *choose, &[], "xsl:choose")?;
    let branches = meaningful_children(document, *choose);
    let [when, otherwise] = branches.as_slice() else {
        return Ok(None);
    };
    if !is_xslt_element(document, *when, "when")
        || !is_xslt_element(document, *otherwise, "otherwise")
    {
        return Ok(None);
    }
    ensure_only_attributes(document, *when, &["test"], "xsl:when")?;
    ensure_only_attributes(document, *otherwise, &[], "xsl:otherwise")?;
    let test = required_attribute(document, *when, None, "test")?;
    let Some((left, right)) = test.split_once('=') else {
        return Ok(None);
    };
    let Some(variable) = left.trim().strip_prefix('$') else {
        return Ok(None);
    };
    let Some(expected) = xpath_string_literal(right.trim()) else {
        return Ok(None);
    };
    let variable = normalize_variable_qname(document, *when, variable).map_err(|_| {
        invalid(
            "FXXP0002",
            format!("invalid variable reference in global conditional: {test}"),
            document.location(*when),
        )
    })?;
    let Some(when_true) = static_xsl_text_child(document, *when)? else {
        return Ok(None);
    };
    let Some(when_false) = static_xsl_text_child(document, *otherwise)? else {
        return Ok(None);
    };
    Ok(Some(GlobalBindingDefault::Xslt10ConditionalText {
        variable,
        expected: expected.to_owned(),
        when_true,
        when_false,
    }))
}

fn static_xsl_text_child(
    document: &Document,
    parent: NodeId,
) -> Result<Option<String>, CompileFailure> {
    let children = stylesheet_preprocessing::constructor_children(document, parent)?;
    let [text] = children.as_slice() else {
        return Ok(None);
    };
    if !is_xslt_element(document, *text, "text") {
        return Ok(None);
    }
    ensure_only_attributes(document, *text, &[], "xsl:text")?;
    if stylesheet_preprocessing::constructor_children(document, *text)?
        .iter()
        .any(|child| document.kind(*child) != NodeKind::Text)
    {
        return Ok(None);
    }
    instruction_compiler::compile_text_value(document, *text).map(Some)
}

fn compile_variable_global(
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    let Some(variable) = expression.strip_prefix('$') else {
        return Ok(None);
    };
    if !is_ascii_ncname(variable) {
        return Err(invalid(
            "FXXP0002",
            format!("invalid variable reference: {expression}"),
            location,
        ));
    }
    Ok(Some(GlobalBindingDefault::Variable(variable.to_owned())))
}

fn compile_untyped_boolean_global(expression: &str) -> Option<GlobalBindingDefault> {
    let lexical = match expression.trim() {
        "true()" => "true",
        "false()" => "false",
        _ => return None,
    };
    Some(GlobalBindingDefault::Atomic(
        AtomicValue::from_validated_lexical(BuiltinAtomicType::Boolean, lexical),
    ))
}

fn compile_count_global(
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    let Some(path) = expression
        .trim()
        .strip_prefix("count(")
        .and_then(|path| path.strip_suffix(')'))
    else {
        return Ok(None);
    };
    parse_location_path(path.trim(), location.clone())
        .map(GlobalBindingDefault::CountLocationPath)
        .map(Some)
        .map_err(map_path_failure)
}

fn compile_typed_atomic_global(
    document: &Document,
    element: NodeId,
    declared_type: &str,
    expression_or_content: &str,
    is_select: bool,
) -> Result<GlobalBindingDefault, CompileFailure> {
    let Some((prefix, local)) = declared_type.split_once(':') else {
        return Err(unsupported_typed_global(document, element, declared_type));
    };
    if namespace_for_prefix(document, element, prefix) != Some(XML_SCHEMA_NAMESPACE) {
        return Err(unsupported_typed_global(document, element, declared_type));
    }
    let atomic_type = match local {
        "string" => BuiltinAtomicType::String,
        "untypedAtomic" => BuiltinAtomicType::UntypedAtomic,
        "boolean" => BuiltinAtomicType::Boolean,
        "integer" => BuiltinAtomicType::Integer,
        "double" => BuiltinAtomicType::Double,
        _ => return Err(unsupported_typed_global(document, element, declared_type)),
    };
    let lexical = if is_select {
        if atomic_type == BuiltinAtomicType::Boolean {
            match expression_or_content.trim() {
                "true()" => "true",
                "false()" => "false",
                _ => {
                    return Err(unsupported(
                        "FXST1016",
                        "the private typed boolean global slice requires true() or false()",
                        document.location(element),
                    ));
                }
            }
        } else {
            typed_atomic_select_lexical(document, element, local, expression_or_content)
                .ok_or_else(|| {
                    unsupported(
                        "FXST1016",
                        "the private typed atomic global slice requires a matching constructor or string literal",
                        document.location(element),
                    )
                })?
        }
    } else {
        expression_or_content
    };
    if !typed_atomic_lexical_is_admitted(atomic_type, lexical) {
        return Err(unsupported(
            "FXST1016",
            "the typed atomic global literal is outside the admitted lexical value space",
            document.location(element),
        ));
    }
    Ok(GlobalBindingDefault::Atomic(
        AtomicValue::from_validated_lexical(atomic_type, lexical),
    ))
}

fn typed_atomic_lexical_is_admitted(atomic_type: BuiltinAtomicType, lexical: &str) -> bool {
    match atomic_type {
        BuiltinAtomicType::String | BuiltinAtomicType::UntypedAtomic => true,
        BuiltinAtomicType::Integer => lexical.parse::<i64>().is_ok(),
        BuiltinAtomicType::Double => lexical.parse::<f64>().is_ok(),
        BuiltinAtomicType::Boolean => matches!(lexical, "true" | "false" | "1" | "0"),
        _ => false,
    }
}

fn compile_atomic_constructor_global(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    let Some((constructor, argument)) = expression.split_once('(') else {
        return Ok(None);
    };
    let Some(argument) = argument.strip_suffix(')') else {
        return Ok(None);
    };
    let Some((prefix, local)) = constructor.split_once(':') else {
        return Ok(None);
    };
    if namespace_for_prefix(document, element, prefix) != Some(XML_SCHEMA_NAMESPACE) {
        return Ok(None);
    }
    let atomic_type = match local {
        "string" => BuiltinAtomicType::String,
        "untypedAtomic" => BuiltinAtomicType::UntypedAtomic,
        "boolean" => BuiltinAtomicType::Boolean,
        "integer" => BuiltinAtomicType::Integer,
        "double" => BuiltinAtomicType::Double,
        _ => return Ok(None),
    };
    let Some(lexical) = xpath_string_literal(argument.trim()) else {
        return Ok(None);
    };
    if !typed_atomic_lexical_is_admitted(atomic_type, lexical) {
        return Err(unsupported(
            "FXST1016",
            "the atomic constructor literal is outside the admitted lexical value space",
            document.location(element),
        ));
    }
    Ok(Some(GlobalBindingDefault::Atomic(
        AtomicValue::from_validated_lexical(atomic_type, lexical),
    )))
}

fn compile_double_division_global(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    let Some((constructor, argument)) = expression.split_once('(') else {
        return Ok(None);
    };
    let Some(argument) = argument.strip_suffix(')') else {
        return Ok(None);
    };
    let Some((prefix, local)) = constructor.split_once(':') else {
        return Ok(None);
    };
    if local != "double"
        || namespace_for_prefix(document, element, prefix) != Some(XML_SCHEMA_NAMESPACE)
    {
        return Ok(None);
    }
    let Some((numerator, denominator)) = argument.split_once(" div ") else {
        return Ok(None);
    };
    let location = document.location(element).clone();
    Ok(Some(GlobalBindingDefault::DoubleDivision {
        numerator: parse_location_path(numerator.trim(), location.clone())
            .map_err(map_path_failure)?,
        denominator: parse_location_path(denominator.trim(), location).map_err(map_path_failure)?,
    }))
}

fn typed_atomic_select_lexical<'a>(
    document: &Document,
    element: NodeId,
    declared_local: &str,
    expression: &'a str,
) -> Option<&'a str> {
    if let Some(literal) = xpath_string_literal(expression) {
        return Some(literal);
    }
    let (constructor, argument) = expression.split_once('(')?;
    let argument = argument.strip_suffix(')')?;
    let (prefix, local) = constructor.split_once(':')?;
    (local == declared_local
        && namespace_for_prefix(document, element, prefix) == Some(XML_SCHEMA_NAMESPACE))
    .then(|| xpath_string_literal(argument))
    .flatten()
}

fn unsupported_typed_global(
    document: &Document,
    element: NodeId,
    declared_type: &str,
) -> CompileFailure {
    unsupported(
        "FXST1016",
        format!("unsupported typed global variable: {declared_type}"),
        document.location(element),
    )
}

fn xpath_string_literal(expression: &str) -> Option<&str> {
    expression
        .strip_prefix('\'')
        .and_then(|value| value.strip_suffix('\''))
        .or_else(|| {
            expression
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
        })
}

fn compile_parentless_temporary_node(
    document: &Document,
    element: NodeId,
    declared_type: Option<&str>,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    let children = stylesheet_preprocessing::constructor_children(document, element)?;
    let [constructor] = children.as_slice() else {
        return Ok(None);
    };
    if is_xslt_element(document, *constructor, "sequence") {
        if declared_type.is_some() {
            return Err(unsupported(
                "FXST1016",
                "the private empty-sequence global slice is untyped",
                document.location(element),
            ));
        }
        ensure_only_attributes(document, *constructor, &["select"], "xsl:sequence")?;
        ensure_no_meaningful_children(document, *constructor, "xsl:sequence")?;
        if required_attribute(document, *constructor, None, "select")? != "()" {
            return Err(unsupported(
                "FXST1016",
                "the private global xsl:sequence slice admits only the empty sequence",
                document.location(*constructor),
            ));
        }
        return Ok(Some(GlobalBindingDefault::EmptySequence));
    }
    if let Some(value) =
        compile_xslt10_temporary_value(document, element, *constructor, declared_type)?
    {
        return Ok(Some(value));
    }
    if let Some(value) =
        compile_xslt10_temporary_copy(document, element, *constructor, declared_type)?
    {
        return Ok(Some(value));
    }
    if is_xslt_element(document, *constructor, "attribute") {
        if declared_type != Some("attribute()") {
            return Err(unsupported(
                "FXST1016",
                "the private parentless attribute slice requires as='attribute()'",
                document.location(element),
            ));
        }
        ensure_only_attributes(document, *constructor, &["name"], "xsl:attribute")?;
        let name = required_attribute(document, *constructor, None, "name")?;
        if !is_ascii_ncname(name) {
            return Err(unsupported(
                "FXST1016",
                "the private parentless attribute slice requires an unprefixed static NCName",
                document.location(*constructor),
            ));
        }
        if document
            .children(*constructor)
            .iter()
            .any(|child| document.kind(*child) == NodeKind::Element)
        {
            return Err(unsupported(
                "FXST1016",
                "the private parentless attribute slice requires static text content",
                document.location(*constructor),
            ));
        }
        return Ok(Some(GlobalBindingDefault::TemporaryAttribute {
            name: ExpandedName {
                namespace: None,
                local: name.to_owned(),
            },
            value: document.string_value(*constructor),
        }));
    }
    let (expected_type, instruction) = if is_xslt_element(document, *constructor, "text") {
        ("text()", compile_text(document, *constructor)?)
    } else if is_xslt_element(document, *constructor, "comment") {
        ("comment()", compile_comment(document, *constructor)?)
    } else if is_xslt_element(document, *constructor, "processing-instruction") {
        (
            "processing-instruction()",
            compile_processing_instruction(document, *constructor)?,
        )
    } else {
        return Ok(None);
    };
    if declared_type != Some(expected_type) {
        return Err(unsupported(
            "FXST1016",
            format!("the private parentless-node global slice requires as='{expected_type}'"),
            document.location(element),
        ));
    }
    let default = match instruction {
        Instruction::Text { value, .. } => GlobalBindingDefault::TemporaryText(value),
        Instruction::CommentNode { value, .. } => GlobalBindingDefault::TemporaryComment(value),
        Instruction::ProcessingInstructionNode { target, value, .. } => {
            GlobalBindingDefault::TemporaryProcessingInstruction { target, value }
        }
        _ => unreachable!("the selected static constructor has one known instruction shape"),
    };
    Ok(Some(default))
}

fn compile_xslt10_temporary_copy(
    document: &Document,
    binding: NodeId,
    constructor: NodeId,
    declared_type: Option<&str>,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    let is_xslt10_copy = is_xslt_element(document, constructor, "copy-of")
        && document.parent(binding).is_some_and(|stylesheet| {
            optional_attribute(document, stylesheet, None, "version") == Some("1.0")
        });
    if !is_xslt10_copy {
        return Ok(None);
    }
    if declared_type.is_some() {
        return Err(unsupported(
            "FXST1016",
            "the XSLT 1.0 temporary source-copy slice does not admit a declared sequence type",
            document.location(binding),
        ));
    }
    ensure_only_attributes(document, constructor, &["select"], "xsl:copy-of")?;
    ensure_no_meaningful_children(document, constructor, "xsl:copy-of")?;
    let select = required_attribute(document, constructor, None, "select")?;
    if select.trim() != "/" {
        return Err(unsupported(
            "FXXP1003",
            "the global XSLT 1.0 temporary source-copy slice admits only the source document",
            document.location(constructor),
        ));
    }
    Ok(Some(GlobalBindingDefault::Xslt10TemporarySourceCopy(
        parse_location_path(select.trim(), document.location(constructor).clone())
            .map_err(map_path_failure)?,
    )))
}

fn compile_xslt10_temporary_value(
    document: &Document,
    binding: NodeId,
    constructor: NodeId,
    declared_type: Option<&str>,
) -> Result<Option<GlobalBindingDefault>, CompileFailure> {
    let is_xslt10_value = is_xslt_element(document, constructor, "value-of")
        && document.parent(binding).is_some_and(|stylesheet| {
            optional_attribute(document, stylesheet, None, "version") == Some("1.0")
        });
    if !is_xslt10_value {
        return Ok(None);
    }
    if declared_type.is_some() {
        return Err(unsupported(
            "FXST1016",
            "the XSLT 1.0 temporary value-of slice does not admit a declared sequence type",
            document.location(binding),
        ));
    }
    ensure_only_attributes(document, constructor, &["select"], "xsl:value-of")?;
    ensure_no_meaningful_children(document, constructor, "xsl:value-of")?;
    let select = required_attribute(document, constructor, None, "select")?;
    // This specialization owns location paths only. Other expressions must
    // reach the shared compiler, which owns their validity and semantics.
    let Ok(path) = parse_location_path(select, document.location(constructor).clone()) else {
        return Ok(None);
    };
    Ok(Some(GlobalBindingDefault::Xslt10TemporarySourceString(
        path,
    )))
}

fn compile_constructed_elements(
    document: &Document,
    parent: NodeId,
) -> Result<Vec<ConstructedElement>, CompileFailure> {
    let mut elements = Vec::new();
    for child in stylesheet_preprocessing::constructor_children(document, parent)? {
        if document.kind(child) != NodeKind::Element {
            return Err(unsupported(
                "FXST1015",
                "mixed-content global sequence constructors are outside the private slice",
                document.location(child),
            ));
        }
        elements.push(compile_constructed_element(document, child)?);
    }
    Ok(elements)
}

fn compile_constructed_nodes(
    document: &Document,
    parent: NodeId,
) -> Result<Vec<ConstructedNode>, CompileFailure> {
    stylesheet_preprocessing::constructor_children(document, parent)?
        .into_iter()
        .map(|child| compile_constructed_node(document, child))
        .collect()
}

fn compile_constructed_node(
    document: &Document,
    node: NodeId,
) -> Result<ConstructedNode, CompileFailure> {
    match document.kind(node) {
        NodeKind::Text => Ok(ConstructedNode::Text(
            document.value(node).unwrap_or_default().to_owned(),
        )),
        NodeKind::Element if is_xslt_element(document, node, "text") => {
            instruction_compiler::compile_text_value(document, node).map(ConstructedNode::Text)
        }
        NodeKind::Element => {
            compile_constructed_element(document, node).map(ConstructedNode::Element)
        }
        NodeKind::Comment | NodeKind::ProcessingInstruction => {
            unreachable!("meaningful_children excludes comments and processing instructions")
        }
        NodeKind::Document | NodeKind::Attribute => Err(invalid(
            "FXST0006",
            "unexpected node kind in a temporary-tree constructor",
            document.location(node),
        )),
    }
}

fn compile_constructed_element(
    document: &Document,
    element: NodeId,
) -> Result<ConstructedElement, CompileFailure> {
    let name = document.name(element).expect("element nodes have names");
    if name.namespace.as_deref() == Some(XSLT_NAMESPACE) {
        return Err(unsupported(
            "FXST1015",
            "XSLT instructions are outside the global temporary-tree constructor slice",
            document.location(element),
        ));
    }
    let attributes = compile_literal_result_attributes(document, element)?
        .into_iter()
        .map(|attribute| match attribute.value {
            LiteralAttributeValue::Text(value) => Ok(ConstructedAttribute {
                name: attribute.name,
                value,
            }),
            _ => Err(unsupported(
                "FXST1015",
                "dynamic literal attributes are outside the global temporary-tree constructor slice",
                &attribute.location,
            )),
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ConstructedElement {
        name: name.clone(),
        namespaces: literal_result_namespaces(document, element),
        attributes,
        children: compile_constructed_children(document, element)?,
    })
}

pub(super) fn compile_constructed_children(
    document: &Document,
    parent: NodeId,
) -> Result<Vec<ConstructedNode>, CompileFailure> {
    stylesheet_preprocessing::constructor_children(document, parent)?
        .into_iter()
        .map(|child| compile_constructed_node(document, child))
        .collect()
}

fn compile_matched_template(
    document: &Document,
    element: NodeId,
    pattern: &str,
    lower_template: &mut impl FnMut(&Document, NodeId) -> Result<Template, CompileFailure>,
) -> Result<MatchedTemplate, CompileFailure> {
    let (pattern, priority) = compile_match_pattern(document, element, pattern)?;
    Ok(MatchedTemplate {
        pattern,
        import_precedence: 0,
        apply_imports_min_precedence: 0,
        priority,
        modes: compile_template_modes_for_rule(document, element)?,
        template: lower_template(document, element)?,
    })
}

fn compile_matched_templates(
    document: &Document,
    element: NodeId,
    lexical_pattern: &str,
    lower_template: &mut impl FnMut(&Document, NodeId) -> Result<Template, CompileFailure>,
) -> Result<Vec<MatchedTemplate>, CompileFailure> {
    let normalized_pattern = strip_outer_pattern_parentheses(lexical_pattern);
    let Some(alternatives) = instruction_compiler::split_top_level_union(normalized_pattern) else {
        return compile_matched_template(document, element, lexical_pattern, lower_template)
            .map(|rule| vec![rule]);
    };
    if template_pattern_compiler::is_homogeneous_qualified_path_union(normalized_pattern) {
        return compile_matched_template(document, element, normalized_pattern, lower_template)
            .map(|rule| vec![rule]);
    }
    let patterns = alternatives
        .into_iter()
        .map(str::trim)
        .map(|alternative| compile_match_pattern(document, element, alternative))
        .collect::<Result<Vec<_>, _>>()?;
    if !template_pattern_compiler::alternatives_are_pairwise_disjoint(&patterns) {
        let Some(priority) = patterns.first().map(|(_, priority)| *priority) else {
            unreachable!("union pattern has more than one alternative")
        };
        if patterns
            .iter()
            .all(|(_, candidate_priority)| *candidate_priority == priority)
        {
            return Ok(vec![MatchedTemplate {
                pattern: MatchPattern::UnionAlternatives(
                    patterns.into_iter().map(|(pattern, _)| pattern).collect(),
                ),
                import_precedence: 0,
                apply_imports_min_precedence: 0,
                priority,
                modes: compile_template_modes_for_rule(document, element)?,
                template: lower_template(document, element)?,
            }]);
        }
    }
    let modes = compile_template_modes_for_rule(document, element)?;
    let template = lower_template(document, element)?;
    Ok(patterns
        .into_iter()
        .map(|(pattern, priority)| MatchedTemplate {
            pattern,
            import_precedence: 0,
            apply_imports_min_precedence: 0,
            priority,
            modes: modes.clone(),
            template: template.clone(),
        })
        .collect())
}

fn strip_outer_pattern_parentheses(pattern: &str) -> &str {
    let trimmed = pattern.trim();
    trimmed
        .strip_prefix('(')
        .and_then(|inner| inner.strip_suffix(')'))
        .map_or(trimmed, str::trim)
}

fn compile_template_modes_for_rule(
    document: &Document,
    element: NodeId,
) -> Result<Vec<String>, CompileFailure> {
    let modes = match optional_attribute(document, element, None, "mode") {
        Some(mode) => Some(parse_template_modes(document, element, mode)?),
        None => match effective_default_mode(document, element) {
            Some("#unnamed") | None => None,
            Some(mode) => Some(parse_template_modes(document, element, mode)?),
        },
    };
    Ok(modes.unwrap_or_default())
}

fn compile_template(document: &Document, element: NodeId) -> Result<Template, CompileFailure> {
    compile_template_with_body(
        document,
        element,
        &mut compile_sequence_excluding_with_bindings,
    )
}

fn compile_template_with_body(
    document: &Document,
    element: NodeId,
    lower_body: &mut impl FnMut(
        &Document,
        NodeId,
        &[NodeId],
        &[String],
    ) -> Result<Vec<Instruction>, CompileFailure>,
) -> Result<Template, CompileFailure> {
    compile_template_with_body_and_validation(
        document,
        element,
        &mut |document, element| {
            ensure_only_attributes(
                document,
                element,
                &[
                    "name",
                    "match",
                    "mode",
                    "priority",
                    "xpath-default-namespace",
                    "default-mode",
                    "exclude-result-prefixes",
                ],
                "xsl:template",
            )
        },
        lower_body,
    )
}

fn compile_template_with_body_and_validation(
    document: &Document,
    element: NodeId,
    validate_attributes: &mut impl FnMut(&Document, NodeId) -> Result<(), CompileFailure>,
    lower_body: &mut impl FnMut(
        &Document,
        NodeId,
        &[NodeId],
        &[String],
    ) -> Result<Vec<Instruction>, CompileFailure>,
) -> Result<Template, CompileFailure> {
    validate_attributes(document, element)?;
    let mut parameters = Vec::new();
    let mut parameter_nodes = Vec::new();
    let mut body_started = false;
    for child in meaningful_children(document, element) {
        if is_xslt_element(document, child, "param") {
            if body_started {
                return Err(invalid(
                    "FXST0011",
                    "xsl:param must precede the template body",
                    document.location(child),
                ));
            }
            ensure_only_attributes(
                document,
                child,
                &["name", "tunnel", "select", "required"],
                "xsl:param",
            )?;
            let lexical_name = required_attribute(document, child, None, "name")?;
            let name = normalize_variable_qname(document, child, lexical_name)?;
            if parameters
                .iter()
                .any(|parameter: &TemplateParameter| parameter.name == name)
            {
                return Err(invalid(
                    "FXST0012",
                    format!("duplicate template parameter: {lexical_name}"),
                    document.location(child),
                ));
            }
            let tunnel = match optional_attribute(document, child, None, "tunnel") {
                None | Some("no") => false,
                Some("yes") => true,
                Some(value) => {
                    return Err(invalid(
                        "FXST0024",
                        format!("invalid xsl:param tunnel value: {value}"),
                        document.location(child),
                    ));
                }
            };
            let required = parse_template_parameter_required(document, child)?;
            let children = stylesheet_preprocessing::constructor_children(document, child)?;
            if required
                && (optional_attribute(document, child, None, "select").is_some()
                    || !children.is_empty())
            {
                return Err(invalid(
                    "XTSE0010",
                    "a required template parameter cannot declare a default value",
                    document.location(child),
                ));
            }
            let default = compile_template_parameter_default(document, child, &children)?;
            parameters.push(TemplateParameter {
                name,
                tunnel,
                required,
                default,
            });
            parameter_nodes.push(child);
        } else {
            body_started = true;
        }
    }
    let parameter_bindings = parameters
        .iter()
        .map(|parameter| parameter.name.clone())
        .collect::<Vec<_>>();
    Ok(Template {
        parameters,
        body: lower_body(document, element, &parameter_nodes, &parameter_bindings)?,
        location: document.location(element).clone(),
    })
}

fn compile_named_template(
    document: &Document,
    element: NodeId,
    name: &str,
) -> Result<NamedTemplate, CompileFailure> {
    compile_named_template_with_body_and_validation(
        document,
        element,
        name,
        &mut validate_named_template_attributes,
        &mut compile_sequence_excluding_with_bindings,
    )
}

pub(super) fn compile_named_template_with_body_and_validation(
    document: &Document,
    element: NodeId,
    name: &str,
    validate: &mut impl FnMut(&Document, NodeId) -> Result<(), CompileFailure>,
    lower_body: &mut impl FnMut(
        &Document,
        NodeId,
        &[NodeId],
        &[String],
    ) -> Result<Vec<Instruction>, CompileFailure>,
) -> Result<NamedTemplate, CompileFailure> {
    validate(document, element)?;
    compile_named_template_after_validation(document, element, name, lower_body)
}

fn validate_named_template_attributes(
    document: &Document,
    element: NodeId,
) -> Result<(), CompileFailure> {
    ensure_only_attributes(
        document,
        element,
        &[
            "name",
            "match",
            "mode",
            "priority",
            "xpath-default-namespace",
            "default-mode",
            "exclude-result-prefixes",
        ],
        "xsl:template",
    )
}

fn compile_named_template_after_validation(
    document: &Document,
    element: NodeId,
    name: &str,
    lower_body: &mut impl FnMut(
        &Document,
        NodeId,
        &[NodeId],
        &[String],
    ) -> Result<Vec<Instruction>, CompileFailure>,
) -> Result<NamedTemplate, CompileFailure> {
    let mut parameters = Vec::new();
    let mut parameter_nodes = Vec::new();
    let mut body_started = false;
    for child in meaningful_children(document, element) {
        if is_xslt_element(document, child, "param") {
            if body_started {
                return Err(invalid(
                    "FXST0011",
                    "xsl:param must precede the named-template body",
                    document.location(child),
                ));
            }
            parameters.push(compile_named_template_parameter(
                document,
                child,
                &parameters,
            )?);
            parameter_nodes.push(child);
        } else {
            body_started = true;
        }
    }
    let parameter_bindings = parameters
        .iter()
        .map(|parameter| parameter.name.clone())
        .collect::<Vec<_>>();
    Ok(NamedTemplate {
        name: name.to_owned(),
        import_precedence: 0,
        parameters: parameters
            .iter()
            .map(|parameter| parameter.name.clone())
            .collect(),
        template: Template {
            parameters,
            body: lower_body(document, element, &parameter_nodes, &parameter_bindings)?,
            location: document.location(element).clone(),
        },
    })
}

fn compile_named_template_parameter(
    document: &Document,
    child: NodeId,
    preceding: &[TemplateParameter],
) -> Result<TemplateParameter, CompileFailure> {
    ensure_only_attributes(
        document,
        child,
        &["name", "tunnel", "select", "required"],
        "xsl:param",
    )?;
    let lexical_parameter = required_attribute(document, child, None, "name")?;
    let parameter = normalize_variable_qname(document, child, lexical_parameter).map_err(|_| {
        invalid(
            "FXST0012",
            format!("invalid named-template parameter: {lexical_parameter}"),
            document.location(child),
        )
    })?;
    if preceding.iter().any(|existing| existing.name == parameter) {
        return Err(invalid(
            "FXST0012",
            format!("duplicate named-template parameter: {lexical_parameter}"),
            document.location(child),
        ));
    }
    let tunnel = match optional_attribute(document, child, None, "tunnel") {
        None | Some("no") => false,
        Some("yes") => true,
        Some(value) => {
            return Err(invalid(
                "FXST0024",
                format!("invalid xsl:param tunnel value: {value}"),
                document.location(child),
            ));
        }
    };
    let required = parse_template_parameter_required(document, child)?;
    let children = stylesheet_preprocessing::constructor_children(document, child)?;
    if required
        && (optional_attribute(document, child, None, "select").is_some() || !children.is_empty())
    {
        return Err(invalid(
            "XTSE0010",
            "a required named-template parameter cannot declare a default value",
            document.location(child),
        ));
    }
    let default = compile_template_parameter_default(document, child, &children)?;
    Ok(TemplateParameter {
        name: parameter,
        tunnel,
        required,
        default,
    })
}

fn compile_template_parameter_default(
    document: &Document,
    child: NodeId,
    children: &[NodeId],
) -> Result<TemplateParameterDefault, CompileFailure> {
    let Some(select) = optional_attribute(document, child, None, "select") else {
        if instruction_compiler::uses_xslt10_compatibility(document, child)
            && let Some(default) = compile_xslt10_text_choice_default(document, children)?
        {
            return Ok(default);
        }
        if instruction_compiler::uses_xslt10_compatibility(document, child)
            && children
                .iter()
                .any(|node| document.kind(*node) != NodeKind::Text)
        {
            const MAX_SEQUENCE_CONSTRUCTOR_CHILDREN: usize = 64;
            if children.len() > MAX_SEQUENCE_CONSTRUCTOR_CHILDREN {
                return Err(unsupported(
                    "FXST1032",
                    format!(
                        "the private XSLT 1.0 template-parameter sequence constructor is limited to {MAX_SEQUENCE_CONSTRUCTOR_CHILDREN} children"
                    ),
                    document.location(child),
                ));
            }
            return Ok(TemplateParameterDefault::Xslt10SequenceConstructor(
                instruction_compiler::compile_sequence(document, child)?.into_boxed_slice(),
            ));
        }
        if children
            .iter()
            .any(|node| document.kind(*node) != NodeKind::Text)
        {
            return Err(unsupported(
                "FXST1032",
                "the private template parameter default slice permits only literal text",
                document.location(child),
            ));
        }
        return Ok(TemplateParameterDefault::Text(
            children
                .iter()
                .map(|node| document.value(*node).unwrap_or_default())
                .collect(),
        ));
    };
    ensure_no_meaningful_children(document, child, "xsl:param")?;
    if let Ok(value) = select.parse::<i64>() {
        return Ok(TemplateParameterDefault::Integer(value));
    }
    if let Some(value) = static_string_literal(select) {
        return Ok(TemplateParameterDefault::Text(value.to_owned()));
    }
    if let Some(crate::xpath::static_string_experiment::StaticStringFunctionValue::String(value)) =
        crate::xpath::static_string_experiment::fold_binary_literal_function(select)
    {
        return Ok(TemplateParameterDefault::Text(value));
    }
    if instruction_compiler::uses_xslt10_compatibility(document, child)
        && let Some((variable, path)) =
            instruction_compiler::compile_xslt10_template_parameter_variable_path(
                document,
                child,
                select,
                document.location(child),
            )?
    {
        return Ok(TemplateParameterDefault::SourceVariablePath { variable, path });
    }
    if let Some(variable) = select
        .strip_prefix('$')
        .filter(|variable| is_ascii_ncname(variable))
    {
        return Ok(TemplateParameterDefault::Variable(variable.to_owned()));
    }
    if instruction_compiler::uses_xslt10_compatibility(document, child)
        && select.split_whitespace().collect::<String>() == "local-name(.)"
    {
        return Ok(TemplateParameterDefault::ContextLocalName);
    }
    if instruction_compiler::uses_xslt10_compatibility(document, child)
        && let ValueExpression::BinaryNumeric(expression) =
            instruction_compiler::compile_value_expression(
                document,
                child,
                select,
                document.location(child),
            )?
    {
        return Ok(TemplateParameterDefault::Xslt10BinaryNumeric(expression));
    }
    if let Ok(path) = parse_location_path(select, document.location(child).clone()) {
        return Ok(TemplateParameterDefault::SourcePath(path));
    }
    Err(unsupported(
        "FXST1032",
        format!("unsupported template parameter default: {select}"),
        document.location(child),
    ))
}

fn compile_xslt10_text_choice_default(
    document: &Document,
    children: &[NodeId],
) -> Result<Option<TemplateParameterDefault>, CompileFailure> {
    let [choice] = children else {
        return Ok(None);
    };
    if !is_xslt_element(document, *choice, "choose") {
        return Ok(None);
    }
    let Instruction::Choose {
        branches,
        otherwise,
        ..
    } = instruction_compiler::compile_choose(document, *choice)?
    else {
        unreachable!("xsl:choose compilation returns a choose instruction");
    };
    let branches = branches
        .into_iter()
        .map(|branch| {
            if !matches!(branch.test, BooleanExpression::NodeStringEquals { .. }) {
                return Err(unsupported(
                    "FXST1032",
                    "the private template parameter choice requires path/string equality tests",
                    document.location(*choice),
                ));
            }
            Ok(Xslt10TextChoiceBranch {
                test: branch.test,
                value: xslt10_text_only_sequence(branch.body, document.location(*choice))?,
            })
        })
        .collect::<Result<Vec<_>, CompileFailure>>()?;
    let otherwise = xslt10_text_only_sequence(otherwise, document.location(*choice))?;
    Ok(Some(TemplateParameterDefault::Xslt10TextChoice {
        branches,
        otherwise,
    }))
}

fn xslt10_text_only_sequence(
    instructions: Vec<Instruction>,
    location: &SourceLocation,
) -> Result<String, CompileFailure> {
    let mut value = String::new();
    for instruction in instructions {
        match instruction {
            Instruction::Text { value: text, .. } => value.push_str(&text),
            _ => {
                return Err(unsupported(
                    "FXST1032",
                    "the private template parameter choice permits literal text branches only",
                    location,
                ));
            }
        }
    }
    Ok(value)
}

fn parse_template_parameter_required(
    document: &Document,
    parameter: NodeId,
) -> Result<bool, CompileFailure> {
    match optional_attribute(document, parameter, None, "required") {
        None | Some("no") => Ok(false),
        Some("yes") => Ok(true),
        Some(value) => Err(invalid(
            "XTSE0020",
            format!("invalid xsl:param required value: {value}"),
            document.location(parameter),
        )),
    }
}

pub(super) fn normalize_named_template_name(
    document: &Document,
    element: NodeId,
    name: &str,
) -> Result<String, CompileFailure> {
    let name = name.trim();
    if name.is_empty() {
        return Err(invalid(
            "FXST1013",
            "named-template name must not be empty or whitespace-only",
            document.location(element),
        ));
    }
    if is_ascii_ncname(name) {
        return Ok(name.to_owned());
    }
    if let Some(qualified) = name.strip_prefix("Q{") {
        let Some((namespace, local)) = qualified.split_once('}') else {
            return Err(unsupported(
                "FXST1013",
                format!("unsupported named-template name: {name}"),
                document.location(element),
            ));
        };
        if namespace.contains(['{', '}']) || !is_ascii_ncname(local) {
            return Err(unsupported(
                "FXST1013",
                format!("unsupported named-template name: {name}"),
                document.location(element),
            ));
        }
        return normalize_expanded_named_template_name(document, element, namespace, local, name);
    }
    let Some((prefix, local)) = name.split_once(':') else {
        return Err(unsupported(
            "FXST1013",
            format!("unsupported named-template name: {name}"),
            document.location(element),
        ));
    };
    if !is_ascii_ncname(prefix) || !is_ascii_ncname(local) {
        return Err(unsupported(
            "FXST1013",
            format!("unsupported named-template name: {name}"),
            document.location(element),
        ));
    }
    let mut current = Some(element);
    while let Some(node) = current {
        if let Some(binding) = document
            .namespace_declarations(node)
            .iter()
            .find(|binding| binding.prefix.as_deref() == Some(prefix))
        {
            return normalize_expanded_named_template_name(
                document,
                element,
                &binding.namespace,
                local,
                name,
            );
        }
        current = document.parent(node);
    }
    Err(unsupported(
        "FXST1013",
        format!("unsupported named-template name: {name}"),
        document.location(element),
    ))
}

fn normalize_expanded_named_template_name(
    document: &Document,
    element: NodeId,
    namespace: &str,
    local: &str,
    lexical_name: &str,
) -> Result<String, CompileFailure> {
    if namespace == XSLT_NAMESPACE {
        if local == "initial-template" {
            return Ok(STANDARD_INITIAL_TEMPLATE_NAME.to_owned());
        }
        return Err(invalid(
            "XTSE0080",
            format!("reserved named-template name: {lexical_name}"),
            document.location(element),
        ));
    }
    if namespace.is_empty() {
        Ok(local.to_owned())
    } else {
        Ok(format!("Q{{{namespace}}}{local}"))
    }
}

fn static_string_literal(expression: &str) -> Option<&str> {
    expression
        .strip_prefix('\'')
        .and_then(|value| value.strip_suffix('\''))
        .or_else(|| {
            expression
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
        })
}

pub(super) fn normalize_variable_qname(
    document: &Document,
    element: NodeId,
    lexical_name: &str,
) -> Result<String, CompileFailure> {
    if is_ascii_ncname(lexical_name) {
        return Ok(lexical_name.to_owned());
    }
    let Some((prefix, local)) = lexical_name.split_once(':') else {
        return Err(invalid(
            "FXST0012",
            format!("invalid template parameter name: {lexical_name}"),
            document.location(element),
        ));
    };
    if !is_ascii_ncname(prefix) || !is_ascii_ncname(local) || local.contains(':') {
        return Err(invalid(
            "FXST0012",
            format!("invalid template parameter name: {lexical_name}"),
            document.location(element),
        ));
    }
    let mut current = Some(element);
    while let Some(node) = current {
        if let Some(binding) = document
            .namespace_declarations(node)
            .iter()
            .find(|binding| binding.prefix.as_deref() == Some(prefix))
        {
            return Ok(format!("Q{{{}}}{local}", binding.namespace));
        }
        current = document.parent(node);
    }
    Err(invalid(
        "FXST0012",
        format!("unbound prefix in template parameter name: {lexical_name}"),
        document.location(element),
    ))
}

pub(super) fn is_xslt_element(document: &Document, node: NodeId, local: &str) -> bool {
    document.name(node).is_some_and(|name| {
        document.kind(node) == NodeKind::Element
            && name.namespace.as_deref() == Some(XSLT_NAMESPACE)
            && name.local == local
    })
}

pub(super) fn effective_xpath_default_namespace(
    document: &Document,
    element: NodeId,
) -> Option<&str> {
    let mut current = Some(element);
    while let Some(node) = current {
        if let Some(namespace) = optional_attribute(document, node, None, "xpath-default-namespace")
            .or_else(|| {
                optional_attribute(
                    document,
                    node,
                    Some(XSLT_NAMESPACE),
                    "xpath-default-namespace",
                )
            })
        {
            return (!namespace.is_empty()).then_some(namespace);
        }
        current = document.parent(node);
    }
    None
}

pub(super) fn effective_default_mode(document: &Document, element: NodeId) -> Option<&str> {
    let mut current = Some(element);
    while let Some(node) = current {
        let is_xslt = document
            .name(node)
            .is_some_and(|name| name.namespace.as_deref() == Some(XSLT_NAMESPACE));
        let lexical = if is_xslt {
            optional_attribute(document, node, None, "default-mode")
        } else {
            optional_attribute(document, node, Some(XSLT_NAMESPACE), "default-mode")
        };
        if lexical.is_some() {
            return lexical.map(str::trim);
        }
        current = document.parent(node);
    }
    None
}

pub(super) fn ensure_only_attributes(
    document: &Document,
    element: NodeId,
    allowed: &[&str],
    display_name: &str,
) -> Result<(), CompileFailure> {
    for attribute in document.attributes(element) {
        let name = document
            .name(*attribute)
            .expect("attribute nodes have expanded names");
        if name.namespace.as_deref() == Some("http://www.w3.org/XML/1998/namespace")
            && name.local == "space"
        {
            match document.value(*attribute).unwrap_or_default() {
                "default" | "preserve" => continue,
                _ => {
                    return Err(invalid(
                        "XTSE0020",
                        "xml:space must be 'default' or 'preserve'",
                        document.location(*attribute),
                    ));
                }
            }
        }
        if is_ignored_xslt10_extension_attribute(document, element, *attribute) {
            continue;
        }
        if is_ignored_xslt10_prefixed_instruction_attribute(document, element, *attribute) {
            continue;
        }
        if instruction_compiler::uses_xslt10_forward_compatible_processing(document, element)
            && (name.namespace.is_some() || !allowed.contains(&name.local.as_str()))
        {
            continue;
        }
        if name.namespace.is_some() || !allowed.contains(&name.local.as_str()) {
            return Err(unsupported(
                "FXST1009",
                format!(
                    "unsupported attribute on {display_name}: {{{}}}{}",
                    name.namespace.as_deref().unwrap_or(""),
                    name.local
                ),
                document.location(*attribute),
            ));
        }
    }
    Ok(())
}

pub(super) fn is_ignored_xslt10_prefixed_instruction_attribute(
    document: &Document,
    element: NodeId,
    attribute: NodeId,
) -> bool {
    let element_name = document
        .name(element)
        .expect("instruction elements have expanded names");
    let attribute_name = document
        .name(attribute)
        .expect("attribute nodes have expanded names");
    instruction_compiler::uses_xslt10_compatibility(document, element)
        && element_name.namespace.as_deref() == Some(XSLT_NAMESPACE)
        && attribute_name.namespace.as_deref() == Some(XSLT_NAMESPACE)
        && matches!(
            (element_name.local.as_str(), attribute_name.local.as_str()),
            (_, "use-attribute-sets")
                | ("template", "preserve-space")
                | ("value-of", "extension-element-prefixes")
                | ("element", "use-attribute-set")
        )
}

pub(super) fn is_ignored_xslt10_extension_attribute(
    document: &Document,
    element: NodeId,
    attribute: NodeId,
) -> bool {
    let name = document
        .name(attribute)
        .expect("attribute nodes have expanded names");
    instruction_compiler::uses_xslt10_compatibility(document, element)
        && name.namespace.as_deref().is_some_and(|namespace| {
            namespace != XSLT_NAMESPACE && namespace != "http://www.w3.org/XML/1998/namespace"
        })
}

pub(super) fn document_element(document: &Document) -> Result<NodeId, CompileFailure> {
    let root = document.document_node();
    let elements: Vec<_> = document
        .children(root)
        .iter()
        .copied()
        .filter(|node| document.kind(*node) == NodeKind::Element)
        .collect();
    if let [element] = elements.as_slice() {
        return Ok(*element);
    }
    Err(invalid(
        "FXST0001",
        "a stylesheet document must contain exactly one document element",
        document.location(root),
    ))
}

pub(super) fn meaningful_children(document: &Document, parent: NodeId) -> Vec<NodeId> {
    document
        .children(parent)
        .iter()
        .copied()
        .filter(|child| match document.kind(*child) {
            NodeKind::Comment | NodeKind::ProcessingInstruction => false,
            NodeKind::Text => !is_xml_whitespace_only(document.value(*child).unwrap_or_default()),
            _ => true,
        })
        .collect()
}

pub(super) fn ensure_no_meaningful_children(
    document: &Document,
    element: NodeId,
    display_name: &str,
) -> Result<(), CompileFailure> {
    if meaningful_children(document, element).is_empty() {
        Ok(())
    } else {
        Err(invalid(
            "FXST0007",
            format!("{display_name} must be empty in the private slice"),
            document.location(element),
        ))
    }
}

pub(super) fn required_attribute<'a>(
    document: &'a Document,
    element: NodeId,
    namespace: Option<&str>,
    local: &str,
) -> Result<&'a str, CompileFailure> {
    document
        .attributes(element)
        .iter()
        .copied()
        .find(|attribute| {
            document
                .name(*attribute)
                .is_some_and(|name| name.namespace.as_deref() == namespace && name.local == local)
        })
        .and_then(|attribute| document.value(attribute))
        .ok_or_else(|| {
            invalid(
                "FXST0008",
                format!("missing required attribute: {local}"),
                document.location(element),
            )
        })
}

fn optional_attribute<'a>(
    document: &'a Document,
    element: NodeId,
    namespace: Option<&str>,
    local: &str,
) -> Option<&'a str> {
    document
        .attributes(element)
        .iter()
        .copied()
        .find(|attribute| {
            document
                .name(*attribute)
                .is_some_and(|name| name.namespace.as_deref() == namespace && name.local == local)
        })
        .and_then(|attribute| document.value(attribute))
}

fn is_ascii_ncname(value: &str) -> bool {
    crate::xml::names::is_ncname(value)
}

fn map_path_failure(failure: PathFailure) -> CompileFailure {
    match failure {
        PathFailure::Invalid {
            standard_code,
            detail,
            location,
        } => CompileFailure {
            code: standard_code,
            category: CompileCategory::Invalid,
            detail,
            location,
        },
        PathFailure::Unsupported { detail, location } => CompileFailure {
            code: "FXXP1001",
            category: CompileCategory::Unsupported,
            detail,
            location,
        },
    }
}

pub(super) fn invalid(
    code: &'static str,
    detail: impl Into<String>,
    location: &SourceLocation,
) -> CompileFailure {
    CompileFailure {
        code,
        category: CompileCategory::Invalid,
        detail: detail.into(),
        location: location.clone(),
    }
}

pub(super) fn unsupported(
    code: &'static str,
    detail: impl Into<String>,
    location: &SourceLocation,
) -> CompileFailure {
    CompileFailure {
        code,
        category: CompileCategory::Unsupported,
        detail: detail.into(),
        location: location.clone(),
    }
}

#[cfg(test)]
#[path = "golden_stylesheet_tests.rs"]
mod tests;
