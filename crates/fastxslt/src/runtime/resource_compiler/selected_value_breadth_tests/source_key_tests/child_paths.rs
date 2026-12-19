//! Two-child key use, filtered match and value paths.
use super::super::source_numbers;
use super::*;

#[test]
fn selected_b40_two_child_key_values_index_each_owner_once() {
    let input = source_numbers::input(
        "<r xmlns:p='urn:other'><a><b>first</b><g><t>x</t><t>x</t></g><g><t>y<c>z</c></t></g></a><a><g><t/></g><b>empty</b></a><a><g/><t>x</t><p:g><t>x</t></p:g><g><p:t>x</p:t></g></a><other id='x'/></r>",
    );
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:key name="k" match="a" use="g/t"/>
        <xsl:key name="k" match="other" use="@id"/>
        <xsl:template match="/"><xsl:value-of select="count(key('k','x'))"/>|<xsl:value-of select="key('k','x')/b"/>|<xsl:value-of select="key('k','yz')/b"/>|<xsl:value-of select="count(key('k',''))"/>|<xsl:value-of select="key('k','')/b"/></xsl:template>
    </xsl:stylesheet>"#;
    for program in [
        compile_stylesheet(&source_numbers::input(sheet)).unwrap(),
        selected(&[(PRINCIPAL, sheet)]).unwrap(),
    ] {
        check_key_iteration(&program, &input, "2|first|first|1|empty");
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("g/t", "g//t"),
        sheet.replace("g/t", "g/@t"),
        sheet.replace("g/t", "g/t/u"),
        sheet.replace("g/t", "g/t[1]"),
        sheet.replace("g/t", "p:g/t"),
        sheet.replace("match=\"a\"", "match=\"a|other\""),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b40_filtered_key_pairs_distinguish_absent_and_empty_attributes() {
    let source = source_numbers::input(
        "<r xmlns:p='urn:other'><a><b>missing</b><g><t>x</t></g></a><a p:allow='yes'><b>other</b><g><t>x</t></g></a><a allow=''><b>empty</b><g><t>x</t></g></a><a allow='yes'><b>first</b><g><t>x</t><t>x</t></g></a><a allow='yes'><b>second</b><g><t>x</t></g></a></r>",
    );
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:key name="k" match="a[@allow='yes']" use="g/t"/>
        <xsl:template match="/"><xsl:value-of select="count(key('k','x'))"/>|<xsl:value-of select="key('k','x')/b"/></xsl:template>
    </xsl:stylesheet>"#;
    for (value, text) in [("yes", "2|first"), ("", "1|empty"), ("no", "0|")] {
        let xml = sheet.replace("yes", value);
        for program in [
            compile_stylesheet(&source_numbers::input(&xml)).unwrap(),
            selected(&[(PRINCIPAL, &xml)]).unwrap(),
        ] {
            check_key_iteration(&program, &source, text);
        }
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("g/t", "g"),
        sheet.replace("g/t", "@k"),
        sheet.replace("a[@", "*[@"),
        sheet.replace("'yes'", "$v"),
        sheet.replace("a[@allow='yes']", "a[1]"),
        sheet.replace("a[@allow='yes']", "a[@allow='yes']|b"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b40_key_child_pair_combines_matches_before_taking_first() {
    let source = source_numbers::input(
        "<r xmlns:p='urn:other'><a k='x'><a k='x'><b><p:c>skip</p:c><c>first</c></b></a><b><c>later</c></b></a><a k='x)/y'><b><c>quoted</c></b></a></r>",
    );
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:key name="k" match="a" use="@k"/>
        <xsl:template match="/"><xsl:value-of select="key('k', 'x')/b/c"/>|<xsl:value-of select="key('k','x)/y')/b/c"/>|<xsl:value-of select="key('k','x')/b/missing"/></xsl:template>
    </xsl:stylesheet>"#;
    for program in [
        compile_stylesheet(&source_numbers::input(sheet)).unwrap(),
        selected(&[(PRINCIPAL, sheet)]).unwrap(),
    ] {
        check_key_iteration(&program, &source, "first|quoted|");
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("/b/c", "/b/c/d"),
        sheet.replace("/b/c", "/b//c"),
        sheet.replace("/b/c", "/b/@k"),
        sheet.replace("/b/c", "/b[1]/c"),
        sheet.replace("'k', 'x'", "'k', @v"),
        sheet.replace("'k', 'x'", "$k, 'x'"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b41_key_indexes_sibling_values_under_matching_ancestors() {
    let input = source_numbers::input(
        "<r><other><entry><label>x</label><n><b>wrong</b></n></entry></other><table><entry><label>x</label><label>x</label><label>y</label><n><b>first</b></n><n><b>next</b></n></entry><entry><n/></entry><entry><label>x</label><n><b>third</b></n></entry></table></r>",
    );
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:key name="k" match="table/entry/n" use="../label"/>
        <xsl:template match="/"><xsl:value-of select="count(key('k','x'))"/>|<xsl:value-of select="key('k','x')/b"/>|<xsl:value-of select="count(key('k','y'))"/>|<xsl:value-of select="count(key('k',''))"/></xsl:template>
    </xsl:stylesheet>"#;
    for program in [
        compile_stylesheet(&source_numbers::input(sheet)).unwrap(),
        selected(&[(PRINCIPAL, sheet)]).unwrap(),
    ] {
        check_key_iteration(&program, &input, "3|first|2|0");
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("table/entry/n", "entry/n"),
        sheet.replace("table/entry/n", "table/*/n"),
        sheet.replace("table/entry/n", "table/entry/n[1]"),
        sheet.replace("../label", "../../label"),
        sheet.replace("../label", "../@label"),
        sheet.replace("table/entry/n", "p:table/entry/n"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
    let principal = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:include href="part.xsl"/></xsl:stylesheet>"#;
    assert_eq!(
        selected(&[
            (PRINCIPAL, principal),
            ("https://example.invalid/part.xsl", sheet)
        ])
        .unwrap_err()
        .category,
        FailureCategory::Unsupported
    );
}

#[test]
fn named_child_union_keys_deduplicate_each_owner_and_keep_document_order() {
    let input = source_numbers::input(
        "<r xmlns:p='urn:p'><a><b>A</b><y>v</y><x>v</x><x>v</x><z>n<c>est</c></z></a><a><b>B</b><p:y>v</p:y><g><x>v</x></g></a><a><b>C</b><x>v</x><y/></a><a><b>D</b></a></r>",
    );
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output method="text"/><xsl:key name="k" match="a" use="x | y | z"/>
      <xsl:template match="/"><xsl:for-each select="key('k','v')"><xsl:value-of select="b"/></xsl:for-each>|<xsl:value-of select="key('k','nest')/b"/>|<xsl:value-of select="key('k','')/b"/></xsl:template>
    </xsl:stylesheet>"#;
    for (usage, expected) in [
        ("x | y | z", "AC|A|C"),
        ("z|y|x", "AC|A|C"),
        ("x|y", "AC||C"),
        ("y|x|y", "AC||C"),
    ] {
        let style = sheet.replace("x | y | z", usage);
        for program in [
            compile_stylesheet(&source_numbers::input(&style)).unwrap(),
            selected(&[(PRINCIPAL, &style)]).unwrap(),
        ] {
            check_key_iteration(&program, &input, expected);
        }
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("x | y | z", "x|y|z|w"),
        sheet.replace("x | y | z", "x|@y"),
        sheet.replace("x | y | z", "x|g/y"),
        sheet.replace("x | y | z", "x|p:y"),
        sheet.replace("x | y | z", "x|y[1]"),
        sheet.replace("match=\"a\"", "match=\"a|b\""),
        sheet.replace("match=\"a\"", "match=\"a[@allow='yes']\""),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn integer_key_iteration_preserves_numeric_conversion_and_literal_distinctions() {
    let source = source_numbers::input(
        "<r><a k='025'><b>padded</b></a><a k='25'><b>A</b></a><a k='25'><b>B</b></a><a k='0'><b>zero</b></a><a k='999999999999999'><b>large</b></a><empty/></r>",
    );
    for (argument, expected) in [
        ("25", "1/2:A2/2:B"),
        ("025", "1/2:A2/2:B"),
        ("'025'", "1/1:padded"),
        ("0", "1/1:zero"),
        ("999999999999999", "1/1:large"),
    ] {
        for nested in [true, false] {
            let expression = format!("key('k', {argument})");
            let program = literal_key_iteration_program("1.0", "", &expression, nested).unwrap();
            check_key_iteration(&program, &source, expected);
        }
    }
    for (version, expression) in [
        ("2.0", "key('k',25)"),
        ("1.0", "key('k',25.0)"),
        ("1.0", "key('k',24+1)"),
        ("1.0", "key('k',-1)"),
        ("1.0", "key('k',1000000000000000)"),
        ("1.0", "key('k',25)/b"),
        ("1.0", "key('k',25)[1]"),
        ("1.0", "key('p:k',25)"),
    ] {
        let error = literal_key_iteration_program(version, "", expression, false).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported, "{expression}");
    }
}

#[test]
fn descendant_key_use_indexes_only_descendants_of_each_matching_owner() {
    let source = source_numbers::input(
        "<r xmlns:p='urn:p'><t>hit</t><a><b>A</b><g><t>h<i>it</i></t><t>hit</t></g><a><b>B</b><t>hit</t></a></a><a><b>C</b><p:t>hit</p:t></a><a><b>D</b><g><t/></g></a></r>",
    );
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:key name="k" match="a" use=".//t"/>
        <xsl:template match="/"><xsl:for-each select="key('k','hit')"><xsl:value-of select="b"/></xsl:for-each>|<xsl:value-of select="count(key('k',''))"/>|<xsl:value-of select="key('k','')/b"/></xsl:template>
    </xsl:stylesheet>"#;
    for program in [
        compile_stylesheet(&source_numbers::input(style)).unwrap(),
        selected(&[(PRINCIPAL, style)]).unwrap(),
    ] {
        check_key_iteration(&program, &source, "AB|1|D");
        let other = source_numbers::input("<r><a><b>Z</b><t>hit</t></a></r>");
        check_key_iteration(&program, &other, "Z|0|");
    }
    for excluded in [
        style.replace("1.0", "2.0"),
        style.replace(".//t", "//t"),
        style.replace(".//t", ".//*"),
        style.replace(".//t", ".//p:t"),
        style.replace(".//t", ".//語"),
        style.replace(".//t", ".//t/i"),
        style.replace(".//t", ".//t[1]"),
        style.replace(".//t", ".//t|b"),
        style.replace("match=\"a\"", "match=\"a|b\""),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}
