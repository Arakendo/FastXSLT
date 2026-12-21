use super::{
    Document, FailureCategory, InvocationControl, ParseLimits, execute_program, parse_document,
    serialize_xml,
};

#[test]
fn static_xsl_element_namespace_serializes_a_default_result_binding() {
    let source = parse_document(
        "memory:static-computed-element-namespace.xml",
        b"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:static-computed-element-namespace.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output method="xml" omit-xml-declaration="yes"/>
          <xsl:template match="/"><xsl:element name="out" namespace="urn:result"/></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("static namespace should compile");

    let result = execute_program(
        &program,
        &source,
        "static-computed-element-namespace-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("static namespaced xsl:element should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "static-computed-element-namespace-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out xmlns=\"urn:result\"></out>");
}

#[test]
fn context_name_xsl_element_resolves_its_static_prefix_binding() {
    let source = parse_document(
        "memory:context-name-computed-element.xml",
        br#"<doc xmlns:p="urn:item"><p:item/></doc>"#,
        ParseLimits {
            max_events: 12,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:context-name-computed-element.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:item" exclude-result-prefixes="p" version="1.0">
          <xsl:output method="xml" omit-xml-declaration="yes"/>
          <xsl:template match="/"><out><xsl:for-each select="doc/p:item"><xsl:element name="{name(.)}"/></xsl:for-each></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("context-name xsl:element should compile");

    let result = execute_program(
        &program,
        &source,
        "context-name-computed-element-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("context-name xsl:element should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "context-name-computed-element-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(
        serialized,
        "<out><p:item xmlns:p=\"urn:item\"></p:item></out>"
    );
}

#[test]
fn path_name_xsl_element_uses_first_node_string_and_validates_the_qname() {
    let source = parse_document(
        "memory:path-name-computed-element.xml",
        br#"<doc><item name="alpha"/><item name="p:beta"/></doc>"#,
        ParseLimits {
            max_events: 16,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:path-name-computed-element.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:item" exclude-result-prefixes="p" version="1.0">
          <xsl:output method="xml" omit-xml-declaration="yes"/>
          <xsl:template match="/"><out><xsl:for-each select="doc/item"><xsl:element name="{@name}"/></xsl:for-each></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("path-valued names should compile");

    let result = execute_program(
        &program,
        &source,
        "path-name-computed-element-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("path-valued names should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "path-name-computed-element-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(
        serialized,
        "<out><alpha></alpha><p:beta xmlns:p=\"urn:item\"></p:beta></out>"
    );

    let invalid_source = parse_document(
        "memory:invalid-path-name-computed-element.xml",
        br#"<doc><item name=" not-a-QName "/></doc>"#,
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let invalid_source = Document::from_parsed(invalid_source).expect("source XDM should build");
    let failure = execute_program(
        &program,
        &invalid_source,
        "invalid-path-name-computed-element-request",
        &mut InvocationControl::unbounded(),
    )
    .expect_err("invalid computed QName should fail");
    assert_eq!(failure.code, "XTDE0820");
    assert_eq!(failure.category, FailureCategory::Invalid);
}

#[test]
fn xslt10_xsl_element_namespace_path_uses_the_first_node_string() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    let source = parse_document(
        "memory:path-namespace-computed-element.xml",
        br#"<docs><a href="urn:result" name="p:named"/></docs>"#,
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:path-namespace-computed-element.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output method="xml" omit-xml-declaration="yes"/>
          <xsl:template match="/"><out><xsl:element name="item" namespace="{docs/a/@href}"/><xsl:element name="{docs/a/@name}" namespace="{docs/a/@href}"/></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("XSLT 1.0 path-valued namespaces should compile");

    let run = |control: &mut InvocationControl| {
        execute_program(
            &program,
            &source,
            "path-namespace-computed-element-request",
            control,
        )
    };
    let limited = |n| {
        InvocationControl::new(
            CancellationToken::new(),
            WorkLimits {
                xdm_string_value_nodes: n,
                ..WorkLimits::unbounded()
            },
        )
    };
    // Namespace, name, namespace. All three are single attribute reads.
    let domain = WorkDomain::XdmStringValueNode;
    for n in 0..3 {
        assert_eq!(run(&mut limited(n)).unwrap_err().code, "FXCT0002");
        assert_eq!(
            run(&mut InvocationControl::unbounded().cancelling_on_charge(domain, n))
                .unwrap_err()
                .code,
            "FXCT0001"
        );
    }
    let mut exact = limited(3);
    let result = run(&mut exact).unwrap();
    assert_eq!(exact.consumed(domain), 3);
    let serialized = serialize_xml(
        &result,
        &program.output,
        "path-namespace-computed-element-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(
        serialized,
        "<out><item xmlns=\"urn:result\"></item><p:named xmlns:p=\"urn:result\"></p:named></out>"
    );
}

#[test]
fn focus_position_xsl_element_name_composes_static_text() {
    let source = parse_document(
        "memory:focus-position-computed-element.xml",
        b"<doc><item>A</item><item>B</item></doc>",
        ParseLimits {
            max_events: 16,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:focus-position-computed-element.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output method="xml" omit-xml-declaration="yes"/>
          <xsl:template match="/"><out><xsl:for-each select="doc/item"><xsl:element name="e{position()}"><xsl:value-of select="."/></xsl:element></xsl:for-each></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("focus-position name should compile");

    let result = execute_program(
        &program,
        &source,
        "focus-position-computed-element-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("focus-position name should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "focus-position-computed-element-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out><e1>A</e1><e2>B</e2></out>");
}

#[test]
fn xslt10_variable_xsl_element_name_composes_static_text() {
    let source = parse_document(
        "memory:variable-computed-element.xml",
        b"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:variable-computed-element.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output method="xml" omit-xml-declaration="yes"/>
          <xsl:template match="/"><xsl:variable name="kind" select="'item'"/><out><xsl:element name="node-{$kind}"/></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 24,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("variable name AVT should compile");

    let result = execute_program(
        &program,
        &source,
        "variable-computed-element-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("variable name AVT should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "variable-computed-element-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out><node-item></node-item></out>");
}

#[test]
fn xslt10_source_variable_paths_supply_computed_names_but_temporary_trees_do_not() {
    let source = parse_document(
        "memory:source-variable-name-path.xml",
        br#"<doc><names><ElementType name="result"><AttributeType name="marker"/></ElementType></names></doc>"#,
        ParseLimits {
            max_events: 16,
            max_depth: 6,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:source-variable-name-path.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output method="xml" omit-xml-declaration="yes"/>
          <xsl:template match="/"><xsl:variable name="names" select="/doc/names"/><xsl:element name="{$names/ElementType/@name}"><xsl:attribute name="{$names/ElementType/AttributeType/@name}">kept</xsl:attribute></xsl:element></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("source-variable name paths should compile");
    let result = execute_program(
        &program,
        &source,
        "source-variable-name-path-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("source-variable name paths should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "source-variable-name-path-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");
    assert_eq!(serialized, "<result marker=\"kept\"></result>");

    let invalid = parse_document(
        "memory:temporary-variable-name-path.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:variable name="names"><ElementType name="result"/></xsl:variable><xsl:template match="/"><xsl:element name="{$names/ElementType/@name}"/></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 24,
            max_depth: 8,
        },
    )
    .expect("invalid stylesheet should remain well-formed XML");
    let invalid = Document::from_parsed(invalid).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&invalid)
        .expect("the variable kind is an invocation-time distinction");
    let failure = execute_program(
        &program,
        &source,
        "temporary-variable-name-path-request",
        &mut InvocationControl::unbounded(),
    )
    .expect_err("an XSLT 1.0 result-tree fragment cannot be navigated as a node-set");
    assert_eq!(failure.code, "XPTY0019");
    assert_eq!(failure.category, FailureCategory::Invalid);
}
