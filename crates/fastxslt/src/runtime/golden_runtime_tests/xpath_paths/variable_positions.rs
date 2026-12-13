use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_variable_node_sequence_supports_a_variable_position_filter() {
    const SOURCE: &str = "urn:fastxslt:xslt10-variable-sequence-position:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-variable-sequence-position:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="/">
          <xsl:variable name="nodes" select="doc/n"/>
          <out><xsl:call-template name="visit"><xsl:with-param name="path" select="$nodes"/></xsl:call-template></out>
        </xsl:template>
        <xsl:template name="visit">
          <xsl:param name="path"/>
          <selected><xsl:for-each select="/doc/n">
              <xsl:variable name="pos" select="position()"/>
              <xsl:for-each select="$path[$pos]"><xsl:value-of select="."/></xsl:for-each>
          </xsl:for-each></selected>
          <values><xsl:for-each select="/doc/n">
              <xsl:variable name="pos" select="position()"/>
              <xsl:value-of select="concat($path[number($pos)], '|')"/>
              <xsl:if test="$pos &lt; count($path)">+</xsl:if>
          </xsl:for-each></values>
        </xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc><n>10</n><n>20</n><n>30</n></doc>".to_vec())
        .expect("admit variable-position source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit variable-position stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile variable-position stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("variable-position", "result", SOURCE))
        .expect("admit variable-position request");

    let results = execute_transform_set(builder.seal()).expect("execute variable position");
    assert_eq!(
        results.by_request["variable-position"].serialized,
        "<out><selected>102030</selected><values>10|+20|+30|</values></out>"
    );
}

#[test]
fn xslt10_numeric_variables_select_path_positions() {
    const SOURCE: &str = "urn:fastxslt:xslt10-variable-position:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-variable-position:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:variable name="first" select="1"/>
        <xsl:variable name="third" select="3"/>
        <xsl:variable name="fraction" select="'2.5'"/>
        <xsl:template match="doc"><xsl:variable name="rtf">2</xsl:variable><xsl:value-of select="a[position() = $first]"/>|<xsl:value-of select="a[$third]"/>|<xsl:value-of select="a[$third = position()]"/>|<xsl:value-of select="a[$fraction]"/>|<xsl:value-of select="a[position() = $fraction]"/>|<xsl:value-of select="a[$rtf]"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><a>A</a><a>B</a><a>C</a></doc>".to_vec())
        .expect("admit variable-position source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit variable-position stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile variable positions");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xslt10-variable-position", "result", SOURCE))
        .expect("admit variable-position request");

    let results = execute_transform_set(builder.seal()).expect("execute variable positions");
    assert_eq!(
        results.by_request["xslt10-variable-position"].serialized,
        // A nonempty string is true as a bare predicate, but converts to
        // fractional 2.5 in an explicit numeric position comparison.
        "A|C|C|A||A"
    );
}

#[test]
fn xslt10_descendant_child_variable_positions_preserve_per_parent_focus() {
    const SOURCE: &str = "urn:fastxslt:xslt10-descendant-position:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-descendant-position:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates select="doc/group"/></xsl:template>
        <xsl:template match="group"><xsl:variable name="pos" select="2"/><xsl:value-of select=".//item[$pos]"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><group><item>A</item><nested><item>B</item><item>C</item></nested></group></doc>"
                .to_vec(),
        )
        .expect("admit descendant-position source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit descendant-position stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile descendant-position stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("descendant-position", "result", SOURCE))
        .expect("admit descendant-position request");

    let results =
        execute_transform_set(builder.seal()).expect("execute descendant-position transform");
    assert_eq!(results.by_request["descendant-position"].serialized, "C");
}

#[test]
fn xslt10_numeric_variable_predicates_use_reverse_axis_proximity_positions() {
    const SOURCE: &str = "urn:fastxslt:xslt10-reverse-variable-position:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-reverse-variable-position:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates select="root/e"/></xsl:template>
        <xsl:template match="e"><xsl:variable name="nearest" select="1"/><xsl:value-of select="preceding::text()[$nearest]"/>|<xsl:value-of select="preceding::text()[position() = $nearest]"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<root>one<a/>two<b/>three<e/></root>".to_vec())
        .expect("admit reverse-variable-position source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit reverse-variable-position stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile reverse variable position");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("reverse-variable-position", "result", SOURCE))
        .expect("admit reverse-variable-position request");

    let results = execute_transform_set(builder.seal()).expect("execute reverse variable position");
    assert_eq!(
        results.by_request["reverse-variable-position"].serialized,
        "three|three"
    );
}

#[test]
fn explicit_position_equality_preserves_types_and_document_order() {
    use super::{
        CancellationToken, Document, InvocationControl, WorkDomain, WorkLimits, XML_LIMITS,
        parse_document,
    };
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let xml = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output method="text"/>
      <xsl:variable name="yes" select="true()"/>
      <xsl:variable name="one" select="1"/>
      <xsl:variable name="no" select="false()"/>
      <xsl:template match="doc">
        <xsl:variable name="positions" select="n"/>
        <xsl:variable name="string" select="'true'"/>
        <xsl:variable name="rtf">2</xsl:variable>
        <xsl:value-of select="a[position()=$yes]"/>|<xsl:value-of select="a[$no=position()]"/>|<xsl:value-of select="a[position()=$string]"/>|<xsl:value-of select="a[position()=$rtf]"/>|<xsl:value-of select="a[$positions=position()]"/><xsl:text>|</xsl:text>
        <xsl:for-each select="row"><xsl:sort select="k[position()=$yes]"/><xsl:value-of select="@id"/></xsl:for-each><xsl:text>|</xsl:text>
        <xsl:for-each select="row"><xsl:sort select="k[$positions=position()]"/><xsl:value-of select="@id"/></xsl:for-each>
        <xsl:text>|</xsl:text>
        <xsl:for-each select="row">
          <xsl:sort select="preceding-sibling::a[position()=$one]"/>
          <xsl:value-of select="@id"/>
          <xsl:value-of select="preceding-sibling::a[position()=$one]"/>
          <xsl:value-of select="preceding-sibling::a[position()=$positions]"/>
        </xsl:for-each>
      </xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(1, 8192, 8192));
    resources.admit("urn:positions", xml.to_vec()).unwrap();
    let program = compile_resource(&resources.seal(), "urn:positions").unwrap();
    let source=Document::from_parsed(parse_document("urn:doc",br#"<doc><n>3</n><n>1</n><a>A</a><a>B</a><a>C</a><row id="x"><k>z</k><k>z</k><k>a</k></row><a>AA</a><row id="y"><k>a</k><k>a</k><k>z</k></row></doc>"#,XML_LIMITS).unwrap()).unwrap();
    let run = |control: &mut InvocationControl| execute(&program, &source, "positions", control);
    let mut full = InvocationControl::unbounded();
    let expected = "A|||B|A|yx|yx|yAABxCA";
    assert_eq!(run(&mut full).unwrap(), expected);
    let work = full.consumed(WorkDomain::XPathOperation);
    for limit in [work - 1, work] {
        let mut limits = WorkLimits::unbounded();
        limits.xpath_operations = limit;
        let output = run(&mut InvocationControl::new(
            CancellationToken::new(),
            limits,
        ));
        if limit == work {
            assert_eq!(output.unwrap(), expected);
        } else {
            assert!(output.unwrap_err().contains("FXCT0002"));
        }
    }
    assert!(run(&mut InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathOperation,1)).unwrap_err().contains("FXCT0001"));
    assert_eq!(run(&mut InvocationControl::unbounded()).unwrap(), expected);
}
