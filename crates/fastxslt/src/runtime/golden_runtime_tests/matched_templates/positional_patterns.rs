use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn positional_patterns_and_avts_share_the_apply_templates_focus() {
    const POSITION_SOURCE: &str = "urn:fastxslt:position-focus:source";
    const POSITION_STYLESHEET: &str = "urn:fastxslt:position-focus:stylesheet";
    let source = b"<doc><simplelist>\n<member>1</member>\n<member>2</member>\n<member>3</member>\n<member>4</member>\n</simplelist></doc>";
    let stylesheet = br#"<xsl:stylesheet version="2.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="/"><xsl:apply-templates/></xsl:template>
        <xsl:template match="doc"><xsl:apply-templates/></xsl:template>
        <xsl:template match="simplelist"><out><xsl:apply-templates/></out></xsl:template>
        <xsl:template match="member[position()&lt;last()]"><member pos="{position()}" last="{last()}"/></xsl:template>
        <xsl:template match="member[position()=last()]"><member final="yes" pos="{position()}" last="{last()}"/></xsl:template>
        <xsl:template match="text()"/>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(POSITION_SOURCE, source.to_vec())
        .expect("admit positional source");
    resources
        .admit(POSITION_STYLESHEET, stylesheet.to_vec())
        .expect("admit positional stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, POSITION_STYLESHEET)
        .expect("compile positional patterns and context AVTs");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("position-focus", "result", POSITION_SOURCE))
        .expect("admit positional request");

    let results = execute_transform_set(builder.seal()).expect("execute positional request");
    assert_eq!(
        results.by_request["position-focus"].serialized,
        "<out><member pos=\"2\" last=\"9\"></member><member pos=\"4\" last=\"9\"></member><member pos=\"6\" last=\"9\"></member><member final=\"yes\" pos=\"8\" last=\"9\"></member></out>"
    );
}

#[test]
fn exact_positional_match_patterns_use_named_source_sibling_position() {
    const SOURCE: &str = "urn:fastxslt:positional-match-source-order:source";
    const STYLESHEET: &str = "urn:fastxslt:positional-match-source-order:stylesheet";
    let source = b"<doc><a z='4'>A</a><a z='3'>B</a><a z='2'>C</a><a z='1'>D</a><b>first</b><b>second</b></doc>";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="doc"><out><xsl:apply-templates select="a"><xsl:sort select="@z" data-type="number"/></xsl:apply-templates><xsl:apply-templates select="b"/></out></xsl:template><xsl:template match="a[position()=1]"><a1><xsl:value-of select="."/></a1></xsl:template><xsl:template match="a[position()=2]"><a2><xsl:value-of select="."/></a2></xsl:template><xsl:template match="a[position()=3]"><a3><xsl:value-of select="."/></a3></xsl:template><xsl:template match="a[position()=4]"><a4><xsl:value-of select="."/></a4></xsl:template><xsl:template match="b[position()&lt;2]"><first><xsl:value-of select="."/></first></xsl:template><xsl:template match="b"/></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, source.to_vec())
        .expect("admit positional source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit positional stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile positional patterns");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("positional-match-source-order", "result", SOURCE))
        .expect("admit positional request");

    let results = execute_transform_set(builder.seal()).expect("execute positional request");
    assert_eq!(
        results.by_request["positional-match-source-order"].serialized,
        "<out><a4>D</a4><a3>C</a3><a2>B</a2><a1>A</a1><first>first</first></out>"
    );
}

#[test]
fn qualified_descendant_position_match_shares_source_and_temporary_semantics() {
    const SOURCE: &str = "urn:fastxslt:qualified-descendant-position:source";
    const STYLESHEET: &str = "urn:fastxslt:qualified-descendant-position:stylesheet";
    let nested = r#"<outer xmlns:n="urn:foo"><n:book><n:chapter><foo/></n:chapter><n:chapter><foo/></n:chapter></n:book></outer>"#;
    let stylesheet = format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:n="urn:foo" exclude-result-prefixes="n">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:variable name="temporary">{nested}</xsl:variable>
          <xsl:template match="/"><out><xsl:apply-templates select="outer/n:book/n:chapter/foo" mode="source"/><xsl:apply-templates select="$temporary/outer/n:book/n:chapter/foo" mode="temporary"/></out></xsl:template>
          <xsl:template match="//n:book/n:chapter[2]/foo" mode="source"><source/></xsl:template>
          <xsl:template match="foo" mode="source"/>
          <xsl:template match="//n:book/n:chapter[2]/foo" mode="temporary"><temporary/></xsl:template>
          <xsl:template match="foo" mode="temporary"/>
        </xsl:stylesheet>"#
    );
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 16_384, 32_768));
    resources
        .admit(SOURCE, nested.as_bytes().to_vec())
        .expect("admit qualified descendant-position source");
    resources
        .admit(STYLESHEET, stylesheet.into_bytes())
        .expect("admit qualified descendant-position stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile qualified descendant-position patterns");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("qualified-descendant-position", "result", SOURCE))
        .expect("admit qualified descendant-position request");
    let results = execute_transform_set(builder.seal())
        .expect("execute qualified descendant-position patterns");
    assert_eq!(
        results.by_request["qualified-descendant-position"].serialized,
        "<out><source></source><temporary></temporary></out>"
    );
}

#[test]
fn descendant_match_positions_are_relative_to_each_child_axis() {
    const SOURCE: &str = "urn:fastxslt:descendant-child-axis-position:source";
    const STYLESHEET: &str = "urn:fastxslt:descendant-child-axis-position:stylesheet";
    let chapter = r"<chapter><section><footnote>one</footnote><footnote>two</footnote></section><section><footnote>three</footnote><footnote>four</footnote></section></chapter>";
    let stylesheet = format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:variable name="temporary">{chapter}</xsl:variable>
          <xsl:template match="/"><out><source><xsl:apply-templates select="chapter/section/footnote" mode="source"/></source><temporary><xsl:apply-templates select="$temporary/chapter/section/footnote" mode="temporary"/></temporary></out></xsl:template>
          <xsl:template match="chapter//footnote[position() != 1]" mode="source"><other/></xsl:template>
          <xsl:template match="footnote" mode="source"><first/></xsl:template>
          <xsl:template match="chapter//footnote[position() != 1]" mode="temporary"><other/></xsl:template>
          <xsl:template match="footnote" mode="temporary"><first/></xsl:template>
        </xsl:stylesheet>"#
    );
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 16_384, 32_768));
    resources
        .admit(SOURCE, chapter.as_bytes().to_vec())
        .expect("admit descendant-position source");
    resources
        .admit(STYLESHEET, stylesheet.into_bytes())
        .expect("admit descendant-position stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile descendant child-axis position patterns");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("descendant-child-position", "result", SOURCE))
        .expect("admit descendant-position request");
    let results = execute_transform_set(builder.seal())
        .expect("execute descendant child-axis position patterns");
    assert_eq!(
        results.by_request["descendant-child-position"].serialized,
        "<out><source><first></first><other></other><first></first><other></other></source><temporary><first></first><other></other><first></first><other></other></temporary></out>"
    );
}

#[test]
fn ordered_position_and_attribute_patterns_share_source_and_temporary_semantics() {
    const SOURCE: &str = "urn:fastxslt:ordered-position-attribute:source";
    const STYLESHEET: &str = "urn:fastxslt:ordered-position-attribute:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:variable name="temporary"><doc><foo att1="c"/><foo att2="ok"/><foo att1="c"/></doc></xsl:variable>
        <xsl:template match="/"><out><a><xsl:apply-templates select="doc/foo" mode="a"/><xsl:apply-templates select="$temporary/doc/foo" mode="a"/></a><b><xsl:apply-templates select="doc/foo" mode="b"/><xsl:apply-templates select="$temporary/doc/foo" mode="b"/></b><c><xsl:apply-templates select="doc/foo" mode="c"/><xsl:apply-templates select="$temporary/doc/foo" mode="c"/></c></out></xsl:template>
        <xsl:template match="foo[2][@att2='ok']" mode="a"><hit/></xsl:template>
        <xsl:template match="foo[position()=2 and @att2='ok']" mode="b"><hit/></xsl:template>
        <xsl:template match="foo[@att1='c'][2]" mode="c"><hit/></xsl:template>
        <xsl:template match="foo" mode="a"/><xsl:template match="foo" mode="b"/><xsl:template match="foo" mode="c"/>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 16_384, 32_768));
    resources
        .admit(
            SOURCE,
            b"<doc><foo att1=\"c\"/><foo att2=\"ok\"/><foo att1=\"c\"/></doc>".to_vec(),
        )
        .expect("admit ordered position/attribute source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit ordered position/attribute stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile ordered position/attribute patterns");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("ordered-position-attribute", "result", SOURCE))
        .expect("admit ordered position/attribute request");
    let results =
        execute_transform_set(builder.seal()).expect("execute ordered position/attribute patterns");
    assert_eq!(
        results.by_request["ordered-position-attribute"].serialized,
        "<out><a><hit></hit><hit></hit></a><b><hit></hit><hit></hit></b><c><hit></hit><hit></hit></c></out>"
    );
}

#[test]
fn sequential_match_predicates_share_filtered_focus_across_source_and_temporary_trees() {
    const SOURCE: &str = "urn:fastxslt:sequential-match-source";
    const STYLESHEET: &str = "urn:fastxslt:sequential-match-stylesheet";
    let items = r#"<x num="1"/><x num="2"/><x num="3"/><x num="4"/><x num="5"/><x num="6"/><x num="7"/><x num="8"/><x num="9"/><x num="10"/><x num="11"/><x num="12"/>"#;
    let stylesheet = format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:variable name="temporary"><root>{items}</root></xsl:variable>
          <xsl:template match="/"><out>
            <xsl:apply-templates select="root/x" mode="p20"/><xsl:apply-templates select="root/x" mode="p21"/><xsl:apply-templates select="root/x" mode="p22"/><xsl:apply-templates select="root/x" mode="p23"/><xsl:apply-templates select="root/x" mode="p24"/><xsl:apply-templates select="root/x" mode="p25"/><xsl:apply-templates select="root/x" mode="p26"/>
            <xsl:apply-templates select="$temporary/root/x" mode="p20"/><xsl:apply-templates select="$temporary/root/x" mode="p21"/><xsl:apply-templates select="$temporary/root/x" mode="p22"/><xsl:apply-templates select="$temporary/root/x" mode="p23"/><xsl:apply-templates select="$temporary/root/x" mode="p24"/><xsl:apply-templates select="$temporary/root/x" mode="p25"/><xsl:apply-templates select="$temporary/root/x" mode="p26"/>
          </out></xsl:template>
          <xsl:template match="x[(position() mod 2)=1][position() &gt; 3]" mode="p20"><p20/></xsl:template>
          <xsl:template match="x[(position() mod 2)=1][position() &gt; 3][position()=2]" mode="p21"><p21/></xsl:template>
          <xsl:template match="x[(position() mod 2) &gt; 0][position() &gt; 3][2]" mode="p22"><p22/></xsl:template>
          <xsl:template match="x[(position() mod 2)=1][position() &gt; 3][last()]" mode="p23"><p23/></xsl:template>
          <xsl:template match="x[(position() mod 2)=1][@num &gt; 5][last()]" mode="p24"><p24/></xsl:template>
          <xsl:template match="x[(@num mod 3)=2][position() &gt; 2][last()]" mode="p25"><p25/></xsl:template>
          <xsl:template match="x[(position() mod 2)=1][2][@num &lt; 10]" mode="p26"><p26/></xsl:template>
          <xsl:template match="x" mode="p20"/><xsl:template match="x" mode="p21"/><xsl:template match="x" mode="p22"/><xsl:template match="x" mode="p23"/><xsl:template match="x" mode="p24"/><xsl:template match="x" mode="p25"/><xsl:template match="x" mode="p26"/>
        </xsl:stylesheet>"#
    );
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 100_000, 200_000));
    resources
        .admit(SOURCE, format!("<root>{items}</root>").into_bytes())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.into_bytes())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile sequential predicates");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(100_000));
    builder
        .add(request("sequential-match", "result", SOURCE))
        .expect("admit request");
    let results = execute_transform_set(builder.seal()).expect("execute sequential predicates");
    assert_eq!(
        results.by_request["sequential-match"].serialized,
        "<out><p20></p20><p20></p20><p20></p20><p21></p21><p22></p22><p23></p23><p24></p24><p25></p25><p26></p26><p20></p20><p20></p20><p20></p20><p21></p21><p22></p22><p23></p23><p24></p24><p25></p25><p26></p26></out>"
    );
}

#[test]
fn chained_child_match_predicates_recompute_focus_after_each_filter() {
    const SOURCE: &str = "urn:fastxslt:chained-match:source";
    const STYLESHEET: &str = "urn:fastxslt:chained-match:stylesheet";
    let mut builder = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    builder.admit(SOURCE, br#"<bookstore specialty="novel"><book id="1"><title>Book 1</title></book><book id="2"><title>Book 2</title></book><book id="3"><title>Book 3</title></book><book id="4"><title>Book 4</title></book></bookstore>"#.to_vec()).expect("source");
    builder.admit(STYLESHEET, br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="bookstore/book" mode="a"/><xsl:text>|</xsl:text><xsl:apply-templates select="bookstore/book" mode="b"/><xsl:text>|</xsl:text><xsl:apply-templates select="bookstore/book" mode="c"/></xsl:template><xsl:template match="bookstore[@specialty='novel'][1]/book[position() &lt; 4][title != 'Book 1']" mode="a"><xsl:value-of select="@id"/></xsl:template><xsl:template match="bookstore[1][@specialty='novel']/book[title != 'Book 1'][position() &lt; 4]" mode="b"><xsl:value-of select="@id"/></xsl:template><xsl:template match="node()[position() = last()][name() = 'bookstore']/book[title != 'Book 1'][position() &lt; last()][position() &lt; last()]" mode="c"><xsl:value-of select="@id"/></xsl:template><xsl:template match="*" mode="a"/><xsl:template match="*" mode="b"/><xsl:template match="*" mode="c"/></xsl:stylesheet>"#.to_vec()).expect("stylesheet");
    let snapshot = builder.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile");
    let mut transforms = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    transforms
        .add(request("chained-match", "result", SOURCE))
        .expect("request");
    let results = execute_transform_set(transforms.seal()).expect("execute");
    assert_eq!(results.by_request["chained-match"].serialized, "23|234|2");
}

#[test]
fn named_sibling_positions_ignore_processing_instruction_targets() {
    let source = b"<r><?a first?><a>A</a><a>B</a><?a last?></r>";
    let stylesheet =
        br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates select="r/node()"/></xsl:template>
        <xsl:template match="a[position()=1]">first:<xsl:value-of select="."/>;</xsl:template>
        <xsl:template match="a[position()=last()]">last:<xsl:value-of select="."/>;</xsl:template>
    </xsl:stylesheet>"#;
    check_element_positions(source, stylesheet, "first:A;last:B;");
}

#[test]
fn element_patterns_require_element_candidates_and_siblings() {
    let source = b"<r a='att'><?a first?><a k='yes'>A</a><a k='yes'>B</a><?a last?></r>";
    for (pattern, expected) in [
        ("a", "hit:A;hit:B;"),
        ("a[(position() mod 2)=1][1]", "hit:A;B"),
        ("a[position()=1][@k='yes']", "hit:A;B"),
        ("r//a[position()!=1]", "Ahit:B;"),
        ("r//a[position()=last()]", "Ahit:B;"),
        ("r/a", "hit:A;hit:B;"),
    ] {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
            <xsl:output method="text"/>
            <xsl:template match="/"><xsl:apply-templates select="r/@a"/><xsl:apply-templates select="r/node()"/></xsl:template>
            <xsl:template match="@*"/>
            <xsl:template match="{pattern}">hit:<xsl:value-of select="."/>;</xsl:template>
        </xsl:stylesheet>"#
        );
        check_element_positions(source, sheet.as_bytes(), expected);
        if pattern == "r//a[position()=last()]" {
            let nested = sheet.replace("r/node()", "r//a");
            check_element_positions(
                b"<r><g><a>A</a><a>B</a></g><g><a>C</a></g></r>",
                nested.as_bytes(),
                "Ahit:B;hit:C;",
            );
        }
    }
}

fn check_element_positions(source: &[u8], stylesheet: &[u8], expected: &str) {
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8192, 16384));
    resources.admit("urn:source", source.to_vec()).unwrap();
    resources.admit("urn:sheet", stylesheet.to_vec()).unwrap();
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, "urn:sheet").unwrap();
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4096));
    builder
        .add(request("sibling-kind", "result", "urn:source"))
        .unwrap();
    let results = execute_transform_set(builder.seal()).unwrap();
    assert_eq!(results.by_request["sibling-kind"].serialized, expected);
}

#[test]
fn positive_number_in_conjunction_is_boolean_on_source_and_temporary_trees() {
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:variable name="t"><r><a k="x" label="D"/><a>E</a><a k="x" label="F"/></r></xsl:variable>
        <xsl:template match="/"><xsl:apply-templates select="r/a"/>/<xsl:apply-templates select="$t/r/a"/></xsl:template>
        <xsl:template match="a[2 and @k='x']"><xsl:value-of select="@label"/></xsl:template>
        <xsl:template match="a"/>
    </xsl:stylesheet>"#;
    check_element_positions(
        br#"<r><a k="x" label="A"/><a>B</a><a k="x" label="C"/></r>"#,
        stylesheet,
        "AC/DF",
    );
}

#[test]
fn source_pattern_literal_equality_charges_borrowed_attribute_values() {
    check_literal_reads(
        br#"<a xmlns:p="urn:p" p:k="y" ignored="unread" k="y" b=""/>"#,
        &[
            ("a[@k='y'][@b='']", 2),
            ("a[@k='y' and @k='y']", 1),
            ("a[@k='y']", 1),
            ("*[@k='y']", 1),
            ("a[2 and @k='y']", 1),
            ("a[1][@k='y']", 1),
            ("a[@k='y'][1]", 2),
        ],
    );
}

#[test]
fn source_node_string_predicates_charge_descendants_after_name_match() {
    check_literal_reads(
        b"<r><a>A<n>B</n><!--ignored--><?p ignored?></a><b/></r>",
        &[
            ("a[.='AB']", 6),
            ("a[.!='B']", 6),
            ("a[.='C' or .='AB']", 6),
            ("a[contains(.,'AB')]", 6),
        ],
    );
}

fn check_literal_reads(xml: &[u8], cases: &[(&str, usize)]) {
    use super::{
        CancellationToken, Document, InvocationControl, WorkDomain, WorkLimits, parse_document,
    };
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:source",
            xml,
            crate::runtime::golden_runtime_experiment::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for &(pattern, reads) in cases {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="{pattern}">hit</xsl:template></xsl:stylesheet>"#
        );
        let mut resources = ResourceSetBuilder::new(ResourceLimits::new(1, 8192, 8192));
        resources.admit("urn:sheet", sheet.into_bytes()).unwrap();
        let program = compile_resource(&resources.seal(), "urn:sheet").unwrap();
        let run = |budget| {
            let mut limits = WorkLimits::unbounded();
            limits.xdm_string_value_nodes = budget;
            let mut control = InvocationControl::new(CancellationToken::new(), limits);
            let result = execute(&program, &source, "literal", &mut control);
            (result, control.consumed(WorkDomain::XdmStringValueNode))
        };
        let (result, used) = run(reads);
        assert_eq!(result.unwrap(), "hit", "{pattern}");
        assert_eq!(used, reads, "{pattern}");
        assert!(
            run(reads - 1).0.unwrap_err().contains("FXCT0002"),
            "{pattern}"
        );
        let mut cancelled = InvocationControl::unbounded()
            .cancelling_on_charge(WorkDomain::XdmStringValueNode, reads - 1);
        assert!(
            execute(&program, &source, "cancel", &mut cancelled)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(run(reads).0.unwrap(), "hit", "{pattern}");
    }
}

#[test]
fn wildcard_numeric_attribute_uses_xml_spaces_on_source_and_temporary_trees() {
    let stylesheet=br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:variable name="t"><r><a k="&#160;4" label="N"/><a k="004.0" label="T"/><a k="4e0" label="E"/></r></xsl:variable>
        <xsl:template match="/"><xsl:apply-templates select="r/a"/>/<xsl:apply-templates select="$t/r/a"/></xsl:template>
        <xsl:template match="*[@k=4]"><xsl:value-of select="@label"/></xsl:template>
    </xsl:stylesheet>"#;
    check_element_positions(br#"<r xmlns:p="urn:p"><a p:k="4" label="P"/><a k="4&#160;" label="N"/><a k="&#9;4 " label="S"/><a k="+4" label="X"/></r>"#,stylesheet,"S/T");
}

#[test]
fn wildcard_numeric_attribute_charges_matched_name_only() {
    check_literal_reads(
        br#"<a xmlns:p="urn:p" p:k="4" other="4" k="04"/>"#,
        &[("*[@k=4]", 1)],
    );
}

#[test]
fn sequential_match_numeric_attribute_charges_and_xml_whitespace() {
    check_literal_reads(
        br#"<a k="4"/>"#,
        &[("a[1][@k=4]", 1), ("a[(@k mod 3)=1][last()]", 1)],
    );
}

#[test]
fn sequential_match_numeric_attribute_converts_xml_spaces_only() {
    for pattern in ["a[@k=4][last()]", "a[(@k mod 3)=1][last()]"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="{pattern}"><xsl:value-of select="@label"/></xsl:template></xsl:stylesheet>"#
        );
        check_element_positions(
            br#"<r><a k=" 4 " label="Y"/><a k="&#160;4" label="N"/></r>"#,
            sheet.as_bytes(),
            "Y",
        );
    }
}

#[test]
fn relative_named_descendant_patterns_vary_depth_and_retry_ancestors() {
    use super::{
        CancellationToken, Document, InvocationControl, WorkDomain, WorkLimits, parse_document,
    };
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let xml = br#"<r xmlns:p="urn:p"><a><b><c/><x><x><c/></x></x><x><b><c/></b></x></b><x><x><b><c/><x><x><c/></x></x></b></x></x><p:b><c/></p:b><b><p:c/><?c data?></b></a><p:a><b><c/></b></p:a></r>"#;
    let source = Document::from_parsed(
        parse_document(
            "urn:source",
            xml,
            crate::runtime::golden_runtime_experiment::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for (pattern, expected) in [
        ("a/b//c", "YYYNNNN"),
        ("a//b/c", "YNYYNNN"),
        ("a//b//c", "YYYYYNN"),
        ("a/child::b//child::c", "YYYNNNN"),
    ] {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
          <xsl:output method="text"/>
          <xsl:template match="c">N</xsl:template>
          <xsl:template match="{pattern}">Y</xsl:template></xsl:stylesheet>"#
        );
        let mut resources = ResourceSetBuilder::new(ResourceLimits::new(1, 8192, 8192));
        resources.admit("urn:sheet", sheet.into_bytes()).unwrap();
        let program = compile_resource(&resources.seal(), "urn:sheet").unwrap();
        let run = |budget| {
            let mut limits = WorkLimits::unbounded();
            limits.xpath_node_visits = budget;
            let mut control = InvocationControl::new(CancellationToken::new(), limits);
            let result = execute(&program, &source, "depth", &mut control);
            (result, control.consumed(WorkDomain::XPathNodeVisit))
        };
        let (result, used) = run(usize::MAX);
        assert_eq!(result.unwrap(), expected, "{pattern}");
        assert!(run(used - 1).0.unwrap_err().contains("FXCT0002"));
        let mut cancelled = InvocationControl::unbounded()
            .cancelling_on_charge(WorkDomain::XPathNodeVisit, used - 1);
        assert!(
            execute(&program, &source, "cancel", &mut cancelled)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(run(used).0.unwrap(), expected);
    }
}
