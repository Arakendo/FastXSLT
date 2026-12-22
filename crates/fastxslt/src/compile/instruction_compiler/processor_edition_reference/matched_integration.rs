//! ADR-0025 matched-template integration checkpoint. Private until profile gates
//! pass; ordinary entry points retain their existing semantics. Uses shared
//! declaration, sequence, instruction, fallback and result construction owners.
#[cfg(test)]
use super::*;
#[cfg(not(test))]
use super::{
    BooleanExpression, CompileFailure, DeclaredVersion, Document, Edition, Instruction, NodeId,
    NodeKind, SourceLocation, ValueExpression, XSLT_NAMESPACE, boolean_expression_compiler,
    compile_apply_imports, compile_apply_templates, compile_copy_of,
    compile_forward_fallbacks_with_body, compile_if_with_lowerers,
    compile_literal_element_parts_with_namespace_count, compile_local_variable_name,
    compile_message_with_body, compile_select_variable, compile_sequence_with_element_lowerer,
    compile_static_atomic_variable, compile_text, compile_text_after_attribute_validation,
    compile_text_tree_variable_with_mode, compile_value_of_with_validated_options, compiler,
    computed_element_compiler, conditional_instruction_compiler, ensure_fallback_attributes,
    ensure_no_meaningful_children, has_local_version, invalid, is_ascii_ncname, is_xslt_element,
    is_xslt10_template_element, literal_attribute_compiler, meaningful_children, module_version,
    number_compiler, optional_attribute, parse_literal_document_call, probe_declared_version,
    require_probe_attribute_set, required_attribute, template_invocation_compiler, unsupported,
    validate_exclude_result_prefixes, value_expression_compiler, xpath_string_literal,
    xslt10_static_introspection_compiler,
};
use crate::execution_control_experiment::InvocationControl;
use crate::xslt::golden_semantics_experiment::StylesheetProgram;
use compiler::stylesheet_preprocessing::StrictPreprocessingFailure;
#[cfg(test)]
use compiler::stylesheet_preprocessing::stylesheet_visibility_view;

#[path = "boolean_call_timing.rs"]
mod boolean_call_timing;

#[path = "selected_sorting.rs"]
mod selected_sorting;

#[path = "selected_attributes.rs"]
mod selected_attributes;

#[path = "selected_local_trees.rs"]
mod selected_local_trees;
#[path = "selected_source_global.rs"]
mod selected_source_global;

#[path = "selected_namespace_alias.rs"]
mod selected_namespace_alias;

#[path = "selected_numbering.rs"]
mod selected_numbering;
use selected_numbering::compile as selected_number;

#[path = "conditional_integration.rs"]
mod conditional_integration;

#[path = "selected_introspection.rs"]
mod selected_introspection;

#[path = "value_admission/mod.rs"]
mod value_admission;
use value_admission::{
    literal_boolean_pair_value, literal_boolean_value, literal_delimiter_value,
    literal_number_value, literal_string_boolean_value,
};

#[path = "keys/mod.rs"]
mod selected_keys;

#[path = "template_arguments/mod.rs"]
mod template_arguments;

#[path = "module_graph/mod.rs"]
mod module_graph;
pub(crate) use module_graph::compile_selected_legacy_import_module;
pub(crate) use module_graph::compile_selected_legacy_include_module;
pub(crate) use module_graph::compile_selected_legacy_mixed_module;
#[cfg(test)]
pub(crate) use module_graph::compile_selected_legacy_resolved_chain_for_test;
pub(crate) use module_graph::compile_selected_legacy_resolved_pair;

#[derive(Clone, Copy)]
enum LocalVersion {
    LegacyNormal,
    LegacyForward,
    ModernWitness(DeclaredVersion),
}

#[cfg(test)]
fn compile(
    document: &Document,
    edition: Edition,
    control: &mut InvocationControl,
) -> Result<StylesheetProgram, StrictPreprocessingFailure> {
    let mut program = lower_module(document, edition, control, &[])?;
    compiler::finalize_attribute_sets(&mut program)?;
    compiler::validate_named_template_references(&program)?;
    Ok(program)
}

// Only a validated supplied dependency edge may be excluded. Named references
// are checked after linking, so imported declarations can satisfy principal reads.
#[cfg(test)]
fn lower_module(
    document: &Document,
    edition: Edition,
    control: &mut InvocationControl,
    dependencies: &[NodeId],
) -> Result<StylesheetProgram, StrictPreprocessingFailure> {
    lower_module_with_globals(
        document,
        edition,
        control,
        dependencies,
        &[],
        dependencies.is_empty(),
    )
}

fn lower_module_with_globals(
    document: &Document,
    edition: Edition,
    control: &mut InvocationControl,
    dependencies: &[NodeId],
    dependency_globals: &[String],
    standalone: bool,
) -> Result<StylesheetProgram, StrictPreprocessingFailure> {
    let root = compiler::document_element(document)?;
    let validated = validate_selected_module(document, root, edition, dependencies, standalone)?;
    lower_validated_module(
        document,
        root,
        edition,
        &validated,
        &ModuleGlobals {
            dependencies: dependency_globals,
            standalone,
        },
        control,
    )
}

fn selected_module_version(
    document: &Document,
    root: NodeId,
    edition: Edition,
    standalone: bool,
) -> Result<LocalVersion, CompileFailure> {
    let version = if matches!(edition, Edition::Legacy) {
        compiler::require_stylesheet_root(document, root)?;
        for attribute in document.attributes(root) {
            let name = document.name(*attribute).expect("attribute name");
            if standalone
                && name.namespace.is_none()
                && name.local == "extension-element-prefixes"
                && document.value(*attribute).is_some_and(|prefix| {
                    selected_attributes::root_extension_exclusion(document, root, prefix)
                })
            {
                super::super::validate_extension_element_prefixes(document, root)?;
                continue;
            }
            if name.namespace.is_some()
                || !matches!(
                    name.local.as_str(),
                    "version" | "id" | "exclude-result-prefixes"
                )
            {
                return Err(refusal(document, *attribute));
            }
        }
        if let Some(list) = optional_attribute(document, root, None, "exclude-result-prefixes")
            && !list.split_whitespace().all(is_ascii_ncname)
            && !(standalone && selected_attributes::root_default_exclusion(document, root, list))
        {
            return Err(refusal(document, root));
        }
        validate_exclude_result_prefixes(document, root)?;
        legacy_numeric_version(
            required_attribute(document, root, None, "version")?,
            document.location(root),
        )?
    } else {
        LocalVersion::ModernWitness(module_version(document, root)?)
    };
    Ok(version)
}

fn special_decimal_format(document: &Document, element: NodeId) -> bool {
    if !meaningful_children(document, element).is_empty() {
        return false;
    }
    let count = document.attributes(element).len();
    if let Some(name) = optional_attribute(document, element, None, "name") {
        if name.len() > 128 || !name.is_ascii() || !is_ascii_ncname(name) {
            return false;
        }
        if optional_attribute(document, element, None, "minus-sign").is_none() {
            return value_admission::paired_symbols(document, element);
        }
        if count != 2
            && !(count == 3
                && optional_attribute(document, element, None, "infinity")
                    .is_some_and(|label| label.len() <= 4096))
        {
            return false;
        }
    } else if count != 1 {
        return value_admission::paired_symbols(document, element);
    }
    if let Some(zero) = optional_attribute(document, element, None, "zero-digit") {
        // Keep all ten consecutive compatibility digits in the same ASCII alphabet.
        return matches!(zero.as_bytes(), [b'A'..=b'Q' | b'a'..=b'q']);
    }
    if let Some(marker) = optional_attribute(document, element, None, "percent")
        .or_else(|| optional_attribute(document, element, None, "per-mille"))
    {
        return marker
            .parse::<char>()
            .is_ok_and(|c| c.is_ascii_alphabetic());
    }
    if let Some(sign) = optional_attribute(document, element, None, "minus-sign") {
        return sign.parse::<char>().is_ok_and(|symbol| {
            !symbol.is_alphanumeric()
                && !symbol.is_whitespace()
                && !symbol.is_control()
                && !matches!(symbol, '.' | ',' | '%' | '‰' | '#' | ';')
        });
    }
    ["infinity", "NaN"].iter().any(|property| {
        optional_attribute(document, element, None, property)
            .is_some_and(|value| value.len() <= 4096)
    })
}

fn validate_selected_template_pattern(
    document: &Document,
    child: NodeId,
    version: LocalVersion,
    edition: Edition,
) -> Result<(), CompileFailure> {
    validate_template_attributes(document, child, version)?;
    let pattern = optional_attribute(document, child, None, "match");
    let pair = pattern.is_some_and(|s| s.len() <= 4096 && s.split('|').count() == 2);
    let element_union = matches!(version, LocalVersion::LegacyNormal)
        && pattern.is_some_and(qualified_element_union);
    let positional_pair = pair
        && matches!(version, LocalVersion::LegacyNormal)
        && document.attributes(child).len() == 1
        && pattern.is_some_and(|value| value.is_ascii() && positional_path_pair(value));
    let mut first_arm = None;
    for (index, part) in pattern
        .into_iter()
        .flat_map(|pattern| pattern.split('|').map(str::trim))
        .enumerate()
    {
        let (compiled, _) = compiler::compile_match_pattern(document, child, part)?;
        if positional_pair
            && matches!(
                &compiled,
                crate::xslt::golden_semantics_experiment::MatchPattern::Path(_)
            )
        {
            continue;
        }
        if matches!(version, LocalVersion::LegacyNormal)
            && pattern == Some(part)
            && ((part == "//*"
                && document.attributes(child).len() == 2
                && optional_attribute(document, child, None, "priority").is_some()
                && matches!(
                    compiled,
                    crate::xslt::golden_semantics_experiment::MatchPattern::DescendantAnyElement
                ))
                || (document.attributes(child).len() == 1
                    && selected_match_only_pattern(part, &compiled))
                || selected_id_attribute_threshold(part, &compiled)
                || selected_named_attribute_threshold(part, &compiled)
                || selected_mode_wildcard_path(document, child, part, &compiled)
                || selected_root_qname(document, child, part, &compiled)
                || selected_rooted_descendant(
                    part,
                    &compiled,
                    document.attributes(child).len() == 1,
                )
                || selected_descendant_position(part, &compiled)
                || selected_standalone_attribute_predicate(
                    part,
                    &compiled,
                    document.attributes(child).len() == 1,
                ))
        {
            continue;
        }
        // Compare the two already compiled arms without reparsing either.
        let arm = if pair {
            predicate_union_arm(part, &compiled)
        } else {
            None
        };
        if index == 0 {
            first_arm = arm;
        }
        if !selected_pattern_admitted(part, &compiled, edition)
            || arm != first_arm
            || (matches!(
                part,
                "@*" | "attribute::*" | "attribute::node()" | "child::*"
            ) || selected_named_attribute_pattern(part)
                || selected_parent_attribute_wildcard_pattern(part)
                || selected_named_descendant_pattern(part)
                || selected_three_name_pattern(part)
                || selected_rooted_descendant_child_pattern(part)
                || selected_child_wildcard_pattern(part)
                || selected_namespace_wildcard_pattern(part)
                || (arm.is_none() && selected_element_predicates(part, &compiled))
                || selected_keys::static_pattern(part, &compiled)
                || selected_id_pattern(part, &compiled)
                || selected_pi_match(part, &compiled)
                || selected_node_string_literal(part, &compiled)
                || selected_wildcard_attribute_literal(part, &compiled)
                || selected_wildcard_attribute_presence(part, &compiled)
                || selected_qualified_attribute_pattern(part)
                || selected_qualified_element_pattern(part))
                && pattern.map(str::trim) != Some(part)
                && !element_union
                && !pattern.is_some_and(selected_kind_pattern_union)
        {
            return Err(refusal(document, child));
        }
    }
    Ok(())
}

struct ValidatedModule {
    standalone: bool,
    version: LocalVersion,
    ignored_top_level: Vec<NodeId>,
    implicit_xml_partner: Option<NodeId>,
}

fn validate_selected_module(
    document: &Document,
    root: NodeId,
    edition: Edition,
    dependencies: &[NodeId],
    standalone: bool,
) -> Result<ValidatedModule, StrictPreprocessingFailure> {
    let version = selected_module_version(document, root, edition, standalone)?;
    let mut implicit_xml_partner = None;
    let mut ignored_top_level = dependencies.to_vec();
    let mut alias_available = standalone;
    let mut decimal_available = standalone && matches!(version, LocalVersion::LegacyNormal);
    let global_path_pair = standalone
        && matches!(version, LocalVersion::LegacyNormal)
        && selected_attributes::global_text_path_pair(document, root);
    let source_iteration = standalone
        && matches!(version, LocalVersion::LegacyNormal)
        && selected_source_global::iteration(document, root);
    let mut sets = StaticSetScope::default();
    // Defaults, globals and modules must not enter an unprofiled lowering route.
    for child in meaningful_children(document, root) {
        if dependencies.contains(&child) {
            continue;
        }
        if is_xslt_element(document, child, "template") {
            validate_selected_template_pattern(document, child, version, edition)?;
        } else if matches!(edition, Edition::Legacy)
            && (is_xslt_element(document, child, "strip-space")
                || is_xslt_element(document, child, "preserve-space"))
        {
            validate_selected_source_whitespace(document, child)?;
        } else if matches!(edition, Edition::Legacy) && is_xslt_element(document, child, "key") {
            selected_keys::validate_declaration(document, child, version, standalone)?;
        } else if is_xslt_element(document, child, "output") {
            if let Some(partner) =
                validate_module_output(document, root, child, version, edition, standalone)?
            {
                implicit_xml_partner = Some(partner);
            }
        } else if standalone
            && matches!(version, LocalVersion::LegacyNormal)
            && is_xslt_element(document, child, "namespace-alias")
        {
            selected_namespace_alias::validate(document, root, child)?;
        } else if matches!(edition, Edition::Legacy)
            && is_xslt_element(document, child, "attribute-set")
        {
            validate_static_attribute_set(document, child, standalone, &mut sets)?;
        } else if decimal_available
            && is_xslt_element(document, child, "decimal-format")
            && special_decimal_format(document, child)
        {
            decimal_available = false;
        } else if matches!(edition, Edition::Legacy)
            && (is_xslt_element(document, child, "param")
                || is_xslt_element(document, child, "variable"))
        {
            if alias_available && selected_parameter_alias(document, root, child) {
                alias_available = false;
            } else if !(standalone
                && matches!(version, LocalVersion::LegacyNormal)
                && (global_path_pair
                    || source_iteration
                    || selected_source_global::eligible(document, root, child)
                    || rooted_source_variable(document, child)
                    || sole_document_focus_parameter(document, root, child)))
            {
                validate_selected_global_binding(document, child)?;
            }
        } else if matches!(edition, Edition::Legacy)
            && document.name(child).is_some_and(|name| {
                name.namespace.as_deref() == Some(XSLT_NAMESPACE)
                    && !is_legacy_top_level_declaration(&name.local)
            })
        {
            if matches!(version, LocalVersion::LegacyNormal) {
                return Err(invalid(
                    "FXST1002",
                    "element is not an XSLT 1.0 top-level declaration",
                    document.location(child),
                )
                .into());
            }
            ignored_top_level.push(child);
        } else {
            return Err(refusal(document, child).into());
        }
    }
    Ok(ValidatedModule {
        standalone,
        version,
        ignored_top_level,
        implicit_xml_partner,
    })
}

struct ModuleGlobals<'a> {
    dependencies: &'a [String],
    standalone: bool,
}

impl ModuleGlobals<'_> {
    fn parameter_rule(
        &self,
        view: &Document,
        root: NodeId,
        version: LocalVersion,
        globals: &[String],
        control: &mut InvocationControl,
    ) -> Result<Option<NodeId>, StrictPreprocessingFailure> {
        if !self.standalone || !globals.is_empty() || !matches!(version, LocalVersion::LegacyNormal)
        {
            return Ok(None);
        }
        Ok(template_arguments::source_parameter_rule(
            view, root, control,
        )?)
    }

    fn bindings(
        &self,
        view: &Document,
        root: NodeId,
        version: LocalVersion,
    ) -> Result<(Vec<String>, &'static [ProvenSlot]), CompileFailure> {
        let mut globals = self.dependencies.to_vec();
        let mut literal_global = false;
        let mut conversion_tree = false;
        let iteration = self.standalone
            && matches!(version, LocalVersion::LegacyNormal)
            && selected_source_global::iteration(view, root);
        for child in meaningful_children(view, root) {
            if is_xslt_element(view, child, "param") || is_xslt_element(view, child, "variable") {
                conversion_tree = self.standalone
                    && matches!(version, LocalVersion::LegacyNormal)
                    && selected_source_global::conversion_tree(view, root, child);
                literal_global = self.standalone
                    && matches!(version, LocalVersion::LegacyNormal)
                    && is_xslt_element(view, child, "variable")
                    && optional_attribute(view, child, None, "select")
                        .and_then(xpath_string_literal)
                        .is_some();
                globals.push(compiler::normalize_variable_qname(
                    view,
                    child,
                    required_attribute(view, child, None, "name")?,
                )?);
            }
        }
        // Count before deduplication. A dependency leaf may still have an overriding importer.
        let initial_slots: &[ProvenSlot] = if globals.len() == 1 && literal_global {
            &[ProvenSlot::SoleGlobalString][..]
        } else if globals.len() == 1 && conversion_tree {
            &[ProvenSlot::GlobalConversionTree]
        } else if globals.len() == 1
            && self.standalone
            && matches!(version, LocalVersion::LegacyNormal)
            && selected_attributes::global_text_path_pair(view, root)
        {
            &[ProvenSlot::GlobalTextPathPair]
        } else if iteration {
            &[ProvenSlot::GlobalIteration]
        } else {
            &[]
        };
        globals.sort();
        globals.dedup();
        Ok((globals, initial_slots))
    }
}

fn lower_validated_module(
    document: &Document,
    root: NodeId,
    edition: Edition,
    validated: &ValidatedModule,
    module: &ModuleGlobals<'_>,
    control: &mut InvocationControl,
) -> Result<StylesheetProgram, StrictPreprocessingFailure> {
    let version = validated.version;
    #[cfg(test)]
    let preprocessing = match edition {
        Edition::Legacy => StylesheetPreprocessingProfile::StrictXslt10,
        #[cfg(test)]
        Edition::Modern => StylesheetPreprocessingProfile::Modern,
    };
    let view = match edition {
        Edition::Legacy => {
            compiler::stylesheet_preprocessing::strict_content::prepare(document, root, control)?
        }
        #[cfg(test)]
        Edition::Modern => stylesheet_visibility_view(document, root, preprocessing, control)?,
    };
    let (globals, initial_slots) = module.bindings(&view, root, version)?;
    let parameter_rule = module.parameter_rule(&view, root, version, &globals, control)?;
    // Same-module conflict recovery can replace a method without replacing
    // its identifiers. Keep each admitted pair tied to its declaring method.
    let mut identifier_method_is_xml = None;
    let program = compiler::compile_stylesheet_with_declaration_lowerers(
        &view,
        root,
        &validated.ignored_top_level,
        &mut |document, root, lexical| match edition {
            Edition::Legacy => legacy_numeric_version(lexical, document.location(root)).map(|_| ()),
            #[cfg(test)]
            Edition::Modern => compiler::validate_declared_version(document, root, lexical),
        },
        &mut |document, template| {
            lower_selected_template(
                document,
                template,
                edition,
                version,
                &globals,
                if parameter_rule == Some(template) {
                    &[ProvenSlot::SourceArgument]
                } else {
                    initial_slots
                },
            )
        },
        &mut |document, element, declared, superseded| {
            let declaration =
                lower_output_declaration(document, element, declared, superseded, validated)?;
            let settings = &declaration.settings;
            if matches!(edition, Edition::Legacy)
                && let Some(method) = settings.method.as_deref()
            {
                let xml = method == "xml";
                if identifier_method_is_xml.is_some_and(|previous| previous != xml) {
                    return Err(refusal(document, element));
                }
                if settings.doctype_public.is_some() || settings.doctype_system.is_some() {
                    identifier_method_is_xml = Some(xml);
                }
            }
            Ok(declaration)
        },
        &mut |document, element, name| {
            compiler::compile_named_template_with_body_and_validation(
                document,
                element,
                name,
                &mut |document, element| {
                    validate_template_attributes(document, element, version)?;
                    validate_literal_parameters(document, element, edition, version)
                },
                &mut |document, parent, excluded, bindings| {
                    body_excluding(
                        document,
                        parent,
                        edition,
                        version,
                        0,
                        StaticBindings {
                            proven_slots: if parameter_rule == Some(parent) {
                                &[ProvenSlot::SourceArgument]
                            } else {
                                &[]
                            },
                            locals: bindings,
                            globals: &globals,
                        },
                        excluded,
                    )
                },
            )
        },
        &mut lower_selected_global,
    )?;
    let context = match edition {
        Edition::Legacy => {
            compiler::stylesheet_preprocessing::StylesheetCompilationContext::selected_legacy()
        }
        #[cfg(test)]
        Edition::Modern => compilation_context(edition, preprocessing),
    };
    let mut program = context.qualify_module(program);
    // Attribute-set linking consumes use sites. Leave them intact until
    // declarations from every included and imported module are merged.
    compiler::finalize_decimal_formats(&mut program)?;
    compiler::finalize_character_maps(&mut program)?;
    Ok(program)
}

fn validate_selected_source_whitespace(
    document: &Document,
    element: NodeId,
) -> Result<(), CompileFailure> {
    require_probe_attribute_set(document, element, "elements")?;
    let names = required_attribute(document, element, None, "elements")?;
    if names.split_whitespace().next().is_none()
        || !names.split_whitespace().all(|name| {
            name == "*"
                || is_ascii_ncname(name)
                || name.split_once(':').is_some_and(|(prefix, local)| {
                    is_ascii_ncname(prefix) && (local == "*" || is_ascii_ncname(local))
                })
        })
    {
        return Err(refusal(document, element));
    }
    ensure_no_meaningful_children(document, element, "source whitespace declaration")
}

fn rooted_source_variable(document: &Document, element: NodeId) -> bool {
    is_xslt_element(document, element, "variable")
        && document.attributes(element).len() == 2
        && document.children(element).is_empty()
        && optional_attribute(document, element, None, "name").is_some_and(parameter_ncname)
        && optional_attribute(document, element, None, "select").is_some_and(|path| {
            rooted_named_child_path(path) && path.is_ascii() && path.matches('/').count() == 2
        })
}

fn sole_document_focus_parameter(document: &Document, root: NodeId, element: NodeId) -> bool {
    is_xslt_element(document, element, "param")
        && document.attributes(element).len() == 2
        && document.children(element).is_empty()
        && matches!(
            optional_attribute(document, element, None, "select"),
            Some("count(*)" | "comment()")
        )
        && optional_attribute(document, element, None, "name")
            .is_some_and(|name| name.len() <= 4096 && name.is_ascii() && is_ascii_ncname(name))
        && document.children(root).iter().all(|&other| {
            other == element
                || !(is_xslt_element(document, other, "param")
                    || is_xslt_element(document, other, "variable"))
        })
}

fn literal_document_global(document: &Document, element: NodeId, select: &str) -> bool {
    is_xslt_element(document, element, "variable")
        && matches!(parse_literal_document_call(select.trim()), Some((reference, None, tail)) if !reference.is_empty() && tail.is_empty())
}

fn lower_selected_global(
    document: &Document,
    element: NodeId,
    kind: compiler::GlobalBindingKind,
) -> Result<compiler::GlobalBinding, CompileFailure> {
    compiler::compile_global_binding_with(document, element, kind, |document, element, label| {
        // Only the standalone source-tree proof admits xml:space on a global.
        if selected_source_global::explicit_space(document, element) {
            return compiler::xslt10_global_constructor_compiler::compile_source_value_tree(
                document, element, None,
            )?
            .ok_or_else(|| refusal(document, element));
        }
        if let Some(select) = optional_attribute(document, element, None, "select")
            && literal_document_global(document, element, select)
        {
            return compiler::compile_literal_document_global(document, element, select)?
                .ok_or_else(|| refusal(document, element));
        }
        compiler::compile_global_default(document, element, label)
    })
}

// A dependency leaf can be overridden by its importer. Only a standalone
// compilation proves that the referenced parameter is the final binding.
fn selected_parameter_alias(document: &Document, root: NodeId, element: NodeId) -> bool {
    let valid_name = |name: &str| name.len() <= 4096 && name.is_ascii() && is_ascii_ncname(name);
    if !is_xslt_element(document, element, "variable")
        || document.attributes(element).len() != 2
        || !document.children(element).is_empty()
        || !optional_attribute(document, element, None, "name").is_some_and(valid_name)
    {
        return false;
    }
    let Some(target) = optional_attribute(document, element, None, "select")
        .and_then(|select| select.strip_prefix('$'))
        .filter(|name| valid_name(name))
    else {
        return false;
    };
    document.children(root).iter().any(|&child| {
        is_xslt_element(document, child, "param")
            && optional_attribute(document, child, None, "name") == Some(target)
    })
}

// Selected globals admit constant strings, bounded positive integers,
// a childless empty-string default, and one literal document root.
// Reads remain limited by the separately guarded selected expressions.
fn validate_selected_global_binding(
    document: &Document,
    element: NodeId,
) -> Result<(), CompileFailure> {
    for attribute in document.attributes(element) {
        let name = document.name(*attribute).expect("attribute name");
        if name.namespace.is_some() || !matches!(name.local.as_str(), "name" | "select") {
            return Err(refusal(document, *attribute));
        }
    }
    let Some(select) = optional_attribute(document, element, None, "select") else {
        if document.children(element).is_empty()
            && optional_attribute(document, element, None, "name").is_some_and(is_ascii_ncname)
        {
            return Ok(());
        }
        return Err(refusal(document, element));
    };
    if literal_document_global(document, element, select) {
        return ensure_no_meaningful_children(document, element, "global binding");
    }
    if selected_positive_integer_literal(select)
        && document.children(element).is_empty()
        && optional_attribute(document, element, None, "name")
            .is_some_and(|name| name.is_ascii() && is_ascii_ncname(name))
    {
        return Ok(());
    }
    let string_argument = select
        .strip_prefix("string(")
        .and_then(|value| value.strip_suffix(')'));
    // The shared direct-global literal path currently accepts single quotes;
    // its string() folder accepts either delimiter. Do not overstate this guard.
    if xpath_string_literal(string_argument.unwrap_or(select)).is_none()
        || string_argument.is_none() && !select.starts_with('\'')
    {
        return Err(refusal(document, element));
    }
    ensure_no_meaningful_children(document, element, "global binding")
}

#[derive(Default)]
struct StaticSetScope {
    declarations: usize,
    references: usize,
}

fn validate_static_attribute_set(
    document: &Document,
    element: NodeId,
    standalone: bool,
    sets: &mut StaticSetScope,
) -> Result<(), CompileFailure> {
    let reference = optional_attribute(document, element, None, "use-attribute-sets");
    sets.declarations += 1;
    sets.references += usize::from(reference.is_some());
    // Every matching declaration is visited recursively. Count edges even
    // when multiple declarations contribute to the same expanded name.
    if sets.references > 0 && (!standalone || sets.references > 2 || sets.declarations > 8) {
        return Err(refusal(document, element));
    }
    for attr in document.attributes(element) {
        let name = document.name(*attr).expect("attribute");
        if name.namespace.is_some() || !matches!(name.local.as_str(), "name" | "use-attribute-sets")
        {
            return Err(refusal(document, *attr));
        }
    }
    if reference.is_some_and(|names| {
        names.len() > 4096 || !names.is_ascii() || !is_ascii_ncname(names.trim())
    }) || !is_ascii_ncname(required_attribute(document, element, None, "name")?)
    {
        return Err(refusal(document, element));
    }
    for child in meaningful_children(document, element) {
        if !is_xslt_element(document, child, "attribute") {
            return Err(refusal(document, child));
        }
        require_probe_attribute_set(document, child, "name")?;
        if !is_ascii_ncname(required_attribute(document, child, None, "name")?)
            || meaningful_children(document, child)
                .iter()
                .any(|node| document.kind(*node) != NodeKind::Text)
        {
            return Err(refusal(document, child));
        }
    }
    Ok(())
}

fn selected_pattern_admitted(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
    edition: Edition,
) -> bool {
    use crate::xslt::golden_semantics_experiment::MatchPattern;
    if matches!(lexical, "/" | "text()")
        || is_ascii_ncname(lexical)
        || matches!(pattern, MatchPattern::ElementWithAttributeValue { .. })
    {
        return true;
    }
    if !matches!(edition, Edition::Legacy) {
        return false;
    }
    matches!(
        lexical,
        "*" | "@*"
            | "attribute::*"
            | "attribute::node()"
            | "child::*"
            | "node()"
            | "comment()"
            | "processing-instruction()"
    ) || selected_named_attribute_pattern(lexical)
        || selected_parent_attribute_wildcard_pattern(lexical)
        || selected_named_descendant_pattern(lexical)
        || selected_three_name_pattern(lexical)
        || selected_rooted_descendant_child_pattern(lexical)
        || selected_child_wildcard_pattern(lexical)
        || selected_namespace_wildcard_pattern(lexical)
        || selected_element_predicates(lexical, pattern)
        || selected_keys::static_pattern(lexical, pattern)
        || selected_id_pattern(lexical, pattern)
        || selected_pi_match(lexical, pattern)
        || selected_node_string_literal(lexical, pattern)
        || selected_wildcard_attribute_literal(lexical, pattern)
        || selected_wildcard_attribute_presence(lexical, pattern)
        || selected_qualified_attribute_pattern(lexical)
        || selected_qualified_element_pattern(lexical)
        || lexical
            .strip_prefix('/')
            .unwrap_or(lexical)
            .split('/')
            .all(is_ascii_ncname)
        || lexical
            .strip_prefix('/')
            .and_then(|path| path.strip_suffix("/*"))
            .is_some_and(|path| path.split('/').all(is_ascii_ncname))
        || lexical.strip_prefix("//").is_some_and(is_ascii_ncname)
        || matches!(
            pattern,
            MatchPattern::ElementWithAttribute { .. } | MatchPattern::AnyElementNumberEquals(_)
        )
        || matches!(pattern, MatchPattern::AnyElementBooleanPredicate(predicate) if selected_match_boolean_admitted(predicate))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PredicateArm<'a> {
    Position(&'a str),
    Attributes(&'a str),
}

fn predicate_union_arm<'a>(
    part: &'a str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> Option<PredicateArm<'a>> {
    use crate::xslt::golden_semantics_experiment::MatchPattern;
    // Individual admission restricts these tests to unqualified ASCII names.
    let (name, _) = part.split_once('[')?;
    match pattern {
        MatchPattern::ElementAtNamedSiblingBoundary { .. } => Some(PredicateArm::Position(name)),
        MatchPattern::ElementWithTwoAttributeValues { .. } => Some(PredicateArm::Attributes(name)),
        _ => None,
    }
}

fn selected_element_predicates(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xslt::golden_semantics_experiment::{MatchPattern, NamedSiblingBoundary};
    if lexical.len() > 4096 {
        return false;
    }
    match pattern {
        MatchPattern::ElementWithTwoAttributeValues { .. } => true,
        MatchPattern::ElementWithSequentialPredicates { predicates, .. } => {
            selected_sequence_pattern(lexical, predicates)
        }
        // Rust's unsigned integer parser also accepts a leading plus,
        // outside the selected positional subset.
        MatchPattern::ElementAtNamedSiblingBoundary {
            boundary:
                NamedSiblingBoundary::Exact(_)
                | NamedSiblingBoundary::Last
                | NamedSiblingBoundary::Before(_),
            ..
        }
        | MatchPattern::ElementAtNamedSiblingWithAttributeValue { .. } => !lexical.contains('+'),
        _ => false,
    }
}

fn selected_sequence_pattern(
    lexical: &str,
    predicates: &[crate::xslt::golden_semantics_experiment::MatchSequencePredicate],
) -> bool {
    use crate::xslt::golden_semantics_experiment::MatchSequencePredicate as P;
    let Some((_, filters)) = lexical.split_once('[') else {
        return false;
    };
    if !filters.is_ascii() || filters.contains(['+', '-']) {
        return false;
    }
    // Keep bare usize positions and divisors in the same range on WASM and native.
    matches!(
        predicates,
        [P::PositionModulo { .. }, P::Position { .. }]
            | [
                P::PositionModulo { .. },
                P::Position { .. },
                P::Position { .. } | P::Last | P::AttributeNumber { .. }
            ]
            | [P::PositionModulo { .. }, P::AttributeNumber { .. }, P::Last]
            | [P::AttributeModulo { .. }, P::Position { .. }, P::Last]
    ) && predicates.iter().all(|predicate| match predicate {
        P::PositionModulo { divisor, .. } => *divisor != 0 && i32::try_from(*divisor).is_ok(),
        P::Position { value, .. } => i32::try_from(*value).is_ok(),
        P::AttributeModulo { divisor, .. } => *divisor > 0,
        P::AttributeNumber { .. } | P::Last => true,
    })
}

fn selected_standalone_attribute_predicate(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
    match_only: bool,
) -> bool {
    use crate::xslt::golden_semantics_experiment::MatchPattern;
    // Shared compilation validates the name literal or presence test.
    lexical.len() <= 4096
        && lexical.is_ascii()
        && match pattern {
            MatchPattern::AttributeNameEquals(_) => true,
            MatchPattern::AnyElementWithAttribute(name) => {
                (lexical.starts_with("node()[@") && name.namespace.is_none())
                    || (match_only && lexical.starts_with("*[@") && name.namespace.is_some())
            }
            _ => false,
        }
}

fn positional_path_pair(pattern: &str) -> bool {
    fn positioned_name(step: &str) -> Option<&str> {
        let (name, position) = step.strip_suffix(']')?.split_once('[')?;
        (is_ascii_ncname(name) && positive_position(position)).then_some(name)
    }
    let Some((left, right)) = pattern.split_once('|') else {
        return false;
    };
    let (rooted, relative) = if left.trim().starts_with("//") {
        (left.trim(), right.trim())
    } else {
        (right.trim(), left.trim())
    };
    let Some(name) = rooted.strip_prefix("//").and_then(positioned_name) else {
        return false;
    };
    relative.split_once('/').is_some_and(|(parent, step)| {
        is_ascii_ncname(parent) && positioned_name(step) == Some(name)
    })
}

fn selected_descendant_position(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xslt::golden_semantics_experiment::{MatchPattern, NamedSiblingBoundary};
    if lexical.len() > 4096 || !lexical.is_ascii() {
        return false;
    }
    let Some((path, predicate)) = lexical.strip_suffix(']').and_then(|p| p.split_once('[')) else {
        return false;
    };
    if !selected_named_descendant_pattern(path) {
        return false;
    }
    match pattern {
        MatchPattern::Path(_) => positive_position(predicate),
        MatchPattern::DescendantElementAtNamedSiblingBoundary {
            boundary: NamedSiblingBoundary::NotExact(_),
            ..
        } => predicate
            .trim()
            .strip_prefix("position()")
            .and_then(|p| p.trim_start().strip_prefix("!="))
            .is_some_and(|digits| positive_position(digits.trim())),
        _ => false,
    }
}

fn positive_wildcard_position(step: &str) -> bool {
    step.strip_prefix("*[")
        .and_then(|s| s.strip_suffix(']'))
        .is_some_and(positive_position)
}

fn positive_position(digits: &str) -> bool {
    digits.bytes().all(|byte| byte.is_ascii_digit()) && digits.parse::<u32>().is_ok_and(|n| n > 0)
}

fn selected_rooted_descendant(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
    match_only: bool,
) -> bool {
    use crate::xpath::path_experiment::PathStep;
    use crate::xslt::golden_semantics_experiment::MatchPattern;

    let MatchPattern::Path(path) = pattern else {
        return false;
    };
    if lexical.len() > 4096 || !lexical.is_ascii() || !path.is_bounded_descendant_named_match_path()
    {
        return false;
    }
    let Some(tail) = lexical.strip_prefix("//") else {
        return false;
    };
    if !path.has_no_predicates() {
        // Shared lowering has already proved a single positional or attribute test.
        let [PathStep::ChildNamed(name)] = path.steps.as_slice() else {
            return false;
        };
        if match_only && value_admission::child_attribute_equality(tail) {
            return true;
        }
        return tail
            .strip_prefix(name.as_str())
            .and_then(|suffix| suffix.strip_prefix('['))
            .and_then(|digits| digits.strip_suffix(']'))
            .is_some_and(positive_position);
    }
    match path.steps.as_slice() {
        // Shared lowering has already removed the static true predicate.
        [PathStep::ChildNamed(name)] => tail.strip_suffix("[true()]") == Some(name.as_str()),
        [
            PathStep::ChildNamed(ancestor),
            PathStep::DescendantOrSelfAnyNode,
            PathStep::ChildNamed(leaf),
        ] => tail.split_once("//") == Some((ancestor.as_str(), leaf.as_str())),
        _ => false,
    }
}

fn selected_named_attribute_threshold(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xslt::golden_semantics_experiment::{
        MatchBooleanPredicate, MatchNumericRelation, MatchPattern,
    };
    let MatchPattern::ElementBooleanPredicate {
        element,
        predicate:
            MatchBooleanPredicate::AttributeNumber {
                attribute,
                relation: MatchNumericRelation::Greater,
                ..
            },
    } = pattern
    else {
        return false;
    };
    lexical.len() <= 4096
        && lexical.is_ascii()
        && element.namespace.is_none()
        && attribute.namespace.is_none()
        && lexical
            .strip_suffix(']')
            .and_then(|s| s.split_once("[@"))
            .is_some_and(|(name, test)| {
                name == element.local && selected_attribute_threshold_test(test)
            })
}

fn selected_match_only_pattern(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xslt::golden_semantics_experiment::MatchPattern;
    if selected_keys::descendant_match_pattern(lexical, pattern) {
        return true;
    }
    let MatchPattern::Path(path) = pattern else {
        return false;
    };
    indexed_attribute_path(lexical)
        || (lexical.len() <= 4096
            && lexical.is_ascii()
            && path.is_named_child_with_nested_child_existence())
        || (indexed_last_child_position(lexical).is_some()
            && path.has_fixed_middle_and_last_child_positions())
}

fn selected_id_attribute_threshold(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xpath::path_experiment::PathStep;
    use crate::xslt::golden_semantics_experiment::{MatchPattern, Xslt10IdArgument};
    let MatchPattern::Xslt10IdLookup(lookup) = pattern else {
        return false;
    };
    if lexical.len() > 4096 || !lexical.is_ascii() {
        return false;
    }
    let (Xslt10IdArgument::Literal(ids), Some(path)) = (&lookup.argument, &lookup.relative_path)
    else {
        return false;
    };
    let Some((call, step)) = lexical.strip_prefix("id(").and_then(|s| s.split_once(")/")) else {
        return false;
    };
    if crate::xpath::static_string_experiment::quoted_literal(call) != Some(ids.as_str())
        || ids.trim().is_empty()
        || !ids.split_ascii_whitespace().all(is_ascii_ncname)
        || path.has_no_predicates()
    {
        return false;
    }
    let Some((child, test)) = step.strip_suffix(']').and_then(|s| s.split_once("[@")) else {
        return false;
    };
    let child_matches = match path.steps.as_slice() {
        [PathStep::ChildAnyElement] => child == "*",
        [PathStep::ChildNamed(name)] => child == name && is_ascii_ncname(child),
        _ => false,
    };
    child_matches && selected_attribute_threshold_test(test)
}

fn selected_attribute_threshold_test(test: &str) -> bool {
    let Some((attribute, threshold)) = test.split_once('>') else {
        return false;
    };
    let threshold = threshold.trim();
    is_ascii_ncname(attribute.trim_end())
        && threshold.bytes().all(|b| b.is_ascii_digit())
        && threshold.parse::<i32>().is_ok()
}

fn selected_id_pattern(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xpath::path_experiment::PathStep;
    use crate::xslt::golden_semantics_experiment::{MatchPattern, Xslt10IdArgument};
    let MatchPattern::Xslt10IdLookup(lookup) = pattern else {
        return false;
    };
    lexical.len() <= 4096
        && matches!(lookup.argument, Xslt10IdArgument::Literal(_))
        && lookup.relative_path.as_ref().is_none_or(|path| {
            if matches!(path.steps.as_slice(), [PathStep::ChildText]) {
                return path.has_no_predicates()
                    && (lexical.ends_with(")/text()") || lexical.ends_with(")//text()"));
            }
            if let [PathStep::ChildNamed(name)] = path.steps.as_slice() {
                // Only the // abbreviation immediately after the literal ID.
                return path.has_no_predicates()
                    && is_ascii_ncname(name)
                    && lexical
                        .rsplit_once(")//")
                        .is_some_and(|(_, tail)| tail == name);
            }
            (2..=3).contains(&path.steps.len())
                && path.is_plain_relative_child_path()
                && path
                    .steps
                    .iter()
                    .all(|step| matches!(step, PathStep::ChildNamed(name) if is_ascii_ncname(name)))
        })
}

fn qualified_element_union(pattern: &str) -> bool {
    pattern.len() <= 4096
        && pattern.contains(':')
        && (2..=4).contains(&pattern.split('|').count())
        && pattern.split('|').map(str::trim).all(|part| {
            part == "*"
                || is_ascii_ncname(part)
                || selected_qualified_element_pattern(part)
                || (!part.starts_with('@') && selected_namespace_wildcard_pattern(part))
        })
}

fn selected_kind_pattern_union(pattern: &str) -> bool {
    pattern.len() <= 4096
        && (2..=8).contains(&pattern.split('|').count())
        && pattern.split('|').all(|part| {
            matches!(
                part.trim(),
                "*" | "@*"
                    | "child::*"
                    | "attribute::*"
                    | "node()"
                    | "text()"
                    | "comment()"
                    | "processing-instruction()"
            )
        })
}

fn selected_namespace_wildcard_pattern(lexical: &str) -> bool {
    lexical.len() <= 4096
        && lexical
            .strip_prefix('@')
            .unwrap_or(lexical)
            .strip_suffix(":*")
            .is_some_and(is_ascii_ncname)
}

fn selected_pi_match(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xslt::golden_semantics_experiment::{
        MatchNodeTest, MatchPattern, MatchStringPredicate,
    };
    lexical.len() <= 4096
        && match pattern {
            MatchPattern::ProcessingInstructionNamed(target) => is_ascii_ncname(target),
            MatchPattern::NodeStringPredicate {
                node_test: MatchNodeTest::ProcessingInstruction(target),
                predicate: MatchStringPredicate::Equals(_),
            } => target.as_deref().is_none_or(is_ascii_ncname),
            _ => false,
        }
}

fn selected_node_string_literal(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xslt::golden_semantics_experiment::{
        MatchNodeTest, MatchPattern, MatchStringPredicate,
    };
    lexical.len() <= 4096
        && matches!(
            pattern,
            MatchPattern::NodeStringPredicate {
                node_test: MatchNodeTest::Text | MatchNodeTest::Comment,
                predicate: MatchStringPredicate::Equals(_),
            } | MatchPattern::NodeStringPredicate {
                node_test: MatchNodeTest::Element(crate::xml::quick_xml_experiment::ExpandedName {
                    namespace: None,
                    ..
                }),
                predicate: MatchStringPredicate::Equals(_)
                    | MatchStringPredicate::NotEquals(_)
                    | MatchStringPredicate::EqualsEither(_, _),
            }
        )
}

fn selected_wildcard_attribute_literal(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xslt::golden_semantics_experiment::MatchPattern;
    if lexical.len() > 4096 || !lexical.starts_with("*[@") {
        return false;
    }
    match pattern {
        MatchPattern::AnyElementWithAttributeValue { attribute, .. } => {
            attribute.namespace.is_none() && is_ascii_ncname(&attribute.local)
        }
        // Shared integer parsing also accepts a sign. Only unsigned literals here.
        MatchPattern::AnyElementWithAttributeNumberEquals { .. } => !lexical
            .split_once('=')
            .is_some_and(|(_, value)| value.starts_with(['+', '-'])),
        _ => false,
    }
}

fn selected_wildcard_attribute_presence(
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    lexical.len() <= 4096
        && lexical.starts_with("*[")
        && matches!(pattern,
            crate::xslt::golden_semantics_experiment::MatchPattern::AnyElementWithAttribute(name)
                if name.namespace.is_none() && is_ascii_ncname(&name.local))
}

fn selected_qualified_attribute_pattern(lexical: &str) -> bool {
    lexical.len() <= 4096
        && lexical
            .strip_prefix('@')
            .is_some_and(selected_qualified_element_pattern)
}

fn selected_qualified_element_pattern(lexical: &str) -> bool {
    lexical.len() <= 4096
        && lexical
            .split_once(':')
            .is_some_and(|(prefix, local)| is_ascii_ncname(prefix) && is_ascii_ncname(local))
}

fn selected_priority(value: &str, legacy_reader: bool) -> bool {
    let value = value.trim();
    // Even rounding 38 nines up to 10^38 fits the shared reader's u128 whole part.
    let digits = value.strip_prefix('-').unwrap_or(value);
    value.parse::<i32>().is_ok()
        || (legacy_reader
            && (1..=38).contains(&digits.len())
            && digits.bytes().all(|byte| byte.is_ascii_digit()))
        || value.len() <= 4096
            && !value.starts_with('+')
            && value.split_once('.').is_some_and(|(whole, fraction)| {
                if fraction.is_empty() {
                    return whole.parse::<i32>().is_ok();
                }
                (matches!(whole, "" | "-") || whole.parse::<i32>().is_ok())
                    && fraction.len() <= 18
                    && (matches!(fraction.trim_end_matches('0'), "" | "25" | "5" | "75")
                        || (legacy_reader && fraction.bytes().all(|b| b.is_ascii_digit())))
            })
}

fn selected_root_qname(
    document: &Document,
    template: NodeId,
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xpath::path_experiment::PathStep;
    use crate::xslt::golden_semantics_experiment::MatchPattern;
    document.attributes(template).len() == 1
        && lexical.len() <= 4096
        && lexical
            .strip_prefix('/')
            .is_some_and(|qname| bound_prefixed_qname(document, template, qname))
        && matches!(pattern, MatchPattern::Path(path) if path.starts_at_document_node()
            && path.has_no_predicates()
            && matches!(path.steps.as_slice(), [PathStep::ChildExpandedName(_)]))
}

fn selected_mode_wildcard_path(
    document: &Document,
    template: NodeId,
    lexical: &str,
    pattern: &crate::xslt::golden_semantics_experiment::MatchPattern,
) -> bool {
    use crate::xslt::golden_semantics_experiment::MatchPattern;
    if lexical.len() > 4096
        || !lexical.is_ascii()
        || !matches!(pattern, MatchPattern::Path(_))
        || document.attributes(template).len() != 2
        || !optional_attribute(document, template, None, "mode")
            .is_some_and(|mode| mode.len() <= 4096 && is_ascii_ncname(mode))
    {
        return false;
    }
    if let Some(rooted) = lexical.strip_prefix('/') {
        rooted
            .strip_suffix("//*")
            .or_else(|| rooted.strip_suffix("/*"))
            .is_some_and(is_ascii_ncname)
    } else {
        lexical.strip_suffix("//*").is_some_and(is_ascii_ncname)
    }
}

fn selected_child_wildcard_pattern(lexical: &str) -> bool {
    if lexical.len() > 4096 {
        return false;
    }
    let mut steps = lexical.split('/');
    if !steps.next().is_some_and(is_ascii_ncname) {
        return false;
    }
    let mut count = 1;
    let mut wildcards = 0;
    for step in steps {
        count += 1;
        if count > 3 || (step != "*" && !is_ascii_ncname(step)) {
            return false;
        }
        wildcards += usize::from(step == "*");
    }
    (2..=3).contains(&count) && (1..=2).contains(&wildcards)
}

fn selected_rooted_descendant_child_pattern(lexical: &str) -> bool {
    lexical.len() <= 4096
        && lexical.strip_prefix("//").is_some_and(|path| {
            path.split_once('/')
                .is_some_and(|(parent, child)| is_ascii_ncname(parent) && is_ascii_ncname(child))
        })
}

fn indexed_attribute_path(pattern: &str) -> bool {
    if pattern.len() > 4096 || !pattern.is_ascii() {
        return false;
    }
    let mut steps = pattern.split('/');
    let (Some(first), Some(second), Some(leaf), Some(attribute), None) = (
        steps.next(),
        steps.next(),
        steps.next(),
        steps.next(),
        steps.next(),
    ) else {
        return false;
    };
    let indexed = |step: &str, marker: &str| {
        step.strip_suffix(']')
            .and_then(|s| s.split_once(marker))
            .is_some_and(|(name, digits)| is_ascii_ncname(name) && positive_position(digits))
    };
    indexed(first, "[")
        && indexed(second, "[position()=")
        && is_ascii_ncname(leaf)
        && attribute.strip_prefix('@').is_some_and(is_ascii_ncname)
}

fn indexed_last_child_position(path: &str) -> Option<&str> {
    if path.len() > 4096 || !path.is_ascii() {
        return None;
    }
    let (first, tail) = path.split_once('/')?;
    let (middle, last) = tail.split_once('/')?;
    let (middle, position) = middle.strip_suffix(']')?.split_once('[')?;
    let last = last.strip_suffix("[last()]")?;
    (is_ascii_ncname(first)
        && is_ascii_ncname(middle)
        && is_ascii_ncname(last)
        && !position.contains(['[', ']']))
    .then_some(position)
}

fn selected_three_name_pattern(lexical: &str) -> bool {
    // Plain child paths already have their own admission and union rules.
    if lexical.len() > 4096
        || !lexical.is_ascii()
        || !(lexical.contains("//") || lexical.contains("child::"))
    {
        return false;
    }
    let Some((first, tail)) = lexical.split_once('/') else {
        return false;
    };
    let Some((middle, last)) = tail.strip_prefix('/').unwrap_or(tail).split_once('/') else {
        return false;
    };
    let last = last.strip_prefix('/').unwrap_or(last);
    is_ascii_ncname(first)
        && [middle, last]
            .into_iter()
            .all(|step| is_ascii_ncname(step.strip_prefix("child::").unwrap_or(step)))
}

fn selected_named_descendant_pattern(lexical: &str) -> bool {
    lexical.len() <= 4096
        && lexical
            .split_once("//")
            .is_some_and(|(ancestor, descendant)| {
                is_ascii_ncname(ancestor) && is_ascii_ncname(descendant)
            })
}

fn selected_parent_attribute_wildcard_pattern(lexical: &str) -> bool {
    lexical.len() <= 4096 && lexical.strip_suffix("/@*").is_some_and(is_ascii_ncname)
}

fn selected_named_attribute_pattern(lexical: &str) -> bool {
    lexical.len() <= 4096 && lexical.strip_prefix('@').is_some_and(is_ascii_ncname)
}

fn selected_match_boolean_admitted(
    predicate: &crate::xslt::golden_semantics_experiment::MatchBooleanPredicate,
) -> bool {
    // These shared typed leaves have no declared-version-dependent lowering.
    // Do not equate all implemented predicate variants with selected admission.
    use crate::xslt::golden_semantics_experiment::MatchBooleanPredicate as P;
    match predicate {
        P::ContextNumberEquals(_) | P::Position { .. } | P::AttributeEquals { .. } => true,
        P::And(left, right) | P::Or(left, right) => {
            selected_match_boolean_admitted(left) && selected_match_boolean_admitted(right)
        }
        P::Not(inner) => selected_match_boolean_admitted(inner),
        P::AttributeNumber { .. } => false,
    }
}

fn lower_selected_template(
    document: &Document,
    template: NodeId,
    edition: Edition,
    version: LocalVersion,
    globals: &[String],
    initial_slots: &[ProvenSlot],
) -> Result<crate::xslt::golden_semantics_experiment::Template, CompileFailure> {
    validate_literal_parameters(document, template, edition, version)?;
    compiler::compile_template_with_body_and_validation(
        document,
        template,
        &mut |document, element| validate_template_attributes(document, element, version),
        &mut |document, parent, excluded, bindings| {
            body_excluding(
                document,
                parent,
                edition,
                version,
                0,
                StaticBindings {
                    proven_slots: initial_slots,
                    locals: bindings,
                    globals,
                },
                excluded,
            )
        },
    )
}

fn plain_matched_parameter(
    document: &Document,
    element: NodeId,
    child: NodeId,
    version: LocalVersion,
) -> bool {
    matches!(version, LocalVersion::LegacyNormal)
        && document.attributes(element).len() == 1
        && optional_attribute(document, element, None, "match")
            .is_some_and(|s| s.len() <= 4096 && s.is_ascii() && is_ascii_ncname(s))
        && document.children(child).is_empty()
}

fn parameter_ncname(name: &str) -> bool {
    name.len() <= 4096 && name.is_ascii() && is_ascii_ncname(name)
}

fn attribute_parameter(
    document: &Document,
    element: NodeId,
    child: NodeId,
    version: LocalVersion,
    select: &str,
) -> bool {
    matches!(version, LocalVersion::LegacyNormal)
        && document.attributes(element).len() == 1
        && (optional_attribute(document, element, None, "match") == Some("*")
            || optional_attribute(document, element, None, "name").is_some_and(parameter_ncname))
        && document.attributes(child).len() == 2
        && document.children(child).is_empty()
        && optional_attribute(document, child, None, "name").is_some_and(parameter_ncname)
        && select.len() <= 4096
        && select.strip_prefix('@').is_some_and(parameter_ncname)
}

fn validate_literal_parameters(
    document: &Document,
    element: NodeId,
    edition: Edition,
    version: LocalVersion,
) -> Result<(), CompileFailure> {
    // The shared parameter compiler owns the default value and its type.
    let mut first_attribute = None;
    for (index, child) in meaningful_children(document, element)
        .into_iter()
        .enumerate()
    {
        if !is_xslt_element(document, child, "param") {
            continue;
        }
        if !matches!(edition, Edition::Legacy) {
            return Err(refusal(document, child));
        }
        for attribute in document.attributes(child) {
            let name = document.name(*attribute).expect("attribute");
            if name.namespace.is_some() || !matches!(name.local.as_str(), "name" | "select") {
                return Err(refusal(document, *attribute));
            }
        }
        if let Some(select) = optional_attribute(document, child, None, "select") {
            let named_integer = matches!(version, LocalVersion::LegacyNormal)
                && selected_positive_integer_literal(select)
                && document.children(child).is_empty()
                && optional_attribute(document, element, None, "name").is_some()
                && optional_attribute(document, element, None, "match").is_none();
            let matched_default = plain_matched_parameter(document, element, child, version)
                && (selected_positive_integer_literal(select)
                    || (select.starts_with("substring-before(")
                        && value_admission::literal_delimiter_value(select))
                    || (select.len() <= 4096 && select.is_ascii() && is_ascii_ncname(select)));
            let attribute = attribute_parameter(document, element, child, version, select);
            if index == 0 && attribute {
                first_attribute = optional_attribute(document, child, None, "name");
            }
            let preceding = index == 1
                && first_attribute.is_some_and(|first| {
                    document.attributes(child).len() == 2
                        && document.children(child).is_empty()
                        && optional_attribute(document, child, None, "name")
                            .is_some_and(|name| name != first && parameter_ncname(name))
                        && select.strip_prefix('$') == Some(first)
                });
            if !named_integer
                && !matched_default
                && xpath_string_literal(select).is_none()
                && !attribute
                && !preceding
            {
                return Err(refusal(document, child));
            }
            ensure_no_meaningful_children(document, child, "xsl:param")?;
        }
        if meaningful_children(document, child)
            .iter()
            .any(|node| document.kind(*node) != NodeKind::Text)
        {
            return Err(refusal(document, child));
        }
    }
    Ok(())
}

fn lower_output_declaration(
    document: &Document,
    element: NodeId,
    declared: &str,
    superseded: bool,
    validated: &ValidatedModule,
) -> Result<compiler::output_compiler::OutputDeclaration, CompileFailure> {
    let version = validated.version;
    match version {
        LocalVersion::ModernWitness(_) => {
            compiler::output_compiler::compile_output(document, element, declared, superseded)
        }
        LocalVersion::LegacyNormal | LocalVersion::LegacyForward => {
            let declaration = compiler::output_compiler::compile_output_with_boolean_policy(
                document,
                element,
                declared,
                superseded,
                compiler::output_compiler::OutputBooleanPolicy::selected_legacy(matches!(
                    version,
                    LocalVersion::LegacyForward
                )),
                &mut |document, element| {
                    validate_output_attributes(document, element, version, validated.standalone)
                },
            )?;
            // Only the verified implicit declaration may rely on its XML
            // partner. The merged settings still pass the graph-level check.
            if validated.implicit_xml_partner == Some(element) {
                if !matches!(declaration.settings.cdata_section_elements.as_slice(), [target] if target.namespace.is_none())
                {
                    return Err(refusal(document, element));
                }
            } else if compiler::selected_legacy_output_limitation(&declaration.settings).is_some() {
                return Err(refusal(document, element));
            }
            Ok(declaration)
        }
    }
}

// XSLT 1.0 section 2.2 recognition, not the shared compiler's capability list.
// Recognized but not yet policy-integrated declarations must still be refused;
// newer declarations must not reach modern lowering through a legacy program.
fn is_legacy_top_level_declaration(local: &str) -> bool {
    matches!(
        local,
        "import"
            | "include"
            | "strip-space"
            | "preserve-space"
            | "output"
            | "key"
            | "decimal-format"
            | "namespace-alias"
            | "attribute-set"
            | "variable"
            | "param"
            | "template"
    )
}

fn refusal(document: &Document, node: NodeId) -> CompileFailure {
    unsupported(
        "FXAR0031",
        "processor policy not yet propagated to this compilation shape",
        document.location(node),
    )
}

fn validate_template_attributes(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
) -> Result<(), CompileFailure> {
    for attribute in document.attributes(element) {
        let name = document.name(*attribute).expect("attribute name");
        if name.namespace.is_some() {
            // The preprocessed stylesheet and shared sequence compiler own whitespace.
            if matches!(version, LocalVersion::LegacyNormal)
                && document.attributes(element).len() == 2
                && name.namespace.as_deref() == Some("http://www.w3.org/XML/1998/namespace")
                && name.local == "space"
                && document.value(*attribute) == Some("preserve")
                && optional_attribute(document, element, None, "match") == Some("/")
            {
                continue;
            }
            return Err(refusal(document, *attribute));
        }
        if name.local == "match"
            || name.local == "name" && !matches!(version, LocalVersion::ModernWitness(_))
        {
            continue;
        }
        if !matches!(version, LocalVersion::ModernWitness(_))
            && optional_attribute(document, element, None, "match").is_some()
        {
            let value = document.value(*attribute).unwrap_or_default();
            if name.local == "mode"
                && (is_ascii_ncname(value)
                    || (optional_attribute(document, element, None, "name").is_none()
                        && bound_prefixed_qname(document, element, value)))
            {
                // Both shared mode readers resolve one name against this element.
                continue;
            }
            // Exact quarters agree in both priority domains. For other bounded
            // fractions require proof that the shared reader uses binary64.
            if name.local == "priority"
                && selected_priority(
                    value,
                    matches!(version, LocalVersion::LegacyNormal)
                        && super::super::uses_xslt10_compatibility(document, element),
                )
            {
                continue;
            }
        }
        // Shared declaration/static-context readers still consume these fields.
        // Do not call them ignored until selected policy reaches those readers.
        if matches!(
            name.local.as_str(),
            "name"
                | "mode"
                | "priority"
                | "xpath-default-namespace"
                | "default-mode"
                | "default-collation"
                | "exclude-result-prefixes"
                | "version"
        ) {
            return Err(refusal(document, *attribute));
        }
        match version {
            LocalVersion::LegacyForward => {}
            LocalVersion::LegacyNormal => {
                return Err(invalid(
                    "XTSE0090",
                    "unknown template attribute outside forward compatibility",
                    document.location(*attribute),
                ));
            }
            LocalVersion::ModernWitness(_) => return Err(refusal(document, *attribute)),
        }
    }
    Ok(())
}

// Private admission ceiling for unparameterized text-output metadata.
fn selected_media_type(value: &str) -> bool {
    value.len() <= 255
        && value.split_once('/').is_some_and(|(kind, subtype)| {
            [kind, subtype].iter().all(|part| {
                part.len() <= 127
                    && part.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
                    && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            })
        })
}

// Keep implicit CDATA independent of graph composition and XHTML inference.
// The writer still selects the method from the actual result.
fn validate_module_output(
    document: &Document,
    root: NodeId,
    child: NodeId,
    version: LocalVersion,
    edition: Edition,
    standalone: bool,
) -> Result<Option<NodeId>, CompileFailure> {
    validate_output_attributes(document, child, version, standalone)?;
    if document
        .attributes(child)
        .iter()
        .any(|&attr| document.name(attr).is_some_and(|n| n.namespace.is_some()))
        && !(standalone && single_literal_root(document, root, child))
    {
        return Err(refusal(document, child));
    }
    if optional_attribute(document, child, None, "encoding")
        .is_some_and(|v| v.eq_ignore_ascii_case("US-ASCII"))
        && !(standalone && single_literal_root(document, root, child))
    {
        return Err(refusal(document, child));
    }
    if matches!(edition, Edition::Legacy)
        && optional_attribute(document, child, None, "method").is_none()
        && let Some(target) = optional_attribute(document, child, None, "cdata-section-elements")
    {
        if !(standalone
            && matches!(version, LocalVersion::LegacyNormal)
            && target.is_ascii()
            && is_ascii_ncname(target))
        {
            return Err(refusal(document, child));
        }
        if paired_xml_output(document, root, child, target) {
            return Ok(Some(child));
        } else if document.attributes(child).len() != 1
            || !single_literal_root(document, root, child)
        {
            return Err(refusal(document, child));
        }
    }
    if matches!(edition, Edition::Legacy)
        && optional_attribute(document, child, None, "method").is_none()
        && (optional_attribute(document, child, None, "doctype-system").is_some()
            || optional_attribute(document, child, None, "doctype-public").is_some())
        && !(standalone && implicit_doctype_root(document, root, child)?)
    {
        return Err(refusal(document, child));
    }
    Ok(None)
}

fn implicit_doctype_root(
    document: &Document,
    root: NodeId,
    output: NodeId,
) -> Result<bool, CompileFailure> {
    let declarations = meaningful_children(document, root);
    let [a, b] = declarations.as_slice() else {
        return Ok(false);
    };
    let template = if *a == output { *b } else { *a };
    if compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, template)? {
        return Ok(false);
    }
    let Some(element) = sole_literal_element(document, template) else {
        return Ok(
            optional_attribute(document, root, None, "version") == Some("1.0")
                && document.attributes(output).len() == 1
                && text_before_html(document, template, output),
        );
    };
    let name = document.name(element).expect("literal element");
    let html = name.local.eq_ignore_ascii_case("html");
    // A lone public identifier is inert only on the inferred XML path.
    if optional_attribute(document, output, None, "doctype-system").is_none()
        && (html
            || name.namespace.is_some()
            || !document.attributes(element).is_empty()
            || !document.children(element).is_empty())
    {
        return Ok(false);
    }
    Ok(match name.namespace.as_deref() {
        None => !html,
        Some("http://www.w3.org/1999/xhtml") => html,
        _ => false,
    })
}

// Prove the first significant result node without setting an explicit method.
// The shared serializer still performs inference on the actual result.
fn text_before_html(document: &Document, template: NodeId, output: NodeId) -> bool {
    if !is_xslt_element(document, template, "template")
        || document.attributes(template).len() != 1
        || optional_attribute(document, template, None, "match") != Some("/")
    {
        return false;
    }
    let [text, html] = *meaningful_children(document, template).as_slice() else {
        return false;
    };
    let [value] = *document.children(text) else {
        return false;
    };
    let Some(name) = document.name(html) else {
        return false;
    };
    let Some(content) = document.value(value) else {
        return false;
    };
    if !is_xslt_element(document, text, "text")
        || document.kind(value) != NodeKind::Text
        || document.kind(html) != NodeKind::Element
        || !document.attributes(html).is_empty()
        || !name.local.eq_ignore_ascii_case("html")
        || content.len() > 4096
    {
        return false;
    }
    let whitespace = crate::xdm::owned_tree_experiment::is_xml_whitespace_only(content);
    match name.namespace.as_deref() {
        None => {
            !whitespace
                && document.attributes(text).is_empty()
                && optional_attribute(document, output, None, "doctype-public").is_some()
        }
        Some(
            ""
            | XSLT_NAMESPACE
            | "http://www.w3.org/1999/xhtml"
            | "http://www.w3.org/XML/1998/namespace",
        ) => false,
        Some(_) => {
            whitespace
                && preserved_text(document, text)
                && optional_attribute(document, output, None, "doctype-system").is_some()
        }
    }
}

fn preserved_text(document: &Document, text: NodeId) -> bool {
    document.attributes(text).len() == 1
        && optional_attribute(
            document,
            text,
            Some("http://www.w3.org/XML/1998/namespace"),
            "space",
        ) == Some("preserve")
}

// Output validation checks standalone graph eligibility. Reuse the same
// constructor proof here so unrelated preserved text stays outside admission.
fn preserved_doctype_prefix(document: &Document, text: NodeId) -> bool {
    if !preserved_text(document, text) {
        return false;
    }
    let Some(template) = document.parent(text) else {
        return false;
    };
    let Some(root) = document.parent(template) else {
        return false;
    };
    let [a, b] = *meaningful_children(document, root).as_slice() else {
        return false;
    };
    let output = if a == template { b } else { a };
    is_xslt_element(document, output, "output")
        && document.attributes(output).len() == 1
        && optional_attribute(document, root, None, "version") == Some("1.0")
        && text_before_html(document, template, output)
}

fn single_literal_root(document: &Document, root: NodeId, output: NodeId) -> bool {
    let declarations = meaningful_children(document, root);
    let [first, second] = declarations.as_slice() else {
        return false;
    };
    let template = if *first == output { *second } else { *first };
    literal_root_template(document, template)
}

fn paired_xml_output(document: &Document, root: NodeId, implicit: NodeId, target: &str) -> bool {
    if document.attributes(implicit).len() != 3
        || optional_attribute(document, implicit, None, "indent") != Some("no")
        || !optional_attribute(document, implicit, None, "encoding")
            .is_some_and(|v| v.eq_ignore_ascii_case("UTF-8"))
    {
        return false;
    }
    let declarations = meaningful_children(document, root);
    let mut others = declarations.iter().copied().filter(|id| *id != implicit);
    let (Some(a), Some(b), None) = (others.next(), others.next(), others.next()) else {
        return false;
    };
    let (explicit, template) = if is_xslt_element(document, a, "output") {
        (a, b)
    } else {
        (b, a)
    };
    is_xslt_element(document, explicit, "output")
        && document.attributes(explicit).len() == 2
        && optional_attribute(document, explicit, None, "method") == Some("xml")
        && optional_attribute(document, explicit, None, "cdata-section-elements")
            .is_some_and(|other| other != target && other.is_ascii() && is_ascii_ncname(other))
        && literal_root_template(document, template)
}

fn literal_root_template(document: &Document, template: NodeId) -> bool {
    sole_literal_element(document, template).is_some_and(|element| {
        document
            .name(element)
            .is_some_and(|name| name.namespace.is_none())
    })
}

fn sole_literal_element(document: &Document, template: NodeId) -> Option<NodeId> {
    if !is_xslt_element(document, template, "template")
        || document.attributes(template).len() != 1
        || optional_attribute(document, template, None, "match") != Some("/")
    {
        return None;
    }
    match meaningful_children(document, template).as_slice() {
        [element] if document.kind(*element) == NodeKind::Element => Some(*element),
        _ => None,
    }
}

fn selected_cdata_targets(value: &str) -> bool {
    if value.len() > 4096 || !value.is_ascii() {
        return false;
    }
    let mut names = value.split_ascii_whitespace();
    if let (Some(first), Some(second), None) = (names.next(), names.next(), names.next()) {
        return first != second && is_ascii_ncname(first) && is_ascii_ncname(second);
    }
    match value.split_once(':') {
        None => is_ascii_ncname(value),
        Some((prefix, local)) => {
            !matches!(prefix, "xml" | "xmlns") && is_ascii_ncname(prefix) && is_ascii_ncname(local)
        }
    }
}

fn selected_output_option(
    document: &Document,
    element: NodeId,
    name: &str,
    value: &str,
    standalone: bool,
) -> bool {
    if name == "encoding" && value.eq_ignore_ascii_case("US-ASCII") {
        return document.attributes(element).len() == 2
            && optional_attribute(document, element, None, "method") == Some("xml");
    }
    // The shared compiler validates the public identifier character set.
    let encoding = optional_attribute(document, element, None, "encoding");
    let indent = optional_attribute(document, element, None, "indent");
    let option_count = match name {
        "version" if value.is_empty() && standalone => {
            return empty_html_version_copy(document, element);
        }
        "version" if compiler::output_compiler::selected_html_version(value) => 1,
        "doctype-public" | "doctype-system" if value.len() <= 4096 && !value.trim().is_empty() => {
            if optional_attribute(document, element, None, "method").is_none() {
                return document.attributes(element).len()
                    == usize::from(
                        optional_attribute(document, element, None, "doctype-system").is_some(),
                    ) + usize::from(
                        optional_attribute(document, element, None, "doctype-public").is_some(),
                    );
            }
            // Each present identifier passes through this check independently.
            usize::from(optional_attribute(document, element, None, "doctype-public").is_some())
                + usize::from(
                    optional_attribute(document, element, None, "doctype-system").is_some(),
                )
        }
        _ => return false,
    };
    let method = optional_attribute(document, element, None, "method");
    (method == Some("html") || (method == Some("xml") && option_count == 2))
        && encoding.is_none_or(|s| s.eq_ignore_ascii_case("UTF-8"))
        && matches!(indent, None | Some("yes" | "no"))
        && document.attributes(element).len()
            == 1 + option_count + usize::from(encoding.is_some()) + usize::from(indent.is_some())
}

// The shared HTML output compiler treats an empty 1.0 version option
// as absent. Limit this recovery to a standalone copy of a named root.
fn empty_html_version_copy(doc: &Document, output: NodeId) -> bool {
    let Some(root) = doc.parent(output) else {
        return false;
    };
    if optional_attribute(doc, root, None, "version") != Some("1.0")
        || doc.attributes(output).len() != 2
        || optional_attribute(doc, output, None, "method") != Some("html")
    {
        return false;
    }
    let [a, b] = *meaningful_children(doc, root).as_slice() else {
        return false;
    };
    let rule = if a == output { b } else { a };
    let Some(copy) = sole_literal_element(doc, rule) else {
        return false;
    };
    is_xslt_element(doc, copy, "copy-of")
        && doc.attributes(copy).len() == 1
        && doc.children(copy).is_empty()
        && optional_attribute(doc, copy, None, "select")
            .is_some_and(|s| s.len() <= 4096 && s.strip_prefix('/').is_some_and(parameter_ncname))
}

fn validate_output_attributes(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    standalone: bool,
) -> Result<(), CompileFailure> {
    for attr in document.attributes(element) {
        let name = document.name(*attr).expect("attribute name");
        if name.namespace.is_some() {
            if matches!(version, LocalVersion::LegacyNormal)
                && document.attributes(element).len() == 3
                && optional_attribute(document, element, None, "method") == Some("xml")
                && matches!(
                    optional_attribute(document, element, None, "indent"),
                    Some("yes" | "no")
                )
                && compiler::is_ignored_xslt10_extension_attribute(document, element, *attr)
            {
                continue;
            }
            return Err(refusal(document, *attr));
        }
        if matches!(version, LocalVersion::LegacyNormal)
            && document.value(*attr).is_some_and(|value| {
                selected_output_option(document, element, &name.local, value, standalone)
            })
        {
            continue;
        }
        if name.local == "standalone" && !matches!(version, LocalVersion::ModernWitness(_)) {
            let encoding = optional_attribute(document, element, None, "encoding");
            if document.attributes(element).len() == 2 + usize::from(encoding.is_some())
                && optional_attribute(document, element, None, "method") == Some("xml")
                && matches!(document.value(*attr), Some("yes" | "no"))
                && encoding.is_none_or(|value| value.eq_ignore_ascii_case("UTF-8"))
            {
                continue;
            }
        }
        if name.local == "media-type"
            && !matches!(version, LocalVersion::ModernWitness(_))
            && document.value(*attr).is_some_and(selected_media_type)
        {
            continue;
        }
        if name.local == "version"
            && matches!(
                version,
                LocalVersion::LegacyNormal | LocalVersion::LegacyForward
            )
            && document.value(*attr) == Some("1.0")
        {
            continue;
        }
        if name.local == "cdata-section-elements"
            && matches!(
                version,
                LocalVersion::LegacyNormal | LocalVersion::LegacyForward
            )
            && document.value(*attr).is_some_and(selected_cdata_targets)
        {
            continue;
        }
        if !matches!(
            name.local.as_str(),
            "method" | "indent" | "omit-xml-declaration" | "encoding"
        ) {
            if !compiler::output_compiler::is_known_output_attribute(&name.local) {
                match version {
                    LocalVersion::LegacyForward => continue,
                    LocalVersion::LegacyNormal => {
                        return Err(invalid(
                            "XTSE0090",
                            "unknown output attribute outside forward compatibility",
                            document.location(*attr),
                        ));
                    }
                    LocalVersion::ModernWitness(_) => {}
                }
            }
            return Err(refusal(document, *attr));
        }
        if name.local == "encoding"
            && !document.value(*attr).is_some_and(|v| {
                v.eq_ignore_ascii_case("UTF-8")
                    || v.eq_ignore_ascii_case("ISO-8859-1")
                    || v.eq_ignore_ascii_case("UTF-16")
            })
        {
            return Err(refusal(document, *attr));
        }
        if matches!(
            version,
            LocalVersion::LegacyNormal | LocalVersion::LegacyForward
        ) && name.local == "method"
            && !document
                .value(*attr)
                .is_some_and(|value| matches!(value.trim(), "xml" | "html" | "text"))
        {
            return Err(refusal(document, *attr));
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum ProvenSlot {
    SourceArgument,
    SoleGlobalString,
    GlobalConversionTree,
    GlobalIteration,
    GlobalTextPathPair,
    NamedChildren { index: usize, steps: usize },
    ContextName { index: usize },
    CopyableVariable { index: usize },
    NamedDescendant { index: usize },
    BranchDescendant { index: usize },
    CountableNodes { index: usize },
    CountableUnion { index: usize },
    DescendantWildcard { index: usize },
    WildcardParent { index: usize },
}

#[derive(Clone, Copy)]
struct StaticBindings<'a> {
    // Preserve global proof and indexed local evidence across lexical prefixes.
    // Never infer value kind from a name alone.
    proven_slots: &'a [ProvenSlot],
    locals: &'a [String],
    globals: &'a [String],
}

impl StaticBindings<'_> {
    fn direct_self_union(self, select: &str) -> bool {
        let Some((left, right)) = select.split_once('|') else {
            return false;
        };
        let spaces = [' ', '\t', '\r', '\n'];
        let left = left.trim_matches(spaces);
        left == right.trim_matches(spaces)
            && left.strip_prefix('$').is_some_and(|name| {
                self.proven_slots.iter().any(|slot| {
                    matches!(*slot, ProvenSlot::CountableNodes { index }
                        if self.locals.get(index).is_some_and(|local| local == name))
                })
            })
    }

    fn admits_node_conversion(self, expression: &str) -> bool {
        if expression == "node()" {
            // Only the single reader proven inside the global source loop.
            return matches!(self.proven_slots.first(), Some(ProvenSlot::GlobalIteration))
                && self.locals.is_empty();
        }
        if let Some(name) = expression
            .strip_prefix("count($")
            .and_then(|s| s.strip_suffix(')'))
        {
            return self.countable_nodes(name);
        }
        if let Some(name) =
            value_expression_compiler::parse_xslt10_variable_conversion(expression, "sum")
        {
            return self.proven_slots.iter().any(|slot| {
                matches!(*slot, ProvenSlot::BranchDescendant { index }
                    if self.locals.get(index).is_some_and(|local| local == name))
            });
        }
        // The standalone graph proof checked the sole reader against the source path.
        if matches!(
            self.proven_slots.first(),
            Some(ProvenSlot::GlobalConversionTree)
        ) && self.locals.is_empty()
            && let [global] = self.globals
        {
            return selected_source_global::conversion_read(expression, global);
        }
        value_expression_compiler::parse_xslt10_variable_conversion(expression, "string")
            .is_some_and(|name| {
                self.proven_slots.iter().any(|slot| {
                    matches!(*slot, ProvenSlot::DescendantWildcard { index }
                    if self.locals.get(index).is_some_and(|local| local == name))
                })
            })
    }

    fn countable_nodes(self, name: &str) -> bool {
        self.proven_slots.iter().any(|slot| {
            matches!(*slot, ProvenSlot::CountableNodes { index } | ProvenSlot::CountableUnion { index }
                if self.locals.get(index).is_some_and(|local| local == name))
        })
    }

    fn iteration_variable(self, select: &str, version: LocalVersion) -> Option<(&str, usize)> {
        let name = select.strip_prefix('$')?;
        if !matches!(version, LocalVersion::LegacyNormal)
            || select.len() > 4096
            || !is_ascii_ncname(name)
        {
            return None;
        }
        self.proven_slots.iter().find_map(|slot| match *slot {
            ProvenSlot::NamedChildren { index, steps }
                if self.locals.get(index).is_some_and(|local| local == name) =>
            {
                Some((name, steps))
            }
            _ => None,
        })
    }

    fn global_id_list(self, select: &str) -> bool {
        let Some(name) = select
            .strip_prefix("id($")
            .and_then(|s| s.strip_suffix(')'))
        else {
            return false;
        };
        is_ascii_ncname(name)
            && matches!(self.globals, [global] if global == name)
            && matches!(
                self.proven_slots.first(),
                Some(ProvenSlot::SoleGlobalString)
            )
            && !self.locals.iter().any(|local| local == name)
    }

    fn wildcard_parent_text(self, select: &str) -> bool {
        let Some(name) = select
            .strip_prefix('$')
            .and_then(|s| s.strip_suffix("//text()"))
        else {
            return false;
        };
        select.len() <= 4096 && is_ascii_ncname(name)
            && self.proven_slots.iter().any(|slot| matches!(*slot,
                ProvenSlot::WildcardParent { index } if self.locals.get(index).is_some_and(|local| local == name)))
    }

    fn copyable_variable(self, select: &str) -> bool {
        let Some(name) = select.strip_prefix('$') else {
            return false;
        };
        select.len() <= 4096 && is_ascii_ncname(name)
            && self.proven_slots.iter().any(|slot| matches!(*slot,
                ProvenSlot::CopyableVariable { index } | ProvenSlot::BranchDescendant { index } if self.locals.get(index).is_some_and(|local| local == name)))
    }

    fn captures_name(self, name: &str) -> bool {
        self.proven_slots.iter().any(|slot| {
            matches!(*slot,
                ProvenSlot::ContextName { index }
                    if self.locals.get(index).is_some_and(|local| local == name)
            )
        })
    }

    fn visible(self) -> Vec<String> {
        self.locals.iter().chain(self.globals).cloned().collect()
    }
}

fn body(
    document: &Document,
    parent: NodeId,
    edition: Edition,
    version: LocalVersion,
    depth: usize,
    inherited: StaticBindings<'_>,
) -> Result<Vec<Instruction>, CompileFailure> {
    body_excluding(document, parent, edition, version, depth, inherited, &[])
}

fn body_excluding(
    document: &Document,
    parent: NodeId,
    edition: Edition,
    version: LocalVersion,
    depth: usize,
    inherited: StaticBindings<'_>,
    excluded: &[NodeId],
) -> Result<Vec<Instruction>, CompileFailure> {
    if depth >= 16 {
        return Err(refusal(document, parent));
    }
    let version = scoped_version(document, parent, edition, version)?;
    let mut proven_slots = inherited.proven_slots.to_vec();
    compile_sequence_with_element_lowerer(
        document,
        parent,
        excluded,
        inherited.locals,
        &mut |document, child, bindings, out| {
            lower_sequence_element(
                document,
                child,
                edition,
                version,
                depth,
                bindings,
                inherited.globals,
                &mut proven_slots,
                out,
            )
        },
    )
}

#[allow(
    clippy::too_many_arguments,
    reason = "element lowering keeps mutable lexical bindings distinct from immutable globals and policy"
)]
fn lower_sequence_element(
    document: &Document,
    child: NodeId,
    edition: Edition,
    version: LocalVersion,
    depth: usize,
    bindings: &mut Vec<String>,
    globals: &[String],
    proven_slots: &mut Vec<ProvenSlot>,
    out: &mut Vec<Instruction>,
) -> Result<(), CompileFailure> {
    let scope = StaticBindings {
        proven_slots,
        locals: bindings,
        globals,
    };
    let child_version = scoped_version(document, child, edition, version)?;
    let name = document.name(child).expect("sequence element");
    if name.namespace.as_deref() != Some(XSLT_NAMESPACE) {
        out.push(selected_literal(
            document, child, edition, version, depth, scope,
        )?);
    } else if matches!(edition, Edition::Legacy) && !is_xslt10_template_element(&name.local) {
        out.extend(selected_unknown_instruction(
            document, child, edition, version, depth, scope,
        )?);
    } else {
        match name.local.as_str() {
            "if" | "choose" => {
                out.push(conditional_integration::compile(
                    document,
                    child,
                    edition,
                    child_version,
                    depth,
                    scope,
                    out,
                )?);
            }
            "fallback" if matches!(edition, Edition::Legacy) => {
                // Section 15: ordinary instantiation is a no-op. Only
                // the parent instruction's fallback path lowers content.
                // Use shared fallback attribute validation; local-version
                // declarations still pass through the guarded scope owner.
                ensure_fallback_attributes(document, child)?;
            }
            "text" => {
                out.push(selected_text(document, child, child_version)?);
            }
            "message" | "comment" | "processing-instruction"
                if matches!(edition, Edition::Legacy) =>
            {
                let lower = match name.local.as_str() {
                    "comment" => selected_comment,
                    "processing-instruction" => selected_processing_instruction,
                    _ => selected_message,
                };
                out.push(lower(document, child, child_version, depth, scope)?);
            }
            "apply-templates" | "call-template" | "apply-imports"
                if matches!(edition, Edition::Legacy) =>
            {
                out.push(template_arguments::compile(
                    document,
                    child,
                    child_version,
                    scope,
                )?);
            }
            "number" if matches!(edition, Edition::Legacy) => {
                out.push(selected_number(document, child, child_version, bindings)?);
            }
            "copy" if matches!(edition, Edition::Legacy) => {
                out.push(selected_copy(document, child, child_version, depth, scope)?);
            }
            "copy-of" if matches!(edition, Edition::Legacy) => {
                out.push(selected_child_copy(scope, document, child, child_version)?);
            }
            "for-each" if matches!(edition, Edition::Legacy) => {
                out.push(selected_child_iteration(
                    document, child, version, depth, scope,
                )?);
            }
            "value-of" => out.push(scoped_value_of(document, child, child_version, scope)?),
            "element" => {
                out.push(computed_element(
                    document, child, edition, version, depth, scope,
                )?);
            }
            "variable" if matches!(edition, Edition::Legacy) => {
                out.push(local_variable_with_proof(
                    document,
                    child,
                    child_version,
                    depth,
                    bindings,
                    globals,
                    proven_slots,
                )?);
            }
            _ => return Err(refusal(document, child)),
        }
    }
    Ok(())
}

fn selected_unknown_instruction(
    document: &Document,
    child: NodeId,
    edition: Edition,
    version: LocalVersion,
    depth: usize,
    scope: StaticBindings<'_>,
) -> Result<Vec<Instruction>, CompileFailure> {
    if matches!(version, LocalVersion::LegacyNormal) {
        return Err(invalid(
            "FXAR0031",
            "unknown instruction outside forward compatibility",
            document.location(child),
        ));
    }
    compile_forward_fallbacks_with_body(
        document,
        child,
        &document.name(child).expect("element").local,
        &mut |document, fallback| body(document, fallback, edition, version, depth + 1, scope),
    )
}

fn selected_copy(
    document: &Document,
    child: NodeId,
    version: LocalVersion,
    depth: usize,
    scope: StaticBindings<'_>,
) -> Result<Instruction, CompileFailure> {
    require_probe_attribute_set(document, child, "use-attribute-sets")?;
    let children = meaningful_children(document, child);
    if let Some(names) = optional_attribute(document, child, None, "use-attribute-sets") {
        let mut items = names.split_ascii_whitespace();
        if names.len() > 4096
            || !names.is_ascii()
            || !(1..=3).contains(&items.clone().count())
            || !items.all(is_ascii_ncname)
            || !(children.is_empty()
                || matches!(children.as_slice(), [attr] if is_xslt_element(document, *attr, "attribute")))
            || compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, child)?
        {
            return Err(refusal(document, child));
        }
    }
    if !(matches!(version, LocalVersion::LegacyNormal)
        && selected_attributes::numbered_copy(document, child, &children)?)
    {
        selected_attributes::validate(document, child, children.len() == 1)?;
    }
    super::super::source_copy_compiler::compile_copy_with_body(
        document,
        child,
        true,
        &mut |document, element, excluded| {
            body_excluding(
                document,
                element,
                Edition::Legacy,
                version,
                depth + 1,
                scope,
                excluded,
            )
        },
    )
}

fn bound_prefixed_qname(document: &Document, element: NodeId, value: &str) -> bool {
    value.len() <= 4096
        && value.is_ascii()
        && value.split_once(':').is_some_and(|(prefix, local)| {
            is_ascii_ncname(local) && bound_prefix(document, element, prefix)
        })
}

fn bound_prefix(document: &Document, element: NodeId, prefix: &str) -> bool {
    is_ascii_ncname(prefix)
        && super::super::namespace_for_prefix(document, element, prefix)
            .is_some_and(|uri| !uri.is_empty())
}

fn qualified_child_selection(document: &Document, element: NodeId, select: &str) -> bool {
    if select.len() > 4096 || !select.is_ascii() || !select.contains(':') {
        return false;
    }
    let child_name = |arm: &str| {
        let Some((prefix, local)) = arm.split_once(':') else {
            return is_ascii_ncname(arm);
        };
        is_ascii_ncname(local) && bound_prefix(document, element, prefix)
    };
    if let Some((left, right)) = select.split_once('|') {
        return child_name(left.trim()) && child_name(right.trim());
    }
    // Only the second step can carry the required prefix.
    select
        .split_once('/')
        .is_some_and(|(parent, child)| is_ascii_ncname(parent) && child_name(child))
}

fn identity_attribute_copy(document: &Document, parent: NodeId, element: NodeId) -> bool {
    let Some(template) = document.parent(parent) else {
        return false;
    };
    is_xslt_element(document, parent, "copy")
        && is_xslt_element(document, template, "template")
        && document.attributes(template).len() == 1
        && optional_attribute(document, template, None, "match") == Some("node()")
        && meaningful_children(document, template) == [parent]
        && optional_attribute(document, element, None, "select") == Some("@*")
        && document.children(element).is_empty()
        && matches!(meaningful_children(document,parent).as_slice(),[first,dispatch]
            if *first==element && is_xslt_element(document,*dispatch,"apply-templates")
            && document.attributes(*dispatch).len()==1
            && optional_attribute(document,*dispatch,None,"select")==Some("node()")
            && document.children(*dispatch).is_empty())
}

fn leading_attribute_copy(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
) -> Result<Instruction, CompileFailure> {
    let Some(parent) = document.parent(element) else {
        return Err(refusal(document, element));
    };
    if !matches!(version, LocalVersion::LegacyNormal)
        || document.kind(parent) != NodeKind::Element
        || !document.attributes(parent).is_empty()
        || compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, parent)?
        || if document
            .name(parent)
            .is_some_and(|name| name.namespace.as_deref() != Some(XSLT_NAMESPACE))
        {
            meaningful_children(document, parent) != [element]
        } else {
            !identity_attribute_copy(document, parent, element)
        }
    {
        return Err(refusal(document, element));
    }
    let mut instruction = compile_copy_of(document, element)?;
    let Instruction::CopyOfLocationPath {
        recover_unattached_attributes,
        ..
    } = &mut instruction
    else {
        return Err(refusal(document, element));
    };
    *recover_unattached_attributes = true;
    Ok(instruction)
}

fn matched_wildcard_union(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
) -> Result<Instruction, CompileFailure> {
    let Some(parent) = document.parent(element) else {
        return Err(refusal(document, element));
    };
    if !matches!(version, LocalVersion::LegacyNormal)
        || !is_xslt_element(document, parent, "template")
        || optional_attribute(document, parent, None, "match").is_none()
        || optional_attribute(document, parent, None, "name").is_some()
        || compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, parent)?
        || meaningful_children(document, parent).as_slice() != [element]
    {
        return Err(refusal(document, element));
    }
    copy_pair_union(document, element)
}

fn copy_pair_union(document: &Document, element: NodeId) -> Result<Instruction, CompileFailure> {
    let mut instruction = compile_copy_of(document, element)?;
    let Instruction::CopyOfPathUnion {
        alternatives,
        recover_unattached_attributes,
        ..
    } = &mut instruction
    else {
        return Err(refusal(document, element));
    };
    if alternatives.len() != 2 {
        return Err(refusal(document, element));
    }
    *recover_unattached_attributes = true;
    Ok(instruction)
}

fn computed_attribute_union(
    document: &Document,
    element: NodeId,
    select: &str,
) -> Result<bool, CompileFailure> {
    let Some(parent) = document.parent(element) else {
        return Ok(false);
    };
    let named = |arm: &str| arm.strip_prefix('@').is_some_and(is_ascii_ncname);
    Ok(select.len() <= 4096
        && select.is_ascii()
        && select
            .split_once('|')
            .is_some_and(|(a, b)| named(a) && named(b))
        && is_xslt_element(document, parent, "element")
        && document.attributes(parent).len() == 1
        && optional_attribute(document, parent, None, "name")
            .is_some_and(|name| name.len() <= 4096 && name.is_ascii() && is_ascii_ncname(name))
        && meaningful_children(document, parent).as_slice() == [element]
        && !compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, parent)?)
}

fn selected_child_copy(
    scope: StaticBindings<'_>,
    document: &Document,
    element: NodeId,
    version: LocalVersion,
) -> Result<Instruction, CompileFailure> {
    require_probe_attribute_set(document, element, "select")?;
    let raw = required_attribute(document, element, None, "select")?;
    if matches!(version, LocalVersion::LegacyNormal)
        && document.children(element).is_empty()
        && scope.copyable_variable(raw)
    {
        let instruction = compile_copy_of(document, element)?;
        return match instruction {
            Instruction::CopyOfVariable {
                recover_unattached_attributes: true,
                ..
            } => Ok(instruction),
            _ => Err(refusal(document, element)),
        };
    }
    if raw.len() <= 4096
        && raw.split_once('|').is_some_and(|(a, b)| {
            let space = [' ', '\t', '\r', '\n'];
            matches!(
                (a.trim_matches(space), b.trim_matches(space)),
                ("*", "@*") | ("@*", "*")
            )
        })
    {
        return matched_wildcard_union(document, element, version);
    }
    if matches!(version, LocalVersion::LegacyNormal)
        && computed_attribute_union(document, element, raw)?
    {
        return copy_pair_union(document, element);
    }
    if raw == "@*" || (raw.len() <= 4096 && raw.strip_prefix('@').is_some_and(is_ascii_ncname)) {
        return leading_attribute_copy(document, element, version);
    }
    if matches!(version, LocalVersion::LegacyNormal)
        && raw.len() <= 4096
        && raw.is_ascii()
        && raw
            .strip_prefix("-(")
            .and_then(|expr| expr.strip_suffix(')'))
            .and_then(|union| union.split_once('|'))
            .is_some_and(|(left, right)| is_ascii_ncname(left) && is_ascii_ncname(right))
    {
        let instruction = compile_copy_of(document, element)?;
        return match instruction {
            Instruction::CopyOfAtomicValue { .. } => Ok(instruction),
            _ => Err(refusal(document, element)),
        };
    }
    let select = raw.trim();
    let string_literal = ['\'', '"'].into_iter().any(|quote| {
        select
            .strip_prefix(quote)
            .and_then(|value| value.strip_suffix(quote))
            .is_some_and(|value| !value.contains(quote))
    });
    if string_literal
        || matches!(select, "true()" | "false()")
        || template_arguments::selected_integer_argument(select)
    {
        let instruction = compile_copy_of(document, element)?;
        return if matches!(instruction, Instruction::CopyOfStaticAtomicText { .. }) {
            Ok(instruction)
        } else {
            Err(refusal(document, element))
        };
    }
    if matches!(version, LocalVersion::LegacyNormal) && selected_keys::literal_lookup(raw, version)
    {
        let instruction = compile_copy_of(document, element)?;
        return match &instruction {
            Instruction::CopyOfXslt10KeyLookup {
                select,
                recover_unattached_attributes: true,
                ..
            } if select.predicate.is_none() && select.tail.is_none() => Ok(instruction),
            _ => Err(refusal(document, element)),
        };
    }
    if matches!(version, LocalVersion::LegacyNormal)
        && raw.len() <= 4096
        && raw.is_ascii()
        && select
            .strip_prefix("*[local-name()=")
            .and_then(|tail| tail.strip_suffix(']'))
            .and_then(xpath_string_literal)
            .is_some_and(is_ascii_ncname)
    {
        let mut instruction = compile_copy_of(document, element)?;
        let Instruction::CopyOfLocationPath {
            recover_unattached_attributes,
            ..
        } = &mut instruction
        else {
            return Err(refusal(document, element));
        };
        *recover_unattached_attributes = true;
        return Ok(instruction);
    }
    selected_element_path_copy(document, element, version, raw)
}

fn overlapping_child_union(select: &str) -> bool {
    if select.len() > 4096 || !select.is_ascii() || !select.contains('|') {
        return false;
    }
    let mut common_parent = None;
    let mut wildcard = false;
    for (index, arm) in select.split('|').map(str::trim).enumerate() {
        let Some((parent, child)) = arm.split_once('/') else {
            return false;
        };
        if index >= 3
            || !is_ascii_ncname(parent)
            || common_parent.is_some_and(|name| name != parent)
        {
            return false;
        }
        common_parent = Some(parent);
        match child {
            "*" if !wildcard => wildcard = true,
            name if is_ascii_ncname(name) => {}
            _ => return false,
        }
    }
    wildcard
}

// Keep the reverse step in the shared path evaluator. This guard only
// identifies the four supported same-source arms, independent of spelling order.
fn positioned_sibling_union(select: &str) -> bool {
    if !select.is_ascii() || !select.contains("/preceding-sibling::*[") {
        return false;
    }
    let mut common_parent = None;
    let (mut rooted, mut named, mut wildcard, mut sibling) = (false, false, false, false);
    for arm in select.split('|').map(str::trim) {
        let descendant = arm.starts_with("//");
        let Some((parent, child)) = arm.strip_prefix("//").unwrap_or(arm).split_once('/') else {
            return false;
        };
        if !is_ascii_ncname(parent) {
            return false;
        }
        if !descendant
            && !sibling
            && child
                .strip_prefix("preceding-sibling::*[")
                .and_then(|tail| tail.strip_suffix("]/*"))
                .is_some_and(positive_position)
        {
            sibling = true;
            continue;
        }
        if common_parent.is_some_and(|name| name != parent) {
            return false;
        }
        common_parent = Some(parent);
        match (descendant, child) {
            (true, name) if !rooted && is_ascii_ncname(name) => rooted = true,
            (false, "*") if !wildcard => wildcard = true,
            (false, name) if !named && is_ascii_ncname(name) => named = true,
            _ => return false,
        }
    }
    rooted && named && wildcard && sibling
}

fn selected_element_path_copy(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    raw: &str,
) -> Result<Instruction, CompileFailure> {
    let select = raw.trim();
    let relative_descendant = matches!(version, LocalVersion::LegacyNormal)
        && raw.len() <= 4096
        && raw.is_ascii()
        && select.strip_prefix(".//").is_some_and(is_ascii_ncname);
    let steps = select.strip_prefix('/').unwrap_or(select);
    let named_steps = steps.strip_suffix("/*").unwrap_or(steps);
    let rooted_descendants = select
        .strip_prefix("//")
        .is_some_and(|path| path.split('/').all(is_ascii_ncname));
    let pi_copy = select
        .strip_prefix("./")
        .or_else(|| select.strip_prefix("//"))
        .and_then(|path| path.strip_prefix("processing-instruction("))
        .and_then(|tail| tail.strip_suffix(')'))
        .and_then(xpath_string_literal)
        .is_some_and(is_ascii_ncname)
        || select == "./processing-instruction()";
    let child_comments = steps == "comment()"
        || steps
            .strip_suffix("/comment()")
            .is_some_and(|path| path.split('/').all(is_ascii_ncname));
    let interior_descendants = steps.split_once("//").is_some_and(|(head, tail)| {
        head.split('/').all(is_ascii_ncname) && tail.split('/').all(is_ascii_ncname)
    });
    if !matches!(select, "*" | "." | "/" | "current()")
        && !named_steps.split('/').all(is_ascii_ncname)
        && !rooted_descendants
        && !relative_descendant
        && !child_comments
        && !pi_copy
        && !interior_descendants
        && !qualified_child_selection(document, element, select)
        && !(matches!(version, LocalVersion::LegacyNormal)
            && raw.len() <= 4096
            && (overlapping_child_union(select) || positioned_sibling_union(select)))
    {
        return Err(refusal(document, element));
    }
    // The shared compiler owns selection. Named child steps and a final * select
    // child elements, never unattached attributes; still supply selected legacy
    // recovery explicitly instead of inheriting a declared version's flag.
    let mut instruction = compile_copy_of(document, element)?;
    let (Instruction::CopyOfPathUnion {
        recover_unattached_attributes,
        ..
    }
    | Instruction::CopyOfLocationPath {
        recover_unattached_attributes,
        ..
    }
    | Instruction::CopyOfChildElements {
        recover_unattached_attributes,
        ..
    }
    | Instruction::CopyOfCurrent {
        recover_unattached_attributes,
        ..
    }) = &mut instruction
    else {
        return Err(refusal(document, element));
    };
    *recover_unattached_attributes = true;
    Ok(instruction)
}

// Namespace focus uses the shared qualified-node evaluator. Limit the body to
// text and focus reads until other consumers have selected-profile evidence.
fn namespace_uri_element(document: &Document, element: NodeId) -> bool {
    is_xslt_element(document, element, "element")
        && document.attributes(element).len() == 1
        && optional_attribute(document, element, None, "name") == Some("{name(.)}")
        && matches!(meaningful_children(document, element).as_slice(), [value]
            if is_xslt_element(document,*value,"value-of")
            && document.attributes(*value).len() == 1
            && optional_attribute(document,*value,None,"select") == Some(".")
            && document.children(*value).is_empty())
}

fn named_namespace(select: &str) -> bool {
    select.len() <= 4096
        && select.is_ascii()
        && select
            .strip_prefix("namespace::")
            .is_some_and(is_ascii_ncname)
}

fn namespace_sorted_body(document: &Document, element: NodeId) -> bool {
    matches!(meaningful_children(document, element).as_slice(), [sort, body]
        if is_xslt_element(document, *sort, "sort")
        && document.attributes(*sort).len() == 1
        && document.children(*sort).is_empty()
        && matches!(optional_attribute(document, *sort, None, "select"), Some("local-name(.)" | "name(.)"))
        && (namespace_uri_element(document,*body)
            || (is_xslt_element(document, *body, "copy")
                && document.attributes(*body).is_empty()
                && document.children(*body).is_empty())))
}

fn namespace_focus_reads(document: &Document, element: NodeId) -> bool {
    document.children(element).iter().all(|&child| {
        document.kind(child) != NodeKind::Element
            || is_xslt_element(document, child, "text")
            || (is_xslt_element(document, child, "value-of")
                && matches!(
                    optional_attribute(document, child, None, "select").map(str::trim),
                    Some(
                        "." | "name()"
                            | "local-name()"
                            | "namespace-uri(.)"
                            | "namespace-uri()"
                            | "position()"
                            | "last()"
                    )
                ))
    })
}

fn selected_id_lookup(select: &str) -> bool {
    select.len() <= 4096
        && select
            .strip_prefix("id(")
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(|argument| {
                xpath_string_literal(argument).is_some()
                    || argument.split_once('/').is_some_and(|(first, last)| {
                        is_ascii_ncname(first)
                            && is_ascii_ncname(last.strip_prefix('@').unwrap_or(last))
                    })
            })
}

fn mixed_child_iteration(
    document: &Document,
    element: NodeId,
    select: &str,
    version: LocalVersion,
) -> bool {
    const SPACE: [char; 4] = [' ', '\t', '\r', '\n'];
    select.len() <= 4096
        && select.split_once('|').is_some_and(|(left, right)| {
            match (
                left.trim_end_matches(SPACE),
                right.trim_start_matches(SPACE),
            ) {
                ("*", "text()") | ("text()", "*") => true,
                ("self::node()", "child::*") | ("child::*", "self::node()") => {
                    matches!(version, LocalVersion::LegacyNormal)
                }
                _ => false,
            }
        })
        && !document
            .children(element)
            .iter()
            .any(|&child| is_xslt_element(document, child, "sort"))
}

fn selected_child_iteration(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    depth: usize,
    scope: StaticBindings<'_>,
) -> Result<Instruction, CompileFailure> {
    require_probe_attribute_set(document, element, "select")?;
    let select = required_attribute(document, element, None, "select")?;
    let unsorted = || {
        !document
            .children(element)
            .iter()
            .any(|&child| is_xslt_element(document, child, "sort"))
    };
    let grouped_child = matches!(version, LocalVersion::LegacyNormal)
        && value_admission::grouped_descendant_child(select)
        && unsorted();
    // last() filters the normalized union, not the individual reverse steps.
    let grouped_ancestor = matches!(version, LocalVersion::LegacyNormal)
        && value_admission::grouped_ancestor_last(select)
        && unsorted();
    let subtree_attributes = matches!(version, LocalVersion::LegacyNormal)
        && select.len() <= 4096
        && select.is_ascii()
        && select
            .strip_suffix("/descendant-or-self::*/@*")
            .and_then(|path| path.split_once('/'))
            .is_some_and(|(parent, child)| is_ascii_ncname(parent) && is_ascii_ncname(child))
        && unsorted();
    let variable = scope.iteration_variable(select, version);
    let source_argument = select.strip_prefix('$').and_then(|name| {
        if !matches!(version, LocalVersion::LegacyNormal) || select.len() > 4096 || !unsorted() {
            return None;
        }
        match scope.proven_slots.first() {
            Some(ProvenSlot::SourceArgument) => scope
                .locals
                .first()
                .filter(|param| *param == name)
                .map(String::as_str),
            Some(ProvenSlot::GlobalIteration) if scope.locals.is_empty() => {
                let key = compiler::normalize_variable_qname(document, element, name).ok()?;
                scope
                    .globals
                    .iter()
                    .find(|global| **global == key)
                    .map(String::as_str)
            }
            _ => None,
        }
    });
    let key_selection = selected_keys::iteration(document, element, select, version, scope)?;
    let descendant_pi = select.len() <= 4096
        && select
            .strip_prefix("//")
            .and_then(|s| s.split_once("//processing-instruction("))
            .is_some_and(|(name, target)| {
                is_ascii_ncname(name)
                    && target
                        .strip_suffix(')')
                        .and_then(xpath_string_literal)
                        .is_some_and(is_ascii_ncname)
            });
    let first_child_kind = select.len() <= 4096
        && select
            .strip_prefix("//")
            .and_then(|path| path.split_once('/'))
            .is_some_and(|(parent, step)| {
                is_ascii_ncname(parent) && matches!(step, "text()[1]" | "comment()[1]")
            });
    let comment_selection = select.len() <= 4096
        && super::super::value_expression_compiler::is_zero_argument_function(select, "comment");
    // Relative/rooted named child paths with optional final wildcard, or one root-descendant name. No variable/atomic/
    // secondary-document/namespace selection or sorting is implied.
    let union_iteration = selected_sorting::child_sort_union(select);
    let sorted_namespace = select == "namespace::*"
        && matches!(version, LocalVersion::LegacyNormal)
        && namespace_sorted_body(document, element);
    let namespace_iteration = sorted_namespace
        || (select == "namespace::*" && namespace_focus_reads(document, element))
        || (matches!(version, LocalVersion::LegacyNormal)
            && named_namespace(select)
            && matches!(meaningful_children(document,element).as_slice(),[child] if namespace_uri_element(document,*child)));
    let name_children = matches!(version, LocalVersion::LegacyNormal)
        && (select == template_invocation_compiler::CURRENT_NAME_CHILDREN
            || (select.len() <= 4096
                && select
                    .strip_prefix("//*[name()=$")
                    .and_then(|s| s.strip_suffix("]/*"))
                    .is_some_and(|name| is_ascii_ncname(name) && scope.captures_name(name))))
        && !document
            .children(element)
            .iter()
            .any(|&child| is_xslt_element(document, child, "sort"));
    let bound_text = matches!(version, LocalVersion::LegacyNormal)
        && scope.wildcard_parent_text(select)
        && unsorted()
        && super::super::uses_xslt10_compatibility(document, element);
    if variable.is_none()
        && source_argument.is_none()
        && !bound_text
        && !name_children
        && !namespace_iteration
        && !mixed_child_iteration(document, element, select, version)
        && !union_iteration
        && !rooted_element_children(select, version)
        && !value_admission::simple_axis_iteration(select)
        && !select
            .strip_prefix("//processing-instruction(")
            .and_then(|tail| tail.strip_suffix(')'))
            .and_then(xpath_string_literal)
            .is_some_and(is_ascii_ncname)
        && !select
            .strip_prefix("//")
            .and_then(|path| path.strip_suffix(']'))
            .and_then(|path| path.split_once('['))
            .is_some_and(|(name, predicate)| {
                is_ascii_ncname(name) && value_admission::language(predicate)
            })
        && !first_child_kind
        && !comment_selection
        && !value_admission::named_child_attribute_path(select)
        && !descendant_pi
        && !selected_id_lookup(select)
        && !(matches!(version, LocalVersion::LegacyNormal)
            && select.len() <= 4096
            && scope.global_id_list(select)
            && !document
                .children(element)
                .iter()
                .any(|&child| is_xslt_element(document, child, "sort")))
        && key_selection.is_none()
        && !value_admission::child_following_numeric_comparison(select)
        && !value_admission::child_following_numeric_relation(select)
        && !value_admission::child_following_boolean(select)
        && !value_admission::child_descendant_string_comparison(select)
        && !value_admission::child_integer_predicate(select, true)
        && !value_admission::explicit_named_child_step(select)
        && !value_admission::explicit_child_kind_step(select)
        && !value_admission::grandparent_child_first(select)
        && !value_admission::qualified_child_step(select)
        && !value_admission::named_child_descendants(select)
        && !value_admission::named_descendant_union(select)
        && !value_admission::child_ordered_literal_conversion(select)
        && !value_admission::child_chained_literal_comparison(select)
        && !value_admission::child_attribute_conjunction(select)
        && !value_admission::child_attribute_disjunction(select)
        && !value_admission::child_attribute_mixed(select)
        && !value_admission::child_attribute_grouped(select)
        && !value_admission::child_attribute_existence_boolean(select)
        && !value_admission::child_name_prefix(select)
        && !value_admission::descendant_name_length(select)
        && !grouped_child
        && !grouped_ancestor
        && !subtree_attributes
        && !value_admission::child_descendant_indexed_iteration(select)
        && !value_admission::child_descendant_or_attribute(select)
        && !value_admission::descendant_child_count_filter(select)
        && !value_admission::descendant_child_presence(select)
        && !value_admission::descendant_parent_attribute(select)
        && !value_admission::child_without_attributes(select)
        && !value_admission::bounded_constant_position(select)
        && !value_admission::child_position_comparison(select)
        && !value_admission::named_child_position(select)
        && !value_admission::nested_child_attribute_iteration(select)
        && !value_admission::child_attribute_equality(select)
        && !(select.len() <= 4096
            && select
                .strip_prefix("//")
                .is_some_and(value_admission::child_attribute_equality))
        && !select
            .strip_prefix('/')
            .unwrap_or(select)
            .strip_suffix("/*")
            .unwrap_or(select.strip_prefix('/').unwrap_or(select))
            .split('/')
            .all(is_ascii_ncname)
        && !select
            .strip_prefix("//")
            .and_then(|path| path.strip_suffix("/descendant::*"))
            .is_some_and(is_ascii_ncname)
        && !select
            .strip_prefix("//")
            .and_then(|path| path.split_once('/'))
            .is_some_and(|(descendant, child)| {
                is_ascii_ncname(descendant) && is_ascii_ncname(child)
            })
        && !select
            .strip_prefix("//")
            .and_then(|path| path.split_once('/'))
            .is_some_and(|(descendant, axis)| {
                is_ascii_ncname(descendant)
                    && matches!(axis, "preceding::node()" | "following::node()")
            })
        && !(select.len() <= 4096
            && select
                .strip_prefix("//")
                .and_then(|s| s.strip_suffix("/text()"))
                .is_some_and(is_ascii_ncname))
        && !select.strip_prefix("//").is_some_and(is_ascii_ncname)
        && !select.strip_prefix(".//").is_some_and(is_ascii_ncname)
        && !select
            .strip_prefix("//")
            .and_then(|path| path.split_once("/@"))
            .is_some_and(|(child, attribute)| is_ascii_ncname(child) && is_ascii_ncname(attribute))
        && !["preceding-sibling::", "following-sibling::"]
            .iter()
            .any(|axis| {
                select
                    .strip_prefix(axis)
                    .is_some_and(|test| test == "*" || is_ascii_ncname(test))
            })
    {
        return Err(refusal(document, element));
    }
    let (sorts, sort_nodes) = if sorted_namespace {
        super::super::sort_compiler::compile_sort_keys_with_compatibility(document, element, true)?
    } else {
        selected_sorting::compile(
            document,
            element,
            union_iteration,
            matches!(version, LocalVersion::LegacyNormal).then_some(scope),
        )?
    };
    let compile_body = || {
        body_excluding(
            document,
            element,
            Edition::Legacy,
            version,
            depth + 1,
            scope,
            &sort_nodes,
        )
    };
    let iteration_name = if let Some((name, steps)) = variable {
        if !selected_sorting::local_iteration_keys(document, &sort_nodes, steps) {
            return Err(refusal(document, element));
        }
        Some(name)
    } else {
        source_argument
    };
    if let Some(name) = iteration_name {
        return Ok(Instruction::ForEachVariable {
            variable: name.to_owned(),
            sorts,
            body: compile_body()?,
            location: document.location(element).clone(),
        });
    }
    if namespace_iteration {
        return super::super::namespace_focus_compiler::compile_with_body(
            document,
            element,
            select,
            sorts,
            compile_body,
        );
    }
    Ok(Instruction::ForEachNodes {
        select: if let Some(lookup) = key_selection {
            crate::xslt::golden_semantics_experiment::ApplySelection::Xslt10KeyLookup(Box::new(
                lookup,
            ))
        } else if select == "current()"
            || first_child_kind
            || value_admission::grandparent_child_first(select)
            || grouped_child
            || value_admission::child_descendant_indexed_iteration(select)
            || value_admission::child_following_boolean(select)
            || value_admission::child_descendant_string_comparison(select)
            || value_admission::child_integer_predicate(select, true)
            || value_admission::explicit_named_child_step(select)
            || value_admission::explicit_child_kind_step(select)
            || value_admission::named_child_descendants(select)
            || value_admission::child_ordered_literal_conversion(select)
            || value_admission::child_chained_literal_comparison(select)
            || value_admission::bounded_constant_position(select)
        {
            // These admitted legacy paths are owned by the selected graph policy,
            // independent of the local declared version used by the ordinary parser.
            crate::xslt::golden_semantics_experiment::ApplySelection::LocationPath(
                crate::xpath::path_experiment::parse_xslt10_location_path(
                    select,
                    document.location(element).clone(),
                )
                .map_err(super::super::map_path_failure)?,
            )
        } else {
            template_invocation_compiler::parse_apply_selection_with_id_compatibility(
                document,
                element,
                select,
                document.location(element).clone(),
                true,
            )?
        },
        sorts,
        body: compile_body()?,
        location: document.location(element).clone(),
    })
}

fn selected_positive_integer_literal(value: &str) -> bool {
    value.len() <= 15
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && !value.trim_start_matches('0').is_empty()
}

fn local_namespace_exclusion(document: &Document, element: NodeId, attr: NodeId) -> bool {
    let name = document.name(attr).expect("attribute");
    name.namespace.as_deref() == Some(XSLT_NAMESPACE)
        && name.local == "exclude-result-prefixes"
        && document.value(attr).is_some_and(|prefix| {
            prefix.len() <= 4096
                && !matches!(prefix, "xml" | "xmlns")
                && bound_prefix(document, element, prefix)
        })
        && optional_attribute(document, element, None, "exclude-result-prefixes").is_none()
        && meaningful_children(document, element)
            .iter()
            .all(|child| document.kind(*child) == NodeKind::Text)
}

fn static_qualified_literal(uri: &str, local: &str, value: &str) -> bool {
    if value.len() > 4096 || value.contains(['{', '}']) {
        return false;
    }
    match uri {
        "http://www.w3.org/XML/1998/namespace" => local == "lang",
        "" | XSLT_NAMESPACE | "http://www.w3.org/2000/xmlns/" => false,
        _ => true,
    }
}

// Admission only. The shared multi-path compiler parses and lowers
// each expression and retains the two literal separators.
fn child_descendants_attribute_avt(value: &str) -> bool {
    let Some((child, tail)) = value.strip_prefix('{').and_then(|s| s.split_once('}')) else {
        return false;
    };
    let Some((before, tail)) = tail.split_once("{.//") else {
        return false;
    };
    let Some((filtered, tail)) = tail.split_once("[text()]}{.//") else {
        return false;
    };
    let Some((descendant, tail)) = tail.split_once('}') else {
        return false;
    };
    let Some((after, attribute)) = tail.strip_suffix('}').and_then(|s| s.split_once("{./@")) else {
        return false;
    };
    [child, filtered, descendant, attribute]
        .into_iter()
        .all(is_ascii_ncname)
        && [before, after]
            .into_iter()
            .all(|s| !s.is_empty() && !s.contains(['{', '}']))
}

fn legacy_normal_literal_avt(value: &str) -> bool {
    if value.len() > 4096 {
        return false;
    }
    if let Some(attribute) = value
        .strip_prefix("{{")
        .or_else(|| value.strip_suffix("}}"))
    {
        return attribute
            .strip_prefix("{(@")
            .and_then(|rest| rest.strip_suffix(")}"))
            .is_some_and(is_ascii_ncname);
    }
    // XML NCNames admit Unicode. Only these narrower child and composite
    // spellings require ASCII; escaped braces above use ordinary XML names.
    if !value.is_ascii() {
        return false;
    }
    if child_descendants_attribute_avt(value) {
        return true;
    }
    if let Some((before, after)) = value
        .strip_suffix("{./text()}")
        .and_then(|prefix| prefix.split_once("{{"))
    {
        return [before, after]
            .iter()
            .all(|part| !part.is_empty() && !part.contains(['{', '}']));
    }
    if let Some((prefix, selection)) = value.split_once("{.//")
        && let Some((steps, attribute)) =
            selection.strip_suffix('}').and_then(|s| s.split_once("/@"))
    {
        return !prefix.is_empty()
            && !prefix.contains(['{', '}'])
            && steps.split('/').count() == 3
            && steps.split('/').all(is_ascii_ncname)
            && is_ascii_ncname(attribute);
    }
    if let Some((attribute, union)) = value
        .strip_prefix("{@")
        .and_then(|rest| rest.strip_suffix('}'))
        .and_then(|pair| pair.split_once("}{"))
        && let Some((left, right)) = union.split_once('|')
    {
        return is_ascii_ncname(attribute)
            && matches!(
                (left.trim(), right.trim()),
                ("./*", "./text()") | ("./text()", "./*")
            );
    }
    if let Some((first, second)) = value
        .strip_prefix("{@")
        .and_then(|rest| rest.strip_suffix("}{text()}"))
        .and_then(|pair| pair.split_once("}{@"))
    {
        return is_ascii_ncname(first) && is_ascii_ncname(second);
    }
    value
        .strip_prefix('{')
        .and_then(|inner| inner.strip_suffix('}'))
        .is_some_and(|child| {
            matches!(child, "*" | "name()" | "position()") || is_ascii_ncname(child)
        })
}

fn validate_literal_attributes(
    document: &Document,
    child: NodeId,
    edition: Edition,
    version: LocalVersion,
    bindings: StaticBindings<'_>,
) -> Result<(), CompileFailure> {
    if matches!(edition, Edition::Legacy) && matches!(version, LocalVersion::LegacyNormal) {
        if selected_attributes::literal_exclusions(document, child)
            || selected_attributes::constructor_exclusions(document, child)?
        {
            return Ok(());
        }
        match (bindings.globals, bindings.locals, bindings.proven_slots) {
            ([], [local], _)
                if selected_attributes::local_text_path_pair(document, child, local) =>
            {
                return Ok(());
            }
            ([_], [], [ProvenSlot::GlobalTextPathPair]) => return Ok(()),
            _ => {}
        }
    }
    validate_individual_literal_attributes(document, child, edition, version, bindings)
}

fn validate_individual_literal_attributes(
    document: &Document,
    child: NodeId,
    edition: Edition,
    version: LocalVersion,
    bindings: StaticBindings<'_>,
) -> Result<(), CompileFailure> {
    // Keep each dynamic form explicit. The shared attribute compiler owns lowering.
    for attr in document.attributes(child) {
        let name = document.name(*attr).expect("attribute");
        if name.namespace.as_deref() == Some(XSLT_NAMESPACE) && name.local == "version" {
            continue;
        }
        if matches!(edition, Edition::Legacy) && local_namespace_exclusion(document, child, *attr) {
            continue;
        }
        if matches!(edition, Edition::Legacy)
            && name.namespace.as_deref() == Some(XSLT_NAMESPACE)
            && name.local == "use-attribute-sets"
            && document.value(*attr).is_some_and(|names| {
                names.len() <= 4096
                    && names.is_ascii()
                    && !names.trim().is_empty()
                    && names.split_ascii_whitespace().all(is_ascii_ncname)
            })
        {
            continue;
        }
        if matches!(edition, Edition::Legacy)
            && name.namespace.as_deref() == Some("http://www.w3.org/XML/1998/namespace")
            && name.local == "space"
            && matches!(document.value(*attr), Some("default" | "preserve"))
        {
            // The canonical preprocessing view already owns inherited/reset
            // whitespace. Literal construction must also retain the attribute.
            continue;
        }
        let value = document
            .value(*attr)
            .ok_or_else(|| refusal(document, child))?;
        if let Some(uri) = name.namespace.as_deref() {
            if matches!(edition, Edition::Legacy)
                && matches!(version, LocalVersion::LegacyNormal)
                && static_qualified_literal(uri, &name.local, value)
            {
                continue;
            }
            return Err(refusal(document, child));
        }
        if matches!(edition, Edition::Legacy)
            && matches!(version, LocalVersion::LegacyNormal)
            && legacy_normal_literal_avt(value)
        {
            continue;
        }
        if matches!(edition, Edition::Legacy)
            && matches!(value, "{name(.)}" | "{count(namespace::*)}" | "{.}")
        {
            // Canonical scalar AVTs; namespace-count eligibility follows the selected policy.
            continue;
        }
        if matches!(edition, Edition::Legacy)
            && value.len() <= 4096
            && value
                .strip_prefix("{@")
                .and_then(|value| value.strip_suffix('}'))
                .is_some_and(is_ascii_ncname)
        {
            continue;
        }
        if matches!(edition, Edition::Legacy)
            && value.len() <= 4096
            && value.contains(['{', '}'])
            && ((matches!(version, LocalVersion::LegacyNormal)
                && literal_attribute_compiler::wrapped_source_attribute_pair(value))
                || literal_attribute_compiler::unescape_static_braces(value).is_some())
        {
            continue;
        }
        if matches!(edition, Edition::Legacy)
            && value.len() <= 4096
            && let Some(name) = literal_attribute_compiler::whole_variable_spelling(value)
            && is_ascii_ncname(name)
            && bindings
                .locals
                .iter()
                .chain(bindings.globals)
                .any(|bound| bound == name)
        {
            continue;
        }
        if value.contains(['{', '}']) {
            let Some(expression) = value
                .strip_prefix('{')
                .and_then(|value| value.strip_suffix('}'))
            else {
                return Err(refusal(document, child));
            };
            if expression.contains(['{', '}'])
                || !selected_literal_variable_concat(
                    expression,
                    version,
                    &bindings.visible(),
                    document.location(*attr),
                )?
            {
                return Err(refusal(document, child));
            }
        }
    }
    Ok(())
}

fn selected_literal(
    document: &Document,
    child: NodeId,
    edition: Edition,
    version: LocalVersion,
    depth: usize,
    bindings: StaticBindings<'_>,
) -> Result<Instruction, CompileFailure> {
    validate_literal_attributes(document, child, edition, version, bindings)?;
    let (mut literal, excluded) = compile_literal_element_parts_with_namespace_count(
        document,
        child,
        matches!(edition, Edition::Legacy)
            || super::super::uses_xslt10_compatibility(document, child),
    )?;
    // Preserve shared static diagnostics before checking the original child
    // list. Lowered attributes alone can hide duplicate and late instructions.
    if !(matches!(edition, Edition::Legacy)
        && matches!(version, LocalVersion::LegacyNormal)
        && match excluded.len() {
            1 | 2 => {
                selected_attributes::literal_namespaced(document, child)?
                    || selected_attributes::late_after_element(document, child)?
                    || (excluded.len() == 1
                        && (selected_attributes::single_value_attribute(document, child)?
                            || selected_attributes::literal_copy_of(document, child)?
                            || selected_attributes::path_named_attribute(document, child)?))
            }
            3..=5 => selected_attributes::replaced_before_element(document, child)?,
            _ => false,
        })
    {
        selected_attributes::validate(document, child, matches!(edition, Edition::Legacy))?;
    }
    let Instruction::LiteralElement { body: content, .. } = &mut literal else {
        unreachable!()
    };
    *content = body_excluding(
        document,
        child,
        edition,
        version,
        depth + 1,
        bindings,
        &excluded,
    )?;
    Ok(literal)
}

fn selected_processing_instruction(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    depth: usize,
    bindings: StaticBindings<'_>,
) -> Result<Instruction, CompileFailure> {
    require_probe_attribute_set(document, element, "name")?;
    let name = required_attribute(document, element, None, "name")?;
    // This slice admits valid static targets only. Dynamic and invalid target
    // timing remain guarded instead of borrowing baseline version semantics.
    if !is_ascii_ncname(name) || name.eq_ignore_ascii_case("xml") {
        return Err(refusal(document, element));
    }
    Ok(Instruction::Xslt10ProcessingInstructionNode {
        target: crate::xslt::golden_semantics_experiment::LiteralAttributeValue::Text(
            name.to_owned(),
        ),
        body: body(
            document,
            element,
            Edition::Legacy,
            version,
            depth + 1,
            bindings,
        )?
        .into_boxed_slice(),
        location: document.location(element).clone(),
    })
}

fn selected_comment(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    depth: usize,
    bindings: StaticBindings<'_>,
) -> Result<Instruction, CompileFailure> {
    // No baseline constructor lowering: expressions and local version
    // interpretation must remain selected throughout the body.
    require_probe_attribute_set(document, element, "")?;
    Ok(Instruction::Xslt10CommentNode {
        body: body(
            document,
            element,
            Edition::Legacy,
            version,
            depth + 1,
            bindings,
        )?
        .into_boxed_slice(),
        location: document.location(element).clone(),
    })
}

fn selected_message(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    depth: usize,
    bindings: StaticBindings<'_>,
) -> Result<Instruction, CompileFailure> {
    // Admit only the already-shared valid legacy attribute subset; forward
    // optional-attribute recovery remains a separate integration gate.
    require_probe_attribute_set(document, element, "terminate")?;
    if !matches!(
        optional_attribute(document, element, None, "terminate"),
        None | Some("yes" | "no")
    ) {
        return Err(refusal(document, element));
    }
    compile_message_with_body(document, element, &mut |document, message| {
        body(
            document,
            message,
            Edition::Legacy,
            version,
            depth + 1,
            bindings,
        )
    })
}

fn selected_text(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
) -> Result<Instruction, CompileFailure> {
    if matches!(version, LocalVersion::ModernWitness(_)) {
        // Keep the preexisting modern witness narrow until its attribute scope
        // is integrated, rather than borrowing legacy optional-attribute rules.
        if !document.attributes(element).is_empty() {
            return Err(refusal(document, element));
        }
        return compile_text(document, element);
    }
    if matches!(version, LocalVersion::LegacyNormal) && preserved_doctype_prefix(document, element)
    {
        return compile_text(document, element);
    }
    let escaping = legacy_text_output_options(document, element, version, false)?;
    compile_text_after_attribute_validation(document, element, escaping)
}

fn legacy_text_output_options(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    allow_select: bool,
) -> Result<bool, CompileFailure> {
    for attribute in document.attributes(element) {
        let name = document.name(*attribute).expect("attribute name");
        if name.namespace.is_some()
            || matches!(
                name.local.as_str(),
                "version"
                    | "default-collation"
                    | "xpath-default-namespace"
                    | "default-mode"
                    | "exclude-result-prefixes"
            )
            || allow_select && name.local == "separator"
        {
            return Err(refusal(document, *attribute));
        }
        if name.local != "disable-output-escaping"
            && !(allow_select && name.local == "select")
            && matches!(version, LocalVersion::LegacyNormal)
        {
            return Err(invalid(
                "XTSE0090",
                "unknown text-output attribute outside forward compatibility",
                document.location(*attribute),
            ));
        }
    }
    let escaping = match optional_attribute(document, element, None, "disable-output-escaping") {
        Some("yes") => true,
        None | Some("no") => false,
        Some(_) if matches!(version, LocalVersion::LegacyForward) => false,
        Some(_) => {
            return Err(invalid(
                "XTSE0020",
                "disable-output-escaping must be 'yes' or 'no'",
                document.location(element),
            ));
        }
    };
    Ok(escaping)
}

// This bounded slice admits literal-result xsl:version scope under each policy.
// The processor and preprocessing stamps never change with this local context.
fn scoped_version(
    document: &Document,
    element: NodeId,
    edition: Edition,
    inherited: LocalVersion,
) -> Result<LocalVersion, CompileFailure> {
    // An instruction unknown to the selected 1.0 processor is not a literal
    // result element. Neither version spelling on it establishes local scope.
    // Recognition is edition-defined, not the modern compiler's capability.
    if matches!(edition, Edition::Legacy)
        && document.name(element).is_some_and(|name| {
            name.namespace.as_deref() == Some(XSLT_NAMESPACE)
                && !is_xslt10_template_element(&name.local)
        })
    {
        return Ok(inherited);
    }
    if !has_local_version(document, element) {
        return Ok(inherited);
    }
    if edition.is_modern()
        && (is_xslt_element(document, element, "value-of")
            || is_xslt_element(document, element, "element"))
        && optional_attribute(document, element, Some(XSLT_NAMESPACE), "version").is_none()
    {
        return probe_declared_version(
            required_attribute(document, element, None, "version")?,
            document.location(element),
        )
        .map(LocalVersion::ModernWitness);
    }
    if document
        .name(element)
        .is_none_or(|name| name.namespace.as_deref() == Some(XSLT_NAMESPACE))
        || optional_attribute(document, element, None, "version").is_some()
    {
        return Err(refusal(document, element));
    }
    let lexical = required_attribute(document, element, Some(XSLT_NAMESPACE), "version")?;
    match edition {
        Edition::Legacy => legacy_numeric_version(lexical, document.location(element)),
        #[cfg(test)]
        Edition::Modern => probe_declared_version(lexical, document.location(element))
            .map(LocalVersion::ModernWitness),
    }
}

// XPath 1.0 Number grammar and IEEE-754 numeric comparison, not modern decimal
// validation or a version interval. Zero and fractions also enable forwarding.
// In particular, do not reuse modern positive-decimal validation: it admits
// a leading plus sign, which is not part of XPath 1.0's Number production.
#[allow(
    clippy::float_cmp,
    reason = "XSLT 1.0 switches on numeric equality to 1.0, not proximity"
)]
fn legacy_numeric_version(
    lexical: &str,
    location: &SourceLocation,
) -> Result<LocalVersion, CompileFailure> {
    let (integer, fraction) = lexical.split_once('.').unwrap_or((lexical, ""));
    if (!integer.is_empty() || !fraction.is_empty())
        && integer.bytes().all(|b| b.is_ascii_digit())
        && fraction.bytes().all(|b| b.is_ascii_digit())
        && let Ok(number) = lexical.parse::<f64>()
    {
        return Ok(if number == 1.0 {
            LocalVersion::LegacyNormal
        } else {
            LocalVersion::LegacyForward
        });
    }
    Err(unsupported(
        "FXAR0031",
        "version outside admitted legacy Number lexical grammar",
        location,
    ))
}

// An unnamed match-only wildcard rule supplies element focus. The nested
// iteration must still pass the normal qualified namespace compiler.
fn wildcard_namespace_constructor(document: &Document, template: NodeId, element: NodeId) -> bool {
    document.attributes(template).len() == 1
        && optional_attribute(document, template, None, "match") == Some("*")
        && document.attributes(element).len() == 1
        && matches!(meaningful_children(document,element).as_slice(),[iteration]
            if is_xslt_element(document,*iteration,"for-each")
                && optional_attribute(document,*iteration,None,"select")==Some("namespace::*")
                && matches!(meaningful_children(document,*iteration).as_slice(), [sort,body]
                    if is_xslt_element(document,*sort,"sort") && namespace_uri_element(document,*body)))
}

// Only a match-only NCName rule proves an unprefixed element focus.
// A default namespace could still change the expanded result name.
fn matched_name_constructor(document: &Document, template: NodeId, element: NodeId) -> bool {
    if document.attributes(template).len() != 1
        || !optional_attribute(document, template, None, "match").is_some_and(parameter_ncname)
        || meaningful_children(document, template) != [element]
        || document.attributes(element).len() != 1
        || super::super::namespace_for_prefix(document, element, "")
            .is_some_and(|uri| !uri.is_empty())
    {
        return false;
    }
    let plain = |node| {
        document.kind(node) == NodeKind::Element
            && document.attributes(node).is_empty()
            && document
                .name(node)
                .is_some_and(|name| name.namespace.is_none() && parameter_ncname(&name.local))
    };
    let [child] = *meaningful_children(document, element).as_slice() else {
        return false;
    };
    let [leaf] = *meaningful_children(document, child).as_slice() else {
        return false;
    };
    plain(child) && plain(leaf) && document.children(leaf).is_empty()
}

fn focus_name_constructor(
    document: &Document,
    element: NodeId,
    name: &str,
    version: LocalVersion,
) -> bool {
    if !matches!(version, LocalVersion::LegacyNormal) || !matches!(name, "{name(.)}" | "{name()}") {
        return false;
    }
    let Some(parent) = document.parent(element) else {
        return false;
    };
    if name == "{name(.)}" && is_xslt_element(document, parent, "template") {
        return wildcard_namespace_constructor(document, parent, element);
    }
    if name == "{name()}" && is_xslt_element(document, parent, "template") {
        return matched_name_constructor(document, parent, element);
    }
    if !is_xslt_element(document, parent, "for-each") {
        return false;
    }
    let Some(select) = optional_attribute(document, parent, None, "select") else {
        return false;
    };
    if name == "{name(.)}" {
        return (select == "namespace::*" || named_namespace(select))
            && namespace_uri_element(document, element);
    }
    // An unqualified //Name selects only unprefixed source elements.
    document.attributes(parent).len() == 1
        && select.len() <= 4096
        && select.is_ascii()
        && select.strip_prefix("//").is_some_and(is_ascii_ncname)
        && meaningful_children(document, parent) == [element]
        && document.attributes(element).len() == 1
        && document
            .children(element)
            .iter()
            .all(|child| document.kind(*child) == NodeKind::Text)
}

fn text_position_constructor(
    document: &Document,
    element: NodeId,
    name: &str,
) -> Result<bool, CompileFailure> {
    if name.len() > 4096
        || !name
            .strip_suffix("{position()}")
            .is_some_and(parameter_ncname)
        || document.attributes(element).len() != 1
    {
        return Ok(false);
    }
    let Some(parent) = document.parent(element) else {
        return Ok(false);
    };
    if !is_xslt_element(document, parent, "for-each")
        || document.attributes(parent).len() != 1
        || optional_attribute(document, parent, None, "select") != Some("text()")
        || compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, element)?
        || meaningful_children(document, parent) != [element]
    {
        return Ok(false);
    }
    let children = meaningful_children(document, element);
    let [value] = children.as_slice() else {
        return Ok(false);
    };
    Ok(is_xslt_element(document, *value, "value-of")
        && document.attributes(*value).len() == 1
        && optional_attribute(document, *value, None, "select") == Some(".")
        && document.children(*value).is_empty())
}

fn empty_path_constructor(document: &Document, element: NodeId, name: &str) -> bool {
    fn path(value: &str) -> Option<&str> {
        if value.len() > 4096 || !value.is_ascii() {
            return None;
        }
        value.strip_prefix('{')?.strip_suffix('}')
    }
    if !document.children(element).is_empty() {
        return false;
    }
    let namespace = optional_attribute(document, element, None, "namespace");
    if document.attributes(element).len() != 1 + usize::from(namespace.is_some()) {
        return false;
    }
    if path(name).is_some_and(is_ascii_ncname) {
        return namespace
            .is_none_or(|uri| uri.len() <= 4096 && uri.is_ascii() && !uri.contains(['{', '}']));
    }
    let Some((children, attribute)) = namespace
        .and_then(path)
        .and_then(|selection| selection.split_once("/@"))
    else {
        return false;
    };
    named_child_pair(children)
        && is_ascii_ncname(attribute)
        && (parameter_ncname(name) || path(name) == Some(children))
}

fn computed_element(
    document: &Document,
    element: NodeId,
    edition: Edition,
    version: LocalVersion,
    depth: usize,
    bindings: StaticBindings<'_>,
) -> Result<Instruction, CompileFailure> {
    let name = required_attribute(document, element, None, "name")?;
    let path_constructor = matches!(version, LocalVersion::LegacyNormal)
        && empty_path_constructor(document, element, name);
    let static_legacy_name = matches!(edition, Edition::Legacy) && is_ascii_ncname(name);
    let static_prefixed = matches!(edition, Edition::Legacy)
        && name.len() <= 4096
        && name.is_ascii()
        && name.split_once(':').is_some_and(|(prefix, local)| {
            if matches!(prefix, "xml" | "xmlns")
                || !is_ascii_ncname(prefix)
                || !is_ascii_ncname(local)
            {
                return false;
            }
            // An explicit namespace wins even for an unbound prefix.
            // Only absence permits lookup in the stylesheet's static scope.
            optional_attribute(document, element, None, "namespace")
                .or_else(|| super::super::namespace_for_prefix(document, element, prefix))
                .is_some_and(|uri| {
                    !uri.trim().is_empty()
                        && !matches!(
                            uri,
                            "http://www.w3.org/XML/1998/namespace"
                                | "http://www.w3.org/2000/xmlns/"
                        )
                })
        });
    for attribute in document.attributes(element) {
        let name = document.name(*attribute).expect("attribute name");
        if name.namespace.is_some()
            || !(name.local == "name"
                || (static_prefixed || path_constructor) && name.local == "namespace"
                || static_legacy_name
                    && matches!(name.local.as_str(), "namespace" | "use-attribute-sets")
                || name.local == "version" && edition.is_modern())
        {
            return Err(refusal(document, *attribute));
        }
    }
    if !path_constructor
        && optional_attribute(document, element, None, "namespace")
            .is_some_and(|namespace| namespace.contains(['{', '}']))
        || optional_attribute(document, element, None, "use-attribute-sets").is_some_and(|names| {
            names.split_whitespace().next().is_none()
                || !names.split_whitespace().all(is_ascii_ncname)
        })
    {
        return Err(refusal(document, element));
    }
    let dynamic_constructor = path_constructor
        || (matches!(version, LocalVersion::LegacyNormal)
            && text_position_constructor(document, element, name)?)
        || matches!(edition, Edition::Legacy)
            && name
                .strip_prefix("{@")
                .and_then(|name| name.strip_suffix('}'))
                .is_some_and(is_ascii_ncname);
    if !is_ascii_ncname(name)
        && !static_prefixed
        && !dynamic_constructor
        && !focus_name_constructor(document, element, name, version)
    {
        return Err(refusal(document, element));
    }
    if !((static_legacy_name || static_prefixed)
        && matches!(version, LocalVersion::LegacyNormal)
        && selected_attributes::computed_static(document, element, name)?)
    {
        selected_attributes::validate(
            document,
            element,
            matches!(edition, Edition::Legacy) && !dynamic_constructor,
        )?;
    }
    let mut lower_body = |document: &Document, parent, excluded: &[NodeId]| {
        body_excluding(
            document,
            parent,
            edition,
            version,
            depth + 1,
            bindings,
            excluded,
        )
    };
    if dynamic_constructor {
        computed_element_compiler::compile_selected_legacy_dynamic_element(
            document,
            element,
            &mut lower_body,
        )
    } else {
        computed_element_compiler::compile_computed_element_after_attribute_validation(
            document,
            element,
            &mut lower_body,
        )
    }
}

fn local_literal_sum(select: &str) -> bool {
    // The two 15-digit operands sum to an exactly representable binary64 integer.
    select.len() <= 31
        && select.split_once('+').is_some_and(|(left, right)| {
            selected_positive_integer_literal(left) && selected_positive_integer_literal(right)
        })
}

fn local_static_variable(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    name: &str,
    select: &str,
) -> Result<Instruction, CompileFailure> {
    let legacy_literal = matches!(version, LocalVersion::LegacyNormal)
        && (selected_positive_integer_literal(select)
            || local_literal_sum(select)
            || (select.starts_with("contains(")
                && select.len() <= 4096
                && !select
                    .chars()
                    .any(|c| c.is_whitespace() && !matches!(c, ' ' | '\t' | '\r' | '\n'))
                && value_admission::literal_string_boolean_value(select)));
    if !legacy_literal && xpath_string_literal(select.trim()).is_none() {
        return Err(refusal(document, element));
    }
    ensure_no_meaningful_children(document, element, "xsl:variable")?;
    compile_static_atomic_variable(
        name,
        select,
        document.location(element),
        !matches!(version, LocalVersion::ModernWitness(_)),
    )
    .ok_or_else(|| refusal(document, element))
}

fn local_child_product(select: &str) -> bool {
    select.len() <= 4096
        && select.is_ascii()
        && select.split_once('*').is_some_and(|(left, right)| {
            [left, right]
                .iter()
                .all(|step| is_ascii_ncname(step.trim_matches([' ', '\t', '\r', '\n'])))
        })
}

fn named_child_pair(path: &str) -> bool {
    path.is_ascii()
        && path
            .split_once('/')
            .is_some_and(|(first, second)| is_ascii_ncname(first) && is_ascii_ncname(second))
}

fn local_descendant_pair(select: &str) -> bool {
    select.len() <= 4096 && select.strip_prefix("//").is_some_and(named_child_pair)
}

fn local_named_selection(select: &str) -> bool {
    select.len() <= 4096
        && select.is_ascii()
        && (is_ascii_ncname(select)
            || select.strip_prefix("*/").is_some_and(is_ascii_ncname)
            || select.split_once("//").is_some_and(|(parent, descendant)| {
                is_ascii_ncname(parent) && (descendant == "*" || is_ascii_ncname(descendant))
            }))
}

fn relative_binding_proof(
    document: &Document,
    child: NodeId,
    select: &crate::xpath::path_experiment::LocationPath,
    name: &str,
    index: usize,
) -> Option<ProvenSlot> {
    use crate::xpath::path_experiment::PathStep::{
        ChildAnyElement, ChildNamed, DescendantOrSelfAnyNode,
    };
    if !select.is_unfiltered_relative_path() {
        return None;
    }
    if optional_attribute(document, child, None, "select")
        .and_then(|path| path.strip_suffix("//*"))
        .is_some_and(named_child_pair)
    {
        return Some(ProvenSlot::DescendantWildcard { index });
    }
    match select.steps.as_slice() {
        [ChildNamed(_), DescendantOrSelfAnyNode, ChildNamed(_)]
            if parameter_ncname(name) && document.children(child).is_empty() =>
        {
            Some(ProvenSlot::BranchDescendant { index })
        }
        [ChildAnyElement, ChildNamed(child)] if is_ascii_ncname(child) => {
            Some(ProvenSlot::WildcardParent { index })
        }
        [ChildNamed(_), ChildNamed(_), ChildNamed(_)] => Some(ProvenSlot::CountableNodes { index }),
        steps
            if (1..=2).contains(&steps.len())
                && select.is_plain_relative_child_path()
                && steps
                    .iter()
                    .all(|step| matches!(step, ChildNamed(name) if is_ascii_ncname(name))) =>
        {
            Some(ProvenSlot::NamedChildren {
                index,
                steps: steps.len(),
            })
        }
        _ => None,
    }
}

fn local_variable_with_proof(
    document: &Document,
    child: NodeId,
    child_version: LocalVersion,
    depth: usize,
    bindings: &mut Vec<String>,
    globals: &[String],
    proven_slots: &mut Vec<ProvenSlot>,
) -> Result<Instruction, CompileFailure> {
    use crate::xpath::path_experiment::PathStep;
    let slot = bindings.len();
    let variable = local_variable(
        document,
        child,
        child_version,
        depth,
        bindings,
        globals,
        proven_slots,
    )?;
    if let Instruction::SequenceTreeVariable { name, body, .. } = &variable
        && matches!(body.as_slice(), [Instruction::ApplyTemplates { .. }])
        && bindings.get(slot) == Some(name)
        && !globals.contains(name)
    {
        // The literal string-read constructor does not prove copy eligibility.
        proven_slots.push(ProvenSlot::CopyableVariable { index: slot });
    }
    if let Instruction::SourceNodeUnionVariable { name, .. } = &variable
        && bindings.get(slot) == Some(name)
        && !globals.contains(name)
    {
        proven_slots.push(ProvenSlot::CountableUnion { index: slot });
    }
    if matches!(child_version, LocalVersion::LegacyNormal)
        && let Instruction::SourceNodeVariable { name, select, .. } = &variable
        && bindings.get(slot) == Some(name)
        && !globals.contains(name)
    {
        if select.starts_at_document_node()
            && let [PathStep::ChildNamed(local)] = select.steps.as_slice()
            && optional_attribute(document, child, None, "select")
                .and_then(|path| path.strip_prefix("//"))
                == Some(local.as_str())
        {
            proven_slots.push(ProvenSlot::NamedDescendant { index: slot });
        }
        // Rooted bindings can be copied, but do not prove the relative
        // context required by NamedChildren iteration.
        if (rooted_source_variable(document, child)
            || optional_attribute(document, child, None, "select")
                .is_some_and(local_descendant_pair))
            && select.starts_at_document_node()
            && matches!(
                select.steps.as_slice(),
                [PathStep::ChildNamed(_), PathStep::ChildNamed(_)]
            )
        {
            proven_slots.push(ProvenSlot::CopyableVariable { index: slot });
        }
        if let Some(proof) = relative_binding_proof(document, child, select, name, slot) {
            proven_slots.push(proof);
        }
    } else if matches!(child_version, LocalVersion::LegacyNormal)
        && let Instruction::ContextNodeNameVariable { name, .. } = &variable
        && bindings.get(slot) == Some(name)
        && !globals.contains(name)
    {
        proven_slots.push(ProvenSlot::ContextName { index: slot });
    } else if matches!(child_version, LocalVersion::LegacyNormal)
        && let Instruction::StaticAtomicVariable { name, value, .. } = &variable
        && bindings.get(slot) == Some(name)
        && !globals.contains(name)
        && match value.atomic_type() {
            crate::xdm::atomic_value_experiment::BuiltinAtomicType::Double => {
                optional_attribute(document, child, None, "select").is_some_and(local_literal_sum)
            }
            crate::xdm::atomic_value_experiment::BuiltinAtomicType::String => {
                value.lexical().is_empty()
                    && document.children(child).is_empty()
                    && optional_attribute(document, child, None, "select").is_none()
            }
            _ => false,
        }
    {
        proven_slots.push(ProvenSlot::CopyableVariable { index: slot });
    }
    Ok(variable)
}

fn local_variable(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    depth: usize,
    bindings: &mut Vec<String>,
    globals: &[String],
    proven_slots: &[ProvenSlot],
) -> Result<Instruction, CompileFailure> {
    for attribute in document.attributes(element) {
        let name = document.name(*attribute).expect("attribute");
        if name.namespace.is_some() || !matches!(name.local.as_str(), "name" | "select") {
            return Err(refusal(document, *attribute));
        }
    }
    let name = compile_local_variable_name(document, element, document.location(element))?;
    if bindings.contains(&name) {
        return Err(invalid(
            "FXST0017",
            format!("duplicate local variable binding: ${name}"),
            document.location(element),
        ));
    }
    if let Some(select) = optional_attribute(document, element, None, "select") {
        let local_alias = matches!(version, LocalVersion::LegacyNormal)
            && select.len() <= 4096
            && select.is_ascii()
            && select
                .trim_matches([' ', '\t', '\r', '\n'])
                .strip_prefix('$')
                .is_some_and(|source| {
                    is_ascii_ncname(source) && bindings.iter().any(|bound| bound == source)
                });
        let child_path = matches!(version, LocalVersion::LegacyNormal)
            && select.len() <= 4096
            && select
                .strip_suffix("/*")
                .unwrap_or(select)
                .split_once('/')
                .is_some_and(|(parent, child)| is_ascii_ncname(parent) && is_ascii_ncname(child));
        let scope = StaticBindings {
            locals: bindings,
            globals,
            proven_slots,
        };
        let plain_local = document.children(element).is_empty()
            && name.is_ascii()
            && is_ascii_ncname(&name)
            && select.len() <= 4096
            && select.is_ascii();
        if child_path
            || (matches!(version, LocalVersion::LegacyNormal)
                && (matches!(select, "*[1]" | "position()" | "count(preceding::text())")
                    || local_named_selection(select)
                    || rooted_source_variable(document, element)
                    || (plain_local
                        && ((!globals.contains(&name) && scope.direct_self_union(select))
                            || select.strip_prefix("//").is_some_and(is_ascii_ncname)
                            || local_descendant_pair(select)
                            || select.strip_suffix("//*").is_some_and(named_child_pair)
                            || (select.matches('/').count() == 2
                                && select.split('/').all(is_ascii_ncname))))
                    || (document.children(element).is_empty() && local_child_product(select))))
            || local_alias
            || matches!(select.trim(), "name()" | "name(.)")
            || select.strip_prefix('@').is_some_and(is_ascii_ncname)
        {
            ensure_no_meaningful_children(document, element, "xsl:variable")?;
            let instruction = compile_select_variable(
                document,
                element,
                name.clone(),
                select,
                document.location(element).clone(),
            )?;
            bindings.push(name);
            return Ok(instruction);
        }
        let instruction = local_static_variable(document, element, version, &name, select)?;
        bindings.push(name);
        return Ok(instruction);
    }
    let instruction = local_content_variable(
        document,
        element,
        version,
        depth,
        &name,
        StaticBindings {
            locals: bindings,
            globals,
            proven_slots,
        },
    )?;
    bindings.push(name);
    Ok(instruction)
}

fn local_content_variable(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    depth: usize,
    name: &str,
    scope: StaticBindings<'_>,
) -> Result<Instruction, CompileFailure> {
    if matches!(version, LocalVersion::LegacyNormal) && document.children(element).is_empty() {
        return super::super::compile_content_variable(
            document,
            element,
            name,
            document.location(element).clone(),
        );
    }
    let children = meaningful_children(document, element);
    if let [each] = children.as_slice()
        && matches!(version, LocalVersion::LegacyNormal)
        && scope.globals.is_empty()
        && scope.locals.is_empty()
        && selected_local_trees::joined_text_read(document, element, *each, name)
    {
        return super::super::compile_xslt10_for_each_text_variable(
            document,
            element,
            name,
            document.location(element),
        )?
        .ok_or_else(|| refusal(document, element));
    }
    if let [literal] = children.as_slice()
        && matches!(version, LocalVersion::LegacyNormal)
        && scope.globals.is_empty()
        && scope.locals.is_empty()
        && selected_local_trees::literal_string_read(document, element, *literal, name)?
    {
        return Ok(Instruction::SequenceTreeVariable {
            name: name.to_owned(),
            body: body(
                document,
                element,
                Edition::Legacy,
                version,
                depth + 1,
                scope,
            )?,
            location: document.location(element).clone(),
        });
    }
    if let [dispatch] = children.as_slice()
        && matches!(version, LocalVersion::LegacyNormal)
        && scope.globals.is_empty()
        && scope.locals.is_empty()
        && is_xslt_element(document, *dispatch, "apply-templates")
        && document.attributes(*dispatch).is_empty()
        && document.children(*dispatch).is_empty()
        && selected_local_trees::root_dispatch_copy_pair(document, element, name)?
    {
        let instruction = template_arguments::compile(document, *dispatch, version, scope)?;
        return Ok(Instruction::SequenceTreeVariable {
            name: name.to_owned(),
            body: vec![instruction],
            location: document.location(element).clone(),
        });
    }
    if let [child] = children.as_slice()
        && is_xslt_element(document, *child, "value-of")
    {
        let child_version = scoped_version(document, *child, Edition::Legacy, version)?;
        let Instruction::ValueOf {
            select,
            disable_output_escaping: false,
            ..
        } = value_of(
            document,
            *child,
            child_version,
            &StaticBindings {
                proven_slots: &[],
                locals: scope.locals,
                globals: scope.globals,
            }
            .visible(),
        )?
        else {
            return Err(refusal(document, *child));
        };

        return Ok(Instruction::Xslt10ValueOfTreeVariable {
            name: name.to_owned(),
            select,
            location: document.location(element).clone(),
        });
    }
    // Only text constructors enter this remaining slice; other local constructors and
    // nonliteral select expressions still require their own policy propagation.
    for child in children {
        if has_local_version(document, child) {
            return Err(refusal(document, child));
        }
    }
    compile_text_tree_variable_with_mode(document, element, name, document.location(element), true)?
        .ok_or_else(|| refusal(document, element))
}

fn scoped_value_of(
    document: &Document,
    child: NodeId,
    version: LocalVersion,
    scope: StaticBindings<'_>,
) -> Result<Instruction, CompileFailure> {
    if matches!(version, LocalVersion::LegacyNormal)
        && document.attributes(child).len() == 1
        && document.children(child).is_empty()
        && optional_attribute(document, child, None, "select")
            .filter(|expr| expr.len() <= 4096)
            .is_some_and(|expr| scope.admits_node_conversion(expr))
    {
        let escaping = legacy_text_output_options(document, child, version, true)?;
        return lower_selected_value_of(document, child, version, escaping);
    }
    value_of(document, child, version, &scope.visible())
}

fn value_of(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    bindings: &[String],
) -> Result<Instruction, CompileFailure> {
    let escaping = if matches!(version, LocalVersion::ModernWitness(_)) {
        validate_modern_value_attributes(document, element)?;
        false
    } else {
        legacy_text_output_options(document, element, version, true)?
    };
    value_of_with_options(document, element, version, bindings, escaping)
}

fn validate_modern_value_attributes(
    document: &Document,
    element: NodeId,
) -> Result<(), CompileFailure> {
    for attribute in document.attributes(element) {
        let name = document.name(*attribute).expect("attribute name");
        if name.namespace.is_some() || !matches!(name.local.as_str(), "select" | "version") {
            return Err(refusal(document, *attribute));
        }
    }
    Ok(())
}

fn selected_literal_variable_concat(
    expression: &str,
    version: LocalVersion,
    bindings: &[String],
    location: &SourceLocation,
) -> Result<bool, CompileFailure> {
    if matches!(version, LocalVersion::ModernWitness(_)) {
        return Ok(false);
    }
    let Some((_, name)) = literal_attribute_compiler::parse_literal_variable_concat(expression)
    else {
        return Ok(false);
    };
    selected_concat_binding(name, bindings, location)
}

fn selected_concat_binding(
    name: &str,
    bindings: &[String],
    location: &SourceLocation,
) -> Result<bool, CompileFailure> {
    if !bindings.iter().any(|binding| binding == name) {
        return Err(invalid(
            "XPST0008",
            format!("unbound variable: ${name}"),
            location,
        ));
    }
    Ok(true)
}

fn selected_variable_concat(
    expression: &str,
    version: LocalVersion,
    bindings: &[String],
    location: &SourceLocation,
) -> Result<bool, CompileFailure> {
    if matches!(version, LocalVersion::ModernWitness(_)) {
        return Ok(false);
    }
    let Some(arguments) = expression
        .strip_prefix("concat(")
        .and_then(|tail| tail.strip_suffix(')'))
    else {
        return Ok(false);
    };
    let names: Option<Vec<_>> = arguments
        .split(',')
        .map(|argument| {
            argument
                .trim()
                .strip_prefix('$')
                .filter(|name| is_ascii_ncname(name))
        })
        .collect();
    let Some(names) = names.filter(|names| names.len() >= 2) else {
        return Ok(false);
    };
    for name in names {
        if !bindings.iter().any(|binding| binding == name) {
            return Err(invalid(
                "XPST0008",
                format!("unbound variable: ${name}"),
                location,
            ));
        }
    }
    Ok(true)
}

fn selected_bound_step_predicate(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    bindings: &[String],
) -> Result<bool, CompileFailure> {
    if matches!(version, LocalVersion::ModernWitness(_)) || expression.len() > 4096 {
        return Ok(false);
    }
    // The predicate applies to the combined path, before the suffix.
    if let Some((path, tail)) = expression
        .strip_prefix('(')
        .and_then(|s| s.split_once(")[$"))
        && let Some((parent, child)) = path.split_once('/')
        && let Some((name, suffix)) = tail.split_once("]/")
        && [parent, child, name, suffix]
            .into_iter()
            .all(is_ascii_ncname)
    {
        validate_value_binding(document, element, name, bindings)?;
        return Ok(true);
    }
    if let Some((child, predicate)) = expression
        .strip_suffix(']')
        .and_then(|s| s.split_once('['))
        && predicate.is_ascii()
        && let Some((name, explicit)) =
            value_expression_compiler::parse_variable_position_predicate(predicate)
        && (is_ascii_ncname(child)
            || (matches!(version, LocalVersion::LegacyNormal)
                && child == "preceding::text()"
                && !explicit))
        // Keep the original bare [$name] spelling restriction.
        && (explicit || predicate.strip_prefix('$') == Some(name))
    {
        validate_value_binding(document, element, name, bindings)?;
        return Ok(true);
    }
    Ok(false)
}

fn selected_bound_child_value(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    bindings: &[String],
) -> Result<bool, CompileFailure> {
    if !matches!(version, LocalVersion::ModernWitness(_))
        && let Some((name, path)) = expression
            .strip_prefix('$')
            .and_then(|value| value.split_once('/'))
        && is_ascii_ncname(name)
        && (path.split('/').all(is_ascii_ncname)
            || (matches!(version, LocalVersion::LegacyNormal)
                && expression.len() <= 4096
                && expression.is_ascii()
                && path
                    .split_once("/@")
                    .is_some_and(|(child, attr)| is_ascii_ncname(child) && is_ascii_ncname(attr))))
    {
        validate_value_binding(document, element, name, bindings)?;
        return Ok(true);
    }
    selected_bound_step_predicate(document, element, expression, version, bindings)
}

fn selected_bound_variable_value(
    document: &Document,
    element: NodeId,
    expression: &str,
    bindings: &[String],
    version: LocalVersion,
    escaping: bool,
) -> Result<Option<Instruction>, CompileFailure> {
    if !matches!(version, LocalVersion::LegacyNormal)
        || expression.len() > 4096
        || !expression.is_ascii()
    {
        return Ok(None);
    }
    if let Some((left, right, true)) =
        value_expression_compiler::parse_xslt10_variable_string_variables_comparison(expression)
    {
        validate_value_binding(document, element, left, bindings)?;
        validate_value_binding(document, element, right, bindings)?;
        return lower_selected_value_of(document, element, version, escaping).map(Some);
    }
    if let Some((name, _, _)) =
        value_expression_compiler::parse_xslt10_variable_boolean_comparison(expression)
        && bindings.iter().any(|binding| binding == name)
    {
        return lower_selected_value_of(document, element, version, escaping).map(Some);
    }
    let Some(value) =
        value_expression_compiler::selected_variable_atomic_comparison(expression, bindings)
            .or_else(|| {
                value_expression_compiler::compile_xslt10_normalized_variable_translate(
                    expression,
                    |name, search, replacement| {
                        search.len() == 1
                            && replacement.len() == 1
                            && bindings.iter().any(|binding| binding == name)
                    },
                )
                .map(|translate| {
                    ValueExpression::Xslt10NormalizedVariableTranslate(Box::new(translate))
                })
            })
            .or_else(|| {
                value_expression_compiler::compile_variable_contains(expression, |name| {
                    bindings.iter().any(|binding| binding == name)
                })
            })
    else {
        return Ok(None);
    };
    let mut value = Some(value);
    compile_value_of_with_validated_options(document, element, escaping, &mut |_, _, _, _| {
        Ok(value.take().expect("one value-of expression"))
    })
    .map(Some)
}

fn admitted_compound_value(expression: &str, version: LocalVersion, bindings: &[String]) -> bool {
    !matches!(version, LocalVersion::ModernWitness(_))
        && expression.len() <= 4096
        && (value_expression_compiler::parse_variable_boolean_call(expression)
            .is_some_and(|name| bindings.iter().any(|binding| binding == name))
            || bound_variable_difference(expression, bindings)
            || value_admission::additive_chain(expression, bindings)
            || (matches!(version, LocalVersion::LegacyNormal)
                && (value_admission::grouped_quotient(expression)
                    || value_admission::quotient_chain(expression, bindings)
                    || value_admission::literal_remainders(expression)
                    || value_admission::rounded_remainders(expression)
                    || value_admission::grouped_remainders(expression, bindings))))
}

fn value_of_with_options(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    bindings: &[String],
    escaping: bool,
) -> Result<Instruction, CompileFailure> {
    let expression = required_attribute(document, element, None, "select")?;
    ensure_no_meaningful_children(document, element, "xsl:value-of")?;
    // A qualified lexical name is only useful here after expansion at the read site.
    // Some callers provide only locals, so leave unseen bindings outside this slice.
    if matches!(version, LocalVersion::LegacyNormal)
        && expression.len() <= 4096
        && let Some(name) = expression.strip_prefix('$')
        && name.contains(':')
        && compiler::normalize_variable_qname(document, element, name)
            .is_ok_and(|expanded| bindings.contains(&expanded))
    {
        return lower_selected_value_of(document, element, version, escaping);
    }
    if !matches!(version, LocalVersion::ModernWitness(_)) && expression.len() <= 4096 {
        match value_expression_compiler::parse_xslt10_same_name_attribute_descendants(expression) {
            Ok(Some(predicate)) => {
                return compile_value_of_with_validated_options(
                    document,
                    element,
                    escaping,
                    &mut |_, _, _, _| Ok(predicate.lower()),
                );
            }
            Err(detail) => {
                let location = document.location(element);
                if matches!(version, LocalVersion::LegacyForward) {
                    return Ok(Instruction::Xslt10DeferredFailure {
                        code: "XPST0003",
                        detail: detail.to_owned(),
                        location: location.clone(),
                    });
                }
                return Err(invalid("XPST0003", detail, location));
            }
            Ok(None) => {}
        }
    }
    if let Some(argument) = expression
        .strip_prefix("count(")
        .and_then(|value| value.strip_suffix(')'))
        && selected_keys::lookup(document, element, argument, version, bindings)?.is_some()
    {
        return lower_selected_value_of(document, element, version, escaping);
    }
    if (matches!(version, LocalVersion::LegacyNormal)
        && value_admission::custom_decimal_picture(document, expression))
        || selected_keys::literal_value(document, element, expression, version)
        || selected_bound_child_value(document, element, expression, version, bindings)?
    {
        return lower_selected_value_of(document, element, version, escaping);
    }
    if matches!(version, LocalVersion::LegacyNormal)
        && let Some(name) = value_admission::literal_wrapped_variable(expression)
    {
        selected_concat_binding(name, bindings, document.location(element))?;
        return lower_selected_value_of(document, element, version, escaping);
    }
    let concat = value_admission::translate_mapping_concat(expression).unwrap_or(expression);
    if selected_variable_concat(concat, version, bindings, document.location(element))?
        || selected_literal_variable_concat(
            expression,
            version,
            bindings,
            document.location(element),
        )?
    {
        return lower_selected_value_of(document, element, version, escaping);
    }
    if let Some(mut literal) = selected_constant_value(document, element, expression, version) {
        // Preserve the canonical value once; shared construction calls its lowerer once.
        // This value-of admission does not extend to variable initializers.
        return compile_value_of_with_validated_options(
            document,
            element,
            escaping,
            &mut |_, _, _, _| Ok(ValueExpression::LiteralString(std::mem::take(&mut literal))),
        );
    }
    if admitted_compound_value(expression, version, bindings) {
        return lower_selected_value_of(document, element, version, escaping);
    }
    if let Some(instruction) =
        selected_bound_variable_value(document, element, expression, bindings, version, escaping)?
    {
        return Ok(instruction);
    }
    let numeric_variable = selected_numeric_variable(expression, version);
    if !admitted_value(expression, version) && numeric_variable.is_none() {
        return classify_remaining_value_of(
            document, element, expression, version, bindings, escaping,
        );
    }
    if let Some(name) = expression.strip_prefix('$').or(numeric_variable) {
        validate_value_binding(document, element, name, bindings)?;
    }
    lower_selected_value_of(document, element, version, escaping)
}

fn classify_remaining_value_of(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
    bindings: &[String],
    escaping: bool,
) -> Result<Instruction, CompileFailure> {
    if matches!(version, LocalVersion::ModernWitness(DeclaredVersion::Four)) {
        return Err(refusal(document, element));
    }
    if let Some(test) = boolean_call_timing::value_with_leaf(
        expression,
        version,
        document.location(element),
        bindings,
        &|expression| selected_introspection::boolean_leaf(document, element, expression, version),
    )? {
        return Ok(boolean_call_timing::text_result(
            test,
            document.location(element),
            escaping,
        ));
    }
    if direct_literal_property_arity_error(expression) {
        let detail = "system-property requires exactly one argument";
        if matches!(version, LocalVersion::LegacyForward) {
            return Ok(Instruction::Xslt10DeferredFailure {
                code: "XPST0017",
                detail: detail.to_owned(),
                location: document.location(element).clone(),
            });
        }
        return Err(invalid("XPST0017", detail, document.location(element)));
    }
    // Only unqualified simple path syntax enters this classification. Do
    // not interpret a general expression rejected by a path parser as an
    // invalid XPath expression, nor catch arbitrary compiler failures.
    let path = expression.trim();
    let path_only = path.is_empty()
        || path.bytes().all(|b| b == b'.')
        || path
            .as_bytes()
            .first()
            .is_some_and(|b| b.is_ascii_alphabetic() || matches!(b, b'_' | b'/'))
            && path
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'/'));
    if path_only
        && let Err(crate::xpath::path_experiment::PathFailure::Invalid {
            standard_code: "XPST0003",
            detail,
            location,
        }) = crate::xpath::path_experiment::parse_location_path(
            path,
            document.location(element).clone(),
        )
    {
        if matches!(version, LocalVersion::LegacyForward) {
            return Ok(Instruction::Xslt10DeferredFailure {
                code: "XPST0003",
                detail,
                location,
            });
        }
        return Err(invalid("XPST0003", detail, &location));
    }
    Err(refusal(document, element))
}

fn validate_value_binding(
    document: &Document,
    element: NodeId,
    name: &str,
    bindings: &[String],
) -> Result<(), CompileFailure> {
    if bindings.iter().any(|binding| binding == name) {
        return Ok(());
    }
    // Some selected consumers still supply locals only. A declared global in
    // those routes is unintegrated, not an invalid stylesheet name.
    let root = compiler::document_element(document)?;
    if meaningful_children(document, root)
        .into_iter()
        .any(|child| {
            (is_xslt_element(document, child, "param")
                || is_xslt_element(document, child, "variable"))
                && optional_attribute(document, child, None, "name") == Some(name)
        })
    {
        return Err(refusal(document, element));
    }
    Err(invalid(
        "XPST0008",
        format!("unbound variable: ${name}"),
        document.location(element),
    ))
}

fn selected_constant_value(
    document: &Document,
    element: NodeId,
    expression: &str,
    version: LocalVersion,
) -> Option<String> {
    selected_introspection::version_number(document, element, expression, version)
        .map(|number| number.to_string())
        .or_else(|| {
            selected_introspection::availability(document, element, expression, version)
                .map(|available| available.to_string())
        })
        .or_else(|| {
            (!matches!(version, LocalVersion::ModernWitness(_)) && expression.len() <= 4096)
                .then(|| {
                    crate::xpath::constant_numeric_experiment::fold_finite_xpath_literal(expression)
                })
                .flatten()
        })
}

fn lower_selected_value_of(
    document: &Document,
    element: NodeId,
    version: LocalVersion,
    escaping: bool,
) -> Result<Instruction, CompileFailure> {
    let mode = match version {
        LocalVersion::LegacyNormal
        | LocalVersion::LegacyForward
        | LocalVersion::ModernWitness(DeclaredVersion::One) => {
            value_expression_compiler::ValueCompatibilityMode::Xslt10
        }
        LocalVersion::ModernWitness(_) => value_expression_compiler::ValueCompatibilityMode::Modern,
    };
    compile_value_of_with_validated_options(
        document,
        element,
        escaping,
        &mut |document, element, expression, location| {
            // LocalVersion carries selected edition as well as declared-version
            // interpretation. A modern 1.0 declaration is not a legacy processor.
            value_expression_compiler::compile_value_expression_with_processor(
                document,
                element,
                expression,
                location,
                mode,
                if matches!(version, LocalVersion::ModernWitness(_)) {
                    crate::xslt::golden_semantics_experiment::ProcessorPolicyStamp::DeclarationDrivenBaseline
                } else {
                    crate::xslt::golden_semantics_experiment::ProcessorPolicyStamp::Xslt10Reference
                },
            )
        },
    )
}

fn rooted_element_children(select: &str, version: LocalVersion) -> bool {
    matches!(
        version,
        LocalVersion::LegacyNormal | LocalVersion::LegacyForward
    ) && select.len() <= 4096
        && select.is_ascii()
        && select
            .strip_prefix('/')
            .and_then(|path| path.strip_suffix("/node()"))
            .is_some_and(is_ascii_ncname)
}

fn rooted_named_child_path(select: &str) -> bool {
    let Some(path) = select.strip_prefix('/') else {
        return false;
    };
    select.len() <= 4096
        && (1..=8).contains(&path.split('/').count())
        && path.split('/').all(is_ascii_ncname)
}

fn indexed_sibling_value(path: &str, version: LocalVersion) -> bool {
    matches!(version, LocalVersion::LegacyNormal)
        && path.len() <= 4096
        && path
            .strip_prefix("preceding-sibling::")
            .or_else(|| path.strip_prefix("following-sibling::"))
            .is_some_and(positive_wildcard_position)
}

fn admitted_value(path: &str, version: LocalVersion) -> bool {
    xpath_string_literal(path).is_some()
        || (matches!(version, LocalVersion::LegacyNormal)
            && (path == value_expression_compiler::ROOTED_CURRENT_NAME_COUNT
                || path
                    .strip_prefix(".+")
                    .is_some_and(selected_positive_integer_literal)
                || value_admission::namespace_name_by_uri(path)
                || value_admission::direct_node_string(path)
                || value_admission::long_literal_concat(path)))
        || indexed_sibling_value(path, version)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::numeric_or_boolean_value(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && (value_admission::qualified_child_step(path)
                || value_admission::source_node_scalar(path))
        || !matches!(version, LocalVersion::ModernWitness(_))
            && (value_admission::source_count(path) || matches!(path, "*" | "//*"))
        || !matches!(version, LocalVersion::ModernWitness(_))
            && path == "ancestor-or-self::*[@xml:lang]/@xml:lang"
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::attribute_read(path)
        || !matches!(version, LocalVersion::ModernWitness(_)) && value_admission::language(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::child_selection_value(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::current_context_value(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::focus_equality(path)
        || !matches!(version, LocalVersion::ModernWitness(_)) && literal_boolean_value(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::comparison_value(path)
        || !matches!(version, LocalVersion::ModernWitness(_)) && literal_boolean_pair_value(path)
        || !matches!(version, LocalVersion::ModernWitness(_)) && literal_number_value(path)
        || !matches!(version, LocalVersion::ModernWitness(_)) && literal_string_boolean_value(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::literal_boolean_string_value(path)
        || !matches!(version, LocalVersion::ModernWitness(_)) && literal_delimiter_value(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::concatenation(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::string_length(path)
        || !matches!(version, LocalVersion::ModernWitness(_)) && value_admission::translate(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::normalize_space(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::source_literal_string_function(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::substring(path, matches!(version, LocalVersion::LegacyNormal))
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::context_string(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && (value_admission::literal_default_format(path)
                || value_admission::literal_formatted_number_conversion(path))
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::source_string(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && path
                .strip_prefix("./")
                .or_else(|| path.strip_prefix('/'))
                .unwrap_or(path)
                .rsplit_once("/@")
                .is_some_and(|(parent, attribute)| {
                    parent.split('/').all(is_ascii_ncname) && is_ascii_ncname(attribute)
                })
        || !matches!(version, LocalVersion::ModernWitness(_))
            && path.strip_prefix("./").is_some_and(|relative| {
                relative
                    .split('/')
                    .all(|step| step == "text()" || is_ascii_ncname(step))
            })
        || !matches!(version, LocalVersion::ModernWitness(_))
            && (value_admission::context_leaf(path)
                || value_admission::first_preceding_attribute(path))
        || !matches!(version, LocalVersion::ModernWitness(_))
            && value_admission::nan_number_equality(path)
        || !matches!(version, LocalVersion::ModernWitness(_))
            && path
                .strip_prefix("./@")
                .or_else(|| path.strip_prefix('@'))
                .is_some_and(is_ascii_ncname)
        || path.strip_prefix('$').is_some_and(is_ascii_ncname)
        || path
            .strip_prefix("(//")
            .and_then(|tail| tail.split_once(")["))
            .and_then(|(name, rest)| {
                rest.split_once("]/")
                    .map(|(position, suffix)| (name, position, suffix))
            })
            .is_some_and(|(name, position, suffix)| {
                is_ascii_ncname(name)
                    && is_ascii_ncname(suffix.trim())
                    && crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(
                        position,
                    )
                    .is_some()
            })
        || path
            .split('/')
            .all(|step| step == "text()" || is_ascii_ncname(step))
}

fn bound_variable_difference(expression: &str, bindings: &[String]) -> bool {
    use crate::xpath::binary_numeric_experiment::{BinaryNumericOperator, split_paths};
    if !expression.starts_with('$') {
        return false;
    }
    let Some((left, BinaryNumericOperator::Subtract, right)) = split_paths(expression) else {
        return false;
    };
    // Require separate tokens even when a hyphen could be part of a name.
    let tokens = expression
        .split([' ', '\t', '\r', '\n'])
        .filter(|s| !s.is_empty());
    let bound = |operand: &str| {
        operand.strip_prefix('$').is_some_and(|name| {
            is_ascii_ncname(name) && bindings.iter().any(|binding| binding == name)
        })
    };
    tokens.eq([left, "-", right]) && bound(left) && bound(right)
}

fn selected_numeric_variable(expression: &str, version: LocalVersion) -> Option<&str> {
    if matches!(version, LocalVersion::ModernWitness(_)) {
        return None;
    }
    if let Some(variable) =
        value_expression_compiler::parse_xslt10_variable_conversion(expression, "number")
    {
        return Some(variable);
    }
    let (left, operator, right) = crate::xpath::binary_numeric_experiment::split_paths(expression)?;
    if operator != crate::xpath::binary_numeric_experiment::BinaryNumericOperator::Add
        || !template_arguments::selected_integer_argument(left.trim())
    {
        return None;
    }
    right
        .trim()
        .strip_prefix('$')
        .filter(|name| is_ascii_ncname(name))
}

// One complete call whose arguments have no evaluation effects. Boolean
// composition uses the same eligibility but puts failure at the call leaf.
fn direct_literal_property_arity_error(expression: &str) -> bool {
    if !super::xslt10_static_introspection_compiler::system_property_arity_error(expression) {
        return false;
    }
    let Some(arguments) = expression
        .trim()
        .strip_prefix("system-property(")
        .and_then(|tail| tail.strip_suffix(')'))
    else {
        return false;
    };
    arguments.trim().is_empty()
        || crate::xpath::static_string_experiment::split_arguments(arguments, 64).is_some_and(
            |arguments| {
                arguments
                    .iter()
                    .all(|argument| xpath_string_literal(argument.trim()).is_some())
            },
        )
}

#[cfg(test)]
#[path = "matched_integration_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "top_level_integration_tests.rs"]
mod top_level_tests;

#[cfg(test)]
#[path = "message_integration_tests.rs"]
mod message_tests;

#[cfg(test)]
#[path = "dispatch_integration_tests.rs"]
mod dispatch_tests;

#[cfg(test)]
#[path = "named_integration_tests.rs"]
mod named_tests;
