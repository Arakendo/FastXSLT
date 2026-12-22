//! Static attribute namespace admission through the shared computed element.
use super::composition::input;
use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

fn sheet(attribute: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns="urn:default" version="1.0">
    <xsl:output omit-xml-declaration="yes"/>
    <xsl:template match="/"><xsl:element name="inner">{attribute}</xsl:element></xsl:template>
    </xsl:stylesheet>"#
    )
}

fn parity(xml: &str, expected: &str) {
    parity_with_bytes(xml, expected, "é水".len());
}

fn parity_with_bytes(xml: &str, expected: &str, bytes: usize) {
    parity_on(xml, &input("<r/>"), expected, bytes);
}

fn parity_on(xml: &str, source: &Document, expected: &str, bytes: usize) -> usize {
    let program = selected(&[(PRINCIPAL, xml)]).unwrap();
    let ordinary = compiler_program(xml, false);
    assert_eq!(
        execute(
            &ordinary,
            source,
            "ordinary",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
    let mut measured = InvocationControl::unbounded();
    assert_eq!(
        execute(&program, source, "selected", &mut measured).unwrap(),
        expected
    );
    let used = measured.consumed(WorkDomain::ResultTextByte);
    assert_eq!(used, bytes);
    for domain in [
        WorkDomain::XsltInstruction,
        WorkDomain::XPathNodeVisit,
        WorkDomain::ResultNode,
        WorkDomain::ResultTextByte,
        WorkDomain::SerializedByte,
    ] {
        let total = measured.consumed(domain);
        // Static constructors may skip navigation. Empty values have no
        // text bytes to undercut, but still charge result nodes and output.
        if (domain == WorkDomain::XPathNodeVisit && total == 0)
            || (domain == WorkDomain::ResultTextByte && bytes == 0)
        {
            continue;
        }
        assert!(total > 0);
        let mut limits = WorkLimits::unbounded();
        for limit in [total - 1, total] {
            match domain {
                WorkDomain::XsltInstruction => limits.xslt_instructions = limit,
                WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                WorkDomain::ResultNode => limits.result_nodes = limit,
                WorkDomain::ResultTextByte => limits.result_text_bytes = limit,
                WorkDomain::SerializedByte => limits.serialized_bytes = limit,
                _ => unreachable!(),
            }
            let result = execute(
                &program,
                source,
                "limit",
                &mut InvocationControl::new(CancellationToken::new(), limits),
            );
            if limit == total {
                assert_eq!(result.unwrap(), expected);
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
        let mut cancel = InvocationControl::unbounded().cancelling_on_charge(domain, 0);
        assert!(
            execute(&program, source, "cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
    }
    assert_eq!(
        execute(
            &program,
            source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
    measured.consumed(WorkDomain::XPathNodeVisit)
}

#[test]
fn unprefixed_attribute_needs_a_prefix_even_for_the_default_uri() {
    for uri in ["urn:default", "urn:other"] {
        let xml = sheet(&format!(
            r#"<xsl:attribute name="a" namespace="{uri}">é水</xsl:attribute>"#
        ));
        parity(
            &xml,
            &format!(r#"<inner xmlns="urn:default" xmlns:ns0="{uri}" ns0:a="é水"></inner>"#),
        );
    }
}

#[test]
fn namespaced_attribute_exclusions() {
    let attr = r#"<xsl:attribute name="a" namespace="urn:a">é水</xsl:attribute>"#;
    let xml = sheet(attr);
    for (old, new) in [
        ("urn:a", "{.}"),
        ("urn:a", "urn: a"),
        ("urn:a", "http://www.w3.org/2000/xmlns/"),
        ("urn:a", "http://www.w3.org/XML/1998/namespace"),
        ("é水", "<xsl:value-of select='.'/>"),
        ("<xsl:element ", "<xsl:element use-attribute-sets='s' "),
        ("<xsl:attribute ", "text<xsl:attribute "),
        (
            "</xsl:attribute>",
            "</xsl:attribute><xsl:attribute name='b'/>",
        ),
        ("urn:a", &"a".repeat(4097)),
    ] {
        let changed = xml.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{old}"
        );
    }
}

#[test]
fn explicit_attribute_namespace_overrides_lexical_binding() {
    for binding in ["", "xmlns:p='urn:wrong'", "xmlns:q='urn:right'"] {
        let xml = sheet(r#"<xsl:attribute name="p:a" namespace="urn:right">é水</xsl:attribute>"#)
            .replace("version=", &format!("{binding} version="));
        parity(
            &xml,
            r#"<inner xmlns="urn:default" xmlns:ns0="urn:right" ns0:a="é水"></inner>"#,
        );
    }
    for name in ["xml:a", "xmlns:a", "p:xmlns", "a:b:c", "p:{.}", ":a", "p:"] {
        let xml = sheet(&format!(
            r#"<xsl:attribute name="{name}" namespace="urn:right">é水</xsl:attribute>"#
        ));
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{name}"
        );
    }
}

#[test]
fn absent_override_resolves_at_the_attribute_instruction() {
    for local in ["", " xmlns:p='urn:local'"] {
        let xml = sheet(&format!(
            r#"<xsl:attribute name="p:a"{local}>é水</xsl:attribute>"#
        ))
        .replace("version=", "xmlns:p='urn:outer' version=");
        let uri = if local.is_empty() {
            "urn:outer"
        } else {
            "urn:local"
        };
        parity(
            &xml,
            &format!(r#"<inner xmlns="urn:default" xmlns:ns0="{uri}" ns0:a="é水"></inner>"#),
        );
    }
    for attrs in [
        "",
        "xmlns:p='urn:p' namespace=''",
        "xmlns:p='urn:p' select='.'",
    ] {
        let xml = sheet(&format!(
            r#"<xsl:attribute name="p:a" {attrs}>é水</xsl:attribute>"#
        ));
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{attrs}"
        );
    }
}

fn literal_sheet(attribute: &str) -> String {
    sheet(attribute)
        .replace(r#"<xsl:element name="inner">"#, "<inner>")
        .replace("</xsl:element>", "</inner>")
}

#[test]
fn literal_parent_attribute_uses_an_available_nondefault_binding() {
    let attr = r#"<xsl:attribute name="a" namespace="urn:right">é水</xsl:attribute>"#;
    for (extra, prefix) in [
        ("", "ns0"),
        ("xmlns:q='urn:right'", "q"),
        ("xmlns:q='urn:right' exclude-result-prefixes='q'", "ns0"),
    ] {
        let xml = literal_sheet(attr).replace("version=", &format!("{extra} version="));
        parity(
            &xml,
            &format!(
                r#"<inner xmlns="urn:default" xmlns:{prefix}="urn:right" {prefix}:a="é水"></inner>"#
            ),
        );
    }
    let xml = literal_sheet(attr);
    for (old, new) in [
        ("é水", ""),
        ("é水", "<xsl:value-of select='.'/>"),
        ("<inner>", "<inner id='x'>"),
        ("<inner>", "<inner>x"),
        ("</inner>", "<xsl:attribute name='b'/></inner>"),
        ("urn:right", "{.}"),
    ] {
        let changed = xml.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{new}"
        );
    }
}

#[test]
fn text_escaping_markers_do_not_survive_attribute_construction() {
    let attr = r#"<xsl:attribute name="key"><xsl:text disable-output-escaping="yes">&amp;&lt;&quot;&gt;&apos;雪</xsl:text></xsl:attribute>"#;
    let xml = literal_sheet(attr).replace(r#" xmlns="urn:default""#, "");
    for setting in ["yes", "no"] {
        let style = xml.replace("escaping=\"yes\"", &format!("escaping=\"{setting}\""));
        parity_with_bytes(
            &style,
            r#"<inner key="&amp;&lt;&quot;&gt;'雪"></inner>"#,
            "&<>\"'雪".len(),
        );
    }
    let bad = xml.replace("escaping=\"yes\"", "escaping=\"maybe\"");
    let err = selected(&[(PRINCIPAL, &bad)]).unwrap_err();
    assert_eq!(err.code, "XTSE0020");
    assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    for changed in [
        xml.replace("match=\"/\"", "match=\"r\""),
        xml.replace(" disable-output-escaping=\"yes\"", ""),
        xml.replace("</xsl:text>", "</xsl:text><xsl:text>more</xsl:text>"),
        xml.replace("</inner>", "<leaf/></inner>"),
        xml.replace("name=\"key\"", "name=\"key\" namespace='urn:other'"),
        literal_sheet(attr),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{changed}"
        );
    }
}

#[test]
fn empty_prefixed_attribute_needs_a_plain_parent_and_explicit_uri() {
    let attr = r#"<xsl:attribute name="xmlA:a" namespace="urn:right"/>"#;
    let xml = literal_sheet(attr).replace(r#" xmlns="urn:default""#, "");
    parity_with_bytes(&xml, r#"<inner xmlns:ns0="urn:right" ns0:a=""></inner>"#, 0);
    let bound = xml.replace("<inner>", "<inner xmlns:q='urn:right'>");
    parity_with_bytes(&bound, r#"<inner xmlns:q="urn:right" q:a=""></inner>"#, 0);
    for changed in [
        xml.replace("xmlA:a", "a"),
        xml.replace("xmlA:a", "xml:a"),
        xml.replace("urn:right", ""),
        xml.replace(attr, &attr.repeat(2)),
        xml.replace(attr, &format!("<leaf/>{attr}")),
        xml.replace("<inner>", "<inner xml:space='preserve'>"),
        literal_sheet(attr),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{changed}"
        );
    }
}

#[test]
fn literal_parent_prefixed_attribute_requires_explicit_uri() {
    let attr = r#"<xsl:attribute name="p:a" namespace="urn:right">é水</xsl:attribute>"#;
    parity(
        &literal_sheet(attr),
        r#"<inner xmlns="urn:default" xmlns:ns0="urn:right" ns0:a="é水"></inner>"#,
    );
    for excluded in [
        r#"<xsl:attribute name="p:a" xmlns:p="urn:local">é水</xsl:attribute>"#,
        r#"<xsl:attribute name="p:a" namespace="urn:right"/>"#,
        r#"<xsl:attribute name="p:a" namespace="">é水</xsl:attribute>"#,
        r#"<xsl:attribute name="xml:a" namespace="urn:right">é水</xsl:attribute>"#,
    ] {
        let xml = literal_sheet(excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
    let prefixed = literal_sheet(attr)
        .replace("<inner>", "<e:inner xmlns:e='urn:e'>")
        .replace("</inner>", "</e:inner>");
    assert_eq!(
        selected(&[(PRINCIPAL, &prefixed)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn scoped_parent_binding_is_reused_or_avoided_during_attribute_fixup() {
    let xml = sheet(r#"<xsl:attribute name="a" namespace="urn:right">é水</xsl:attribute>"#)
        .replace(r#"name="inner""#, r#"name="p:inner" xmlns:p="urn:parent""#);
    parity(
        &xml,
        r#"<p:inner xmlns:p="urn:parent" xmlns:ns0="urn:right" ns0:a="é水"></p:inner>"#,
    );
    parity(
        &xml.replace("urn:right", "urn:parent"),
        r#"<p:inner xmlns:p="urn:parent" p:a="é水"></p:inner>"#,
    );
    parity(
        &xml.replace("p:inner", "ns0:inner")
            .replace("xmlns:p", "xmlns:ns0"),
        r#"<ns0:inner xmlns:ns0="urn:parent" xmlns:ns1="urn:right" ns1:a="é水"></ns0:inner>"#,
    );
    for (before, after) in [
        ("p:inner", "unbound:inner"),
        ("<xsl:element ", "<xsl:element namespace='urn:test' "),
        (r#"name="a""#, r#"name="p:a""#),
        ("é水", ""),
        ("é水", "<xsl:value-of select='.'/>"),
        ("</xsl:attribute>", "</xsl:attribute>tail"),
        ("1.0", "2.0"),
    ] {
        let changed = xml.replace(before, after);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{after}"
        );
    }
}

#[test]
fn implicit_xml_attributes_require_no_namespace_declaration() {
    for (name, value) in [
        ("xml:lang", "en-US"),
        ("xml:space", "default"),
        ("xml:space", "preserve"),
    ] {
        let xml = literal_sheet(&format!(
            r#"<xsl:attribute name="{name}">{value}</xsl:attribute>"#
        ));
        parity_with_bytes(
            &xml,
            &format!(r#"<inner xmlns="urn:default" {name}="{value}"></inner>"#),
            value.len(),
        );
    }
    for attr in [
        "<xsl:attribute name='xml:other'>x</xsl:attribute>",
        "<xsl:attribute name='xml:lang' namespace='urn:a'>x</xsl:attribute>",
        "<xsl:attribute name='xml:space'>other</xsl:attribute>",
        "<xsl:attribute name='xml:lang'/>",
        "<xsl:attribute name='xml:lang'><xsl:value-of select='.'/></xsl:attribute>",
    ] {
        let xml = literal_sheet(attr);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{attr}"
        );
    }
}

#[test]
fn plain_then_namespaced_attributes_preserve_order_and_bindings() {
    let first = r#"<xsl:attribute name="x">é</xsl:attribute>"#;
    let second = r#"<xsl:attribute name="y" namespace="urn:right">水</xsl:attribute>"#;
    let attrs = format!("{first}{second}");
    let computed = |body: &str| {
        sheet(body).replace(r#"name="inner""#, r#"name="p:inner" xmlns:p="urn:right""#)
    };
    parity(
        &literal_sheet(&attrs),
        r#"<inner xmlns="urn:default" xmlns:ns0="urn:right" x="é" ns0:y="水"></inner>"#,
    );
    parity(
        &computed(&attrs),
        r#"<p:inner xmlns:p="urn:right" x="é" p:y="水"></p:inner>"#,
    );
    parity(
        &computed(&attrs)
            .replace("p:inner", "ns0:inner")
            .replace("xmlns:p=\"urn:right\"", "xmlns:ns0=\"urn:left\""),
        r#"<ns0:inner xmlns:ns0="urn:left" xmlns:ns1="urn:right" x="é" ns1:y="水"></ns0:inner>"#,
    );
    for rejected in [
        format!("{second}{first}"),
        format!("{first}text{second}"),
        format!("{first}{second}{first}"),
        attrs.replace("é", ""),
        attrs.replace("水", ""),
        attrs.replace("é", "<xsl:value-of select='.'/>"),
        attrs.replace("\"y\"", "\"x\""),
        attrs.replace("\"y\"", "\"q:y\""),
    ] {
        for xml in [literal_sheet(&rejected), computed(&rejected)] {
            assert_eq!(
                selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{xml}"
            );
        }
    }
}

const NUMBERED: &str = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:n="urn:note" xmlns:f="urn:outer">
    <xsl:output omit-xml-declaration="yes"/>
    <xsl:template match="n:note"><xsl:element name="entry">
        <xsl:attribute name="i"><xsl:number level="single" from="f:chapter"/></xsl:attribute>
        <xsl:value-of select="."/>
    </xsl:element></xsl:template>
</xsl:stylesheet>"#;

#[test]
fn numbered_attribute_resolves_expanded_names_and_nearest_boundary() {
    let source = input(
        "<chapter xmlns='urn:outer'><chapter xmlns='urn:inner'><note xmlns='urn:note'>é</note><note/><p:note xmlns:p='urn:note'>B</p:note></chapter></chapter>",
    );
    let expected = r#"<entry i="1">é</entry><entry i="2">B</entry>"#;
    let outer = parity_on(NUMBERED, &source, expected, 5);
    assert!(outer > 0);
    let local = NUMBERED.replace("<xsl:number ", "<xsl:number xmlns:f='urn:inner' ");
    assert!(parity_on(&local, &source, expected, 5) < outer);
    parity_on(
        NUMBERED,
        &input("<note xmlns='urn:note'>Z</note>"),
        r#"<entry i="1">Z</entry>"#,
        2,
    );
    for (old, new) in [
        ("1.0", "2.0"),
        ("f:chapter", "missing:chapter"),
        ("f:chapter", "chapter"),
        ("<xsl:number ", "<xsl:number format='01' "),
        ("<xsl:number ", "<xsl:number count='*' "),
        ("<xsl:template ", "<xsl:template name='t' "),
        ("<xsl:attribute ", "tail<xsl:attribute "),
        ("n:note", "*"),
        ("single", "multiple"),
    ] {
        let xml = NUMBERED.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{new}"
        );
    }
}

#[test]
fn numbered_attribute_any_counts_across_parents_until_the_boundary() {
    let any = NUMBERED.replace("single", "any");
    let source = input(
        "<r xmlns:n='urn:note' xmlns:f='urn:outer'><f:chapter><n:note>A</n:note><g><n:note>B</n:note></g></f:chapter><f:chapter><n:note>C</n:note></f:chapter></r>",
    );
    parity_on(
        &any,
        &source,
        r#"<entry i="1">A</entry><entry i="2">B</entry><entry i="1">C</entry>"#,
        6,
    );
    parity_on(
        &any.replace("f:chapter", "f:other"),
        &source,
        r#"<entry i="1">A</entry><entry i="2">B</entry><entry i="3">C</entry>"#,
        6,
    );
}

fn number_position_sheet() -> String {
    let pair = r#"<xsl:attribute name="i"><xsl:number/></xsl:attribute><xsl:attribute name="p"><xsl:value-of select="position()"/></xsl:attribute>"#;
    format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="r"><out><xsl:apply-templates/></out></xsl:template>
        <xsl:template match="ch"><xsl:element name="a">{pair}
            <xsl:value-of select="v[1]"/><xsl:apply-templates select="." mode="again"/>
        </xsl:element></xsl:template>
        <xsl:template match="ch" mode="again"><xsl:element name="b">{pair}</xsl:element></xsl:template>
    </xsl:stylesheet>"#
    )
}

#[test]
fn number_and_position_attributes_observe_distinct_focus_in_repeat_mode() {
    let xml = number_position_sheet();
    parity_on(
        &xml,
        &input("<r><other/><ch><v>A</v><v>X</v></ch><other/><ch><v>B</v></ch></r>"),
        r#"<out><a i="1" p="2">A<b i="1" p="1"></b></a><a i="2" p="4">B<b i="2" p="1"></b></a></out>"#,
        10,
    );
    for (old, new) in [
        ("position()", "last()"),
        ("<xsl:number/>", "<xsl:number level='any'/>"),
        ("name=\"p\"", "name=\"i\""),
        ("match=\"ch\"", "match=\"*\""),
        ("v[1]", "v[2]"),
        ("select=\".\"", "select=\"../../node()\""),
    ] {
        let rejected = xml.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &rejected)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{new}"
        );
    }
}

#[test]
fn parent_child_dispatch_counts_all_visible_siblings_in_mode() {
    let xml = number_position_sheet().replace("select=\".\"", "select=\"../node()\"");
    parity_on(
        &xml,
        &input("<r>A<ch><v>X</v></ch>B<!--gap-->C</r>"),
        r#"<out>A<a i="1" p="2">XA<b i="1" p="2"></b>BC</a>BC</out>"#,
        11,
    );
    for mode in ["", "mode='n:m' xmlns:n='urn:n'"] {
        let rejected = xml.replacen("mode=\"again\"", mode, 1);
        assert_eq!(
            selected(&[(PRINCIPAL, &rejected)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn text_sibling_numbers_skip_comments_but_selection_positions_include_them() {
    let xml = number_position_sheet()
        .replace("select=\".\"", "select=\"../node()\"")
        .replace(
            "</xsl:stylesheet>",
            r#"<xsl:template match="text()" mode="again">
        <xsl:text>&#10;</xsl:text><xsl:element name="t">
          <xsl:attribute name="i"><xsl:number/></xsl:attribute>
          <xsl:attribute name="p"><xsl:value-of select="position()"/></xsl:attribute>
        </xsl:element></xsl:template></xsl:stylesheet>"#,
        );
    parity_on(
        &xml,
        &input("<r>A<ch><v>X</v></ch>B<!--gap-->C</r>"),
        r#"<out>A<a i="1" p="2">X
<t i="1" p="1"></t><b i="1" p="2"></b>
<t i="2" p="3"></t>
<t i="3" p="5"></t></a>BC</out>"#,
        17,
    );
    for rule in [
        r#"match="text()""#,
        r#"match="comment()" mode="again""#,
        r#"match="text()" mode="again" name="t""#,
    ] {
        let rejected = xml.replace(r#"match="text()" mode="again""#, rule);
        assert_eq!(
            selected(&[(PRINCIPAL, &rejected)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn literal_attribute_copy_keeps_only_selected_text_in_order() {
    let source = input(
        "<r xmlns:p='urn:p'><g>é<!--skip--><n>水<x>hidden</x>!</n><?hint skip?>end</g><g>β</g><n>A</n><p:n>skip</p:n></r>",
    );
    let base = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="/"><out><xsl:attribute name="a"><xsl:copy-of select="r//n"/></xsl:attribute></out></xsl:template>
    </xsl:stylesheet>"#;
    for (path, text) in [("r//n/text()", "水!A"), ("r/g/node()", "éendβ")] {
        parity_on(
            &base.replace("r//n", path),
            &source,
            &format!(r#"<out a="{text}"></out>"#),
            text.len(),
        );
    }
    for profile in [false, true] {
        super::composition::controls(
            &compiler_program(base, profile),
            &source,
            r#"<out a=""></out>"#,
        );
    }
    for bad in [
        base.replace("1.0", "2.0"),
        base.replace("r//n", "r//n/node()"),
        base.replace("r//n", "r/g/text()"),
        base.replace("r//n", "r//語"),
        base.replace("r//n", "r/g/@a"),
        base.replace("<out>", "<out extra='a'>"),
        base.replace("<out>", "<out xmlns='urn:test'>"),
        base.replace("<out>", "<out>late"),
        base.replace(r#"name="a""#, r#"name="a" namespace="urn:a""#),
        base.replace("<xsl:template", "<xsl:template xml:space='preserve'"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
}

#[test]
fn numbered_source_copy_resolves_static_attribute_name_and_document_position() {
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:id">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="/"><xsl:apply-templates/></xsl:template>
        <xsl:template match="*"><xsl:copy>
            <xsl:attribute name="p:id"><xsl:number level="any" count="*"/></xsl:attribute>
            <xsl:apply-templates select="@*|node()|comment()|processing-instruction()"/>
        </xsl:copy></xsl:template>
    </xsl:stylesheet>"#;
    let source = input("<r><a>é</a><b/></r>");
    // The copied source has no in-scope prefix for this URI. Fixup supplies one.
    let expected = r#"<r xmlns:ns0="urn:id" ns0:id="1"><a ns0:id="2">é</a><b ns0:id="3"></b></r>"#;
    parity_on(style, &source, expected, 5);
    let explicit = style.replace(r#"name="p:id""#, r#"name="p:id" namespace="urn:id""#);
    parity_on(&explicit, &source, expected, 5);
    parity_on(&explicit.replace("p:id", "id"), &source, expected, 5);
    for (old, new) in [
        ("1.0", "2.0"),
        ("p:id", "q:id"),
        ("p:id", "xmlns:id"),
        ("p:id", "p:id'"),
        ("<xsl:attribute ", "<xsl:attribute namespace='urn:other' "),
        ("<xsl:copy>", "<xsl:copy>late"),
        (r#"match="*""#, r#"match="r""#),
        (
            "<xsl:apply-templates select",
            "<xsl:apply-templates mode='m' select",
        ),
        (r#"level="any""#, r#"level="single""#),
        (r#"count="*""#, r#"count="r""#),
        ("<xsl:number ", "<xsl:number format='01' "),
        ("<xsl:copy>", "<xsl:copy xml:space='preserve'>"),
        ("@*|node()", "@*|text()"),
    ] {
        let other = style.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn late_attribute_after_markup_preserves_earlier_attribute_and_following_child() {
    let source = input("<doc/>");
    let late = "<xsl:attribute name='late'>ignored</xsl:attribute>";
    for (markup, serialized) in [
        ("<xsl:comment>note</xsl:comment>", "<!--note-->"),
        (
            "<xsl:processing-instruction name='tag'>data</xsl:processing-instruction>",
            "<?tag data?>",
        ),
    ] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
            <xsl:output omit-xml-declaration="yes"/>
            <xsl:template match="doc"><out><xsl:element name="parent">
                <xsl:attribute name="first">é</xsl:attribute>{markup}{late}<xsl:element name="child"/>
            </xsl:element></out></xsl:template></xsl:stylesheet>"#
        );
        let expected =
            format!(r#"<out><parent first="é">{serialized}<child></child></parent></out>"#);
        // Selected constructors charge both body text and the final node payload.
        // The ordinary compiler can fold a literal body before execution.
        let bytes = "é".len()
            + 2 * "note".len()
            + if serialized.starts_with("<?") {
                "tag".len()
            } else {
                0
            };
        parity_on(&style, &source, &expected, bytes);
        parity_on(
            &style.replace("ignored", &"x".repeat(1024)),
            &source,
            &expected,
            bytes,
        );
        for other in [
            style.replace("1.0", "2.0"),
            style.replace("'late'", "'first'"),
            style.replace("'late'", "'late' namespace='urn:late'"),
            style.replace("ignored", "<xsl:value-of select='.'/>"),
            style.replace("ignored", "<xsl:text>ignored</xsl:text>"),
            style.replace(late, &late.repeat(2)),
            style.replace("<out>", "<out xml:space='preserve'>"),
            style.replace(
                markup,
                "<xsl:comment><xsl:value-of select='.'/></xsl:comment>",
            ),
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{other}"
            );
        }
    }
}

#[test]
fn literal_parent_discards_only_static_late_attributes_after_computed_child() {
    let source = input("<doc/>");
    let late = "<xsl:attribute name='a'>ignored</xsl:attribute>";
    for (content, suffix, expected) in [
        (
            "<xsl:attribute name='a'>é</xsl:attribute>",
            late.repeat(2),
            r#"<out><child a="é"></child></out>"#,
        ),
        (
            "é",
            late.replace("'a'", "'a' namespace='urn:late'"),
            "<out><child>é</child></out>",
        ),
    ] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
            <xsl:output omit-xml-declaration="yes"/>
            <xsl:template match="/"><out><xsl:element name="child">{content}</xsl:element>{suffix}</out></xsl:template>
            </xsl:stylesheet>"#
        );
        parity_on(&style, &source, expected, "é".len());
        // Shared static diagnostics precede original-child admission.
        let future = style.replace("1.0", "2.0");
        let failure = selected(&[(PRINCIPAL, &future)]).unwrap_err();
        assert_eq!(failure.category, FailureCategory::Invalid);
        assert_eq!(failure.code, "XTDE0410");
        for other in [
            style.replace("<out>", "<out attr='v'>"),
            style.replace("<out>", "<out xml:space='preserve'>"),
            style.replace("ignored", "<xsl:value-of select='.'/>"),
            style.replace(&suffix, &late.repeat(3)),
            style.replace(&suffix, &late.replace("'a'", "'a' namespace='{@uri}'")),
            style.replace(&suffix, &late.replace("'a'", "'a' unknown='x'")),
            style.replace(&suffix, &late.replace("'a'", "'{@name}'")),
            style.replace("</out>", "<extra/></out>"),
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{other}"
            );
        }
    }
}

#[test]
fn duplicate_attributes_keep_last_leading_value_even_with_late_replacement() {
    let source = input("<doc/>");
    let first = "<xsl:attribute name='a'>old</xsl:attribute>";
    let winner = "<xsl:attribute name='a'>水</xsl:attribute>";
    let child = "<xsl:element name='child'/>";
    let late = "<xsl:attribute name='a'>late</xsl:attribute>";
    let sheet = |count| {
        format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="/"><out>{}{winner}{child}{late}</out></xsl:template>
        </xsl:stylesheet>"#,
            first.repeat(count)
        )
    };
    for n in 1..=3 {
        let style = sheet(n);
        let expected = r#"<out a="水"><child></child></out>"#;
        parity_on(&style, &source, expected, "水".len());
        parity_on(
            &style
                .replace("old", &"x".repeat(1024))
                .replace(">late<", &format!(">{}<", "y".repeat(1024))),
            &source,
            expected,
            "水".len(),
        );
    }
    let style = sheet(1);
    let future = style.replace("1.0", "2.0");
    let failure = selected(&[(PRINCIPAL, &future)]).unwrap_err();
    assert_eq!(failure.category, FailureCategory::Invalid);
    assert_eq!(failure.code, "XTDE0410");
    for other in [
        sheet(0),
        sheet(4),
        style.replace("<out>", "<out attr='v'>"),
        style.replace("<out>", "<out xml:space='preserve'>"),
        style.replace(first, &first.replace("'a'", "'b'")),
        style.replace(winner, &winner.replace("'a'", "'b'")),
        style.replace(late, &late.replace("'a'", "'b'")),
        style.replace(late, &late.repeat(2)),
        style.replace("old", "<xsl:value-of select='.'/>"),
        style.replace(">late<", "><xsl:value-of select='.'/><"),
        style.replace(child, "<xsl:element name='child'>text</xsl:element>"),
        style.replace(late, &late.replace("'a'", "'a' namespace='urn:a'")),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn computed_attribute_joins_named_children_in_focus_order() {
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="docs"><xsl:element name="out">
          <xsl:attribute name="data">
            <xsl:for-each select="item"><xsl:value-of select="."/></xsl:for-each>
          </xsl:attribute>
        </xsl:element></xsl:template></xsl:stylesheet>"#;
    let source =
        input("<docs><item>é<b>水</b></item><other>skip</other><item/><item>&amp;Z</item></docs>");
    let visits = parity_on(
        style,
        &source,
        r#"<out data="é水&amp;Z"></out>"#,
        "é水&Z".len(),
    );
    assert!(visits > 0);
    let program = selected(&[(PRINCIPAL, style)]).unwrap();
    let mut empty = InvocationControl::unbounded();
    assert_eq!(
        execute(&program, &input("<docs/>"), "empty", &mut empty).unwrap(),
        r#"<out data=""></out>"#
    );
    assert_eq!(empty.consumed(WorkDomain::ResultTextByte), 0);
    let mut full = InvocationControl::unbounded();
    execute(&program, &source, "full", &mut full).unwrap();
    assert_eq!(
        full.consumed(WorkDomain::XsltInstruction),
        empty.consumed(WorkDomain::XsltInstruction) + 3
    );
    for (old, new) in [
        ("1.0", "2.0"),
        ("<xsl:template ", "<xsl:template xml:space='preserve' "),
        (r#"name="data""#, "name='data' namespace='urn:attr'"),
        (r#"name="data""#, "name='{@data}'"),
        (r#"select="item""#, "select='item[1]'"),
        (r#"select="item""#, "select='item/sub'"),
        (r#"select=".""#, "select='@id'"),
        ("<xsl:value-of ", "<xsl:sort/><xsl:value-of "),
        ("</xsl:attribute>", "extra</xsl:attribute>"),
        ("</xsl:element>", "<extra/></xsl:element>"),
    ] {
        let other = style.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn path_named_attribute_uses_first_node_and_preserves_parent_binding() {
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="/"><p:out xmlns:p="urn:parent">
          <xsl:attribute name="{doc/key}" namespace="urn:attr">é</xsl:attribute>
        </p:out></xsl:template></xsl:stylesheet>"#;
    let source = input("<doc><key>p:name</key><key>bad name</key></doc>");
    let visits = parity_on(
        style,
        &source,
        r#"<p:out xmlns:p="urn:parent" xmlns:ns0="urn:attr" ns0:name="é"></p:out>"#,
        "é".len(),
    );
    assert!(visits > 0);
    let bare = style
        .replace(r#"p:out xmlns:p="urn:parent""#, "out")
        .replace("</p:out>", "</out>");
    parity_on(
        &bare,
        &source,
        r#"<out xmlns:ns0="urn:attr" ns0:name="é"></out>"#,
        "é".len(),
    );

    let program = selected(&[(PRINCIPAL, style)]).unwrap();
    for (xml, code) in [
        ("<doc/>", "XTDE0850"),
        ("<doc><key>bad name</key></doc>", "XTDE0850"),
        ("<doc><key>xmlns</key></doc>", "XTDE0855"),
    ] {
        let failure = execute(
            &program,
            &input(xml),
            "invalid",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(failure.contains(code), "{failure}");
    }
    for n in 0..2 {
        let limits = WorkLimits {
            xdm_string_value_nodes: n,
            ..WorkLimits::unbounded()
        };
        let mut limited = InvocationControl::new(CancellationToken::new(), limits);
        assert!(
            execute(&program, &source, "limit", &mut limited)
                .unwrap_err()
                .contains("FXCT0002")
        );
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XdmStringValueNode, n);
        assert!(
            execute(&program, &source, "cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
    }
    let mut exact = InvocationControl::new(
        CancellationToken::new(),
        WorkLimits {
            xdm_string_value_nodes: 2,
            ..WorkLimits::unbounded()
        },
    );
    assert!(
        execute(&program, &source, "reuse", &mut exact)
            .unwrap()
            .contains("ns0:name=")
    );
    for other in [
        style.replace("doc/key", "doc"),
        style.replace("doc/key", "doc/key/sub"),
        style.replace("doc/key", "doc/key[1]"),
        style.replace("urn:attr", "{doc/key/@uri}"),
        style.replace("urn:attr", &"u".repeat(4097)),
        style.replace("doc/key", &format!("a/{}", "b".repeat(4095))),
        style.replace("</p:out>", "<extra/></p:out>"),
        style.replace("<p:out ", "<p:out xml:space='preserve' "),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[path = "source_attribute_tests.rs"]
mod source_attribute_tests;
