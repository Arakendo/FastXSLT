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
