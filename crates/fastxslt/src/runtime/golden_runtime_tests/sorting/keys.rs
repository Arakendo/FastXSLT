//! Sort key evaluation against the current source and variable bindings.

use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_sort_uses_a_bounded_attribute_substring_key() {
    const SOURCE: &str = "urn:fastxslt:xslt10-substring-sort:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-substring-sort:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc><item key="zc5"/><item key="ua3"/><item key="yb7"/><item key="xd2"/></doc>"#
                .to_vec(),
        )
        .expect("admit substring-sort source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="doc/item"><xsl:sort select="substring(@key,2,1)"/><xsl:value-of select="@key"/><xsl:text>,</xsl:text></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit substring-sort stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile substring sort key");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("substring-sort", "result", SOURCE))
        .expect("admit substring-sort request");

    let results = execute_transform_set(builder.seal()).expect("execute substring sort key");
    assert_eq!(
        results.by_request["substring-sort"].serialized,
        "ua3,yb7,zc5,xd2,"
    );
}

#[test]
fn xslt10_sort_uses_an_existential_child_path_string_comparison() {
    const SOURCE: &str = "urn:fastxslt:xslt10-path-comparison-sort:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-path-comparison-sort:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc><author id="bob"><last-name>Bob</last-name></author><author id="alice"><last-name>Alice</last-name></author><author id="also-bob"><last-name>Jones</last-name><last-name>Bob</last-name></author></doc>"#.to_vec(),
        )
        .expect("admit path-comparison sort source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="doc/author"><xsl:sort select="last-name = 'Bob'"/><xsl:value-of select="@id"/><xsl:text>|</xsl:text></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit path-comparison sort stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile path-comparison sort key");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("path-comparison-sort", "result", SOURCE))
        .expect("admit path-comparison sort request");

    let results = execute_transform_set(builder.seal()).expect("execute path-comparison sort key");
    assert_eq!(
        results.by_request["path-comparison-sort"].serialized,
        "alice|bob|also-bob|"
    );
}

#[test]
fn xslt10_sort_supports_numeric_variable_position_keys() {
    const SOURCE: &str = "urn:fastxslt:xslt10-variable-position-sort:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-variable-position-sort:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="global-index" select="2"/>
        <xsl:template match="/">
          <out>
            <local><xsl:variable name="index" select="1"/><xsl:for-each select="doc/row"><xsl:sort select="*[$index]"/><xsl:value-of select="@id"/></xsl:for-each></local>
            <global><xsl:apply-templates select="doc/row" mode="global"><xsl:sort select="*[position() = $global-index]"/></xsl:apply-templates></global>
          </out>
        </xsl:template>
        <xsl:template match="row" mode="global"><xsl:value-of select="@id"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc><row id="a"><first>z</first><second>a</second></row><row id="b"><first>a</first><second>z</second></row></doc>"#.to_vec(),
        )
        .expect("admit variable-position sort source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit variable-position sort stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile variable-position sort stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("variable-position-sort", "result", SOURCE))
        .expect("admit variable-position sort request");

    let results = execute_transform_set(builder.seal()).expect("execute variable-position sort");
    assert_eq!(
        results.by_request["variable-position-sort"].serialized,
        "<out><local>ba</local><global>ab</global></out>"
    );
}

#[test]
fn xslt10_sort_selects_a_child_key_by_variable_lexical_name() {
    const SOURCE: &str = "urn:fastxslt:xslt10-variable-child-name-sort:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-variable-child-name-sort:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="left-column" select="'left'"/>
        <xsl:variable name="right-column" select="'right'"/>
        <xsl:template match="/">
          <out>
            <left><xsl:for-each select="doc/row"><xsl:sort select="./*[name(.) = $left-column]"/><xsl:value-of select="@id"/></xsl:for-each></left>
            <right><xsl:for-each select="doc/row"><xsl:sort select="*[$right-column = name(.)]"/><xsl:value-of select="@id"/></xsl:for-each></right>
          </out>
        </xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc><row id="a"><left>z</left><right>a</right></row><row id="b"><left>a</left><right>z</right></row></doc>"#.to_vec(),
        )
        .expect("admit variable-child-name sort source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit variable-child-name sort stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile variable-child-name sort stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("variable-child-name-sort", "result", SOURCE))
        .expect("admit variable-child-name sort request");

    let results = execute_transform_set(builder.seal()).expect("execute variable-child-name sort");
    assert_eq!(
        results.by_request["variable-child-name-sort"].serialized,
        "<out><left>ba</left><right>ab</right></out>"
    );

    let modern = stylesheet
        .windows(b"version=\"1.0\"".len())
        .position(|window| window == b"version=\"1.0\"")
        .map(|offset| {
            let mut modern = stylesheet.to_vec();
            modern[offset + 9] = b'3';
            modern
        })
        .expect("stylesheet has version declaration");
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit modern regression source");
    resources
        .admit(STYLESHEET, modern)
        .expect("admit modern regression stylesheet");
    let snapshot = resources.seal();
    let failure = compile_resource(&snapshot, STYLESHEET)
        .expect_err("modern variable child-name sort remains outside the admitted XPath slice");
    assert_eq!(failure.code, "FXXP1001");
}

#[test]
fn xslt10_sort_uses_the_first_node_from_a_context_path_key_lookup() {
    const SOURCE: &str = "urn:fastxslt:xslt10-key-sort:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-key-sort:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:key name="month-number" match="months/entry/number" use="../name"/><xsl:template match="/"><out><xsl:for-each select="doc/birthday"><xsl:sort select="key('month-number', month)" data-type="number"/><xsl:value-of select="@person"/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc><months><entry><name>Jan</name><number>1</number></entry><entry><name>Apr</name><number>4</number></entry><entry><name>Sep</name><number>9</number></entry></months><birthday person="late"><month>Sep</month></birthday><birthday person="early"><month>Jan</month></birthday><birthday person="middle"><month>Apr</month></birthday></doc>"#.to_vec(),
        )
        .expect("admit key sorting source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit key sorting stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile key sort");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-sort", "result", SOURCE))
        .expect("admit key sort request");

    let results = execute_transform_set(builder.seal()).expect("execute key sort");

    assert_eq!(
        results.by_request["key-sort"].serialized,
        "<out>earlymiddlelate</out>"
    );
}

#[test]
fn xslt10_sort_resolves_a_qualified_attribute_key() {
    const SOURCE: &str = "urn:fastxslt:xslt10-qualified-sort:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-qualified-sort:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<doc xmlns:p="urn:rank"><item p:rank="2">B</item><item p:rank="1">A</item></doc>"#
                .to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:rank"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/item"><xsl:sort select="@p:rank" data-type="number"/><xsl:value-of select="."/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile qualified sort key");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("qualified-sort", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute qualified sort key");

    assert_eq!(
        results.by_request["qualified-sort"].serialized,
        "<out xmlns:p=\"urn:rank\">AB</out>"
    );
}

#[test]
fn xslt10_sort_uses_the_shared_binary_numeric_evaluator() {
    const SOURCE: &str = "urn:fastxslt:xslt10-binary-numeric-sort:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-binary-numeric-sort:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="doc/item"><xsl:sort select="@height * @width" data-type="number"/><xsl:value-of select="@name"/><xsl:text>|</xsl:text></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            br#"<doc><item name="wide" height="3" width="4"/><item name="small" height="2" width="2"/><item name="tall" height="5" width="2"/></doc>"#.to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile numeric expression sort");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "xslt10-binary-numeric-sort",
            "binary-numeric-sort-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute numeric expression sort");

    assert_eq!(
        results.by_request["xslt10-binary-numeric-sort"].serialized,
        "small|tall|wide|"
    );
}
