use super::super::source_numbers::input;
use super::*;

const FRAGMENT: &str = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
<xsl:output method="text"/>
<xsl:template match="/"><xsl:for-each select="r/item">
  <xsl:call-template name="check"><xsl:with-param name="v"><xsl:value-of select="@n"/></xsl:with-param></xsl:call-template>
</xsl:for-each></xsl:template>
<xsl:template name="check"><xsl:param name="v"/>[<xsl:if test="not($v = 1)">different</xsl:if>]</xsl:template>
</xsl:stylesheet>"#;

#[test]
fn named_fragment_negated_equality_uses_numeric_conversion() {
    let source = input(
        "<r><item n='01'/><item n=' 1 '/><item n='2'/><item n='bad'/><item n='+1'/><item/></r>",
    );
    for test in ["not($v = 1)", "not($v=1)", "not( $v&#x9;=&#xA;1 )"] {
        let sheet = FRAGMENT.replace("not($v = 1)", test);
        for profile in [false, true] {
            let program = compiler_program(&sheet, profile);
            measured_controls(
                &program,
                &source,
                "[][][different][different][different][different]",
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XsltInstruction,
                    WorkDomain::ResultNode,
                ],
            );
        }
    }
}

#[test]
fn negated_equality_preserves_boolean_precedence_and_existential_node_sets() {
    let source = input("<r><item><x>2</x><x>1</x></item><item><x>2</x></item><item/></r>");
    for (binding, target, expected) in [
        ("x", "1", "[][N][N]"),
        ("contains('ab','a')", "2", "[][][]"),
        ("contains('ab','c')", "0", "[][][]"),
    ] {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/item">
        <xsl:variable name="v" select="{binding}"/>[<xsl:if test="not($v={target})">N</xsl:if>]</xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        for profile in [false, true] {
            let program = compiler_program(&sheet, profile);
            assert_eq!(
                execute(
                    &program,
                    &source,
                    "typed",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
}

#[test]
fn negated_local_equality_preserves_static_binding_and_scope() {
    let missing = FRAGMENT.replace("not($v = 1)", "not($missing = 1)");
    let error = selected(&[(PRINCIPAL, &missing)]).unwrap_err();
    assert_eq!(error.code, "XPST0008");
    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    for sheet in [
        FRAGMENT.replace("1.0", "2.0"),
        FRAGMENT.replace("$v = 1", "$v = +1"),
        FRAGMENT.replace("$v = 1", "$v = 2147483648"),
        FRAGMENT.replace("$v = 1", "1 = $v"),
        FRAGMENT.replace("$v = 1", "$v != 1"),
        FRAGMENT.replace("$v = 1", "$v = 1 or $v = 2"),
        FRAGMENT
            .replace(
                "<xsl:output",
                r#"<xsl:variable name="g" select="'1'"/><xsl:output"#,
            )
            .replace("$v = 1", "$g = 1"),
    ] {
        let error = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
        assert_eq!(error.code, "FXAR0031", "{sheet}");
    }
}

const COUNTDOWN: &str = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
<xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r/*"/></xsl:template>
<xsl:template match="*"><xsl:call-template name="countdown"><xsl:with-param name="v"><xsl:value-of select="@n"/></xsl:with-param></xsl:call-template></xsl:template>
<xsl:template name="countdown"><xsl:param name="v"/>
<xsl:value-of select="name()"/><xsl:value-of select="$v"/><xsl:text>;</xsl:text>
<xsl:if test="not($v = 1)"><xsl:call-template name="countdown">
<xsl:with-param name="v"><xsl:value-of select="$v - 1"/></xsl:with-param>
</xsl:call-template></xsl:if></xsl:template></xsl:stylesheet>"#;

#[test]
fn recursive_decrement_preserves_caller_focus_and_limits() {
    let source = input("<r><a n='3'/><b n='1'/><c n='2'/></r>");
    let expected = "a3;a2;a1;b1;c2;c1;";
    for expr in ["$v - 1", "$v&#x9;-&#xA;1"] {
        let sheet = COUNTDOWN.replace("$v - 1", expr);
        for profile in [false, true] {
            let program = compiler_program(&sheet, profile);
            measured_controls(
                &program,
                &source,
                expected,
                &[
                    WorkDomain::XPathOperation,
                    WorkDomain::XsltInstruction,
                    WorkDomain::ResultTextByte,
                ],
            );
            let mut cancelled =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XsltInstruction, 8);
            assert!(
                execute(&program, &source, "cancel", &mut cancelled)
                    .unwrap_err()
                    .contains("FXCT0001")
            );
            assert!(
                execute(
                    &program,
                    &input("<r><a n='bad'/></r>"),
                    "bad",
                    &mut InvocationControl::unbounded()
                )
                .unwrap_err()
                .contains("FXRT1022")
            );
            assert_eq!(
                execute(
                    &program,
                    &source,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
}

#[test]
fn decrement_result_remains_a_fragment_in_a_predicate() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/><xsl:template match="r"><xsl:variable name="v" select="3"/>
    <xsl:call-template name="sink"><xsl:with-param name="n"><xsl:value-of select="$v - 1"/></xsl:with-param></xsl:call-template></xsl:template>
    <xsl:template name="sink"><xsl:param name="n"/><xsl:value-of select="$n"/>:<xsl:value-of select="x[$n]"/></xsl:template>
    </xsl:stylesheet>"#;
    let source = input("<r><x>A</x><x>B</x></r>");
    let compiled = compiler_program(sheet, true);
    assert_eq!(
        execute(
            &compiled,
            &source,
            "fragment",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "2:A"
    );
}

#[test]
fn constructed_decrement_requires_local_binding_and_one_value() {
    let sheet = COUNTDOWN.replace("not($v = 1)", "false()");
    for (expr, code) in [
        ("$missing - 1", "XPST0008"),
        ("$v-1", "XPST0008"),
        ("$v - 2", "FXAR0031"),
        ("$v - 1 - 1", "FXAR0031"),
        ("$v + 1", "FXAR0031"),
        ("$v&#160;- 1", "FXAR0031"),
    ] {
        let error = selected(&[(PRINCIPAL, &sheet.replace("$v - 1", expr))]).unwrap_err();
        assert_eq!(error.code, code, "{expr}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
    for other in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("$v - 1", "$g - 1").replace(
            "<xsl:output",
            r#"<xsl:variable name="g" select="'2'"/><xsl:output"#,
        ),
        sheet.replace(r#"$v - 1"/>"#, r#"$v - 1"/><xsl:text>extra</xsl:text>"#),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().code,
            "FXAR0031"
        );
    }
}

#[test]
fn named_integer_defaults_keep_predicate_type_and_call_scope() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output method="text"/>
      <xsl:template match="r">
        <xsl:call-template name="pick"/>
        <xsl:call-template name="pick"><xsl:with-param name="n" select="1"/></xsl:call-template>
        <xsl:call-template name="pick"/>
      </xsl:template>
      <xsl:template name="pick">
        <xsl:param name="n" select="2"/>
        <xsl:value-of select="x[$n]"/><xsl:text>|</xsl:text>
      </xsl:template>
    </xsl:stylesheet>"#;
    let source = input("<r><x>A</x><x>B</x></r>");
    for (value, expected) in [
        ("2", "B|A|B|"),
        ("000000000000002", "B|A|B|"),
        ("'2'", "A|A|A|"),
        ("999999999999999", "|A||"),
    ] {
        let variant = sheet.replace(r#"select="2""#, &format!(r#"select="{value}""#));
        for profile in [false, true] {
            measured_controls(
                &compiler_program(&variant, profile),
                &source,
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XsltInstruction,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
    }
    for value in ["0", "-1", "+1", "2.0", "0000000000000002", "1 + 1"] {
        let variant = sheet.replace(r#"select="2""#, &format!(r#"select="{value}""#));
        let error = selected(&[(PRINCIPAL, &variant)]).unwrap_err();
        assert_eq!(error.code, "FXAR0031");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
    for (version, attributes) in [
        ("2.0", r#"name="pick""#),
        ("1.0", r#"name="pick" match="other""#),
        // Plain match-only integer defaults now have positive predicate
        // coverage in template_focus. Wildcard matches remain outside it.
        ("1.0", r#"match="*""#),
    ] {
        let variant = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
          <xsl:template match="/"><xsl:text>ok</xsl:text></xsl:template>
          <xsl:template {attributes}><xsl:param name="n" select="2"/><xsl:value-of select="$n"/></xsl:template>
        </xsl:stylesheet>"#
        );
        selected(&[(
            PRINCIPAL,
            &variant.replace(r#"select="2""#, r#"select="'2'""#),
        )])
        .unwrap();
        let error = selected(&[(PRINCIPAL, &variant)]).unwrap_err();
        assert_eq!(error.code, "FXAR0031");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn local_less_than_preserves_xpath_numeric_semantics() {
    let source = input(
        "<r><item n='1'><x>4</x><x>1</x></item><item n='2'><x>bad</x></item><item n='bad'/></r>",
    );
    let fragment = FRAGMENT.replace("not($v = 1)", "$v&#x9;&lt;&#xA;2");
    for (binding, threshold, expected) in [
        ("x", 2, "[N][][]"),
        ("contains('ab','a')", 1, "[][][]"),
        ("contains('ab','c')", 1, "[N][N][N]"),
    ] {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/item">
        <xsl:variable name="v" select="{binding}"/>[<xsl:if test="$v&lt;{threshold}">N</xsl:if>]</xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        for profile in [false, true] {
            measured_controls(
                &compiler_program(&sheet, profile),
                &source,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultTextByte],
            );
        }
    }
    for profile in [false, true] {
        measured_controls(
            &compiler_program(&fragment, profile),
            &source,
            "[different][][]",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultTextByte],
        );
    }
}

#[test]
fn named_integer_less_than_recursion_and_scope() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output method="text"/>
      <xsl:template match="/"><xsl:call-template name="loop"/></xsl:template>
      <xsl:template name="loop"><xsl:param name="v" select="1"/>
        <xsl:value-of select="$v"/>
        <xsl:if test="$v &lt; 3"><xsl:call-template name="loop"><xsl:with-param name="v" select="$v + 1"/></xsl:call-template></xsl:if>
      </xsl:template></xsl:stylesheet>"#;
    for profile in [false, true] {
        measured_controls(
            &compiler_program(sheet, profile),
            &input("<r/>"),
            "123",
            &[WorkDomain::XsltInstruction, WorkDomain::ResultTextByte],
        );
    }
    for (test, code) in [
        ("$missing &lt; 2", "XPST0008"),
        ("$v &lt; +2", "FXAR0031"),
        ("$v &lt; 2147483648", "FXAR0031"),
        ("$v &lt;= 2", "FXAR0031"),
        ("2 &gt; $v", "FXAR0031"),
        ("$v &lt; 2 or true()", "FXAR0031"),
        ("not($v &lt; 2)", "FXAR0031"),
    ] {
        let error = selected(&[(PRINCIPAL, &FRAGMENT.replace("not($v = 1)", test))]).unwrap_err();
        assert_eq!(error.code, code);
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}
