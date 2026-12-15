//! Selected xsl:number static formatting and work controls.
use super::*;
use std::fmt::Write;

fn sheet(attrs: &str) -> String {
    format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="n"><xsl:number level="any" from="g" format="(1)" {attrs}/></xsl:template>
        </xsl:stylesheet>"#
    )
}

fn check(xml: &str, stylesheet: &str, expected: &str) {
    let source = super::source_numbers::input(xml);
    let program = selected(&[(PRINCIPAL, stylesheet)]).unwrap();
    let mut cancel =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 5);
    assert!(
        execute(&program, &source, "cancel", &mut cancel)
            .unwrap_err()
            .contains("FXCT0001")
    );
    super::source_arithmetic::measured_controls(
        &program,
        &source,
        expected,
        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
    );
}

#[test]
fn any_grouping_requires_both_attributes_and_resets() {
    let xml = format!("<r><g>{}</g><g><n/></g></r>", "<n/>".repeat(100));
    let mut prefix = String::new();
    for n in 1..100 {
        write!(prefix, "({n})").unwrap();
    }
    let grouped = sheet("grouping-size='2' grouping-separator=','");
    for guarded in [
        grouped.replace("from=\"g\"", "from=\"é\""),
        grouped.replace("(1)", "(01)"),
        grouped.replace("any", "single"),
        grouped.replace("any", "multiple"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &guarded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    for (attrs, last) in [
        ("grouping-size='2' grouping-separator=','", "(1,00)"),
        ("grouping-size='2' grouping-separator=' '", "(1 00)"),
        ("grouping-separator=':' grouping-size='2'", "(1:00)"),
        ("grouping-separator=','", "(100)"),
        ("grouping-size='2'", "(100)"),
    ] {
        check(&xml, &sheet(attrs), &format!("{prefix}{last}(1)"));
    }
    for attrs in [
        "grouping-size='0'",
        "grouping-size='10'",
        "grouping-size='{$s}'",
        "grouping-separator='::'",
        "grouping-separator='{'",
        "grouping-size='2' lang='en'",
        "grouping-size='2' count='n'",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(attrs))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{attrs}"
        );
    }
}

#[test]
fn any_uppercase_tokens_roll_over_and_reset() {
    let alpha = sheet("").replace("(1)", "(A) ");
    let roman = sheet("").replace("(1)", "[I]");
    let xml = format!("<r><g>{}</g><g><n/></g></r>", "<n/>".repeat(27));
    check(
        &xml,
        &alpha,
        "(A) (B) (C) (D) (E) (F) (G) (H) (I) (J) (K) (L) (M) (N) (O) (P) (Q) (R) (S) (T) (U) (V) (W) (X) (Y) (Z) (AA) (A) ",
    );
    let xml = format!("<r><g>{}</g><g><n/></g></r>", "<n/>".repeat(9));
    check(&xml, &roman, "[I][II][III][IV][V][VI][VII][VIII][IX][I]");
    check(
        &xml,
        &roman.replace("from=\"g\"", "from=\"n\""),
        &"[]".repeat(10),
    );
    for guarded in [
        alpha.replace("(A)", "a"),
        alpha.replace("(A)", "A.1.I"),
        alpha.replace("(A)", "{$f}"),
        alpha.replace("(A)", &format!("A{}", ".".repeat(63))),
        alpha.replace("any", "single"),
        alpha.replace("any", "multiple"),
        alpha.replace("from=\"g\"", "from=\"g|r\""),
        sheet("count='n'").replace("(1)", "A"),
        sheet("grouping-size='2'").replace("(1)", "I"),
        sheet("letter-value='alphabetic'").replace("(1)", "A"),
        sheet("lang='en'").replace("(1)", "I"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &guarded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn multiple_child_count_requires_the_immediate_parent() {
    let xml = "<r xmlns:p='urn:p'><n/><g><x><n/></x><n><g><n/><n/></g></n><p:n/><?n data?><n/></g><p:g><n/></p:g><g><n/></g></r>";
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="n"><xsl:number level="multiple" count="g/n" format="1"/>;<xsl:apply-templates/></xsl:template>
        </xsl:stylesheet>"#;
    for sheet in [style.to_owned(), style.replace(r#" format="1""#, "")] {
        check(xml, &sheet, ";;1;1.1;1.2;2;;1;");
    }
    for guarded in [
        style.replace("g/n", "g//n"),
        style.replace("g/n", "r/g/n"),
        style.replace("g/n", "g/n|n"),
        style.replace("g/n", "é/n"),
        style.replace("multiple", "any"),
        style.replace("multiple", "single"),
        style.replace("count=", "from='r' count="),
        style.replace(r#"format="1""#, "format='(1)'"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &guarded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn sibling_modulo_counts_only_same_name_elements() {
    let xml = "<r xmlns:p='urn:p'><n/><p:n/><?n data?><n/><x/><n/><n/><n/><g><n/></g></r>";
    for level in ["single", "multiple"] {
        let style = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
            <xsl:output method="text"/>
            <xsl:template match="n"><xsl:number level="{level}" count="n[position() mod 2 = 1]" format="1"/>;</xsl:template>
            </xsl:stylesheet>"#
        );
        check(xml, &style, "1;;2;;3;1;");
        check(xml, &style.replace("2 = 1", "2 = 0"), ";1;;2;;;");
        check(
            xml,
            &style
                .replace("2 = 1", "3 = 2")
                .replace(r#" format="1""#, ""),
            ";1;;;2;;",
        );
        for guarded in [
            style.replace("2 = 1", "0 = 1"),
            style.replace("2 = 1", "10 = 1"),
            style.replace("2 = 1", "2 = $r"),
            style.replace("2 = 1", "2 = 1][1"),
            style.replace("n[", "é["),
            style.replace(level, "any"),
            style.replace("count=", "from='r' count="),
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &guarded)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn child_value_uses_first_node_string_and_recovers_before_formatting() {
    let xml = "<r xmlns:p='urn:p'><n><p:v>8</p:v><v>2<x>.5</x></v><v>9</v><NaN>4</NaN></n><n/><n><v>bad</v><v>1</v></n><n><v>0.4</v></n></r>";
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="n"><xsl:number value="v" format="(01)"/>;</xsl:template>
        </xsl:stylesheet>"#;
    check(xml, style, "(03);NaN;NaN;0.4;");
    check(
        xml,
        &style.replace(r#"value="v""#, "value='NaN'"),
        "(04);NaN;NaN;NaN;",
    );
    super::source_arithmetic::measured_controls(
        &selected(&[(PRINCIPAL, style)]).unwrap(),
        &super::source_numbers::input(xml),
        "(03);NaN;NaN;0.4;",
        &[WorkDomain::XdmStringValueNode],
    );
    for guarded in [
        style.replace("1.0", "2.0"),
        style.replace("value=", "level='any' value="),
        style.replace("(01)", "I"),
        style.replace(r#"value="v""#, "value='v/x'"),
        style.replace(r#"value="v""#, "value='@v'"),
        style.replace(r#"value="v""#, "value='v[1]'"),
        style.replace(r#"value="v""#, "value='é'"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &guarded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn any_single_number_uses_first_token_and_outer_affixes_only() {
    let xml = "<r><g><n/><n/><n/><n/></g><g><n/></g></r>";
    for (format, expected) in [
        ("A-1 ", "A B C D A "),
        ("(A.1)", "(A)(B)(C)(D)(A)"),
        ("[I A]", "[I][II][III][IV][I]"),
        ("1+I", "12341"),
    ] {
        check(xml, &sheet("").replace("(1)", format), expected);
    }
    check(
        xml,
        &sheet("")
            .replace("(1)", "(A.1)")
            .replace("from=\"g\"", "from=\"n\""),
        "()()()()()",
    );
    for guard in ["A--1", "01-A", "A{1", "I-a", "A11", "A.1.I"] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet("").replace("(1)", guard))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn multiple_alphabetic_numbers_repeat_only_the_last_token_and_separator() {
    let xml = "<r><x/><g><x/><h/><g><x/><h><g/><g><x/></g></h></g></g></r>";
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="x"><xsl:number level="multiple" count="g|h" format="A.a+a"/>;</xsl:template>
        </xsl:stylesheet>"#;
    check(xml, sheet, ";A;A.b;A.b+a+b;");
    check(xml, &sheet.replace("A.a+a", "a-A"), ";a;a-B;a-B-A-B;");
    check(xml, &sheet.replace("A.a+a", "a-A+a.A-a"), ";a;a-B;a-B+a.B;");
    for guarded in [
        sheet.replace("A.a+a", "a-A+a.A-a+A"),
        sheet.replace("A.a+a", "(A.a)"),
        sheet.replace("A.a+a", "A..a"),
        sheet.replace("A.a+a", "A.1"),
        sheet.replace("A.a+a", "A/a"),
        sheet.replace("count=", "from='r' count="),
        sheet.replace(r#"count="g|h""#, ""),
        sheet.replace("multiple", "single"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &guarded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_fractional_number_literals_round_before_static_formatting() {
    let source = super::source_numbers::input("<r/>");
    let style = |attrs: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:number {attrs}/></xsl:template></xsl:stylesheet>"#
        )
    };
    for (value, token, expected) in [
        ("2.499999999", "01", "02"),
        ("2.500000000001", "1", "3"),
        ("6.5000000000", "i", "vii"),
        ("99.49", "I", "XCIX"),
        ("99.50", "a", "cv"),
        ("26.5", "A", "AA"),
        ("999.99", "I", "M"),
    ] {
        let sheet = style(&format!("value='{value}' format='{token}'"));
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        super::source_arithmetic::measured_controls(
            &program,
            &source,
            expected,
            &[WorkDomain::XPathOperation, WorkDomain::ResultNode],
        );
    }
    for attrs in [
        "value='.5' format='1'",
        "value='0.5' format='1'",
        "value='-1.2' format='1'",
        "value='2.' format='1'",
        "value='1.5e2' format='1'",
        "value='1000.0' format='I'",
        "value='1.0000000000000' format='1'",
        "value='2' format='A'",
        "value='1.1' format='(1)'",
        "value='2.5' format='1' level='single'",
        "value='2.5' format='{$fmt}'",
    ] {
        let err = selected(&[(PRINCIPAL, &style(attrs))]).unwrap_err();
        assert_eq!(err.category, FailureCategory::Unsupported, "{attrs}");
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn multiple_implicit_count_preserves_affixes_across_from_boundaries() {
    let xml = "<r><n/><n><n/><g><n><n/></n><n/></g></n></r>";
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="n"><xsl:number level="multiple" from="g" format="(1) "/><xsl:apply-templates/></xsl:template>
        </xsl:stylesheet>"#;
    check(xml, style, "(1) (2) (2.1) (1) (1.1) (2) ");
    check(
        xml,
        &style.replace("(1) ", "[01]"),
        "[01][02][02.01][01][01.01][02]",
    );
    for guarded in [
        style.replace("1.0", "2.0"),
        style.replace("from=", "count='n' from="),
        style.replace("from=\"g\"", "from='g|r'"),
        style.replace("from=\"g\"", "from='g/n'"),
        style.replace("from=\"g\"", "from='é'"),
        style.replace("(1) ", "(A) "),
        style.replace("(1) ", "(1.1) "),
        style.replace("(1) ", &format!("{}1", " ".repeat(64))),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &guarded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{guarded}"
        );
    }
}

#[test]
fn multiple_document_boundary_excludes_the_root_itself() {
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/">[<xsl:number level="multiple" from="/"/>]<xsl:apply-templates/></xsl:template>
        <xsl:template match="n"><xsl:number level="multiple" from="/"/>;<xsl:apply-templates/></xsl:template>
    </xsl:stylesheet>"#;
    check("<r><n/><n><n/><n/></n></r>", style, "[]1;2;2.1;2.2;");
    for excluded in [
        style.replace("1.0", "2.0"),
        style.replace("from=", "format='1' from="),
        style.replace("from=", "count='n' from="),
        style.replace("from=\"/\"", "from='/r'"),
        style.replace("multiple", "single"),
        style.replace("multiple", "any"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}
