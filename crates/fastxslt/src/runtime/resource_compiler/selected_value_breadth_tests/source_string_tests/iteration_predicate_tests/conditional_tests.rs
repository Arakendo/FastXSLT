use super::*;

#[test]
fn selected_b29_position_ordered_condition() {
    for version in ["1.0", "2.0", "3.0"] {
        for (test, expected) in [
            ("position() &gt;= 2 and position() &lt;= 3", "B;C;!1"),
            ("2 &lt;= position() and 3 &gt;= position()", "B;C;!1"),
            ("position() &gt; 2 and position() &lt; 4", "C;!1"),
            ("2 &lt; position() and 4 &gt; position()", "C;!1"),
            ("position() &lt; 2 or position() &gt; 3", "A;D;!1"),
            ("not(position() &lt; 2)", "B;C;D;!1"),
            ("position() &lt;= 0", "!1"),
            ("position() &gt; 4294967295", "!1"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="a"><xsl:if test="{test}"><xsl:value-of select="."/>;</xsl:if></xsl:for-each>!<xsl:value-of select="position()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let source = super::super::super::source_numbers::input(
                "<r><a>A</a><a>B</a><a>C</a><a>D</a></r>",
            );
            super::super::super::source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &compiled,
                    &source,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        let shell = |test: &str, body: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:template match="/"><xsl:if test="{test}">{body}</xsl:if></xsl:template></xsl:stylesheet>"#
            )
        };
        for test in [
            "last() &gt; 2",
            "position() &gt; -1",
            "position() &gt; 1.5",
            "position() &gt; 4294967296",
            "position()+1 &gt; 2",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &shell(test, "ok"))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{test}"
            );
        }
        let failure = selected(&[(
            PRINCIPAL,
            &shell("position() &lt; 0", r#"<xsl:value-of select="$missing"/>"#),
        )])
        .unwrap_err();
        assert_eq!(failure.category, FailureCategory::Invalid);
        assert!(format!("{failure:?}").contains("XPST0008"));
    }
}

#[test]
fn selected_b29_child_numeric_less_condition() {
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:choose><xsl:when test="a &lt; 2">one</xsl:when><xsl:when test="a &lt; 4">two</xsl:when><xsl:otherwise>none</xsl:otherwise></xsl:choose></xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        for (xml, expected) in [
            ("<r><a>1</a></r>", "one"),
            ("<r><a>2</a></r>", "two"),
            ("<r><a>4</a></r>", "none"),
            ("<r><a>99</a><a>1</a></r>", "one"),
            ("<r><a>NaN</a><a>3</a></r>", "two"),
            ("<r><a>NaN</a><a/></r>", "none"),
            ("<r><a> -1 </a></r>", "one"),
            ("<r><a><b>1</b>.5</a></r>", "one"),
            ("<r xmlns:p='urn:p'><p:a>1</p:a></r>", "none"),
            ("<r/>", "none"),
        ] {
            let source = super::super::super::source_numbers::input(xml);
            super::super::super::source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &compiled,
                    &source,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "a &lt;= 2",
            "a &gt; 2",
            "2 &gt; a",
            "@a &lt; 2",
            "p:a &lt; 2",
            "a/b &lt; 2",
            "a &lt; 1.5",
            "a &lt; -1",
            "a &lt; 4294967296",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("a &lt; 2", expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
        let invalid_branch = style.replace(
            "<xsl:otherwise>none",
            r#"<xsl:otherwise><xsl:value-of select="$missing"/>"#,
        );
        let failure = selected(&[(PRINCIPAL, &invalid_branch)]).unwrap_err();
        assert_eq!(failure.category, FailureCategory::Invalid);
        assert!(format!("{failure:?}").contains("XPST0008"));
    }
}

#[test]
fn selected_b29_literal_sum_equality_condition() {
    for version in ["1.0", "2.0", "3.0"] {
        let style = |test: &str, body: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/">!<xsl:if test="{test}">{body}</xsl:if></xsl:template></xsl:stylesheet>"#
            )
        };
        for (test, expected) in [
            ("2+2 = 4", "!yes"),
            ("2 + 2=5", "!"),
            ("4294967295+0=4294967295", "!yes"),
            ("4294967295+4294967295=4294967294", "!"),
            ("not(2+2=5) and 1+1=2", "!yes"),
        ] {
            let compiled = selected(&[(
                PRINCIPAL,
                &style(test, r#"<xsl:if test="1+1=2">yes</xsl:if>"#),
            )])
            .unwrap();
            let input = super::super::super::source_numbers::input("<r/>");
            super::super::super::source_arithmetic::measured_controls(
                &compiled,
                &input,
                expected,
                &[WorkDomain::ResultNode],
            );
            assert!(
                execute(
                    &compiled,
                    &input,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::ResultNode, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for test in [
            "1+1 &gt; 1",
            "2-1=1",
            "1.5+1=2.5",
            "-1+1=0",
            "a+1=2",
            "4294967296+0=1",
            "1+1+1=3",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style(test, "yes"))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{test}"
            );
        }
        let failure = selected(&[(
            PRINCIPAL,
            &style("1+1=3", r#"<xsl:value-of select="$missing"/>"#),
        )])
        .unwrap_err();
        assert_eq!(failure.category, FailureCategory::Invalid);
        assert!(format!("{failure:?}").contains("XPST0008"));
    }
}

#[test]
fn b29_c01_shared_path_name_correctness() {
    for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
        for (selection, path, literal, xml, expected) in [
            (
                "//a",
                "..",
                "r",
                "<r xmlns='urn:r'><a xmlns=''/></r>",
                "!yes",
            ),
            ("//a", "..", "r", "<p:r xmlns:p='urn:r'><a/></p:r>", "!"),
            ("r", "..", "r", "<r/>", "!"),
            ("r", "missing", "a", "<r/>", "!"),
            ("r", "*", "a", "<r> <z/><a/> </r>", "!"),
            ("r", "*", "a", "<r> <a xmlns='urn:a'/><z/> </r>", "!yes"),
            ("r", "*", "a", "<r xmlns:p='urn:a'><p:a/><a/></r>", "!"),
            ("r", "@*", "a", "<r a='value'/>", "!yes"),
            ("r", "@*", "a", "<r xmlns:p='urn:a' p:a='value'/>", "!"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{selection}">!<xsl:if test="name({path})='{literal}'">yes</xsl:if></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let style_doc = super::super::super::source_numbers::input(&style);
            let compiled =
                crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style_doc)
                    .unwrap();
            let source = super::super::super::source_numbers::input(xml);
            super::super::super::source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &compiled,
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
fn selected_b29_parent_name_equality_condition() {
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, xml, expected) in [
            ("//a", "<r><a/></r>", "!yes"),
            ("//a", "<r xmlns='urn:r'><a xmlns=''/></r>", "!yes"),
            ("//a", "<p:r xmlns:p='urn:r'><a/></p:r>", "!"),
            ("//a", "<r><b><a/></b></r>", "!"),
            ("r", "<r/>", "!"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{selection}">!<xsl:if test="name(..)='r'">yes</xsl:if></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let source = super::super::super::source_numbers::input(xml);
            super::super::super::source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &compiled,
                    &source,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        let style = |test: &str, body: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:template match="/"><xsl:if test="{test}">{body}</xsl:if></xsl:template></xsl:stylesheet>"#
            )
        };
        for test in [
            "name(../..)='r'",
            "local-name(..)='r'",
            "name(..)!='r'",
            "name(..)='p:r'",
            "name(..)=''",
            "'r'=name(..)",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style(test, "yes"))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{test}"
            );
        }
        let failure = selected(&[(
            PRINCIPAL,
            &style(
                "name(..)='impossible'",
                r#"<xsl:value-of select="$missing"/>"#,
            ),
        )])
        .unwrap_err();
        assert_eq!(failure.category, FailureCategory::Invalid);
        assert!(format!("{failure:?}").contains("XPST0008"));
    }
}

#[test]
fn selected_b29_literal_modulo_equality_condition() {
    for version in ["1.0", "2.0", "3.0"] {
        let style = |test: &str, body: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/">!<xsl:choose><xsl:when test="false()">wrong</xsl:when><xsl:otherwise><xsl:if test="{test}">{body}</xsl:if></xsl:otherwise></xsl:choose></xsl:template></xsl:stylesheet>"#
            )
        };
        for (test, expected) in [
            ("9 mod 3 = 0", "!yes"),
            ("9 mod 4 = 1", "!yes"),
            ("9 mod 4 = 0", "!"),
            ("0 mod 3 = 0", "!yes"),
            ("4294967295 mod 2 = 1", "!yes"),
            ("not(9 mod 4=0) and 9 mod 3=0", "!yes"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &style(test, r#"<xsl:choose><xsl:when test="9 mod 3=0">yes</xsl:when><xsl:otherwise>wrong</xsl:otherwise></xsl:choose>"#))]).unwrap_or_else(|failure| panic!("{test}: {failure:?}"));
            let input = super::super::super::source_numbers::input("<r/>");
            super::super::super::source_arithmetic::measured_controls(
                &compiled,
                &input,
                expected,
                &[WorkDomain::ResultNode],
            );
            assert!(
                execute(
                    &compiled,
                    &input,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::ResultNode, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for test in [
            "3 mod 0 = 0",
            "0 mod 0 = 0",
            "9 mod 3 &gt; 0",
            "9 div 3=3",
            "-9 mod 3=0",
            "9.5 mod 3=0.5",
            "a mod 3=0",
            "9 mod 3 mod 2=0",
            "4294967296 mod 2=0",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style(test, "yes"))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{test}"
            );
        }
        let failure = selected(&[(
            PRINCIPAL,
            &style("9 mod 3=1", r#"<xsl:value-of select="$missing"/>"#),
        )])
        .unwrap_err();
        assert_eq!(failure.category, FailureCategory::Invalid);
        assert!(format!("{failure:?}").contains("XPST0008"));
    }
}

#[test]
fn selected_b29_following_sibling_name_condition() {
    for version in ["1.0", "2.0", "3.0"] {
        for (prefix, source, expected) in [
            ("", "<r><x/> text<!--c--><z/><q/></r>", "!yes;x"),
            ("", "<r><x/><q/><z/></r>", "!;x"),
            ("", "<r><x/><z xmlns='urn:z'/></r>", "!yes;x"),
            ("", "<r xmlns:p='urn:z'><x/><p:z/></r>", "!;x"),
            ("", "<r><x/></r>", "!;x"),
            ("../", "<r><p><x/><inside/></p><z/></r>", "!yes;x"),
            ("../../", "<r><g><p><x/></p></g><z/></r>", "!yes;x"),
            ("../../", "<r><p><x/></p><z/></r>", "!;x"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//x">!<xsl:choose><xsl:when test="name({prefix}following-sibling::*[1])='z'">yes</xsl:when><xsl:otherwise/></xsl:choose>;<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let input = super::super::super::source_numbers::input(source);
            super::super::super::source_arithmetic::measured_controls(
                &compiled,
                &input,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            assert!(
                execute(
                    &compiled,
                    &input,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        let style = |test: &str, body: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:template match="/"><xsl:if test="{test}">{body}</xsl:if></xsl:template></xsl:stylesheet>"#
            )
        };
        for test in [
            "name(following-sibling::*[2])='z'",
            "name(../../../following-sibling::*[1])='z'",
            "name(preceding-sibling::*[1])='z'",
            "name(following-sibling::*[1])='p:z'",
            "name(following-sibling::*[1])=''",
            "'z'=name(following-sibling::*[1])",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style(test, "yes"))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{test}"
            );
        }
        let failure = selected(&[(
            PRINCIPAL,
            &style(
                "name(following-sibling::*[1])='z'",
                r#"<xsl:value-of select="$missing"/>"#,
            ),
        )])
        .unwrap_err();
        assert_eq!(failure.category, FailureCategory::Invalid);
        assert!(format!("{failure:?}").contains("XPST0008"));
    }
}

#[test]
fn selected_b29_literal_round_condition() {
    for version in ["1.0", "2.0", "3.0"] {
        let style = |test: &str, body: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/">!<xsl:if test="{test}">{body}</xsl:if></xsl:template></xsl:stylesheet>"#
            )
        };
        for (test, expected) in [
            ("(round(3.7) > 3)", "!yes"),
            ("round(3.5) > 3", "!yes"),
            ("round(3.499999) > 3", "!"),
            ("round(3.500001) > 3", "!yes"),
            ("round(0) > 0", "!"),
            ("round(0.5) > 0", "!yes"),
            ("round(4294967295.5) > 4294967295", "!yes"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &style(test, "yes"))]).unwrap();
            let input = super::super::super::source_numbers::input("<r/>");
            super::super::super::source_arithmetic::measured_controls(
                &compiled,
                &input,
                expected,
                &[WorkDomain::ResultNode],
            );
            assert!(
                execute(
                    &compiled,
                    &input,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::ResultNode, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for test in [
            "round(-1.5) > 0",
            "round(.) > 0",
            "round($v) > 0",
            "round(3.1234567) > 3",
            "floor(3.7) > 3",
            "round(3.7) = 4",
            "round(round(3.7)) > 3",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style(test, "yes"))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{test}"
            );
        }
        let error = selected(&[(
            PRINCIPAL,
            &style("round(0) > 0", r#"<xsl:value-of select="$missing"/>"#),
        )])
        .unwrap_err();
        assert_eq!(error.category, FailureCategory::Invalid);
        assert!(format!("{error:?}").contains("XPST0008"));
    }
}

#[test]
fn selected_descendant_child_path_equality_condition() {
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:if test="//g[a = b]">D</xsl:if>|<xsl:if test="//g[a = b/c]">N</xsl:if></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        for (xml, expected) in [
            (
                "<r><g><a>x</a><a>z</a><b><c>q</c><c>z</c></b></g></r>",
                "|N",
            ),
            ("<r><g><a>01</a><b>1</b></g><g><a>1</a></g></r>", "|"),
            ("<r><g><a/><b/></g></r>", "D|"),
            ("<r><g><a xmlns='urn:other'>x</a><b>x</b></g></r>", "|"),
        ] {
            let input = super::super::super::source_numbers::input(xml);
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "condition",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        let input = super::super::super::source_numbers::input("<g><a>x</a><b><c>x</c></b></g>");
        super::super::super::source_arithmetic::measured_controls(
            &compiled,
            &input,
            "D|N",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::XdmStringValueNode,
                WorkDomain::XPathOperation,
            ],
        );
        for excluded in [
            "//g[a != b]",
            "//g[a/b = c]",
            "//g[a = b/c/d]",
            "//g[@a = b]",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("//g[a = b]", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn named_child_nonempty_condition_checks_each_child_string_value() {
    let compile = |test: &str| {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/><xsl:template match="r"><xsl:if test="{test}">yes</xsl:if>|<xsl:value-of select="name()"/></xsl:template></xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &xml)])
    };
    for test in ["b[not(.='')]", "b[not(.=&quot;&quot;)]"] {
        let compiled = compile(test).unwrap();
        for (source, expected) in [
            ("<r><b/><b><i>雪</i></b></r>", "yes|r"),
            ("<r><b> </b></r>", "yes|r"),
            ("<r><b><!--skip--></b></r>", "|r"),
            ("<r><c/></r>", "|r"),
        ] {
            let input = super::super::super::source_numbers::input(source);
            super::super::super::source_arithmetic::measured_controls(
                &compiled,
                &input,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            assert!(
                execute(
                    &compiled,
                    &input,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
    for test in [
        "b[not(.='x')]",
        "b/c[not(.='')]",
        "b[not(.='')][1]",
        "*[not(.='')]",
    ] {
        assert_eq!(
            compile(test).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}
