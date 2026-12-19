//! Caller and matched-template focus in parameter transport.
use super::*;

const FOCUS: &str = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="doc"><xsl:apply-templates select="a"/></xsl:template>
<xsl:template match="a"><xsl:apply-templates select="b">
<xsl:with-param name="a.pos" select="position()"/>
<xsl:with-param name="a.size" select="last()"/>
</xsl:apply-templates></xsl:template>
<xsl:template match="b">
<xsl:param name="a.pos" select="'missing'"/>
<xsl:param name="a.size" select="'none'"/>[<xsl:value-of select="$a.pos"/>/<xsl:value-of select="$a.size"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>]</xsl:template>
</xsl:stylesheet>"#;

fn check_focus(sheet: &str, src: &str, expected: &str) {
    let input = source_numbers::input(src);
    for profile in [false, true] {
        source_arithmetic::measured_controls(
            &compiler_program(sheet, profile),
            &input,
            expected,
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::ResultTextByte,
                WorkDomain::XsltInstruction,
            ],
        );
    }
}

#[test]
fn arguments_capture_focus_before_dispatch() {
    check_focus(
        FOCUS,
        "<doc><a><b/><b/><b/></a><a><b/></a></doc>",
        "[1/2:1/3][1/2:2/3][1/2:3/3][2/2:1/1]",
    );
    for bad in [
        FOCUS.replacen("position()", "position()+1", 1),
        FOCUS.replace("select=\"b\"", "select=\"*\""),
        FOCUS.replace("select=\"b\"", "select=\"b\" mode=\"m\""),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn child_defaults_use_matched_focus_only_when_omitted() {
    let supplied = FOCUS
        .replace("'missing'", "pos-bad")
        .replace("'none'", "last-bad");
    let src = "<doc><a><b><pos-bad>X</pos-bad><pos-bad>Y</pos-bad></b><b><last-bad>Z</last-bad></b></a></doc>";
    check_focus(&supplied, src, "[1/1:1/2][1/1:2/2]");
    let omitted = supplied.replace(
        &supplied[supplied.find("<xsl:with-param").unwrap()
            ..supplied.find("</xsl:apply-templates>").unwrap()],
        "",
    );
    check_focus(&omitted, src, "[X/:1/2][/Z:2/2]");
    for path in ["pos-bad[1]", "child/pos-bad", "@pos-bad", "p:pos-bad", "Ã©"] {
        let bad = omitted.replace("pos-bad", path);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    for bad in [
        omitted.replace("match=\"b\"", "name=\"b\""),
        omitted.replace("version=\"1.0\"", "version=\"2.0\""),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn quoted_numeric_arguments_preserve_string_type_and_spelling() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="doc"><xsl:apply-templates select="a"><xsl:with-param name="n" select="'2'"/></xsl:apply-templates></xsl:template>
<xsl:template match="a"><xsl:param name="n" select="'missing'"/>[<xsl:value-of select="$n"/>:<xsl:value-of select="item[$n]"/>]</xsl:template>
</xsl:stylesheet>"#;
    let src = "<doc><a><item>A</item><item>B</item></a></doc>";
    for (arg, want) in [
        ("'2'", "[2:A]"),
        ("'0'", "[0:A]"),
        ("&quot;002&quot;", "[002:A]"),
        ("2", "[2:B]"),
    ] {
        check_focus(&sheet.replace("'2'", arg), src, want);
    }
    for (arg, want) in [(" '002' ", "[002:A]"), ("'1' + '1'", "[2:B]")] {
        source_arithmetic::measured_controls(
            &compiler_program(&sheet.replace("'2'", arg), false),
            &source_numbers::input(src),
            want,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultTextByte],
        );
    }
}

#[test]
fn integer_defaults_keep_numeric_predicate_semantics() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="doc"><xsl:apply-templates select="a"/></xsl:template>
<xsl:template match="a"><xsl:param name="n" select="2"/>[<xsl:value-of select="item[$n]"/>]</xsl:template>
</xsl:stylesheet>"#;
    let src = "<doc><a><item>first</item><item>second</item></a><a><item>only</item></a></doc>";
    check_focus(sheet, src, "[second][]");
    let supplied = sheet.replace(r#"<xsl:apply-templates select="a"/>"#,r#"<xsl:apply-templates select="a"><xsl:with-param name="n" select="'2'"/></xsl:apply-templates>"#);
    check_focus(&supplied, src, "[first][only]");
    for value in ["0", "-1", "2.5", "1+1", "1234567890123456"] {
        let bad = sheet.replace("select=\"2\"", &format!("select=\"{value}\""));
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn rooted_element_argument_uses_source_root_without_granting_iteration() {
    let read = r#"<xsl:value-of select="$_values"/>"#;
    let sheet = node_set_comparisons::named_attribute_sheet("/doc/a/b/c", read);
    check_focus(
        &sheet,
        "<doc><doc><a><b><c>relative</c></b></a></doc><a><b><c>first</c><c>second</c></b></a></doc>",
        "[first]",
    );
    check_focus(&sheet, "<doc><a><b/></a></doc>", "[]");
    for path in [
        "/doc/a/b",
        "/doc/a/b/c/d",
        "/doc/*/b/c",
        "/doc/a/b/c[1]",
        "/doc/a/b/é",
    ] {
        let bad = node_set_comparisons::named_attribute_sheet(path, read);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    let iteration = sheet.replace(
        read,
        r#"<xsl:for-each select="$_values"><xsl:value-of select="."/></xsl:for-each>"#,
    );
    assert_eq!(
        selected(&[(PRINCIPAL, &iteration)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn bound_child_attributes_use_first_present_value_in_document_order() {
    let sheet = node_set_comparisons::named_attribute_sheet(
        "/doc/a/b/c",
        r#"<xsl:value-of select="$_values/place/@country"/>"#,
    );
    check_focus(
        &sheet,
        "<doc><a><b><c><place city='X'/></c></b></a></doc>",
        "[]",
    );
    check_focus(&sheet, "<doc/>", "[]");
    let src = "<doc xmlns:p='urn:p'><a><b><c><place p:country='wrong'/><p:place country='wrong'/></c><c><place country='first'/></c><c><place country='second'/></c></b></a></doc>";
    check_focus(&sheet, src, "[first]");
    for profile in [false, true] {
        let program = compiler_program(&sheet.replace("/doc/a/b/c", "'scalar'"), profile);
        let failure = execute(
            &program,
            &source_numbers::input(src),
            "scalar",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(failure.contains("XPTY0019"), "{failure}");
    }
    let unbound = sheet.replace("$_values", "$unknown");
    assert_eq!(
        selected(&[(PRINCIPAL, &unbound)]).unwrap_err().code,
        "XPST0008"
    );
    for path in [
        "*/@country",
        "place/@*",
        "place[1]/@country",
        "place/sub/@country",
        "place/@p:country",
    ] {
        let bad = sheet.replace("place/@country", path);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn global_parameters_use_document_focus_unless_supplied() {
    use crate::runtime::golden_runtime_experiment::{
        MultipleMatchPolicy, execute_program_with_parameters, runtime_context::InvocationParameter,
        serialize_xml,
    };
    use crate::xdm::atomic_value_experiment::AtomicValue;
    use std::collections::BTreeMap;
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="xml" omit-xml-declaration="yes"/>
<xsl:param name="size" select="count(*)"/>
<xsl:template match="doc"><out><xsl:value-of select="$size"/></out></xsl:template>
</xsl:stylesheet>"#;
    let comments = sheet.replace("count(*)", "comment()");
    let source = source_numbers::input("<!--outside--><doc><a/><b/><c/></doc><!--after-->");
    let supplied = BTreeMap::from([(
        "size".to_owned(),
        InvocationParameter {
            value: AtomicValue::string("host").into(),
            tunnel: false,
        },
    )]);
    for (sheet, expected) in [
        (sheet, "<out>1</out>"),
        (comments.as_str(), "<out>outside</out>"),
    ] {
        for profile in [false, true] {
            let program = compiler_program(sheet, profile);
            let mut control = InvocationControl::unbounded();
            let result = execute_program_with_parameters(
                &program,
                &source,
                &supplied,
                MultipleMatchPolicy::UseLast,
                "override",
                &mut control,
            )
            .unwrap();
            assert_eq!(
                serialize_xml(&result, &program.output, "override", 1024, &mut control).unwrap(),
                "<out>host</out>"
            );
            source_arithmetic::measured_controls(
                &program,
                &source,
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::ResultTextByte,
                    WorkDomain::XsltInstruction,
                ],
            );
        }
    }
    let text = comments
        .replace("<out>", "<out>[")
        .replace("</out>", "]</out>");
    check_focus(
        &text,
        "<doc><!--inside--></doc><!--after-->",
        "<out>[after]</out>",
    );
    check_focus(&text, "<doc><!--inside--></doc>", "<out>[]</out>");
    for bad in [
        comments.replace("comment()", "//comment()"),
        comments.replace("comment()", "processing-instruction()"),
        comments.replace("comment()", "text()"),
        sheet.replace("count(*)", "count(doc)"),
        sheet.replace("xsl:param", "xsl:variable"),
        sheet.replace("<xsl:param", r#"<xsl:param name="other"/><xsl:param"#),
        sheet.replace("version=\"1.0\"", "version=\"2.0\""),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn matched_parameter_folds_literal_substring_before_only() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="doc"><xsl:apply-templates select="a"/></xsl:template>
<xsl:template match="a"><xsl:param name="s" select="substring-before('西,東,北',',')"/>[<xsl:value-of select="$s"/>]</xsl:template>
</xsl:stylesheet>"#;
    let src = "<doc><a/></doc>";
    check_focus(sheet, src, "[西]");
    for delimiter in ["'z'", "''"] {
        check_focus(
            &sheet.replace(",',')", &format!(",{delimiter})")),
            src,
            "[]",
        );
    }
    let supplied = sheet.replace(r#"<xsl:apply-templates select="a"/>"#,
        r#"<xsl:apply-templates select="a"><xsl:with-param name="s" select="'override'"/></xsl:apply-templates>"#);
    check_focus(&supplied, src, "[override]");
    for bad in [
        sheet.replace(",',')", ",@delim)"),
        sheet.replace("substring-before", "substring-after"),
        sheet.replace("substring-before", "contains"),
        sheet.replace("match=\"a\"", "name=\"a\""),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn equality_of_bound_variables_keeps_xpath_types() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/><xsl:variable name="empty"/>
<xsl:template match="/"><xsl:apply-templates select="doc"/></xsl:template>
<xsl:template match="doc"><xsl:param name="x" select="substring-before('a','z')"/>[<xsl:value-of select="$x=$empty"/>]</xsl:template>
</xsl:stylesheet>"#;
    check_focus(sheet, "<doc/>", "[true]");
    let pair = sheet
        .replace(r#"<xsl:variable name="empty"/>"#, "")
        .replace("substring-before('a','z')", "'02'")
        .replace(
            "[<xsl:value-of",
            r#"<xsl:param name="empty" select="2"/>[<xsl:value-of"#,
        );
    check_focus(&pair, "<doc/>", "[true]");
    check_focus(
        &pair.replace("select=\"2\"", "select=\"'2'\""),
        "<doc/>",
        "[false]",
    );
    let nodes = pair
        .replace("'02'", "a")
        .replace("select=\"2\"", "select=\"b\"");
    check_focus(
        &nodes,
        "<doc><a>x</a><a>y</a><b>z</b><b>y</b></doc>",
        "[true]",
    );
    check_focus(&nodes, "<doc/>", "[false]");
    for profile in [false, true] {
        source_arithmetic::measured_controls(
            &compiler_program(&nodes, profile),
            &source_numbers::input("<doc><a>x</a><b>y</b></doc>"),
            "[false]",
            &[WorkDomain::XPathOperation],
        );
    }
    for expr in ["$unknown=$empty", "$x=$unknown"] {
        let bad = sheet.replace("$x=$empty", expr);
        assert_eq!(selected(&[(PRINCIPAL, &bad)]).unwrap_err().code, "XPST0008");
    }
    for expr in ["$x!=$empty", "$x=string($empty)"] {
        let bad = sheet.replace("$x=$empty", expr);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

const ATTRIBUTE_DEFAULTS: &str = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="/"><xsl:apply-templates select="*"/></xsl:template>
<xsl:template match="*"><xsl:param name="first" select="@id"/>[<xsl:value-of select="$first"/>:<xsl:call-template name="show"/>]<xsl:apply-templates select="*"/></xsl:template>
<xsl:template name="show"><xsl:param name="first" select="@id"/><xsl:value-of select="$first"/></xsl:template>
</xsl:stylesheet>"#;

#[test]
fn attribute_parameter_defaults_follow_each_callers_element() {
    let src = "<doc id='root' xmlns:p='urn:p'><item p:id='ignored'/><item id='next'/></doc>";
    check_focus(ATTRIBUTE_DEFAULTS, src, "[root:root][:][next:next]");
    let supplied = ATTRIBUTE_DEFAULTS.replacen(r#"<xsl:apply-templates select="*"/>"#,r#"<xsl:apply-templates select="*"><xsl:with-param name="first" select="'explicit'"/></xsl:apply-templates>"#,1)
        .replace(r#"<xsl:call-template name="show"/>"#,r#"<xsl:call-template name="show"><xsl:with-param name="first" select="'named'"/></xsl:call-template>"#);
    check_focus(&supplied, src, "[explicit:named][:named][next:named]");
    for bad in ["@*", "@p:id", "@id[1]", "child/@id", "@é"] {
        let sheet = ATTRIBUTE_DEFAULTS.replace("@id", bad);
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn second_parameter_reads_bound_first_in_both_call_styles() {
    let sheet = ATTRIBUTE_DEFAULTS
        .replace(
            r#"select="@id"/>"#,
            r#"select="@id"/><xsl:param name="second" select="$first"/>"#,
        )
        .replace(
            r#"<xsl:value-of select="$first"/>"#,
            r#"<xsl:value-of select="$first"/>/<xsl:value-of select="$second"/>"#,
        );
    let src = "<doc id='A'><a/><b id='B'/></doc>";
    check_focus(&sheet, src, "[A/A:A/A][/:/][B/B:B/B]");
    for (name, expected) in [("first", "[X/X:X/X]"), ("second", "[A/X:A/X]")] {
        let arg = format!(r#"<xsl:with-param name="{name}" select="'X'"/>"#);
        let supplied = sheet
            .replacen(
                r#"<xsl:apply-templates select="*"/>"#,
                &format!(r#"<xsl:apply-templates select="*">{arg}</xsl:apply-templates>"#),
                1,
            )
            .replace(
                r#"<xsl:call-template name="show"/>"#,
                &format!(r#"<xsl:call-template name="show">{arg}</xsl:call-template>"#),
            );
        check_focus(&supplied, "<doc id='A'/>", expected);
    }
    for bad in [
        sheet.replace("@id", "$second"),
        sheet.replace("@id", "'literal'"),
        sheet.replace(
            r#"name="second" select="$first""#,
            r#"name="second" select="$second""#,
        ),
        sheet.replace(
            r#"name="second" select="$first"/>"#,
            r#"name="second" select="$first"/><xsl:param name="third" select="$second"/>"#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn undeclared_call_argument_does_not_shadow_global_in_when() {
    use crate::runtime::golden_runtime_experiment::{
        MultipleMatchPolicy, execute_program_with_parameters, runtime_context::InvocationParameter,
        serialize_xml,
    };
    use crate::xdm::atomic_value_experiment::AtomicValue;
    use std::collections::BTreeMap;
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="xml" omit-xml-declaration="yes"/>
<xsl:param name="p" select="'global'"/>
<xsl:template match="/"><out><xsl:call-template name="show"><xsl:with-param name="p" select="'local'"/></xsl:call-template></out></xsl:template>
<xsl:template name="show"><xsl:choose><xsl:when test="$p = 'global'">default</xsl:when><xsl:otherwise>other</xsl:otherwise></xsl:choose></xsl:template>
</xsl:stylesheet>"#;
    let source = source_numbers::input("<doc/>");
    let supplied = BTreeMap::from([(
        "p".to_owned(),
        InvocationParameter {
            value: AtomicValue::string("host").into(),
            tunnel: false,
        },
    )]);
    for profile in [false, true] {
        let program = compiler_program(sheet, profile);
        let mut control = InvocationControl::unbounded();
        let result = execute_program_with_parameters(
            &program,
            &source,
            &supplied,
            MultipleMatchPolicy::UseLast,
            "override",
            &mut control,
        )
        .unwrap();
        assert_eq!(
            serialize_xml(&result, &program.output, "override", 1024, &mut control).unwrap(),
            "<out>other</out>"
        );
        source_arithmetic::measured_controls(
            &program,
            &source,
            "<out>default</out>",
            &[WorkDomain::ResultTextByte, WorkDomain::XsltInstruction],
        );
    }
    for bad in [
        sheet.replace("<xsl:choose>", r#"<xsl:param name="p"/><xsl:choose>"#),
        sheet.replace("$p = 'global'", "$p != 'global'"),
        sheet.replace("$p = 'global'", "'global' = $p"),
        sheet.replace("<xsl:choose><xsl:when", "<xsl:if").replace(
            "</xsl:when><xsl:otherwise>other</xsl:otherwise></xsl:choose>",
            "</xsl:if>",
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

const ROOTED_GLOBALS: &str = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:variable name="nodes" select="/doc/item"/>
<xsl:variable name="other" select="/doc/other"/>
<xsl:template match="doc">[<xsl:value-of select="$nodes"/>:<xsl:value-of select="$other"/>]</xsl:template>
</xsl:stylesheet>"#;

#[test]
fn rooted_global_variables_follow_each_invocations_document() {
    for profile in [false, true] {
        let program = compiler_program(ROOTED_GLOBALS, profile);
        for (src, expected) in [
            (
                "<doc xmlns:p='urn:p'><p:item>X</p:item><item>first</item><item>second</item></doc>",
                "[first:]",
            ),
            (
                "<doc><doc><item>nested</item></doc><other>new</other></doc>",
                "[:new]",
            ),
        ] {
            source_arithmetic::measured_controls(
                &program,
                &source_numbers::input(src),
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::ResultTextByte,
                    WorkDomain::XsltInstruction,
                ],
            );
        }
    }
    for bad in [
        "/doc/*",
        "//item",
        "/doc/item/sub",
        "/doc/item[1]",
        "/doc/p:item",
        "/doc/é",
    ] {
        let sheet = ROOTED_GLOBALS.replace("/doc/item", bad);
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    for bad in [
        ROOTED_GLOBALS.replace("xsl:variable", "xsl:param"),
        ROOTED_GLOBALS.replace("version=\"1.0\"", "version=\"2.0\""),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    let part = "https://example.invalid/part.xsl";
    let root = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:include href="part.xsl"/></xsl:stylesheet>"#;
    let err = selected(&[(PRINCIPAL, root), (part, ROOTED_GLOBALS)]).unwrap_err();
    assert_eq!(err.category, FailureCategory::Unsupported);
    assert_eq!(err.location.unwrap().resource, part);
}

#[test]
fn global_empty_string_comparisons_are_independently_existential() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:variable name="nodes" select="/doc/item"/>
<xsl:template match="/"><xsl:apply-templates select="doc"/></xsl:template>
<xsl:template match="doc">
<xsl:choose><xsl:when test="$nodes = ''">T</xsl:when><xsl:otherwise>F</xsl:otherwise></xsl:choose>
<xsl:choose><xsl:when test="$nodes != &quot;&quot;">T</xsl:when><xsl:otherwise>F</xsl:otherwise></xsl:choose>
</xsl:template></xsl:stylesheet>"#;
    check_focus(&sheet.replace("/doc/item", "''"), "<doc/>", "TF");
    check_focus(&sheet.replace("/doc/item", "'v'"), "<doc/>", "FT");
    let mixed = source_numbers::input("<doc><item/><item><nested>v</nested></item></doc>");
    for profile in [false, true] {
        let program = compiler_program(sheet, profile);
        for (src, want) in [
            ("<doc/>", "FF"),
            ("<doc><item/></doc>", "TF"),
            ("<doc><item>v</item></doc>", "FT"),
        ] {
            source_arithmetic::measured_controls(
                &program,
                &source_numbers::input(src),
                want,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultTextByte],
            );
        }
        let domain = WorkDomain::XdmStringValueNode;
        let run = |control: &mut InvocationControl| execute(&program, &mixed, "mixed", control);
        let mut measured = InvocationControl::unbounded();
        assert_eq!(run(&mut measured).unwrap(), "TT");
        let mut cancelled = InvocationControl::unbounded()
            .cancelling_on_charge(domain, measured.consumed(domain) - 1);
        assert!(run(&mut cancelled).unwrap_err().contains("FXCT0001"));
        source_arithmetic::measured_controls(
            &program,
            &mixed,
            "TT",
            &[domain, WorkDomain::XPathNodeVisit],
        );
    }
}

#[test]
fn wrapped_attribute_pairs_preserve_focus_and_retained_bytes() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="xml" omit-xml-declaration="yes"/>
<xsl:template match="doc"><out z="α{concat(@a,@b)}雪" ok="({starts-with(@a,@b)})"/></xsl:template>
</xsl:stylesheet>"#;
    for profile in [false, true] {
        let program = compiler_program(sheet, profile);
        for (src, want) in [
            (
                "<doc a='東x' b='東'/>",
                r#"<out z="α東x東雪" ok="(true)"></out>"#,
            ),
            (
                "<doc xmlns:p='urn:p' p:a='x' b='x'/>",
                r#"<out z="αx雪" ok="(false)"></out>"#,
            ),
            ("<doc/>", r#"<out z="α雪" ok="(true)"></out>"#),
        ] {
            source_arithmetic::measured_controls(
                &program,
                &source_numbers::input(src),
                want,
                &[
                    WorkDomain::XPathOperation,
                    WorkDomain::ResultTextByte,
                    WorkDomain::ResultNode,
                ],
            );
        }
    }
    for value in [
        "{concat(@a,@b)}雪",
        "α{concat(@a,@b)}",
        "α{concat(@a,@b)}{.}雪",
        "α{concat(@a,@b,@c)}雪",
        "α{concat(@p:a,@b)}雪",
        "α{contains(@a,@b)}雪",
        "α{@a - 1}雪",
    ] {
        let bad = sheet.replace("α{concat(@a,@b)}雪", value);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

const LOCAL_ROOTED: &str = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="doc"><xsl:variable name="items" select="/doc/item"/>[<xsl:value-of select="$items"/>]</xsl:template>
</xsl:stylesheet>"#;

#[test]
fn rooted_local_selection_is_independent_of_the_current_element() {
    check_focus(
        LOCAL_ROOTED,
        "<doc xmlns:p='urn:p'><doc><item>nested</item></doc><p:item>other</p:item><item>first</item><item>second</item></doc>",
        "[first]",
    );
    check_focus(
        LOCAL_ROOTED,
        "<doc><doc><item>nested</item></doc></doc>",
        "[]",
    );
    for path in [
        "/doc/*",
        "/doc/item[1]",
        "/doc/item/sub",
        "/doc/p:item",
        "/doc/é",
    ] {
        let bad = LOCAL_ROOTED.replace("/doc/item", path);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    for bad in [
        LOCAL_ROOTED.replace("version=\"1.0\"", "version=\"2.0\""),
        LOCAL_ROOTED.replace(
            r#"<xsl:value-of select="$items"/>"#,
            r#"<xsl:for-each select="$items"><xsl:value-of select="."/></xsl:for-each>"#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn rooted_local_copies_preserve_order_namespace_scope_and_slot() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="xml" omit-xml-declaration="yes"/>
<xsl:template match="/"><xsl:variable name="items" select="/doc/item"/><xsl:variable name="other" select="doc"/>
<out><xsl:copy-of select="$items"/></out></xsl:template>
</xsl:stylesheet>"#;
    let src = source_numbers::input(
        "<doc xmlns:p='urn:test'><item id='α'><p:x>one</p:x></item><skip/><item>two</item></doc>",
    );
    for profile in [false, true] {
        let program = compiler_program(sheet, profile);
        source_arithmetic::measured_controls(
            &program,
            &src,
            r#"<out><item xmlns:p="urn:test" id="α"><p:x>one</p:x></item><item xmlns:p="urn:test">two</item></out>"#,
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::ResultNode,
                WorkDomain::ResultTextByte,
            ],
        );
        source_arithmetic::measured_controls(
            &program,
            &source_numbers::input("<doc/>"),
            "<out></out>",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
    for bad in [
        sheet.replace("$items", "$other"),
        sheet.replace("/doc/item", "doc/item"),
        sheet.replace(
            "<xsl:template ",
            r#"<xsl:variable name="items" select="'global'"/><xsl:template "#,
        ),
        sheet
            .replace(
                "<out>",
                r#"<xsl:variable name="alias" select="$items"/><out>"#,
            )
            .replace(r#"copy-of select="$items""#, r#"copy-of select="$alias""#),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn rooted_pair_named_argument_matches_local_binding_without_iteration_rights() {
    let read = r#"<xsl:value-of select="$_values"/>"#;
    let direct = node_set_comparisons::named_attribute_sheet("/doc/item", read);
    let bound = node_set_comparisons::named_attribute_sheet("$v", read).replace(
        r#"<xsl:template match="doc">"#,
        r#"<xsl:template match="doc"><xsl:variable name="v" select="/doc/item"/>"#,
    );
    for sheet in [&direct, &bound] {
        check_focus(
            sheet,
            r#"<doc xmlns:p="urn:p"><doc><item>nested</item></doc><p:item>other</p:item><item>first</item><item>second</item></doc>"#,
            "[first]",
        );
        check_focus(sheet, "<doc/>", "[]");
    }
    let iteration = direct.replace(
        read,
        r#"<xsl:for-each select="$_values"><xsl:value-of select="."/></xsl:for-each>"#,
    );
    assert_eq!(
        selected(&[(PRINCIPAL, &iteration)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn local_named_descendant_starts_at_document_and_confers_no_slot_proof() {
    let sheet = LOCAL_ROOTED.replace("/doc/item", "//item");
    check_focus(
        &sheet,
        "<root xmlns:p='urn:p'><p:item/><other><item>first</item></other><doc><item>second</item></doc></root>",
        "first[first]",
    );
    check_focus(&sheet, "<doc/>", "[]");
    for path in [
        "//*",
        ".//item",
        "//item[1]",
        "//p:item",
        "//é",
        "//item/x/z",
        "//item/é",
        "//item/*",
    ] {
        let bad = sheet.replace("//item", path);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    for instruction in [
        r#"<xsl:copy-of select="$items"/>"#,
        r#"<xsl:for-each select="$items"><xsl:value-of select="."/></xsl:for-each>"#,
    ] {
        let bad = sheet.replace(r#"<xsl:value-of select="$items"/>"#, instruction);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

const LOCAL_UNION: &str = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="doc"><xsl:variable name="x" select="//a"/><xsl:variable name="y" select="//b"/>[<xsl:apply-templates select="$x | $y"/>]</xsl:template>
<xsl:template match="*"><xsl:value-of select="."/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template>
</xsl:stylesheet>"#;
const UNION_INPUT: &str =
    "<doc xmlns:p='urn:p'><b>B</b><g><a>A</a><b>N</b></g><p:a/><a>C</a></doc>";

#[test]
fn local_descendant_union_dispatches_once_in_document_order() {
    check_focus(LOCAL_UNION, UNION_INPUT, "[B:1/4;A:2/4;N:3/4;C:4/4;]");
    check_focus(LOCAL_UNION, "<doc/>", "[]");
    check_focus(
        &LOCAL_UNION.replace("//b", "//a"),
        UNION_INPUT,
        "[A:1/2;C:2/2;]",
    );
    for bad in [
        LOCAL_UNION.replace("//b", "'scalar'"),
        LOCAL_UNION.replace("//b", "$x"),
        LOCAL_UNION.replace("//b", "/doc/b"),
        LOCAL_UNION.replace("$y", "$y|$x"),
        LOCAL_UNION.replace("$y", "$other"),
        LOCAL_UNION.replace(
            "<xsl:output",
            r#"<xsl:variable name="x" select="'global'"/><xsl:output"#,
        ),
        LOCAL_UNION.replace("apply-templates ", r#"apply-templates mode="m" "#),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn local_union_child_arm_uses_only_immediate_children() {
    for selection in ["$x|child::b", "child::b | $x"] {
        let sheet = LOCAL_UNION.replace("$x | $y", selection);
        check_focus(&sheet, UNION_INPUT, "[B:1/3;A:2/3;C:3/3;]");
        check_focus(&sheet, "<doc/>", "[]");
        check_focus(
            &sheet.replace("child::b", "child::a"),
            UNION_INPUT,
            "[A:1/2;C:2/2;]",
        );
    }
    for selection in [
        "$x|b",
        "$x|child::*",
        "$x|child::b[1]",
        "$x|descendant::b",
        "$x|child::é",
        "$x|child::b|$y",
    ] {
        let bad = LOCAL_UNION.replace("$x | $y", selection);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{selection}"
        );
    }
}

#[test]
fn local_union_literal_key_is_merged_by_identity() {
    let base = LOCAL_UNION.replace(
        "<xsl:output",
        r#"<xsl:key name="k" match="b" use="@id"/><xsl:output"#,
    );
    let input = "<doc><b id='x|y'>B</b><a>A</a><b id='x'>skip</b><g><b id='x|y'>N</b></g></doc>";
    for select in ["$x|key('k','x|y')", "key('k','x|y') | $x"] {
        let sheet = base.replace("$x | $y", select);
        check_focus(&sheet, input, "[B:1/3;A:2/3;N:3/3;]");
        check_focus(&sheet.replace("$x", "$y"), input, "[B:1/3;skip:2/3;N:3/3;]");
        check_focus(&sheet, "<doc/>", "[]");
    }
    for select in [
        "$x|key('k',@id)",
        "$x|key($y,'x')",
        "$x|key('k','x')/a",
        "$x|key('k','x')|$y",
    ] {
        let bad = base.replace("$x | $y", select);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{select}"
        );
    }
}

#[test]
fn relative_three_child_binding_keeps_local_focus_without_iteration_or_copy() {
    let sheet = LOCAL_ROOTED.replace("/doc/item", "g/a/item");
    check_focus(
        &sheet,
        "<doc xmlns:p='urn:p'><g><a><p:item>other</p:item><item>first</item></a></g><g><a><item>second</item></a></g></doc>",
        "[first]",
    );
    check_focus(&sheet, "<doc><g><item>skip</item></g></doc>", "[]");
    for instruction in [
        r#"<xsl:copy-of select="$items"/>"#,
        r#"<xsl:for-each select="$items"><xsl:value-of select="."/></xsl:for-each>"#,
    ] {
        let bad = sheet.replace(r#"<xsl:value-of select="$items"/>"#, instruction);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

const LOCAL_COUNT: &str = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="/"><xsl:variable name="items" select="doc/g/a"/><xsl:variable name="scalar" select="'s'"/><out><xsl:value-of select="count($items)"/></out></xsl:template>
</xsl:stylesheet>"#;

#[test]
fn count_uses_the_bound_three_step_source_slot() {
    check_focus(LOCAL_COUNT, "<doc><g><a/><a/></g><g><a/></g></doc>", "3");
    check_focus(LOCAL_COUNT, "<doc><a/></doc>", "0");
    for bad in [
        LOCAL_COUNT.replace("$items", "$scalar"),
        LOCAL_COUNT.replace("$items", "$unknown"),
        LOCAL_COUNT.replace("doc/g/a", "doc/g"),
        LOCAL_COUNT.replace("doc/g/a", "//a"),
        LOCAL_COUNT.replace("$items", "$items/a"),
        LOCAL_COUNT.replace(
            "<xsl:output",
            r#"<xsl:variable name="items" select="'global'"/><xsl:output"#,
        ),
        LOCAL_COUNT
            .replace(
                "<out>",
                r#"<xsl:variable name="alias" select="$items"/><out>"#,
            )
            .replace("count($items)", "count($alias)"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
}

#[test]
fn local_self_union_deduplicates_by_node_identity() {
    let sheet = LOCAL_COUNT
        .replace(
            "<out>",
            r#"<xsl:variable name="u" select="$items | $items"/><out>"#,
        )
        .replace("count($items)", "count($u)");
    for profile in [false, true] {
        let program = compiler_program(&sheet, profile);
        for (xml, expected) in [
            ("<doc><g><a>same</a><a>same</a></g></doc>", "2"),
            ("<doc/>", "0"),
        ] {
            source_arithmetic::measured_controls(
                &program,
                &source_numbers::input(xml),
                expected,
                &[
                    WorkDomain::XPathOperation,
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
    }
    for expr in [
        "$scalar|$scalar",
        "$items|$scalar",
        "$items|$items|$items",
        "$unknown|$unknown",
        "$items/a|$items/a",
    ] {
        let bad = sheet.replace("$items | $items", expr);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{expr}"
        );
    }
    for bad in [
        sheet.replace("<out>", r#"<xsl:variable name="v" select="$u|$u"/><out>"#),
        sheet.replace(
            "<xsl:output",
            r#"<xsl:variable name="items" select="'global'"/><xsl:output"#,
        ),
        sheet.replace("doc/g/a", "doc/g"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn descendant_pair_is_copied_twice_without_consuming_the_source() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="xml" omit-xml-declaration="yes"/>
<xsl:template match="/"><xsl:variable name="items" select="//item/x"/>
<out><xsl:copy-of select="$items"/><xsl:copy-of select="$items"/></out></xsl:template>
</xsl:stylesheet>"#;
    let xml = r#"<doc xmlns:p="urn:p"><item><x>one</x><p:x/><g><x>skip</x></g></item><g xmlns:p="urn:q"><item><x><p:n/></x></item></g></doc>"#;
    let pair = r#"<x xmlns:p="urn:p">one</x><x xmlns:p="urn:q"><p:n></p:n></x>"#;
    for profile in [false, true] {
        let program = compiler_program(sheet, profile);
        source_arithmetic::measured_controls(
            &program,
            &source_numbers::input(xml),
            &format!("<out>{pair}{pair}</out>"),
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::ResultNode,
                WorkDomain::ResultTextByte,
            ],
        );
        source_arithmetic::measured_controls(
            &program,
            &source_numbers::input("<doc/>"),
            "<out></out>",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
    for bad in [
        sheet.replace(
            "<xsl:output",
            r#"<xsl:variable name="items" select="'global'"/><xsl:output"#,
        ),
        sheet.replace(
            r#"<xsl:copy-of select="$items"/>"#,
            r#"<xsl:for-each select="$items"><xsl:value-of select="."/></xsl:for-each>"#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn local_descendant_wildcard_uses_first_element_below_named_pair() {
    let sheet = LOCAL_ROOTED.replace("/doc/item", "g/a//*");
    check_focus(
        &sheet,
        "<doc xmlns:p='urn:p'><g><p:a><x>skip</x></p:a><a>skip<p:n>α<b>β</b>γ</p:n><x>later</x></a></g><g><a><x>end</x></a></g></doc>",
        "[αβγ]",
    );
    check_focus(&sheet, "<doc><g><a>text<!--comment--></a></g></doc>", "[]");
    for path in [
        "/g/a//*",
        "g/a/b//*",
        "g/a//b",
        "g/a//*[1]",
        "g/é//*",
        "g/*//*",
    ] {
        let bad = sheet.replace("g/a//*", path);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{path}"
        );
    }
    for consumer in [
        r#"<xsl:copy-of select="$items"/>"#,
        r#"<xsl:for-each select="$items"><xsl:value-of select="."/></xsl:for-each>"#,
        r#"<xsl:value-of select="count($items)"/>"#,
    ] {
        let bad = sheet.replace(r#"<xsl:value-of select="$items"/>"#, consumer);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn string_conversion_reads_only_the_proven_descendant_wildcard_slot() {
    let sheet = LOCAL_ROOTED
        .replace("/doc/item", "g/a//*")
        .replace("$items", "string($items)");
    check_focus(
        &sheet,
        "<doc><g><a>skip<first>α<n>β</n>γ</first><later>skip</later></a></g></doc>",
        "[αβγ]",
    );
    check_focus(&sheet, "<doc><g><a>text</a></g></doc>", "[]");
    for bad in [
        sheet.replace("g/a//*", "g/a"),
        sheet.replace("g/a//*", "'scalar'"),
        sheet.replace("string($items)", "string(g/a//*)"),
        sheet.replace("string($items)", "string($missing)"),
        sheet.replace(
            "<xsl:output",
            r#"<xsl:variable name="items" select="'shadow'"/><xsl:output"#,
        ),
        sheet
            .replace(
                "[<xsl:value-of",
                r#"<xsl:variable name="alias" select="$items"/>[<xsl:value-of"#,
            )
            .replace("string($items)", "string($alias)"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
}

const BRANCH_COPY: &str = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="xml" omit-xml-declaration="yes"/>
<xsl:template match="doc"><xsl:variable name="nodes" select="g//x"/>
<out><xsl:copy-of select="$nodes"/><xsl:value-of select="$nodes"/></out></xsl:template>
</xsl:stylesheet>"#;

#[test]
fn copy_named_descendants_keeps_source_selection_for_later_reads() {
    let xml =
        "<doc><x>skip</x><g><a><x>α</x></a><x>β</x></g><g><x xmlns='urn:x'/><x>γ</x></g></doc>";
    for profile in [false, true] {
        let program = compiler_program(BRANCH_COPY, profile);
        source_arithmetic::measured_controls(
            &program,
            &source_numbers::input(xml),
            "<out><x>α</x><x>β</x><x>γ</x>α</out>",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::ResultNode,
                WorkDomain::ResultTextByte,
            ],
        );
        source_arithmetic::measured_controls(
            &program,
            &source_numbers::input("<doc><g><other/></g></doc>"),
            "<out></out>",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
    for bad in [
        BRANCH_COPY.replace("g//x", "g//*"),
        BRANCH_COPY.replace("g//x", "g/x"),
        BRANCH_COPY.replace(
            "<xsl:output",
            r#"<xsl:variable name="nodes" select="'shadow'"/><xsl:output"#,
        ),
        BRANCH_COPY
            .replace(
                "<out>",
                r#"<xsl:variable name="alias" select="$nodes"/><out>"#,
            )
            .replace("copy-of select=\"$nodes\"", "copy-of select=\"$alias\""),
        BRANCH_COPY.replace(
            r#"<xsl:copy-of select="$nodes"/>"#,
            r#"<xsl:for-each select="$nodes"><xsl:value-of select="."/></xsl:for-each>"#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn branch_sum_reads_original_nodes_after_copy() {
    let sheet = BRANCH_COPY.replace(
        "value-of select=\"$nodes\"",
        "value-of select=\"sum($nodes)\"",
    );
    for profile in [false, true] {
        let program = compiler_program(&sheet, profile);
        for (input, expected) in [
            (
                "<doc><x>9</x><g><x>1<n>2</n></x></g><g><a><x>12</x></a></g></doc>",
                "<out><x>1<n>2</n></x><x>12</x>24</out>",
            ),
            ("<doc><g><x>1e2</x></g></doc>", "<out><x>1e2</x>NaN</out>"),
        ] {
            source_arithmetic::measured_controls(
                &program,
                &source_numbers::input(input),
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XPathOperation,
                    WorkDomain::XdmStringValueNode,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
        source_arithmetic::measured_controls(
            &program,
            &source_numbers::input("<doc><g><other/></g></doc>"),
            "<out>0</out>",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultTextByte],
        );
    }
    let read = sheet.replace(r#"<xsl:copy-of select="$nodes"/>"#, "");
    for bad in [
        read.replace("g//x", "'atomic'"),
        read.replace("g//x", "/doc/g"),
        read.replace("g//x", "g//*"),
        read.replace(
            "<xsl:output",
            r#"<xsl:variable name="nodes" select="'shadow'"/><xsl:output"#,
        ),
        read.replace(
            "<out>",
            r#"<xsl:variable name="alias" select="$nodes"/><out>"#,
        )
        .replace("sum($nodes)", "sum($alias)"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn root_template_preserves_whitespace_only_in_its_own_constructor() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="/" xml:space="preserve">&#x9;<!--c--> <?pi ok?><out>&#xD;&#xA;<xsl:apply-templates select="r/n"/> </out>&#x9;</xsl:template>
<xsl:template match="n"> <xsl:value-of select="."/> </xsl:template>
</xsl:stylesheet>"#;
    check_focus(sheet, "<r><n>A</n><n>B</n></r>", "\t \r\nAB \t");
    check_focus(
        &sheet.replace(r#" xml:space="preserve""#, ""),
        "<r><n>A</n></r>",
        "A",
    );
    for bad in [
        sheet.replace("preserve", "default"),
        sheet.replace("match=\"/\"", "match=\"r\""),
        sheet.replace("xml:space", "xml:lang"),
        sheet.replace("xml:space", "priority=\"1\" xml:space"),
        sheet.replace("1.0", "2.0"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
}

#[test]
fn matched_namespace_names_filter_on_binding_value() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0" xmlns:t="urn:t">
<xsl:output method="text"/>
<xsl:template match="/t:a"><xsl:value-of select="local-name(namespace::*[string()='http://example/p'])"/>|<xsl:value-of select="namespace-uri(namespace::*[string()='http://example/p'])"/>|<xsl:value-of select="local-name(namespace::*[string()='urn:t'])"/>|<xsl:value-of select="local-name(namespace::*[string()='missing'])"/></xsl:template>
</xsl:stylesheet>"#;
    let input = source_numbers::input(
        r#"<a xmlns="urn:t" xmlns:z="http://example/p" xmlns:b="http://example/p"/>"#,
    );
    for profile in [false, true] {
        source_arithmetic::measured_controls(
            &compiler_program(sheet, profile),
            &input,
            "b|||",
            &[
                WorkDomain::XdmStringValueNode,
                WorkDomain::ResultTextByte,
                WorkDomain::XsltInstruction,
            ],
        );
    }
    for bad in [
        sheet.replace("local-name(", "count("),
        sheet.replace("string()=", "string()!="),
        sheet.replace("missing", "missing'][string()='x"),
        sheet.replace("missing", "urn:x/namespace::y"),
        sheet.replace("missing", &"a".repeat(129)),
        sheet.replace("1.0", "2.0"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
}
