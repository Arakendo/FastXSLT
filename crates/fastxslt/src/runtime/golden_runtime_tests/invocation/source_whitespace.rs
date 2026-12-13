use super::{
    BTreeMap, Document, ExpandedName, InvocationControl, MultipleMatchPolicy, ParseLimits,
    ResourceLimits, ResourceSetBuilder, ResultNode, TransformSetBuilder, WhitespaceRepresentation,
    compile_resource, execute_program, execute_program_with_parameters_using,
    execute_transform_set, parse_document, policy, request, serialize_xml,
};

#[test]
fn one_prepared_source_supports_preserving_and_stripping_stylesheets_without_mutation() {
    let parsed_source = parse_document(
        "memory:shared-source.xml",
        b"<root>  <a>A</a>\n  <b>B</b>  </root>",
        ParseLimits {
            max_events: 64,
            max_depth: 8,
        },
    )
    .expect("shared source should parse");
    let source = Document::from_parsed(parsed_source).expect("shared source should prepare");
    let compile = |identity: &str, declaration: &str| {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="3.0">{declaration}<xsl:template match="/"><out><xsl:value-of select="."/></out></xsl:template></xsl:stylesheet>"#
        );
        let parsed = parse_document(
            identity,
            xml.as_bytes(),
            ParseLimits {
                max_events: 64,
                max_depth: 8,
            },
        )
        .expect("stylesheet should parse");
        let document = Document::from_parsed(parsed).expect("stylesheet XDM should build");
        crate::compile::golden_stylesheet_experiment::compile_stylesheet(&document)
            .expect("stylesheet should compile")
    };
    let preserving = compile("memory:preserving.xsl", "");
    let stripping = compile("memory:stripping.xsl", r#"<xsl:strip-space elements="*"/>"#);

    let execute = |program: &crate::xslt::golden_semantics_experiment::StylesheetProgram,
                   request_id: &str| {
        let mut control = InvocationControl::unbounded();
        execute_program(program, &source, request_id, &mut control)
            .expect("shared prepared source should execute")
    };
    let preserved = execute(&preserving, "preserving-request");
    let stripped = execute(&stripping, "stripping-request");
    let mut reference_control = InvocationControl::unbounded();
    let reference = execute_program_with_parameters_using(
        &stripping,
        &source,
        &BTreeMap::new(),
        MultipleMatchPolicy::UseLast,
        "stripping-reference-request",
        WhitespaceRepresentation::CompleteReference,
        None,
        None,
        &mut reference_control,
    )
    .expect("complete reference should execute");

    assert_eq!(
        preserved.children,
        [ResultNode::Element {
            name: ExpandedName {
                namespace: None,
                local: "out".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: Vec::new(),
            children: vec![ResultNode::Text("  A\n  B  ".to_owned())],
        }]
    );
    assert_eq!(
        stripped.children,
        [ResultNode::Element {
            name: ExpandedName {
                namespace: None,
                local: "out".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: Vec::new(),
            children: vec![ResultNode::Text("AB".to_owned())],
        }]
    );
    assert_eq!(stripped, reference);
    assert_eq!(source.string_value(source.document_node()), "  A\n  B  ");

    std::thread::scope(|scope| {
        let preserving_run = scope.spawn(|| {
            for iteration in 0..100 {
                assert_eq!(
                    execute(&preserving, &format!("concurrent-preserve-{iteration}")),
                    preserved
                );
            }
        });
        let stripping_run = scope.spawn(|| {
            for iteration in 0..100 {
                assert_eq!(
                    execute(&stripping, &format!("concurrent-strip-{iteration}")),
                    stripped
                );
            }
        });
        preserving_run
            .join()
            .expect("preserving worker should join");
        stripping_run.join().expect("stripping worker should join");
    });
    assert_eq!(source.string_value(source.document_node()), "  A\n  B  ");
}

#[test]
fn xslt10_mixed_whitespace_rules_preserve_exact_names_over_strip_all() {
    let parsed_source = parse_document(
        "memory:mixed-whitespace.xml",
        b"<root> <kept> </kept> <stripped> </stripped> </root>",
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("mixed whitespace source should parse");
    let source = Document::from_parsed(parsed_source).expect("source XDM should build");
    let parsed_stylesheet = parse_document(
        "memory:mixed-whitespace.xsl",
        br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:preserve-space elements="kept"/><xsl:strip-space elements="*"/><xsl:template match="/"><out><xsl:copy-of select="root"/></out></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 64,
            max_depth: 8,
        },
    )
    .expect("mixed whitespace stylesheet should parse");
    let stylesheet = Document::from_parsed(parsed_stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("mixed whitespace rules should compile");

    let actual = execute_program(
        &program,
        &source,
        "mixed-whitespace-view",
        &mut InvocationControl::unbounded(),
    )
    .expect("mixed whitespace view should execute");
    let reference = execute_program_with_parameters_using(
        &program,
        &source,
        &BTreeMap::new(),
        MultipleMatchPolicy::UseLast,
        "mixed-whitespace-reference",
        WhitespaceRepresentation::CompleteReference,
        None,
        None,
        &mut InvocationControl::unbounded(),
    )
    .expect("mixed whitespace reference should execute");
    assert_eq!(actual, reference);
    let serialized = serialize_xml(
        &actual,
        &program.output,
        "mixed-whitespace-view",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("mixed whitespace result should serialize");

    assert_eq!(
        serialized,
        "<out><root><kept> </kept><stripped></stripped></root></out>"
    );
    assert_eq!(
        source.string_value(source.document_node()),
        "     ",
        "the prepared source must remain unchanged"
    );
}

#[test]
fn xslt10_namespace_wildcard_whitespace_rules_preserve_exact_name_priority() {
    let parsed_source = parse_document(
        "memory:namespace-wildcard-whitespace.xml",
        br#"<root xmlns:n="urn:n" xmlns:o="urn:other"> <n:drop> </n:drop> <n:keep> </n:keep> <o:keep> </o:keep> </root>"#,
        ParseLimits {
            max_events: 48,
            max_depth: 8,
        },
    )
    .expect("namespace wildcard source should parse");
    let source = Document::from_parsed(parsed_source).expect("source XDM should build");
    let parsed_stylesheet = parse_document(
        "memory:namespace-wildcard-whitespace.xsl",
        br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:n="urn:n"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:preserve-space elements="n:keep"/><xsl:strip-space elements="n:*"/><xsl:template match="/"><out><xsl:copy-of select="root"/></out></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 64,
            max_depth: 8,
        },
    )
    .expect("namespace wildcard stylesheet should parse");
    let stylesheet = Document::from_parsed(parsed_stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("namespace wildcard whitespace rules should compile");

    let actual = execute_program(
        &program,
        &source,
        "namespace-wildcard-whitespace-view",
        &mut InvocationControl::unbounded(),
    )
    .expect("namespace wildcard whitespace view should execute");
    let reference = execute_program_with_parameters_using(
        &program,
        &source,
        &BTreeMap::new(),
        MultipleMatchPolicy::UseLast,
        "namespace-wildcard-whitespace-reference",
        WhitespaceRepresentation::CompleteReference,
        None,
        None,
        &mut InvocationControl::unbounded(),
    )
    .expect("namespace wildcard whitespace reference should execute");
    assert_eq!(actual, reference);
    let serialized = serialize_xml(
        &actual,
        &program.output,
        "namespace-wildcard-whitespace-view",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("namespace wildcard whitespace result should serialize");

    assert!(serialized.contains("<n:drop></n:drop>"));
    assert!(serialized.contains("<n:keep> </n:keep>"));
    assert!(serialized.contains("<o:keep> </o:keep>"));
    assert_eq!(source.string_value(source.document_node()), "       ");
}

#[test]
fn xslt10_exact_preserve_and_first_text_string_length_compose() {
    const SOURCE: &str = "urn:fastxslt:preserve-string-length:source";
    const STYLESHEET: &str = "urn:fastxslt:preserve-string-length:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<foo><book>  lala  </book><book> rocks</book><book>foo  </book><book>\t</book></foo>"
                .to_vec(),
        )
        .expect("admit preserve source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:preserve-space elements="book"/><xsl:template match="//book"><xsl:value-of select="string-length(string(text()))"/><xsl:text>,</xsl:text></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit preserve stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile exact preserve and first-text string length");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("preserve-string-length", "result", SOURCE))
        .expect("admit preserve request");

    let results = execute_transform_set(builder.seal())
        .expect("execute exact preserve and first-text string length");
    assert_eq!(
        results.by_request["preserve-string-length"].serialized,
        "8,6,5,1,"
    );
}

#[test]
fn xslt10_literal_document_child_uses_invocation_owned_whitespace_view() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTRA: &str = "https://example.test/job/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:strip-space elements="*"/><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="document('extra.xml')/external"/></out></xsl:template><xsl:template match="value"><xsl:value-of select="."/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(
            EXTRA,
            b"<external>  <value>sealed</value>  </external>".to_vec(),
        )
        .expect("admit sealed supplemental document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile whitespace-filtered literal document-child dispatch");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("document-child-whitespace", "result", SOURCE))
        .expect("admit document-child request");

    let results = execute_transform_set(builder.seal())
        .expect("execute whitespace-filtered literal document-child dispatch");
    assert_eq!(
        results.by_request["document-child-whitespace"].serialized,
        "<out>sealed</out>"
    );
}
