use super::super::execute_compiled_stylesheet_controlled_for_test;
use super::{
    CancellationToken, Document, InvocationControl, ParseLimits, ResourceLimits,
    ResourceSetBuilder, TransformSetBuilder, WorkDomain, WorkLimits, XML_LIMITS, compile_resource,
    execute_program, execute_transform_set, parse_document, policy, request, serialize_xml,
};

#[test]
fn xslt10_computed_attribute_for_each_concatenates_selected_string_values() {
    const SOURCE: &str = "urn:fastxslt:computed-attribute-for-each:source";
    const STYLESHEET: &str = "urn:fastxslt:computed-attribute-for-each:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:attribute name="joined"><xsl:for-each select="doc/a"><xsl:value-of select="."/></xsl:for-each></xsl:attribute></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><a>one</a><a>two</a></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("computed-attribute-for-each", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["computed-attribute-for-each"].serialized,
        "<out joined=\"onetwo\"></out>"
    );
}

#[test]
fn xslt10_computed_attribute_sequence_runs_text_producers_and_ignores_non_text_nodes() {
    const SOURCE: &str = "urn:fastxslt:computed-attribute-sequence:source";
    const STYLESHEET: &str = "urn:fastxslt:computed-attribute-sequence:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:attribute name="joined">prefix<ignored>bad</ignored><xsl:for-each select="doc/a"><xsl:apply-templates/></xsl:for-each>suffix</xsl:attribute></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><a>one</a><a>two</a></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("bounded XSLT 1.0 attribute sequence should compile");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("computed-attribute-sequence", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal())
        .expect("bounded XSLT 1.0 attribute sequence should execute");

    assert_eq!(
        results.by_request["computed-attribute-sequence"].serialized,
        "<out joined=\"prefixonetwosuffix\"></out>"
    );
}

#[test]
fn computed_attribute_context_strings_share_source_and_temporary_node_semantics() {
    const SOURCE: &str = "urn:fastxslt:computed-context-string:source";
    const STYLESHEET: &str = "urn:fastxslt:computed-context-string:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output omit-xml-declaration="yes"/>
      <xsl:variable name="temporary"><item>alpha<part>beta</part>gamma</item></xsl:variable>
      <xsl:template match="/"><out><xsl:apply-templates select="doc/item"/><xsl:apply-templates select="$temporary/item" mode="temporary"/></out></xsl:template>
      <xsl:template match="item"><source><xsl:attribute name="value"><xsl:value-of select="."/></xsl:attribute></source></xsl:template>
      <xsl:template match="item" mode="temporary"><temporary><xsl:attribute name="value"><xsl:value-of select="."/></xsl:attribute></temporary></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item>head<part>middle</part>tail</item></doc>".to_vec(),
        )
        .expect("admit computed-context source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit computed-context stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile computed context-string attributes");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("computed-context", "result", SOURCE))
        .expect("admit computed-context request");
    let results =
        execute_transform_set(builder.seal()).expect("execute computed context-string attributes");
    assert_eq!(
        results.by_request["computed-context"].serialized,
        "<out><source value=\"headmiddletail\"></source><temporary value=\"alphabetagamma\"></temporary></out>"
    );
}

#[test]
fn standalone_computed_attribute_reads_the_complete_context_string() {
    const SOURCE: &str = "urn:fastxslt:standalone-computed-context:source";
    const STYLESHEET: &str = "urn:fastxslt:standalone-computed-context:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output omit-xml-declaration="yes"/>
      <xsl:template match="/"><xsl:apply-templates select="doc/item"/></xsl:template>
      <xsl:template match="item"><xsl:copy><xsl:attribute name="value"><xsl:value-of select="."/></xsl:attribute></xsl:copy></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item>head<part>middle</part>tail</item></doc>".to_vec(),
        )
        .expect("admit standalone computed-context source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit standalone computed-context stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile standalone computed context-string attribute");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("standalone-computed-context", "result", SOURCE))
        .expect("admit standalone computed-context request");
    let results = execute_transform_set(builder.seal())
        .expect("execute standalone computed context-string attribute");
    assert_eq!(
        results.by_request["standalone-computed-context"].serialized,
        "<item value=\"headmiddletail\"></item>"
    );
}

#[test]
fn xslt10_copy_of_attribute_content_retains_only_copied_text_and_attribute_values() {
    const SOURCE: &str = "urn:fastxslt:computed-attribute-copy-of:source";
    const STYLESHEET: &str = "urn:fastxslt:computed-attribute-copy-of:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:attribute name="nodes"><xsl:copy-of select="doc/a/node()"/></xsl:attribute><xsl:attribute name="elements"><xsl:copy-of select="doc/a/b"/></xsl:attribute><xsl:attribute name="source-attribute"><xsl:copy-of select="doc/a/@mark"/></xsl:attribute></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><a mark='kept'>left<b>ignored</b>right</a></doc>".to_vec(),
        )
        .expect("admit computed-attribute copy-of source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit computed-attribute copy-of stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XSLT 1.0 computed-attribute copy-of recovery");
    let doc = Document::from_parsed(
        parse_document(
            SOURCE,
            "<doc><a mark='水'>é<b>ignored</b>ab</a></doc>".as_bytes(),
            XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let run = |control: &mut InvocationControl| {
        execute_compiled_stylesheet_controlled_for_test(&program, &doc, "attribute-copy", control)
    };
    for (limit, accepted) in [(0, 0), (3, 2), (6, 4)] {
        let mut limits = WorkLimits::unbounded();
        limits.result_text_bytes = limit;
        let mut control = InvocationControl::new(CancellationToken::new(), limits);
        assert!(run(&mut control).unwrap_err().contains("FXCT0002"));
        assert_eq!(control.consumed(WorkDomain::ResultTextByte), accepted);
    }
    let mut cancelled =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 1);
    assert!(run(&mut cancelled).unwrap_err().contains("FXCT0001"));
    assert_eq!(cancelled.consumed(WorkDomain::ResultTextByte), 2);
    let mut exact = WorkLimits::unbounded();
    exact.result_text_bytes = 7;
    let mut control = InvocationControl::new(CancellationToken::new(), exact);
    assert_eq!(
        run(&mut control).unwrap(),
        r#"<out nodes="éab" elements="" source-attribute="水"></out>"#
    );
    assert_eq!(control.consumed(WorkDomain::ResultTextByte), 7);

    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("computed-attribute-copy-of", "result", SOURCE))
        .expect("admit computed-attribute copy-of request");

    let results = execute_transform_set(builder.seal())
        .expect("execute XSLT 1.0 computed-attribute copy-of recovery");

    assert_eq!(
        results.by_request["computed-attribute-copy-of"].serialized,
        "<out nodes=\"leftright\" elements=\"\" source-attribute=\"kept\"></out>"
    );
}

#[test]
fn modern_copy_of_attribute_content_remains_explicitly_unsupported() {
    const STYLESHEET: &str = "urn:fastxslt:modern-computed-attribute-copy-of:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><out><xsl:attribute name="value"><xsl:copy-of select="doc/a/node()"/></xsl:attribute></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(1, 8_192, 8_192));
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit modern computed-attribute copy-of stylesheet");
    let snapshot = resources.seal();

    let failure = compile_resource(&snapshot, STYLESHEET)
        .expect_err("modern computed-attribute sequence construction remains unsupported");

    assert_eq!(failure.code, "FXST1033");
}

#[test]
fn xslt10_computed_attributes_count_typed_source_paths() {
    let source = parse_document(
        "memory:computed-attribute-count.xml",
        "<doc><section><item><child> one  <leaf/> two </child></item><simplesect><item> x 💡 </item></simplesect></section></doc>"
            .as_bytes(),
        ParseLimits {
            max_events: 20,
            max_depth: 6,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:computed-attribute-count.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:template match="doc"><out><xsl:for-each select="descendant::item"><n normalized-avt="{normalize-space(child)}"><xsl:attribute name="descendants"><xsl:value-of select="count(descendant::*)"/></xsl:attribute><xsl:attribute name="with-self"><xsl:value-of select="count(descendant-or-self::*)"/></xsl:attribute><xsl:attribute name="section-ancestors"><xsl:value-of select="count(ancestor::section | ancestor::simplesect)"/></xsl:attribute><xsl:attribute name="normalized-size"><xsl:value-of select="string-length(normalize-space(.))"/></xsl:attribute><xsl:attribute name="normalized"><xsl:value-of select="normalize-space(child)"/></xsl:attribute><xsl:value-of select="name((ancestor::section | ancestor::simplesect)[last()])"/></n></xsl:for-each></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 48,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("computed source-path counts should compile");

    let result = execute_program(
        &program,
        &source,
        "computed-attribute-count-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("computed source-path counts should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "computed-attribute-count-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(
        serialized,
        r#"<out><n normalized-avt="one two" descendants="2" with-self="3" section-ancestors="1" normalized-size="7" normalized="one two">section</n><n normalized-avt="" descendants="0" with-self="1" section-ancestors="2" normalized-size="3" normalized="">simplesect</n></out>"#
    );
}

#[test]
fn xslt10_computed_attribute_counts_its_local_source_path_variable() {
    const SOURCE: &str = "urn:fastxslt:computed-attribute-local-count:source";
    const STYLESHEET: &str = "urn:fastxslt:computed-attribute-local-count:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:attribute name="count"><xsl:variable name="selected" select="doc/item"/><xsl:value-of select="count($selected)"/></xsl:attribute></out></xsl:template></xsl:stylesheet>"#;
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
        .add(request("computed-attribute-local-count", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["computed-attribute-local-count"].serialized,
        "<out count=\"3\"></out>"
    );
}

#[test]
fn computed_scalar_attribute_charges_result_text_before_retention() {
    use super::ResultNode;

    let source = Document::from_parsed(
        parse_document(
            "urn:source",
            b"<r><a>  abcdefghijkl  </a><a/><a/><a/><a/><a/><a/><a/><a/><a/></r>",
            XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for (binding, constructor, expected) in [
        ("", r#"<xsl:number value="12" format="001"/>"#, "012"),
        ("", r#"<xsl:number value="12" format="«001»"/>"#, "«012»"),
        ("", r#"<xsl:number level="single" count="missing"/>"#, ""),
        ("", r#"<xsl:value-of select="count(r/a)"/>"#, "10"),
        (
            "",
            r#"<xsl:value-of select="count(r/a | r/missing)"/>"#,
            "10",
        ),
        ("", r#"<xsl:value-of select="count(r/missing)"/>"#, "0"),
        (
            "",
            r#"<xsl:variable name="nodes" select="r/a"/><xsl:value-of select="count($nodes)"/>"#,
            "10",
        ),
        (
            r#"<xsl:variable name="nodes" select="r/a"/>"#,
            r#"<xsl:value-of select="count($nodes)"/>"#,
            "10",
        ),
        (
            "",
            r#"<xsl:value-of select="string-length(normalize-space(.))"/>"#,
            "12",
        ),
    ] {
        let stylesheet = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:template match="/">{binding}<out><xsl:attribute name="id">{constructor}</xsl:attribute></out></xsl:template></xsl:stylesheet>"#
        );
        let document = Document::from_parsed(
            parse_document("urn:sheet", stylesheet.as_bytes(), XML_LIMITS).unwrap(),
        )
        .unwrap();
        let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&document)
            .expect("compile computed number attribute");
        let run = |control: &mut InvocationControl| {
            execute_program(&program, &source, "number-attribute", control)
        };
        let limited = |cap| {
            InvocationControl::new(
                CancellationToken::new(),
                WorkLimits {
                    result_text_bytes: cap,
                    ..WorkLimits::unbounded()
                },
            )
        };
        if !expected.is_empty() {
            for limit in [0, expected.len() - 1] {
                let error = run(&mut limited(limit)).unwrap_err();
                assert_eq!(error.code, "FXCT0002");
                assert_eq!(error.work_domain, Some(WorkDomain::ResultTextByte));
                assert_eq!(error.request_id.as_deref(), Some("number-attribute"));
            }
            let mut cancelled =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 0);
            let error = run(&mut cancelled).unwrap_err();
            assert_eq!(error.code, "FXCT0001");
            assert_eq!(error.work_domain, Some(WorkDomain::ResultTextByte));
        }
        let mut exact = limited(expected.len());
        let result = run(&mut exact).expect("fresh invocation retains the attribute");
        let [
            ResultNode::Element {
                attributes,
                children,
                ..
            },
        ] = result.children.as_slice()
        else {
            panic!("expected one result element");
        };
        let [attribute] = attributes.as_slice() else {
            panic!("expected one attribute");
        };
        assert_eq!(attribute.name.local, "id");
        assert_eq!(attribute.value, expected);
        assert!(children.is_empty());
        assert_eq!(exact.consumed(WorkDomain::ResultTextByte), expected.len());
    }
}

#[test]
fn retained_focus_attributes_charge_all_decimal_digits() {
    let source = Document::from_parsed(
        parse_document(
            "urn:focus",
            b"<r><a/><a/><a/><a/><a/><a/><a/><a/><a/><a/></r>",
            XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for body in [
        r#"<v i="{position()}" n="{last()}"/>"#,
        r#"<v><xsl:attribute name="i"><xsl:value-of select="position()"/></xsl:attribute><xsl:attribute name="n"><xsl:value-of select="last()"/></xsl:attribute></v>"#,
    ] {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:for-each select="r/a">{body}</xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let style = Document::from_parsed(
            parse_document("urn:style", sheet.as_bytes(), XML_LIMITS).unwrap(),
        )
        .unwrap();
        let program =
            crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style).unwrap();
        let run = |control: &mut InvocationControl| {
            execute_compiled_stylesheet_controlled_for_test(&program, &source, "digits", control)
        };
        let mut measure = InvocationControl::unbounded();
        let actual = run(&mut measure).unwrap();
        assert!(actual.ends_with(r#"<v i="10" n="10"></v>"#), "{actual}");
        let domain = WorkDomain::ResultTextByte;
        assert_eq!(measure.consumed(domain), 31, "{body}");
        let mut short = WorkLimits::unbounded();
        short.result_text_bytes = 30;
        let mut denied = InvocationControl::new(CancellationToken::new(), short);
        assert!(run(&mut denied).unwrap_err().contains("FXCT0002"));
        assert_eq!(denied.consumed(domain), 29);
        let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 19);
        assert!(run(&mut cancelled).unwrap_err().contains("FXCT0001"));
        short.result_text_bytes = 31;
        assert_eq!(
            run(&mut InvocationControl::new(CancellationToken::new(), short)).unwrap(),
            actual
        );
    }
}

#[test]
fn source_attribute_avts_charge_retained_utf8_before_allocation() {
    for (expr, expected) in [
        ("concat(@a,@b)", "西abc西"),
        ("starts-with(@a,@b)", "true"),
        ("starts-with(@b,@a)", "false"),
        ("@n - 1", "-10"),
        ("@one - 1", "0"),
    ] {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output omit-xml-declaration="yes"/><xsl:template match="doc"><out z="α{{{expr}}}雪"/></xsl:template></xsl:stylesheet>"#
        );
        let doc = |xml: &str| {
            Document::from_parsed(parse_document("urn:test", xml.as_bytes(), XML_LIMITS).unwrap())
                .unwrap()
        };
        let source = doc(r#"<doc a="西abc" b="西" n="-9" one="1"/>"#);
        let program =
            crate::compile::golden_stylesheet_experiment::compile_stylesheet(&doc(&sheet)).unwrap();
        let run = |control: &mut InvocationControl| {
            execute_compiled_stylesheet_controlled_for_test(&program, &source, "avt", control)
        };
        let domain = WorkDomain::ResultTextByte;
        let bytes = format!("α{expected}雪").len();
        let mut measure = InvocationControl::unbounded();
        let output = run(&mut measure).unwrap();
        assert_eq!(output, format!(r#"<out z="α{expected}雪"></out>"#));
        assert_eq!(measure.consumed(domain), bytes, "{expr}");
        let mut limits = WorkLimits::unbounded();
        limits.result_text_bytes = bytes - 1;
        let mut short = InvocationControl::new(CancellationToken::new(), limits);
        assert!(run(&mut short).unwrap_err().contains("FXCT0002"));
        assert_eq!(short.consumed(domain), 0);
        let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 0);
        assert!(run(&mut cancelled).unwrap_err().contains("FXCT0001"));
        limits.result_text_bytes = bytes;
        assert_eq!(
            run(&mut InvocationControl::new(
                CancellationToken::new(),
                limits
            ))
            .unwrap(),
            output
        );
    }
}

#[test]
fn source_path_avts_visit_and_retain_only_the_first_selected_string() {
    let doc = |xml: &str| {
        Document::from_parsed(parse_document("urn:test", xml.as_bytes(), XML_LIMITS).unwrap())
            .unwrap()
    };
    let source = doc("<doc><v>西<x>β</x></v><v>ignored</v><w>last</w></doc>");
    for (avt, expected, visits) in [
        ("α{v}雪", "α西β雪", 4),
        ("α{missing}雪", "α雪", 0),
        ("{v}:{w|v}", "西β:西β", 8),
        ("{v}-{1 + 2}", "西β-3", 4),
    ] {
        assert_path_attribute(&source, &format!(r#"<out z="{avt}"/>"#), expected, visits);
    }
}

#[test]
fn path_avt_pi_target_is_charged_only_by_its_constructor() {
    let doc = |xml: &str| {
        Document::from_parsed(parse_document("urn:test", xml.as_bytes(), XML_LIMITS).unwrap())
            .unwrap()
    };
    let source = doc("<doc><v>target</v></doc>");
    let sheet = doc(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output omit-xml-declaration="yes"/><xsl:template match="doc"><xsl:processing-instruction name="{v}"/></xsl:template></xsl:stylesheet>"#,
    );
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&sheet).unwrap();
    let mut limits = WorkLimits::unbounded();
    limits.result_text_bytes = "target".len();
    let mut exact = InvocationControl::new(CancellationToken::new(), limits);
    let output =
        execute_compiled_stylesheet_controlled_for_test(&program, &source, "pi", &mut exact)
            .unwrap();
    assert_eq!(output, "<?target?>");
    assert_eq!(exact.consumed(WorkDomain::ResultTextByte), "target".len());
    assert_eq!(exact.consumed(WorkDomain::XdmStringValueNode), 2);
}

#[test]
fn attribute_iteration_and_path_comparison_charge_visits_and_retained_bytes() {
    let doc = |xml: &str| {
        Document::from_parsed(parse_document("urn:test", xml.as_bytes(), XML_LIMITS).unwrap())
            .unwrap()
    };
    let source = doc("<doc><v>西<x>β</x></v><v>last</v></doc>");
    for (body, expected, visits) in [
        (
            r#"<out><xsl:attribute name="z"><xsl:for-each select="v"><xsl:value-of select="."/></xsl:for-each></xsl:attribute></out>"#,
            "西βlast",
            6,
        ),
        (r#"<out z="{v='西β'}"/>"#, "true", 4),
        (r#"<out z="{v!='西β'}"/>"#, "true", 6),
        (r#"<out z="{v='西'}"/>"#, "false", 6),
        (r#"<out z="{missing!='anything'}"/>"#, "false", 0),
    ] {
        assert_path_attribute(&source, body, expected, visits);
    }
}

fn assert_path_attribute(source: &Document, body: &str, expected: &str, visits: usize) {
    let sheet = format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output omit-xml-declaration="yes"/><xsl:template match="doc">{body}</xsl:template></xsl:stylesheet>"#
    );
    let document =
        Document::from_parsed(parse_document("urn:sheet", sheet.as_bytes(), XML_LIMITS).unwrap())
            .unwrap();
    let program =
        crate::compile::golden_stylesheet_experiment::compile_stylesheet(&document).unwrap();
    let run = |control: &mut InvocationControl| {
        execute_compiled_stylesheet_controlled_for_test(&program, source, "avt", control)
    };
    let mut limits = WorkLimits::unbounded();
    limits.result_text_bytes = expected.len() - 1;
    assert!(
        run(&mut InvocationControl::new(
            CancellationToken::new(),
            limits
        ))
        .unwrap_err()
        .contains("FXCT0002")
    );
    limits.result_text_bytes += 1;
    if visits > 0 {
        limits.xdm_string_value_nodes = visits - 1;
        assert!(
            run(&mut InvocationControl::new(
                CancellationToken::new(),
                limits
            ))
            .unwrap_err()
            .contains("FXCT0002")
        );
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XdmStringValueNode, 2);
        assert!(run(&mut cancelled).unwrap_err().contains("FXCT0001"));
    }
    limits.xdm_string_value_nodes = visits;
    let mut exact = InvocationControl::new(CancellationToken::new(), limits);
    assert_eq!(
        run(&mut exact).unwrap(),
        format!(r#"<out z="{expected}"></out>"#)
    );
    assert_eq!(exact.consumed(WorkDomain::ResultTextByte), expected.len());
    assert_eq!(exact.consumed(WorkDomain::XdmStringValueNode), visits);
}

#[test]
fn context_name_pi_target_charges_only_the_final_copy() {
    let doc = |xml: &str| {
        Document::from_parsed(parse_document("urn:test", xml.as_bytes(), XML_LIMITS).unwrap())
            .unwrap()
    };
    let source = doc("<target/>");
    let sheet = doc(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output omit-xml-declaration="yes"/><xsl:template match="target"><xsl:processing-instruction name="{name()}"/></xsl:template></xsl:stylesheet>"#,
    );
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&sheet).unwrap();
    let mut limits = WorkLimits::unbounded();
    limits.result_text_bytes = "target".len();
    let mut exact = InvocationControl::new(CancellationToken::new(), limits);
    assert_eq!(
        execute_compiled_stylesheet_controlled_for_test(&program, &source, "pi", &mut exact)
            .unwrap(),
        "<?target?>"
    );
    assert_eq!(exact.consumed(WorkDomain::ResultTextByte), "target".len());
}
