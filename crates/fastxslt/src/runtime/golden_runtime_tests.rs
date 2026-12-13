//! General runtime contract tests retained separately from execution semantics.

#[path = "golden_runtime_tests/local_variables/atomic_bindings.rs"]
mod local_variable_atomic_bindings;
#[path = "golden_runtime_tests/local_variables/lexical_scope.rs"]
mod local_variable_lexical_scope;
#[path = "golden_runtime_tests/local_variables/temporary_trees.rs"]
mod local_variable_temporary_trees;

#[path = "golden_runtime_tests/result_construction/attribute_attachment.rs"]
mod attribute_attachment;
#[path = "golden_runtime_tests/result_construction/attribute_strings.rs"]
mod attribute_strings;
#[path = "golden_runtime_tests/result_construction/attribute_value_templates.rs"]
mod attribute_value_templates;
#[path = "golden_runtime_tests/result_construction/comments_and_processing_instructions.rs"]
mod comments_and_processing_instructions;
#[path = "golden_runtime_tests/result_construction/element_names.rs"]
mod element_names;
#[path = "golden_runtime_tests/result_construction/shallow_copy.rs"]
mod shallow_copy;
#[path = "golden_runtime_tests/result_construction/value_of.rs"]
mod value_of;

#[path = "golden_runtime_tests/copy_of/source_nodes.rs"]
mod copy_of_source_nodes;
#[path = "golden_runtime_tests/copy_of/values.rs"]
mod copy_of_values;

#[path = "golden_runtime_tests/secondary_documents/base_uri.rs"]
mod document_base_uri;
#[path = "golden_runtime_tests/secondary_documents/copy.rs"]
mod document_copy;
#[path = "golden_runtime_tests/secondary_documents/dispatch.rs"]
mod document_dispatch;
#[path = "golden_runtime_tests/secondary_documents/iteration.rs"]
mod document_iteration;
#[path = "golden_runtime_tests/secondary_documents/values.rs"]
mod document_values;

#[path = "golden_runtime_tests/module_composition/declaration_precedence.rs"]
mod declaration_precedence;
#[path = "golden_runtime_tests/module_composition/graph_composition.rs"]
mod graph_composition;
#[path = "golden_runtime_tests/module_composition/namespace_aliases.rs"]
mod namespace_aliases;
#[path = "golden_runtime_tests/module_composition/output_declarations.rs"]
mod output_declarations;

#[path = "golden_runtime_tests/matched_templates/apply_imports.rs"]
mod matched_template_apply_imports;
#[path = "golden_runtime_tests/matched_templates/arguments.rs"]
mod matched_template_arguments;
#[path = "golden_runtime_tests/matched_templates/attribute_patterns.rs"]
mod matched_template_attribute_patterns;
#[path = "golden_runtime_tests/matched_templates/built_in.rs"]
mod matched_template_built_in;
#[path = "golden_runtime_tests/matched_templates/parameters.rs"]
mod matched_template_parameters;
#[path = "golden_runtime_tests/matched_templates/positional_patterns.rs"]
mod matched_template_positional_patterns;
#[path = "golden_runtime_tests/matched_templates/priority.rs"]
mod matched_template_priority;
#[path = "golden_runtime_tests/matched_templates/string_value_patterns.rs"]
mod matched_template_string_value_patterns;
#[path = "golden_runtime_tests/matched_templates/temporary_trees.rs"]
mod matched_template_temporary_trees;

#[path = "golden_runtime_tests/named_templates/arguments.rs"]
mod named_template_arguments;
#[path = "golden_runtime_tests/named_templates/binding.rs"]
mod named_template_binding;

#[path = "golden_runtime_tests/invocation/controls.rs"]
mod invocation_controls;
#[path = "golden_runtime_tests/invocation/initial_entries.rs"]
mod invocation_initial_entries;
#[path = "golden_runtime_tests/invocation/transform_sets.rs"]
mod invocation_transform_sets;
#[path = "golden_runtime_tests/invocation/messages.rs"]
mod messages;
#[path = "golden_runtime_tests/invocation/range_limits.rs"]
mod range_limits;
#[path = "golden_runtime_tests/invocation/source_whitespace.rs"]
mod source_whitespace;

#[path = "golden_runtime_tests/decimal_formats/declarations.rs"]
mod decimal_declarations;
#[path = "golden_runtime_tests/decimal_formats/format_number.rs"]
mod decimal_format_number;

#[path = "golden_runtime_tests/attribute_sets/application.rs"]
mod attribute_set_application;
#[path = "golden_runtime_tests/attribute_sets/composition.rs"]
mod attribute_set_composition;

#[path = "golden_runtime_tests/global_variables/constructor_scope.rs"]
mod global_constructor_scope;
#[path = "golden_runtime_tests/global_variables/constructor_whitespace.rs"]
mod global_constructor_whitespace;
#[path = "golden_runtime_tests/global_variables/forward_dependencies.rs"]
mod global_forward_dependencies;
#[path = "golden_runtime_tests/global_variables/mixed_content.rs"]
mod global_mixed_content;
#[path = "golden_runtime_tests/global_variables/source_trees.rs"]
mod global_source_trees;

#[path = "golden_runtime_tests/keys/definitions.rs"]
mod key_definitions;
#[path = "golden_runtime_tests/keys/grouping.rs"]
mod key_grouping;
#[path = "golden_runtime_tests/keys/selection.rs"]
mod key_selection;

#[path = "golden_runtime_tests/serialization/disable_output_escaping.rs"]
mod disable_output_escaping;
#[path = "golden_runtime_tests/serialization/html.rs"]
mod html_serialization;
#[path = "golden_runtime_tests/serialization/namespace_bindings.rs"]
mod namespace_bindings;
#[path = "golden_runtime_tests/serialization/encoding.rs"]
mod output_encoding;
#[path = "golden_runtime_tests/serialization/text_output.rs"]
mod text_output;
#[path = "golden_runtime_tests/serialization/xhtml.rs"]
mod xhtml_serialization;
#[path = "golden_runtime_tests/serialization/indentation.rs"]
mod xml_indentation;

#[path = "golden_runtime_tests/numbering/formatting.rs"]
mod number_formatting;
#[path = "golden_runtime_tests/numbering/patterns.rs"]
mod number_patterns;

#[path = "golden_runtime_tests/xpath_paths/sequence_positions.rs"]
mod sequence_positions;
#[path = "golden_runtime_tests/xpath_paths/sequential_predicates.rs"]
mod sequential_predicates;

#[path = "golden_runtime_tests/xpath_paths/variable_path_roots.rs"]
mod variable_path_roots;

#[path = "golden_runtime_tests/xpath_paths/current_name_predicates.rs"]
mod current_name_predicates;

#[path = "golden_runtime_tests/xpath_paths/current_value_predicates.rs"]
mod current_value_predicates;
#[path = "golden_runtime_tests/xpath_paths/expanded_names.rs"]
mod expanded_names;
#[path = "golden_runtime_tests/xpath_paths/generate_id.rs"]
mod generate_id;
#[path = "golden_runtime_tests/xpath_paths/id_lookup.rs"]
mod id_lookup;
#[path = "golden_runtime_tests/xpath_paths/lexical_names.rs"]
mod lexical_names;
#[path = "golden_runtime_tests/xpath_paths/qualified_source_paths.rs"]
mod qualified_source_paths;
#[path = "golden_runtime_tests/xpath_paths/string_conversion.rs"]
mod string_conversion;

#[path = "golden_runtime_tests/xpath_paths/variable_positions.rs"]
mod variable_positions;

#[path = "golden_runtime_tests/path_unions.rs"]
mod path_unions;

#[path = "golden_runtime_tests/xpath_comparisons/atomic_literals.rs"]
mod atomic_literals;
#[path = "golden_runtime_tests/xpath_comparisons/node_set_equality.rs"]
mod node_set_equality;
#[path = "golden_runtime_tests/xpath_comparisons/node_set_scalar.rs"]
mod node_set_scalar;
#[path = "golden_runtime_tests/xpath_comparisons/sequence_focus.rs"]
mod sequence_focus;

#[path = "golden_runtime_tests/xpath_numbers/non_finite_division.rs"]
mod non_finite_division;
#[path = "golden_runtime_tests/xpath_numbers/number_conversion.rs"]
mod number_conversion;
#[path = "golden_runtime_tests/xpath_numbers/sum.rs"]
mod sum;

#[path = "golden_runtime_tests/xpath_strings/argument_conversions.rs"]
mod argument_conversions;
#[path = "golden_runtime_tests/xpath_strings/concat.rs"]
mod concat;
#[path = "golden_runtime_tests/xpath_strings/normalize_space.rs"]
mod normalize_space;
#[path = "golden_runtime_tests/xpath_strings/string_length.rs"]
mod string_length;
#[path = "golden_runtime_tests/xpath_strings/substrings.rs"]
mod substrings;
#[path = "golden_runtime_tests/xpath_strings/translate.rs"]
mod translate;
#[path = "golden_runtime_tests/xpath_strings/variable_conversions.rs"]
mod variable_conversions;

#[path = "golden_runtime_tests/composed_contains.rs"]
mod composed_contains;

#[path = "golden_runtime_tests/deferred_boolean.rs"]
mod deferred_boolean;

#[path = "golden_runtime_tests/numeric_composition.rs"]
mod numeric_composition;

#[path = "golden_runtime_tests/sorting/concat_sort.rs"]
mod concat_sort;
#[path = "golden_runtime_tests/sorting/keys.rs"]
mod sort_keys;
#[path = "golden_runtime_tests/sorting/ordering.rs"]
mod sort_ordering;

#[path = "golden_runtime_tests/current_document_lookup.rs"]
mod current_document_lookup;
#[path = "golden_runtime_tests/document_variable_dispatch.rs"]
mod document_variable_dispatch;

#[path = "golden_runtime_tests/id_name_composition.rs"]
mod id_name_composition;

#[path = "golden_runtime_tests/identity_union_position.rs"]
mod identity_union_position;

#[path = "golden_runtime_tests/computed_element_namespaces.rs"]
mod computed_element_namespaces;

#[path = "golden_runtime_tests/template_rule_context.rs"]
mod template_rule_context;

use std::collections::{BTreeMap, HashSet};

use crate::execution_control_experiment::{
    CancellationToken, InvocationControl, WorkDomain, WorkLimits,
};
use crate::resources::{ResourceLimits, ResourceSetBuilder};
use crate::xdm::atomic_value_experiment::AtomicValue;
use crate::xdm::owned_tree_experiment::Document;
use crate::xml::quick_xml_experiment::{ExpandedName, ParseLimits, parse_document};

use super::{
    ExecutionPolicy, FailureCategory, InvocationEntry, InvocationParameter, MultipleMatchPolicy,
    ResultAttribute, ResultNode, SemanticResult, StylesheetCompileLimits, TransformRequest,
    TransformSetBuilder, WhitespaceRepresentation, XML_LIMITS, compile_resource,
    compile_resource_with_denied_and_limits, execute_program,
    execute_program_with_parameters_using, execute_transform_set, materialize_integer_range,
    serialize_xml, serialize_xml_bytes,
};

const SOURCE_ID: &str = "urn:fastxslt:golden:hello:source";
const STYLESHEET_ID: &str = "urn:fastxslt:golden:hello:stylesheet";

fn snapshot() -> crate::resources::ResourceSnapshot {
    let mut builder = ResourceSetBuilder::new(ResourceLimits::new(8, 4_096, 8_192));
    builder
        .admit(
            SOURCE_ID,
            include_bytes!("../../../../corpus/golden/hello/input.xml").to_vec(),
        )
        .expect("admit source");
    builder
        .admit(
            STYLESHEET_ID,
            include_bytes!("../../../../corpus/golden/hello/stylesheet.xsl").to_vec(),
        )
        .expect("admit stylesheet");
    builder.seal()
}

fn request(request_id: &str, result_id: &str, source_id: &str) -> TransformRequest {
    TransformRequest {
        identity: request_id.to_owned(),
        result_identity: result_id.to_owned(),
        entry: InvocationEntry::PrincipalSource {
            resource: source_id.to_owned(),
        },
        parameters: BTreeMap::new(),
        cancellation: CancellationToken::new(),
        cancellation_fault: None,
    }
}

fn policy(serialized_byte_limit: usize) -> ExecutionPolicy {
    ExecutionPolicy {
        denied_sources: HashSet::new(),
        serialized_byte_limit,
        work_limits: WorkLimits::unbounded(),
    }
}

#[test]
fn source_dependent_global_count_uses_the_principal_document_focus() {
    let source = parse_document(
        "memory:global-count.xml",
        b"<docs><item/><item/></docs>",
        ParseLimits {
            max_events: 16,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:global-count.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:param name="children" select="count(*)"/>
          <xsl:template match="/"><out><xsl:value-of select="$children"/></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("global count should compile");

    let result = execute_program(
        &program,
        &source,
        "global-count-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("global count should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "global-count-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>1</out>");
}

#[test]
fn document_child_wildcard_pattern_matches_the_document_element() {
    let source = parse_document(
        "memory:document-child-wildcard.xml",
        b"<root>built-in fallback</root>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:document-child-wildcard.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:template match="/"><xsl:apply-templates select="/*"/></xsl:template>
          <xsl:template match="/*"><selected/></xsl:template>
          <xsl:template match="node()"/>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("document-child wildcard pattern should compile");

    let result = execute_program(
        &program,
        &source,
        "document-child-wildcard-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("document-child wildcard pattern should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "document-child-wildcard-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<selected></selected>");
}

#[test]
fn xslt10_binary_numeric_tree_composes_paths_and_a_global_variable() {
    let source = parse_document(
        "memory:variable-arithmetic.xml",
        b"<doc><n2>2</n2><n5>5</n5></doc>",
        ParseLimits {
            max_events: 16,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:variable-arithmetic.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:variable name="offset" select="10"/>
          <xsl:template match="doc"><out><xsl:value-of select="n2+3+$offset+7+n5"/></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("variable-bearing arithmetic should compile");

    let result = execute_program(
        &program,
        &source,
        "variable-arithmetic-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("variable-bearing arithmetic should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "variable-arithmetic-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>27</out>");
}

#[test]
fn xslt10_binary_numeric_tree_uses_sequence_position_and_size() {
    const SOURCE: &str = "urn:fastxslt:focus-arithmetic:source";
    const STYLESHEET: &str = "urn:fastxslt:focus-arithmetic:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output omit-xml-declaration="yes"/>
      <xsl:variable name="offset" select="10"/>
      <xsl:template match="/"><out><xsl:apply-templates select="doc/book"/></out></xsl:template>
      <xsl:template match="book"><n><xsl:value-of select="$offset+position()+last()"/></n></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><book/><book/><book/></doc>".to_vec())
        .expect("admit focus-arithmetic source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit focus-arithmetic stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile focus arithmetic");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("focus-arithmetic", "result", SOURCE))
        .expect("admit focus-arithmetic request");

    let results = execute_transform_set(builder.seal()).expect("execute focus arithmetic");

    assert_eq!(
        results.by_request["focus-arithmetic"].serialized,
        "<out><n>14</n><n>15</n><n>16</n></out>"
    );
}

#[test]
fn xslt10_binary_numeric_tree_composes_round_and_modulo() {
    const SOURCE: &str = "urn:fastxslt:round-modulo:source";
    const STYLESHEET: &str = "urn:fastxslt:round-modulo:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="anum" select="10"/><xsl:template match="doc"><out><xsl:value-of select="48 mod 17 - 2 mod 9 + 13 mod 5"/>|<xsl:value-of select="56 mod round(n5*2+1.444) - n6 mod 4 + 7 mod n4"/>|<xsl:value-of select="(77 mod $anum + n5 mod 8) mod $anum"/>|<xsl:value-of select="round(-2.5)"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><n4>4</n4><n5>5</n5><n6>6</n6></doc>".to_vec(),
        )
        .expect("admit round/modulo source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit round/modulo stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile round/modulo arithmetic");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("round-modulo", "result", SOURCE))
        .expect("admit round/modulo request");

    let results = execute_transform_set(builder.seal()).expect("execute round/modulo arithmetic");

    assert_eq!(
        results.by_request["round-modulo"].serialized,
        "<out>15|2|2|-2</out>"
    );
}

#[test]
fn xslt10_binary_numeric_tree_composes_count_operands() {
    const SOURCE: &str = "urn:fastxslt:count-arithmetic:source";
    const STYLESHEET: &str = "urn:fastxslt:count-arithmetic:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="count(/doc/*) - count(/doc/b)"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><a/><a/><b/></doc>".to_vec())
        .expect("admit count-arithmetic source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit count-arithmetic stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile count arithmetic");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("count-arithmetic", "result", SOURCE))
        .expect("admit count-arithmetic request");

    let results = execute_transform_set(builder.seal()).expect("execute count arithmetic");

    assert_eq!(results.by_request["count-arithmetic"].serialized, "2");
}

#[test]
fn xslt10_binary_numeric_uses_lexical_context_for_wildcards_and_operator_names() {
    const SOURCE: &str = "urn:fastxslt:xpath10-operator-context:source";
    const STYLESHEET: &str = "urn:fastxslt:xpath10-operator-context:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc><div>9</div></doc>".to_vec())
        .expect("admit XPath 1.0 operator-context source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="doc"><xsl:value-of select="25-*"/>|<xsl:value-of select="54 div*"/>|<xsl:value-of select="' 6 '*div"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit XPath 1.0 operator-context stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XPath 1.0 lexical-context arithmetic");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xpath10-operator-context", "result", SOURCE))
        .expect("admit XPath 1.0 operator-context request");

    let results = execute_transform_set(builder.seal())
        .expect("execute XPath 1.0 lexical-context arithmetic");
    assert_eq!(
        results.by_request["xpath10-operator-context"].serialized,
        "16|6|54"
    );
}

#[test]
fn xslt10_untyped_global_boolean_retains_atomic_value() {
    let source = parse_document(
        "memory:global-boolean.xml",
        b"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:global-boolean.xsl",
        br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:variable name="number" select="1"/><xsl:variable name="string" select="'1000'"/><xsl:variable name="enabled" select="true()"/><xsl:variable name="disabled" select="false()"/><xsl:template match="/"><xsl:value-of select="$enabled"/>|<xsl:value-of select="$disabled"/>|<xsl:value-of select="number($number) + number($string) + number($enabled)"/></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("untyped global boolean constants should compile");

    let result = execute_program(
        &program,
        &source,
        "global-boolean-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("global boolean constants should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "global-boolean-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "true|false|1002");
}

#[test]
fn standalone_exact_numeric_literal_uses_the_checked_numeric_value_path() {
    let source = parse_document(
        "memory:standalone-numeric.xml",
        b"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:standalone-numeric.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:template match="doc"><out><xsl:value-of select="9876543210"/></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 24,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("standalone exact numeric literal should compile");

    let result = execute_program(
        &program,
        &source,
        "standalone-numeric-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("standalone exact numeric literal should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "standalone-numeric-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>9876543210</out>");
}

#[test]
fn xslt10_value_path_navigates_from_a_source_node_parameter() {
    let source = parse_document(
        "memory:variable-path.xml",
        br#"<page><hotel><location country="US"/></hotel><hotel><location country="CA"/></hotel></page>"#,
        ParseLimits {
            max_events: 24,
            max_depth: 6,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:variable-path.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:template match="page"><xsl:call-template name="emit"><xsl:with-param name="hotels" select="hotel"/></xsl:call-template></xsl:template>
          <xsl:template name="emit"><xsl:param name="hotels"/><out><xsl:value-of select="$hotels/location/@country"/></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 48,
            max_depth: 10,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("source-variable path should compile");

    let result = execute_program(
        &program,
        &source,
        "variable-path-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("source-variable path should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "variable-path-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>US</out>");
}

#[test]
fn xslt10_current_predicate_retains_the_outer_source_focus() {
    const SOURCE: &str = "urn:fastxslt:current-predicate:source";
    const STYLESHEET: &str = "urn:fastxslt:current-predicate:stylesheet";
    let stylesheet =
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="xml" omit-xml-declaration="yes"/>
      <xsl:template match="doc"><out><xsl:apply-templates select="mark"/></out></xsl:template>
      <xsl:template match="mark"><count><xsl:value-of select="count(current())"/></count><named><xsl:value-of select="current()/@name"/></named><direct><xsl:value-of select="following-sibling::ch[current()]"/></direct><filtered><xsl:value-of select="(following-sibling::ch[current()])[1]"/></filtered><numeric><xsl:value-of select="following-sibling::*[count(current())]"/></numeric></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><mark name='outer'/><ch>first</ch><ch>second</ch></doc>".to_vec(),
        )
        .expect("admit current-predicate source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit current-predicate stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile current predicate");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("current-predicate", "result", SOURCE))
        .expect("admit current-predicate request");

    let results = execute_transform_set(builder.seal()).expect("execute current predicate");
    assert_eq!(
        results.by_request["current-predicate"].serialized,
        "<out><count>1</count><named>outer</named><direct>first</direct><filtered>first</filtered><numeric>first</numeric></out>"
    );
}

#[test]
fn xslt10_namespace_axis_count_is_empty_for_attribute_focus() {
    const SOURCE: &str = "urn:fastxslt:attribute-namespace-axis:source";
    const STYLESHEET: &str = "urn:fastxslt:attribute-namespace-axis:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc xmlns:p="urn:example" plain="a" p:qualified="b"/>"#.to_vec(),
        )
        .expect("admit attribute namespace-axis source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc"/></out></xsl:template><xsl:template match="doc"><element namespaces="{count(namespace::*)}"><xsl:apply-templates select="@*"/></element></xsl:template><xsl:template match="doc/@*"><item name="{name(.)}" namespaces="{count(namespace::*)}"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit attribute namespace-axis stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile attribute namespace-axis count");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("attribute-namespace-axis", "result", SOURCE))
        .expect("admit attribute namespace-axis request");

    let results =
        execute_transform_set(builder.seal()).expect("execute attribute namespace-axis count");
    assert_eq!(
        results.by_request["attribute-namespace-axis"].serialized,
        r#"<out><element namespaces="2"><item name="plain" namespaces="0"></item><item name="p:qualified" namespaces="0"></item></element></out>"#
    );
}

#[test]
fn xslt10_prior_descendant_name_test_uses_the_outer_focus_and_position_variable() {
    const SOURCE: &str = "urn:fastxslt:prior-descendant-name:source";
    const STYLESHEET: &str = "urn:fastxslt:prior-descendant-name:stylesheet";
    let stylesheet =
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="text"/>
      <xsl:template match="/"><xsl:for-each select="/descendant::*"><xsl:variable name="pos" select="position()"/><xsl:if test="not(/descendant::*[position() &lt; $pos and name() = name(current())])"><xsl:value-of select="name()"/>;</xsl:if></xsl:for-each></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><a/><b><a/></b><c/><b/></doc>".to_vec())
        .expect("admit prior-descendant source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit prior-descendant stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile prior-descendant test");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("prior-descendant-name", "result", SOURCE))
        .expect("admit prior-descendant request");

    let results = execute_transform_set(builder.seal()).expect("execute prior-descendant test");
    assert_eq!(
        results.by_request["prior-descendant-name"].serialized,
        "doc;a;b;c;"
    );

    let modern = stylesheet
        .windows(b"version=\"1.0\"".len())
        .position(|window| window == b"version=\"1.0\"")
        .map(|offset| {
            let mut modern = stylesheet.to_vec();
            modern[offset + 9] = b'3';
            modern
        })
        .expect("stylesheet has version declaration");
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit modern regression source");
    resources
        .admit(STYLESHEET, modern)
        .expect("admit modern regression stylesheet");
    let snapshot = resources.seal();
    let failure = compile_resource(&snapshot, STYLESHEET)
        .expect_err("XSLT 1.0 predicate must not widen modern XPath");
    assert_eq!(failure.code, "FXXP1001");
}

#[test]
fn xslt10_prior_descendant_name_test_accepts_an_invocation_variable() {
    const SOURCE: &str = "urn:fastxslt:prior-descendant-variable-name:source";
    const STYLESHEET: &str = "urn:fastxslt:prior-descendant-variable-name:stylesheet";
    let stylesheet =
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="text"/>
      <xsl:template match="/"><xsl:for-each select="/descendant::*"><xsl:variable name="pos" select="position()"/><xsl:variable name="candidate-name" select="name()"/><xsl:if test="not(/descendant::*[position() &lt; $pos and name() = $candidate-name])"><xsl:value-of select="$candidate-name"/>;</xsl:if></xsl:for-each></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><a/><b><a/></b><c/><b/></doc>".to_vec())
        .expect("admit variable-name source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit variable-name stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile variable-name test");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("prior-variable-name", "result", SOURCE))
        .expect("admit variable-name request");

    let results = execute_transform_set(builder.seal()).expect("execute variable-name test");
    assert_eq!(
        results.by_request["prior-variable-name"].serialized,
        "doc;a;b;c;"
    );

    let modern = stylesheet
        .windows(b"version=\"1.0\"".len())
        .position(|window| window == b"version=\"1.0\"")
        .map(|offset| {
            let mut modern = stylesheet.to_vec();
            modern[offset + 9] = b'3';
            modern
        })
        .expect("stylesheet has version declaration");
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit modern regression source");
    resources
        .admit(STYLESHEET, modern)
        .expect("admit modern regression stylesheet");
    let snapshot = resources.seal();
    let failure = compile_resource(&snapshot, STYLESHEET)
        .expect_err("XSLT 1.0 variable-name predicate must not widen modern XPath");
    assert_eq!(failure.code, "FXXP1001");
}

#[test]
fn xslt10_variable_named_parent_children_retain_first_names_in_sequence() {
    const SOURCE: &str = "urn:fastxslt:variable-named-parent-children:source";
    const STYLESHEET: &str = "urn:fastxslt:variable-named-parent-children:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><a><x/><y/><x xmlns='urn:other'/></a><a><z/><y/></a><b><x/></b></doc>".to_vec(),
        )
        .expect("admit variable-parent source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:variable name="parent-name" select="'a'"/><xsl:for-each select="//*[name()=$parent-name]/*"><xsl:variable name="position" select="position()"/><xsl:if test="not(//*[name()=$parent-name]/*[position() &lt; $position and name()=name(current())])"><xsl:value-of select="name()"/>;</xsl:if></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit variable-parent stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile variable-parent test");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("variable-parent", "result", SOURCE))
        .expect("admit variable-parent request");

    let results = execute_transform_set(builder.seal()).expect("execute variable-parent test");
    assert_eq!(results.by_request["variable-parent"].serialized, "x;y;");

    let modern = br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="3.0"><xsl:template match="/"><xsl:variable name="parent-name" select="'a'"/><xsl:for-each select="//*[name()=$parent-name]/*"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit modern variable-parent source");
    resources
        .admit(STYLESHEET, modern.to_vec())
        .expect("admit modern variable-parent stylesheet");
    let snapshot = resources.seal();
    let failure = compile_resource(&snapshot, STYLESHEET)
        .expect_err("XSLT 1.0 variable-parent selection must not widen modern XPath");
    assert_eq!(failure.code, "FXXP1001");
}

#[test]
fn xslt_current_predicate_does_not_enter_the_general_xpath_path_parser() {
    let stylesheet = parse_document(
        "urn:fastxslt:modern-current-predicate:stylesheet",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="3.0"><xsl:template match="mark"><xsl:value-of select="following-sibling::ch[current()]"/></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 16,
            max_depth: 5,
        },
    )
    .expect("modern stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");

    let failure = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect_err("XSLT 1.0 compatibility must not widen the general XPath parser");

    assert_eq!(failure.code, "FXXP1001");

    let stylesheet = parse_document(
        "urn:fastxslt:modern-current-name-attribute:stylesheet",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="3.0"><xsl:template match="item"><xsl:value-of select="//*[name()=name(current()) and @cell='2']"/></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 16,
            max_depth: 5,
        },
    )
    .expect("modern stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let failure = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect_err("typed XSLT 1.0 current-name predicates must remain private");
    assert!(matches!(failure.code, "FXXP1001" | "FXXP1019"));
}

#[test]
fn static_xsl_element_executes_nested_sequence_constructors() {
    let source = parse_document(
        "memory:static-computed-element.xml",
        b"<docs><a>X</a><a>Y</a><a>Z</a></docs>",
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:static-computed-element.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:template match="docs">
            <out><xsl:element name="all"><xsl:for-each select="a"><xsl:value-of select="."/></xsl:for-each></xsl:element></out>
          </xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 64,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("static xsl:element should compile");

    let result = execute_program(
        &program,
        &source,
        "static-computed-element-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("static xsl:element should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "static-computed-element-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(
        serialized,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><out><all>XYZ</all></out>"
    );
}

#[test]
fn descendant_match_path_accepts_nonadjacent_ancestor() {
    let source = parse_document(
        "memory:descendant-match.xml",
        b"<a><b><c/></b><b><e><c/></e></b></a>",
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:descendant-match.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output method="xml" omit-xml-declaration="yes"/>
          <xsl:template match="/"><out><xsl:apply-templates/></out></xsl:template>
          <xsl:template match="a|b|e"><xsl:apply-templates/></xsl:template>
          <xsl:template match="a//c"><descendant/></xsl:template>
          <xsl:template match="a/*/c"><grandchild/></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 64,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("descendant match paths should compile");

    let result = execute_program(
        &program,
        &source,
        "descendant-match-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("descendant match path should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "descendant-match-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(
        serialized,
        "<out><grandchild></grandchild><descendant></descendant></out>"
    );
}

#[test]
fn leading_descendant_name_match_uses_document_membership() {
    let source = parse_document(
        "memory:leading-descendant-match.xml",
        b"<doc><foo att='one'><foo att='two'/></foo></doc>",
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:leading-descendant-match.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output method="xml" omit-xml-declaration="yes"/>
          <xsl:template match="/"><out><xsl:apply-templates/></out></xsl:template>
          <xsl:template match="doc"><xsl:apply-templates/></xsl:template>
          <xsl:template match="//foo"><hit><xsl:value-of select="@att"/></hit><xsl:apply-templates/></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 64,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("leading descendant match should compile");

    let result = execute_program(
        &program,
        &source,
        "leading-descendant-match-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("leading descendant match should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "leading-descendant-match-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out><hit>one</hit><hit>two</hit></out>");
}

#[test]
fn bounded_leading_descendant_paths_distinguish_child_and_descendant_steps() {
    let source = parse_document(
        "memory:leading-descendant-paths.xml",
        b"<doc><branch><item id='child'/><middle><item id='nested'/></middle></branch><item id='other'/></doc>",
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:leading-descendant-paths.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output method="xml" omit-xml-declaration="yes"/>
          <xsl:template match="/"><out><xsl:apply-templates select="//item" mode="child"/><xsl:apply-templates select="//item" mode="descendant"/></out></xsl:template>
          <xsl:template match="//branch/item" mode="child"><child><xsl:value-of select="@id"/></child></xsl:template>
          <xsl:template match="item" mode="child"/>
          <xsl:template match="//branch//item" mode="descendant"><descendant><xsl:value-of select="@id"/></descendant></xsl:template>
          <xsl:template match="item" mode="descendant"/>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 96,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("bounded leading descendant paths should compile");

    let result = execute_program(
        &program,
        &source,
        "leading-descendant-paths-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("bounded leading descendant paths should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "leading-descendant-paths-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(
        serialized,
        "<out><child>child</child><descendant>child</descendant><descendant>nested</descendant></out>"
    );
}

#[test]
fn leading_descendant_predicates_use_attribute_and_sibling_position() {
    let source = parse_document(
        "memory:leading-descendant-predicates.xml",
        b"<doc><group><item id='one'/><item id='two'/></group><group><item id='three'/><item/></group></doc>",
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:leading-descendant-predicates.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output method="xml" omit-xml-declaration="yes"/>
          <xsl:template match="/"><out><xsl:apply-templates select="//item" mode="attribute"/><xsl:apply-templates select="//item" mode="position"/></out></xsl:template>
          <xsl:template match="//item[@id='two']" mode="attribute"><attribute/></xsl:template>
          <xsl:template match="item" mode="attribute"/>
          <xsl:template match="//item[2]" mode="position"><position><xsl:value-of select="@id"/></position></xsl:template>
          <xsl:template match="item" mode="position"/>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 96,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("bounded leading descendant predicates should compile");

    let result = execute_program(
        &program,
        &source,
        "leading-descendant-predicates-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("bounded leading descendant predicates should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "leading-descendant-predicates-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(
        serialized,
        "<out><attribute></attribute><position>two</position><position></position></out>"
    );
}

#[test]
fn leading_descendant_static_true_predicate_preserves_selection() {
    let source = parse_document(
        "memory:leading-descendant-static-true.xml",
        b"<doc><foo/><branch><foo/></branch></doc>",
        ParseLimits {
            max_events: 16,
            max_depth: 8,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:leading-descendant-static-true.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output method="xml" omit-xml-declaration="yes"/>
          <xsl:template match="/"><out><xsl:apply-templates/></out></xsl:template>
          <xsl:template match="doc|branch"><xsl:apply-templates/></xsl:template>
          <xsl:template match="//foo[true()]"><hit/></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 64,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("static-true descendant pattern should compile");

    let result = execute_program(
        &program,
        &source,
        "leading-descendant-static-true-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("static-true descendant pattern should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "leading-descendant-static-true-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out><hit></hit><hit></hit></out>");
}

#[test]
fn exact_element_templates_dispatch_repeated_nodes_in_document_order() {
    const DISPATCH_SOURCE: &str = "urn:fastxslt:golden:template-dispatch:source";
    const DISPATCH_STYLESHEET: &str = "urn:fastxslt:golden:template-dispatch:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 4_096, 8_192));
    resources
        .admit(
            DISPATCH_SOURCE,
            include_bytes!("../../../../corpus/golden/template-dispatch/input.xml").to_vec(),
        )
        .expect("admit dispatch source");
    resources
        .admit(
            DISPATCH_STYLESHEET,
            include_bytes!("../../../../corpus/golden/template-dispatch/stylesheet.xsl").to_vec(),
        )
        .expect("admit dispatch stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, DISPATCH_STYLESHEET).expect("compile dispatch stylesheet once");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "dispatch-request",
            "dispatch-result",
            DISPATCH_SOURCE,
        ))
        .expect("add dispatch request");

    let results = execute_transform_set(builder.seal()).expect("execute dispatch set");

    assert_eq!(
        results.by_request["dispatch-request"].serialized,
        include_str!("../../../../corpus/golden/template-dispatch/expected.xml").trim()
    );
}

#[test]
fn xslt10_avt_folds_the_current_stylesheet_version_document_lookup() {
    const SOURCE: &str = "urn:fastxslt:xslt10-avt-stylesheet-version:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-avt-stylesheet-version:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/book"/></out></xsl:template><xsl:template match="book"><entry detail="current: {current()/title}, document: {document('')/xsl:stylesheet/@version}"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><book><title>T</title></book></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet-document version AVT");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xslt10-avt-stylesheet-version", "result", SOURCE))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute stylesheet-document version AVT");

    assert_eq!(
        results.by_request["xslt10-avt-stylesheet-version"].serialized,
        "<out><entry detail=\"current: T, document: 1.0\"></entry></out>"
    );
}

#[test]
fn ignored_stylesheet_comments_do_not_split_literal_text_runs() {
    const SOURCE: &str = "urn:fastxslt:stylesheet-comment-text:source";
    const STYLESHEET: &str = "urn:fastxslt:stylesheet-comment-text:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out>x
    <!-- ignored -->y
    <!-- ignored -->
    <z><!-- ignored --> </z></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("stylesheet-comment-text", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["stylesheet-comment-text"].serialized,
        "<out>x\n    y\n    \n    <z></z></out>"
    );
}

#[test]
fn xslt10_global_source_variable_paths_follow_dependency_order() {
    const SOURCE: &str = "urn:fastxslt:global-variable-path:source";
    const STYLESHEET: &str = "urn:fastxslt:global-variable-path:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="authors" select="doc/book/author"/><xsl:variable name="last-names" select="$authors/last-name"/><xsl:template match="/"><out><xsl:for-each select="$last-names"><name><xsl:value-of select="."/></name></xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><book><author><last-name>Able</last-name></author></book><book><author><last-name>Baker</last-name></author></book></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("global-variable-path", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["global-variable-path"].serialized,
        "<out><name>Able</name><name>Baker</name></out>"
    );
}

#[test]
fn parenthesized_absolute_paths_bind_local_source_node_variables() {
    const SOURCE: &str = "urn:fastxslt:parenthesized-local-path:source";
    const STYLESHEET: &str = "urn:fastxslt:parenthesized-local-path:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:variable name="nodes" select="(/doc/item)"/><out><xsl:for-each select="$nodes"><xsl:value-of select="position()"/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><item/><item/><item/></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("parenthesized-local-path", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["parenthesized-local-path"].serialized,
        "<out>123</out>"
    );
}

#[test]
fn xslt10_node_set_variable_comparison_filters_source_paths() {
    const SOURCE: &str = "urn:fastxslt:node-set-comparison:source";
    const STYLESHEET: &str = "urn:fastxslt:node-set-comparison:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="selected" select="doc/selection/last-name"/><xsl:template match="/"><out><xsl:for-each select="doc/book[$selected = ./author/last-name]"><title><xsl:value-of select="title"/></title></xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><selection><last-name>Able</last-name><last-name>Clark</last-name></selection><book><title>One</title><author><last-name>Able</last-name></author></book><book><title>Two</title><author><last-name>Baker</last-name></author></book><book><title>Three</title><author><last-name>Clark</last-name></author></book></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("node-set-comparison", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["node-set-comparison"].serialized,
        "<out><title>One</title><title>Three</title></out>"
    );
}

#[test]
fn context_string_value_avts_share_source_and_temporary_node_semantics() {
    const SOURCE: &str = "urn:fastxslt:context-string-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:context-string-avt:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="temporary"><item>alpha<part>beta</part>gamma</item></xsl:variable>
        <xsl:template match="/"><out><xsl:apply-templates select="doc"/><xsl:apply-templates select="$temporary/item" mode="temporary"/></out></xsl:template>
        <xsl:template match="doc"><source value="{.}"/></xsl:template>
        <xsl:template match="item" mode="temporary"><temporary value="{.}"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc>head<part>middle</part>tail</doc>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit context string-value AVT stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile context string-value AVTs");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("context-string-avt", "result", SOURCE))
        .expect("admit context string-value AVT request");

    let results = execute_transform_set(builder.seal()).expect("execute string-value AVTs");
    assert_eq!(
        results.by_request["context-string-avt"].serialized,
        "<out><source value=\"headmiddletail\"></source><temporary value=\"alphabetagamma\"></temporary></out>"
    );
}

#[test]
fn xslt10_exact_current_select_observes_each_instruction_context() {
    const STYLESHEET: &str = "urn:fastxslt:xslt10-current-select";
    const SOURCE: &str = "urn:fastxslt:xslt10-current-select-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/item"><xsl:for-each select="current()"><xsl:value-of select="current()"/></xsl:for-each></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc><item>a</item><item>b</item></doc>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile exact current selects");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xslt10-current", "xslt10-current-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute exact current selects");

    assert_eq!(
        results.by_request["xslt10-current"].serialized,
        "<out>ab</out>"
    );
}

#[test]
fn local_count_path_variables_reuse_controlled_axis_evaluation() {
    const SOURCE: &str = "urn:fastxslt:local-count-path:source";
    const STYLESHEET: &str = "urn:fastxslt:local-count-path:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output omit-xml-declaration="yes"/>
      <xsl:template match="/"><xsl:apply-templates select="root/e"/></xsl:template>
      <xsl:template match="e"><xsl:variable name="before" select="count(preceding::text())"/><out><xsl:value-of select="$before"/></out></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<root>one<a/>two<e/></root>".to_vec())
        .expect("admit local-count-path source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit local-count-path stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile local count-path variable");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("local-count-path", "result", SOURCE))
        .expect("admit local-count-path request");
    let results = execute_transform_set(builder.seal()).expect("execute local count-path variable");
    assert_eq!(
        results.by_request["local-count-path"].serialized,
        "<out>2</out>"
    );
}

#[test]
fn xslt10_local_variables_reuse_path_numeric_arithmetic() {
    const SOURCE: &str = "urn:fastxslt:local-path-arithmetic:source";
    const STYLESHEET: &str = "urn:fastxslt:local-path-arithmetic:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output method="text"/>
      <xsl:template match="doc"><xsl:variable name="area" select="width * depth"/><xsl:value-of select="$area"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            b"<doc><width>6</width><depth>7</depth></doc>".to_vec(),
        )
        .expect("admit local-path-arithmetic source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit local-path-arithmetic stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile local path arithmetic");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("local-path-arithmetic", "result", SOURCE))
        .expect("admit local-path-arithmetic request");
    let results = execute_transform_set(builder.seal()).expect("execute local path arithmetic");
    assert_eq!(results.by_request["local-path-arithmetic"].serialized, "42");
}

#[test]
fn xslt10_local_node_variables_compose_with_relative_paths() {
    const SOURCE: &str = "urn:fastxslt:local-variable-path:source";
    const STYLESHEET: &str = "urn:fastxslt:local-variable-path:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output method="text"/>
      <xsl:template match="/"><xsl:variable name="store" select="bookstore"/><xsl:variable name="books" select="$store/book"/><xsl:for-each select="$books"><xsl:value-of select="last()"/></xsl:for-each></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            b"<bookstore><book/><book/><book/></bookstore>".to_vec(),
        )
        .expect("admit local-variable-path source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit local-variable-path stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile local variable path");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("local-variable-path", "result", SOURCE))
        .expect("admit local-variable-path request");
    let results = execute_transform_set(builder.seal()).expect("execute local variable path");
    assert_eq!(results.by_request["local-variable-path"].serialized, "333");
}

#[test]
fn xslt10_qualified_variable_paths_use_expanded_binding_identity() {
    const SOURCE: &str = "urn:fastxslt:qualified-variable-path:source";
    const STYLESHEET: &str = "urn:fastxslt:qualified-variable-path:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><left><value>A</value></left><right><value>B</value></right></doc>".to_vec(),
        )
        .expect("source");
    resources.admit(STYLESHEET, br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:a="urn:binding" xmlns:b="urn:binding" xmlns:c="urn:other"><xsl:output method="text"/><xsl:variable name="a:nodes" select="doc/left"/><xsl:variable name="c:nodes" select="doc/right"/><xsl:template match="/"><xsl:value-of select="$b:nodes/value"/><xsl:value-of select="$c:nodes/value"/><xsl:call-template name="emit"><xsl:with-param name="a:selected" select="doc/right"/></xsl:call-template></xsl:template><xsl:template name="emit"><xsl:param name="b:selected"/><xsl:for-each select="$a:selected/value"><xsl:value-of select="$b:selected/value"/></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec()).expect("stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile qualified variable paths");
    let mut transforms = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    transforms
        .add(request("qualified-variable-path", "result", SOURCE))
        .expect("request");
    let results =
        execute_transform_set(transforms.seal()).expect("execute qualified variable paths");
    assert_eq!(
        results.by_request["qualified-variable-path"].serialized,
        "ABB"
    );
}

#[test]
fn local_position_variable_uses_each_selected_source_node_focus() {
    const SOURCE: &str = "urn:fastxslt:position-variable:source";
    const STYLESHEET: &str = "urn:fastxslt:position-variable:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="2.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="/"><out><xsl:for-each select="doc/item"><xsl:variable name="p" select="position()"/><xsl:variable name="offset" select="position() + 50"/><xsl:value-of select="$p"/>:<xsl:value-of select="$offset"/>;</xsl:for-each></out></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc><item/><item/></doc>".to_vec())
        .expect("admit position-variable source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit position-variable stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile position variable");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("position-variable", "result", SOURCE))
        .expect("admit position-variable request");

    let results = execute_transform_set(builder.seal()).expect("execute position variable");
    assert_eq!(
        results.by_request["position-variable"].serialized,
        "<out>1:51;2:52;</out>"
    );
}

#[test]
fn xslt10_global_variable_qnames_compare_by_expanded_name() {
    const SOURCE: &str = "urn:fastxslt:xslt10-global-variable-qname:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-global-variable-qname:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
        xmlns:decl="urn:fastxslt:variables"
        xmlns:use="urn:fastxslt:variables"
        exclude-result-prefixes="decl use">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="decl:value" select="'expanded'"/>
        <xsl:variable name="decl:nodes" select="bookstore"/>
        <xsl:template match="/"><xsl:variable name="decl:local">local</xsl:variable><out><xsl:value-of select="$use:value"/><xsl:value-of select="$use:local"/><xsl:for-each select="$use:nodes"><n/></xsl:for-each><xsl:for-each select="$use:nodes/book"><b/></xsl:for-each></out></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<bookstore><book/><book/></bookstore>".to_vec())
        .expect("admit QName-variable source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit QName-variable stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile QName-variable stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("qname-variable", "result", SOURCE))
        .expect("admit QName-variable request");

    let results = execute_transform_set(builder.seal()).expect("execute QName variable");
    assert_eq!(
        results.by_request["qname-variable"].serialized,
        "<out>expandedlocal<n></n><b></b><b></b></out>"
    );
}

#[test]
fn typed_string_globals_retain_atomic_identity_for_effective_boolean_value() {
    const SOURCE: &str = "urn:fastxslt:typed-global-ebv:source";
    const STYLESHEET: &str = "urn:fastxslt:typed-global-ebv:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="2.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
        xmlns:xs="http://www.w3.org/2001/XMLSchema"
        exclude-result-prefixes="xs">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="present" as="xs:untypedAtomic">value</xsl:variable>
        <xsl:variable name="empty" as="xs:string" select="''"/>
        <xsl:template match="/"><out><xsl:if test="$present">yes</xsl:if><xsl:if test="$empty">no</xsl:if><xsl:value-of select="boolean($present)"/><xsl:value-of select="boolean($empty)"/></out></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit typed-global source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit typed-global stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile typed globals");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("typed-global-ebv", "result", SOURCE))
        .expect("admit typed-global request");

    let results = execute_transform_set(builder.seal()).expect("execute typed global EBV");
    assert_eq!(
        results.by_request["typed-global-ebv"].serialized,
        "<out>yestruefalse</out>"
    );
}

#[test]
fn xslt10_empty_bindings_are_strings_while_constructed_content_is_a_temporary_tree() {
    const SOURCE: &str = "urn:fastxslt:xslt10-variable-ebv:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-variable-ebv:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="empty"></xsl:variable>
        <xsl:variable name="present">value</xsl:variable>
        <xsl:variable name="source-value"><xsl:value-of select="/doc/value"/></xsl:variable>
        <xsl:template match="/"><xsl:variable name="local-empty"/><out><xsl:value-of select="boolean($local-empty)"/><xsl:value-of select="boolean($empty)"/><xsl:value-of select="boolean($present)"/><xsl:value-of select="boolean($source-value)"/></out></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc><value>source</value></doc>".to_vec())
        .expect("admit variable EBV source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit variable EBV stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile variable EBV");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xslt10-variable-ebv", "result", SOURCE))
        .expect("admit variable EBV request");

    let results = execute_transform_set(builder.seal()).expect("execute variable EBV");
    assert_eq!(
        results.by_request["xslt10-variable-ebv"].serialized,
        "<out>falsefalsetruetrue</out>"
    );
}

#[test]
fn xslt10_temporary_tree_compares_by_string_or_number_as_required() {
    const SOURCE: &str = "urn:fastxslt:xslt10-temporary-comparison:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-temporary-comparison:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="word"><xsl:value-of select="/doc/word"/></xsl:variable>
        <xsl:variable name="number"><xsl:value-of select="/doc/number"/></xsl:variable>
        <xsl:template match="doc"><out>
            <s><xsl:value-of select="$word='found'"/></s>
            <sn><xsl:value-of select="'found'!=$word"/></sn>
            <n><xsl:value-of select="$number=17"/></n>
            <nn><xsl:value-of select="not(17=$number)"/></nn>
        </out></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><word>found</word><number>17</number></doc>".to_vec(),
        )
        .expect("admit temporary comparison source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit temporary comparison stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile temporary comparisons");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xslt10-temporary-comparison", "result", SOURCE))
        .expect("admit temporary comparison request");

    let results = execute_transform_set(builder.seal()).expect("execute temporary comparisons");
    assert_eq!(
        results.by_request["xslt10-temporary-comparison"].serialized,
        "<out><s>true</s><sn>false</sn><n>true</n><nn>false</nn></out>"
    );
}

#[test]
fn xslt10_value_of_tree_variable_uses_typed_variable_conversion() {
    const SOURCE: &str = "urn:fastxslt:xslt10-value-of-tree-expression:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-value-of-tree-expression:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="doc"><xsl:call-template name="emit"><xsl:with-param name="number" select="555"/></xsl:call-template></xsl:template>
        <xsl:template name="emit"><xsl:param name="number"/><xsl:variable name="temporary"><xsl:value-of select="number($number)"/></xsl:variable><out><xsl:value-of select="$temporary"/></out></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit value-of tree expression source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit value-of tree expression stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile value-of tree expression stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xslt10-value-of-tree-expression", "result", SOURCE))
        .expect("admit value-of tree expression request");

    let results =
        execute_transform_set(builder.seal()).expect("execute value-of tree expression transform");
    assert_eq!(
        results.by_request["xslt10-value-of-tree-expression"].serialized,
        "<out>555</out>"
    );
}

#[test]
fn count_path_equality_drives_instruction_conditions() {
    const SOURCE: &str = "urn:fastxslt:count-condition:source";
    const STYLESHEET: &str = "urn:fastxslt:count-condition:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            b"<doc><item>A</item><item><child>B</child></item></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/item"/></out></xsl:template><xsl:template match="item"><xsl:choose><xsl:when test="count(./*)=0"><leaf/></xsl:when><xsl:otherwise><branch/></xsl:otherwise></xsl:choose></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile count condition");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("count-condition", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute count condition");
    assert_eq!(
        results.by_request["count-condition"].serialized,
        "<out><leaf></leaf><branch></branch></out>"
    );
}

#[test]
fn xslt10_text_tree_variable_composes_with_source_path_avts() {
    const SOURCE: &str = "urn:fastxslt:text-tree-variable-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:text-tree-variable-avt:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<photograph><href>headquarters.jpg</href><size width="300"/></photograph>"#
                .to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="photograph"><xsl:variable name="image-dir">/images</xsl:variable><out src="{$image-dir}/{href}" width="{size/@width}"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile text-tree variable AVT");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("text-tree-variable-avt", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute text-tree variable AVT");
    assert_eq!(
        results.by_request["text-tree-variable-avt"].serialized,
        "<out src=\"/images/headquarters.jpg\" width=\"300\"></out>"
    );
}

#[test]
fn xslt10_global_text_tree_and_empty_parameter_variables_materialize_in_avts() {
    const SOURCE: &str = "urn:fastxslt:global-text-tree-variable-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:global-text-tree-variable-avt:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br"<photograph><href>headquarters.jpg</href></photograph>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="image-dir">/images</xsl:variable><xsl:param name="empty"/><xsl:template match="photograph"><out src="{$image-dir}/{href}" empty="{$empty}"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile global text-tree variable AVT");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("global-text-tree-variable-avt", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal())
        .expect("execute global text-tree and empty parameter AVTs");
    assert_eq!(
        results.by_request["global-text-tree-variable-avt"].serialized,
        "<out src=\"/images/headquarters.jpg\" empty=\"\"></out>"
    );
}

#[test]
fn xslt10_static_text_constructors_share_local_and_global_temporary_tree_semantics() {
    const SOURCE: &str = "urn:fastxslt:static-text-tree-sequence:source";
    const STYLESHEET: &str = "urn:fastxslt:static-text-tree-sequence:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit static text-tree source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="global"><xsl:text>global-</xsl:text><xsl:text>tree</xsl:text></xsl:variable><xsl:template match="doc"><xsl:variable name="local"><xsl:text>local-</xsl:text><xsl:text>tree</xsl:text></xsl:variable><out><xsl:value-of select="$global"/>|<xsl:value-of select="$local"/>|<xsl:value-of select="string-length(string($global)) * 3"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit static text-tree stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile static text-tree sequences");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("static-text-tree-sequence", "result", SOURCE))
        .expect("admit static text-tree request");

    let results =
        execute_transform_set(builder.seal()).expect("execute static text-tree sequences");
    assert_eq!(
        results.by_request["static-text-tree-sequence"].serialized,
        "<out>global-tree|local-tree|33</out>"
    );
}

#[test]
fn boolean_relative_name_path_uses_the_dynamic_context() {
    const SOURCE: &str = "urn:fastxslt:boolean-path:source";
    const STYLESHEET: &str = "urn:fastxslt:boolean-path:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br"<doc><present/></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="doc"/></xsl:template><xsl:template match="doc"><xsl:value-of select="boolean(present)"/>|<xsl:value-of select="boolean(missing)"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile boolean path");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("boolean-path", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute boolean path");
    assert_eq!(results.by_request["boolean-path"].serialized, "true|false");
}

#[test]
fn xpath10_mixed_boolean_equality_is_selected_at_compilation() {
    const SOURCE: &str = "urn:fastxslt:xpath10-boolean-coercion:source";
    const LEGACY: &str = "urn:fastxslt:xpath10-boolean-coercion:legacy";
    const MODERN: &str = "urn:fastxslt:xpath10-boolean-coercion:modern";
    let body = r#"<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="true()='0'"/>|<xsl:value-of select="false()=''"/>|<xsl:value-of select="true()=2"/>|<xsl:value-of select="false()=0"/>|<xsl:value-of select="0=false()"/>|<xsl:value-of select="'0'=true()"/>|<xsl:value-of select="1='001'"/>|<xsl:value-of select="0='false'"/>|<xsl:value-of select="0!='false'"/></xsl:template>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            LEGACY,
            format!(r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit legacy stylesheet");
    resources
        .admit(
            MODERN,
            format!(r#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit modern stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, LEGACY).expect("compile XPath 1.0 coercion");
    let modern = compile_resource(&snapshot, MODERN).expect_err("modern coercion stays rejected");
    assert_eq!(modern.code, "FXXP1019");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xpath10-coercion", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute XPath 1.0 coercion");
    assert_eq!(
        results.by_request["xpath10-coercion"].serialized,
        "true|true|true|true|true|true|true|false|true"
    );
}

#[test]
fn source_free_literal_boolean_composition_uses_shared_modern_semantics() {
    const SOURCE: &str = "urn:fastxslt:literal-boolean-composition:source";
    const STYLESHEET: &str = "urn:fastxslt:literal-boolean-composition:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="'foo' and 'fop'"/>|<xsl:value-of select="'1' and '0'"/>|<xsl:value-of select="0 or ''"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile boolean composition");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("literal-boolean-composition", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute boolean composition");
    assert_eq!(
        results.by_request["literal-boolean-composition"].serialized,
        "true|true|false"
    );
}

#[test]
fn xpath10_nan_composition_is_selected_at_compilation() {
    const SOURCE: &str = "urn:fastxslt:xpath10-nan-composition:source";
    const LEGACY: &str = "urn:fastxslt:xpath10-nan-composition:legacy";
    const MODERN: &str = "urn:fastxslt:xpath10-nan-composition:modern";
    let body = r#"<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="number('bad')=number('bad')"/>|<xsl:value-of select="number('bad')=0"/>|<xsl:value-of select="2 + number('bad')"/>|<xsl:value-of select="2 * -number('bad')"/>|<xsl:value-of select="2 div number('bad')"/>|<xsl:value-of select="floor(number('bad'))"/>|<xsl:value-of select="ceiling(number('bad'))"/>|<xsl:value-of select="round(number('bad'))"/></xsl:template>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            LEGACY,
            format!(r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit legacy stylesheet");
    resources
        .admit(
            MODERN,
            format!(r#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit modern stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, LEGACY).expect("compile XPath 1.0 NaN composition");
    compile_resource(&snapshot, MODERN).expect_err("modern decimal semantics stay unchanged");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xpath10-nan-composition", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute XPath 1.0 NaN composition");
    assert_eq!(
        results.by_request["xpath10-nan-composition"].serialized,
        "false|false|NaN|NaN|NaN|NaN|NaN|NaN"
    );
}

#[test]
fn explicit_axis_paths_have_effective_boolean_values_in_instructions() {
    const SOURCE: &str = "urn:fastxslt:axis-boolean:source";
    const STYLESHEET: &str = "urn:fastxslt:axis-boolean:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br#"<doc><item a="value"/></doc>"#.to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="doc/item/@a"><xsl:choose><xsl:when test="self::node()">true</xsl:when><xsl:otherwise>false</xsl:otherwise></xsl:choose>|<xsl:choose><xsl:when test="self::*">true</xsl:when><xsl:otherwise>false</xsl:otherwise></xsl:choose>|<xsl:choose><xsl:when test="self::text()">true</xsl:when><xsl:otherwise>false</xsl:otherwise></xsl:choose>|<xsl:choose><xsl:when test="self::a">true</xsl:when><xsl:otherwise>false</xsl:otherwise></xsl:choose></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile axis boolean paths");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("axis-boolean", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute axis boolean paths");
    assert_eq!(
        results.by_request["axis-boolean"].serialized,
        "true|false|false|false"
    );
}

#[test]
fn xslt10_static_introspection_is_namespace_aware_and_compiled_once() {
    const SOURCE: &str = "urn:fastxslt:xslt10-static-introspection:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-static-introspection:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="system-property('xsl:version')"/>|<xsl:value-of select="function-available('current')"/>|<xsl:value-of select="function-available('format-number')"/>|<xsl:value-of select="function-available('document')"/>|<xsl:value-of select="function-available('missing')"/>|<xsl:value-of select="element-available('xsl:value-of')"/>|<xsl:value-of select="element-available('xsl:stylesheet')"/>|<xsl:value-of select="element-available('value-of')"/>|<xsl:value-of xmlns="http://www.w3.org/1999/XSL/Transform" select="element-available('apply-templates')"/>|<xsl:if test="element-available('xsl:value-of')">if</xsl:if>|<xsl:choose><xsl:when test="system-property('xsl:version') >= 1">version</xsl:when><xsl:otherwise>bad</xsl:otherwise></xsl:choose>|<xsl:if test="contains(system-property('xsl:vendor-url'), 'Arakendo')">vendor</xsl:if></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile static introspection functions");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("static-introspection", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute static introspection");
    assert_eq!(
        results.by_request["static-introspection"].serialized,
        "1|true|true|true|false|true|false|false|true|if|version|vendor"
    );
}

#[test]
fn forward_compatible_choose_executes_the_supported_fallback_branch() {
    const SOURCE: &str = "urn:fastxslt:forward-compatible-choose:source";
    const STYLESHEET: &str = "urn:fastxslt:forward-compatible-choose:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="17.1" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:choose><xsl:when test="system-property('xsl:version') &gt;= 17.1"><xsl:future/></xsl:when><xsl:otherwise>fallback</xsl:otherwise></xsl:choose></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile forward-compatible false branch");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("forward-compatible", "result", SOURCE))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute forward-compatible fallback branch");
    assert_eq!(
        results.by_request["forward-compatible"].serialized,
        "fallback"
    );
}

#[test]
fn xslt10_child_path_equality_charges_both_strings_until_the_first_match() {
    let style = br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:if test="//g[a = b/c]">Y</xsl:if></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(1, 8192, 8192));
    resources.admit(STYLESHEET_ID, style.to_vec()).unwrap();
    let compiled = compile_resource(&resources.seal(), STYLESHEET_ID).unwrap();
    let source = Document::from_parsed(
        parse_document(
            SOURCE_ID,
            b"<r><g><a><n>value</n></a><a>unused</a><b><c>value</c><c>unused</c></b></g></r>",
            XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let run = |control: &mut InvocationControl| {
        super::execute_compiled_stylesheet_controlled_for_test(&compiled, &source, "equal", control)
    };
    let domain = WorkDomain::XdmStringValueNode;
    // Three visits for a/n/text(), two for c/text(). Later pairs stay unread.
    for limit in [0, 4, 5] {
        let mut limits = WorkLimits::unbounded();
        limits.xdm_string_value_nodes = limit;
        let mut control = InvocationControl::new(CancellationToken::new(), limits);
        let result = run(&mut control);
        if limit == 5 {
            assert_eq!(result.unwrap(), "Y");
        } else {
            assert!(result.unwrap_err().contains("FXCT0002"));
        }
        assert_eq!(control.consumed(domain), limit);
    }
    for accepted in [1, 4] {
        let mut control = InvocationControl::unbounded().cancelling_on_charge(domain, accepted);
        assert!(run(&mut control).unwrap_err().contains("FXCT0001"));
        assert_eq!(control.consumed(domain), accepted);
    }
    assert_eq!(run(&mut InvocationControl::unbounded()).unwrap(), "Y");
}

#[test]
fn xslt10_static_mixed_equality_predicates_filter_typed_paths() {
    const SOURCE: &str = "urn:fastxslt:static-boolean-predicate:source";
    const STYLESHEET: &str = "urn:fastxslt:static-boolean-predicate:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><a>first</a><a>second</a></doc>".to_vec())
        .expect("admit source document");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="doc"><xsl:value-of select="a[true()=4]"/>|<xsl:value-of select="a[true()='present']"/>|<xsl:value-of select="a[false()=4]"/>|<xsl:value-of select="a[3.0='3.0']"/>|<xsl:value-of select="a[0 &lt; true()]"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("static-boolean-predicate", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute static predicates");

    assert_eq!(
        results.by_request["static-boolean-predicate"].serialized,
        "first|first||first|first"
    );
}

#[test]
fn xslt10_boolean_node_set_predicates_use_following_sibling_existence() {
    const SOURCE: &str = "urn:fastxslt:boolean-node-set-predicate:source";
    const STYLESHEET: &str = "urn:fastxslt:boolean-node-set-predicate:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 16_384, 32_768));
    resources
        .admit(
            SOURCE,
            b"<doc><a>1</a><a>2</a><a>3</a><last/></doc>".to_vec(),
        )
        .expect("admit source document");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="doc"><xsl:value-of select="a[true()=following-sibling::*]"/>|<xsl:for-each select="a[following-sibling::*=true()]"><xsl:value-of select="."/></xsl:for-each>|<xsl:for-each select="a[false()!=following-sibling::*]"><xsl:value-of select="."/></xsl:for-each>|<xsl:for-each select="a[following-sibling::*!=false()]"><xsl:value-of select="."/></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("boolean-node-set-predicate", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute boolean predicates");

    assert_eq!(
        results.by_request["boolean-node-set-predicate"].serialized,
        "1|123|123|123"
    );
}

#[test]
fn binary_numeric_paths_share_execution_with_compiled_cardinality_policy() {
    const SOURCE: &str = "urn:fastxslt:binary-numeric:source";
    const LEGACY: &str = "urn:fastxslt:binary-numeric:legacy";
    const MODERN: &str = "urn:fastxslt:binary-numeric:modern";
    let body = r#"<xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="doc"/></xsl:template><xsl:template match="doc"><xsl:value-of select="n1+n2"/>|<xsl:value-of select="(n1/@attrib)*(n2/@attrib)"/>|<xsl:value-of select="n-2 - n-1"/>|<xsl:value-of select="div div mod"/>|<xsl:value-of select="n-2+-n-1"/>|<xsl:value-of select="n-2 - -n-1"/>|<xsl:value-of select="-n-2 --n-1"/>|<xsl:value-of select="-n-2/@attrib --n-1/@attrib"/>|<xsl:value-of select="-(n-2/@attrib) - -(n-1/@attrib)"/>|<xsl:value-of select="n-2 mod n-1"/>|<xsl:value-of select="div mod mod"/>|<xsl:value-of select="n1*n2*n3"/>|<xsl:value-of select="n0 div n1 div n2"/>|<xsl:value-of select="(n0*n1) div n2"/>|<xsl:value-of select="n1+5"/>|<xsl:value-of select="(n1+5)*3"/>|<xsl:value-of select="-(4-6)"/>|<xsl:value-of select="n1*.5"/></xsl:template>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br"<doc><n0>36</n0><n1 attrib='5'>3</n1><n1 attrib='100'>100</n1><n2 attrib='5'>6</n2><n3>2</n3><n-1 attrib='9'>3</n-1><n-2 attrib='1'>7</n-2><div>8</div><mod>4</mod></doc>"
                .to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            LEGACY,
            format!(r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit legacy stylesheet");
    resources
        .admit(
            MODERN,
            format!(r#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit modern stylesheet");
    let snapshot = resources.seal();
    let legacy = compile_resource(&snapshot, LEGACY).expect("compile XPath 1.0 arithmetic");
    let modern = compile_resource(&snapshot, MODERN).expect("compile modern arithmetic");

    let mut legacy_builder = TransformSetBuilder::new(snapshot.clone(), legacy, 1, policy(4_096));
    legacy_builder
        .add(request("legacy-binary", "legacy-result", SOURCE))
        .expect("admit legacy request");
    let results = execute_transform_set(legacy_builder.seal()).expect("execute legacy arithmetic");
    assert_eq!(
        results.by_request["legacy-binary"].serialized,
        "9|25|4|2|4|10|-4|8|8|1|0|36|2|18|8|24|2|1.5"
    );

    let mut modern_builder = TransformSetBuilder::new(snapshot, modern, 1, policy(4_096));
    modern_builder
        .add(request("modern-binary", "modern-result", SOURCE))
        .expect("admit modern request");
    let failure = execute_transform_set(modern_builder.seal())
        .expect_err("modern path cardinality remains enforced");
    assert_eq!(failure.code, "XPTY0004");
}

#[test]
fn wildcard_subtraction_uses_the_shared_numeric_plan_in_both_versions() {
    const SOURCE: &str = "urn:fastxslt:wildcard-arithmetic:source";
    const STYLESHEET: &str = "urn:fastxslt:wildcard-arithmetic:stylesheet";
    for version in ["1.0", "3.0"] {
        let stylesheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="doc"/></xsl:template><xsl:template match="doc"><xsl:value-of select="@*-5"/>|<xsl:value-of select="attribute::*-5"/>|<xsl:value-of select="*-5"/>|<xsl:value-of select="n*-5"/>|<xsl:value-of select="@* * -5"/></xsl:template></xsl:stylesheet>"#
        );
        let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
        resources
            .admit(SOURCE, br#"<doc value="20"><n>9</n></doc>"#.to_vec())
            .expect("source");
        resources
            .admit(STYLESHEET, stylesheet.into_bytes())
            .expect("stylesheet");
        let snapshot = resources.seal();
        let program = compile_resource(&snapshot, STYLESHEET).expect("compile wildcard arithmetic");
        let mut transforms = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
        transforms
            .add(request("wildcard-arithmetic", "result", SOURCE))
            .expect("request");
        let results =
            execute_transform_set(transforms.seal()).expect("execute wildcard arithmetic");
        assert_eq!(
            results.by_request["wildcard-arithmetic"].serialized, "15|15|4|-45|-100",
            "version {version}"
        );
    }
}

#[test]
fn xpath_constant_integral_numeric_expressions_fold_exact_results() {
    const SOURCE: &str = "urn:fastxslt:integral-functions:source";
    const STYLESHEET: &str = "urn:fastxslt:integral-functions:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br"<doc><low>-1.5</low><high>2.999999</high></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="floor(1.9)"/>|<xsl:value-of select="floor(-1.5)"/>|<xsl:value-of select="ceiling(1.1)"/>|<xsl:value-of select="ceiling(-1.5)"/>|<xsl:value-of select="round(2.5)"/>|<xsl:value-of select="round(-2.5)"/>|<xsl:value-of select="floor(1.9)=1"/>|<xsl:value-of select="round(-1.5)=-1"/>|<xsl:value-of select="floor(doc/low)"/>|<xsl:value-of select="ceiling(doc/high)"/>|<xsl:value-of select="round(doc/high)"/>|<xsl:value-of select="floor(doc/missing)"/>|<xsl:value-of select="2*3"/>|<xsl:value-of select="7 - -3"/>|<xsl:value-of select="6 div -2"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile exact integral functions");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("integral-functions", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute integral functions");
    assert_eq!(
        results.by_request["integral-functions"].serialized,
        "1|-2|2|-1|3|-2|true|true|-2|3|3||6|10|-3"
    );
}

#[test]
fn xslt10_number_path_compares_with_compiled_constant_arithmetic() {
    const SOURCE: &str = "urn:fastxslt:xslt10-number-comparison:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-number-comparison:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br"<doc><k>0.0004</k></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="number(doc/k) = (4 div 10000)"/>|<xsl:value-of select="number(doc/k) != (2 div 5000)"/>|<xsl:value-of select="number(doc/missing) != (4 div 10000)"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile XSLT 1.0 number-path comparisons");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("number-comparison", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute number comparisons");
    assert_eq!(
        results.by_request["number-comparison"].serialized,
        "true|false|true"
    );
}

#[test]
fn xpath_integral_path_rejects_more_than_one_node() {
    const SOURCE: &str = "urn:fastxslt:integral-many:source";
    const STYLESHEET: &str = "urn:fastxslt:integral-many:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br"<doc><n>1</n><n>2</n></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:value-of select="floor(doc/n)"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile integral path");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("integral-many", "result", SOURCE))
        .expect("admit request");

    let failure = execute_transform_set(builder.seal()).expect_err("cardinality must be enforced");
    assert_eq!(failure.code, "XPTY0004");
    assert_eq!(failure.category, FailureCategory::Invalid);
}

#[test]
fn xpath_static_string_functions_preserve_typed_results() {
    const SOURCE: &str = "urn:fastxslt:static-string-functions:source";
    const STYLESHEET: &str = "urn:fastxslt:static-string-functions:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="contains('ENCYCLOPEDIA', 'CYCL')"/>|<xsl:value-of select="starts-with('abc', '')"/>|<xsl:value-of select="substring-before('1999/04/01', '/')"/>|<xsl:value-of select="substring-after('é😀', 'é')"/>|<xsl:value-of select="translate('zzaaazzz', 'abcz', 'ABC')"/>|<xsl:value-of select="substring('é😀x', 2, 1)"/></xsl:template></xsl:stylesheet>"#.as_bytes().to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile static string functions");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("static-string-functions", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute static string functions");
    assert_eq!(
        results.by_request["static-string-functions"].serialized,
        "true|true|1999|😀|AAA|😀"
    );
}

#[test]
fn child_attribute_predicate_keeps_modern_and_xslt10_string_conversion_distinct() {
    const SOURCE: &str = "urn:fastxslt:xslt10-child-attribute-variable:source";
    const LEGACY: &str = "urn:fastxslt:xslt10-child-attribute-variable:legacy";
    const MODERN: &str = "urn:fastxslt:xslt10-child-attribute-variable:modern";
    let body = r#"<xsl:output method="text"/><xsl:template match="todo"><xsl:call-template name="section"><xsl:with-param name="x">high</xsl:with-param></xsl:call-template><xsl:call-template name="section"><xsl:with-param name="x">low</xsl:with-param></xsl:call-template></xsl:template><xsl:template name="section"><xsl:param name="x"/><xsl:if test="./action[@priority=string($x)]"><xsl:value-of select="$x"/>|</xsl:if></xsl:template>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 12_288, 24_576));
    resources
        .admit(
            SOURCE,
            br#"<todo><action priority="high"/></todo>"#.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            LEGACY,
            format!(r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit legacy stylesheet");
    resources
        .admit(
            MODERN,
            format!(r#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit modern stylesheet");
    let snapshot = resources.seal();
    let legacy = compile_resource(&snapshot, LEGACY)
        .expect("compile XSLT 1.0 child attribute-variable predicate");
    let modern = compile_resource(&snapshot, MODERN)
        .expect("compile modern child attribute-variable predicate");
    let mut legacy_builder = TransformSetBuilder::new(snapshot.clone(), legacy, 1, policy(8_192));
    legacy_builder
        .add(request("legacy-child-attribute", "result", SOURCE))
        .expect("admit legacy request");
    let mut modern_builder = TransformSetBuilder::new(snapshot, modern, 1, policy(8_192));
    modern_builder
        .add(request("modern-child-attribute", "result", SOURCE))
        .expect("admit modern request");

    let legacy_results = execute_transform_set(legacy_builder.seal())
        .expect("execute XSLT 1.0 child attribute-variable predicate");
    let modern_results = execute_transform_set(modern_builder.seal())
        .expect("execute modern child attribute-variable predicate");
    assert_eq!(
        legacy_results.by_request["legacy-child-attribute"].serialized,
        "high|"
    );
    assert_eq!(
        modern_results.by_request["modern-child-attribute"].serialized,
        "high|"
    );
}

#[test]
fn xpath_lang_uses_the_nearest_inherited_xml_language() {
    const SOURCE: &str = "urn:fastxslt:lang:source";
    const STYLESHEET: &str = "urn:fastxslt:lang:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<doc xml:lang="EN-us"><p id="1">P</p><q id="2" xml:lang="fr">Q</q></doc>"#.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="doc/*[@id='1' and lang('en')]"/>|<xsl:apply-templates select="doc/*"/></xsl:template><xsl:template match="p"><xsl:if test="lang('en')">yes:</xsl:if><xsl:value-of select="lang('en')"/>|</xsl:template><xsl:template match="q"><xsl:if test="lang('en')">wrong:</xsl:if><xsl:value-of select="lang('en')"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile lang function");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("lang", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute lang function");
    assert_eq!(results.by_request["lang"].serialized, "P|yes:true|false");
}

#[test]
fn apply_templates_executes_a_convergent_path_node_once() {
    const SOURCE: &str = "urn:fastxslt:path-normalization:source";
    const STYLESHEET: &str = "urn:fastxslt:path-normalization:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<r><a/><a/></r>".to_vec())
        .expect("admit convergent source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="/r/a/.."/></out></xsl:template><xsl:template match="r"><hit/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit convergent stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile convergent stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("convergent", "result", SOURCE))
        .expect("admit convergent request");

    let results = execute_transform_set(builder.seal()).expect("execute convergent request");

    assert_eq!(
        results.by_request["convergent"].serialized,
        "<out><hit></hit></out>"
    );
}

#[test]
fn named_template_recursion_stops_at_the_private_depth_limit() {
    const SOURCE: &str = "urn:fastxslt:recursion:source";
    const STYLESHEET: &str = "urn:fastxslt:recursion:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit recursion source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template name="loop"><xsl:call-template name="loop"/></xsl:template><xsl:template match="/"><xsl:call-template name="loop"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit recursive stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile recursive stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("recursive", "recursive-result", SOURCE))
        .expect("admit recursive request");

    let failure = execute_transform_set(builder.seal())
        .expect_err("recursive call chain must stop at the private depth limit");

    assert_eq!(failure.code, "FXRT0003");
    assert_eq!(failure.category, FailureCategory::Limit);
    assert_eq!(failure.request_id.as_deref(), Some("recursive"));
}

#[test]
fn xslt10_global_text_can_use_a_bounded_named_template_constructor() {
    const SOURCE: &str = "urn:fastxslt:global-named-template-text:source";
    const STYLESHEET: &str = "urn:fastxslt:global-named-template-text:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:param name="input" select="'value'"/><xsl:variable name="result"><xsl:call-template name="emit"/></xsl:variable><xsl:template match="/"><out><xsl:value-of select="$result"/></out></xsl:template><xsl:template name="emit"><xsl:value-of select="$input"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<unused/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile bounded named-template global constructor");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("global-named-template-text", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal())
        .expect("execute bounded named-template global constructor");

    assert_eq!(
        results.by_request["global-named-template-text"].serialized,
        "<out>value</out>"
    );
}

#[test]
fn xslt10_boolean_wildcard_match_predicate_preserves_focus_and_short_circuiting() {
    const SOURCE: &str = "urn:fastxslt:boolean-match:source";
    const STYLESHEET: &str = "urn:fastxslt:boolean-match:stylesheet";
    let mut builder = ResourceSetBuilder::new(ResourceLimits::new(4, 8_192, 16_384));
    builder
        .admit(
            SOURCE,
            br#"<doc><item id="1" century="yes">1</item><item id="2" century="yes">2</item><item id="3" century="yes">3</item><item id="4" foo="nope">4</item><item id="5" foo="nope">5</item></doc>"#.to_vec(),
        )
        .expect("admit source");
    builder
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="doc/*"/></xsl:template><xsl:template match="*[(not(.=3) and ((position() &gt; 1) and (position() &lt; 5))) and ((@century='yes') or (@foo='nope'))]"><xsl:value-of select="@id"/></xsl:template><xsl:template match="*"/></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = builder.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut transforms = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    transforms
        .add(request("boolean-match", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(transforms.seal()).expect("execute transform");

    assert_eq!(results.by_request["boolean-match"].serialized, "24");
}

#[test]
fn xslt10_match_predicate_compares_a_child_attribute_union_to_a_string() {
    const SOURCE: &str = "urn:fastxslt:node-set-union-match:source";
    const STYLESHEET: &str = "urn:fastxslt:node-set-union-match:stylesheet";
    let mut builder = ResourceSetBuilder::new(ResourceLimits::new(4, 8_192, 16_384));
    builder
        .admit(
            SOURCE,
            br#"<catalog><book id="a"><title>textbook</title></book><book id="b" style="textbook"/><book id="c"><price>textbook</price></book><book id="d"><title>other</title></book></catalog>"#.to_vec(),
        )
        .expect("admit source");
    builder
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="catalog/book"/></xsl:template><xsl:template match="book[(title | @style) | price = 'textbook']"><xsl:value-of select="@id"/></xsl:template><xsl:template match="book"/></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = builder.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut transforms = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    transforms
        .add(request("node-set-union-match", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(transforms.seal()).expect("execute transform");

    assert_eq!(results.by_request["node-set-union-match"].serialized, "abc");
}
