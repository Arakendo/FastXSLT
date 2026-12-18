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
