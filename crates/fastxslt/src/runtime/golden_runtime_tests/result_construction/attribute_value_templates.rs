use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn literal_result_attribute_name_avt_uses_the_retained_source_lexical_prefix() {
    const SOURCE: &str = "urn:fastxslt:name-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:name-avt:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<doc xmlns:p="urn:example"><p:item/></doc>"#.to_vec(),
        )
        .expect("admit namespaced source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:example"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:apply-templates select="doc/*"/></xsl:template><xsl:template match="p:item"><out source-name="{name(.)}"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile context-name AVT");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("namespaced-name-avt", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute context-name AVT");
    assert_eq!(
        results.by_request["namespaced-name-avt"].serialized,
        "<out xmlns:p=\"urn:example\" source-name=\"p:item\"></out>"
    );
}

#[test]
fn literal_result_attribute_composes_multiple_source_paths() {
    const SOURCE: &str = "urn:fastxslt:multi-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:multi-avt:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<doc><text name="a{" size="1}">   {{} </text><text name="b}" size="{">   { </text></doc>"#.to_vec(),
        )
        .expect("admit brace-bearing source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:for-each select="//text"><a href="{@name}{@size}{text()}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile multi-path AVT");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("multi-path-avt", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute multi-path AVT");
    assert_eq!(
        results.by_request["multi-path-avt"].serialized,
        "<a href=\"a{1}   {{} \"></a><a href=\"b}{   { \"></a>"
    );
}

#[test]
fn literal_result_attribute_composes_parenthesized_path_and_escaped_brace() {
    const SOURCE: &str = "urn:fastxslt:parenthesized-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:parenthesized-avt:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<doc><text name="a"/><text name="b"/></doc>"#.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:for-each select="//text"><a left="{{{(@name)}" right="{(@name)}}}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile parenthesized escaped-brace AVT");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("parenthesized-avt", "result", SOURCE))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute parenthesized escaped-brace AVT");
    assert_eq!(
        results.by_request["parenthesized-avt"].serialized,
        "<a left=\"{a\" right=\"a}\"></a><a left=\"{b\" right=\"b}\"></a>"
    );
}

#[test]
fn literal_result_attribute_composes_multiple_numeric_expressions() {
    const SOURCE: &str = "urn:fastxslt:numeric-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:numeric-avt:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<doc><text size="1"/><text size="5"/></doc>"#.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:for-each select="//text"><out value="{(@size + 1)} + {@size div 2}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile numeric AVT");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("numeric-avt", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute numeric AVT");
    assert_eq!(
        results.by_request["numeric-avt"].serialized,
        "<out value=\"2 + 0.5\"></out><out value=\"6 + 2.5\"></out>"
    );
}

#[test]
fn xslt10_literal_attribute_composes_text_with_first_source_path_node() {
    const SOURCE: &str = "urn:fastxslt:mixed-path-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:mixed-path-avt:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<docs><doc2><doc3><a level="first"/><a level="second"/></doc3></doc2></docs>"#
                .to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out href="before:{.//doc2/doc3/a/@level}:after" empty="before:{missing/@value}:after"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile mixed path AVT");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("mixed-path-avt", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute mixed path AVT");
    assert_eq!(
        results.by_request["mixed-path-avt"].serialized,
        "<out href=\"before:first:after\" empty=\"before::after\"></out>"
    );
}

#[test]
fn xslt10_literal_attribute_composes_text_with_source_attribute_integer_offset() {
    const SOURCE: &str = "urn:fastxslt:attribute-offset-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:attribute-offset-avt:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br#"<response indice="1"/>"#.to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="response"><out y="before{@indice - 1}after"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile attribute-offset AVT");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("attribute-offset-avt", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute attribute-offset AVT");
    assert_eq!(
        results.by_request["attribute-offset-avt"].serialized,
        "<out y=\"before0after\"></out>"
    );
}

#[test]
fn xslt10_literal_attribute_concatenates_two_source_attributes_inside_text() {
    const SOURCE: &str = "urn:fastxslt:attribute-concat-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:attribute-concat-avt:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br#"<doc a="Front" b="Back"/>"#.to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="doc"><out z="Before{concat(@a,@b)}After"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile attribute-concat AVT");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("attribute-concat-avt", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute attribute-concat AVT");
    assert_eq!(
        results.by_request["attribute-concat-avt"].serialized,
        "<out z=\"BeforeFrontBackAfter\"></out>"
    );
}

#[test]
fn xslt10_literal_attribute_compares_two_source_attributes_with_starts_with() {
    const SOURCE: &str = "urn:fastxslt:attribute-starts-with-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:attribute-starts-with-avt:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br#"<doc a="fools" b="foo"/>"#.to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="doc"><out z="Before{starts-with(@a,@b)}After"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile attribute starts-with AVT");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("attribute-starts-with-avt", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute attribute starts-with AVT");
    assert_eq!(
        results.by_request["attribute-starts-with-avt"].serialized,
        "<out z=\"BeforetrueAfter\"></out>"
    );
}

#[test]
fn xslt10_literal_attribute_concatenates_literal_with_global_variable() {
    const SOURCE: &str = "urn:fastxslt:literal-variable-concat-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:literal-variable-concat-avt:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="color" select="'red'"/><xsl:template match="doc"><out style="{concat('border: solid ',$color)}"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile literal-variable concat AVT");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("literal-variable-concat-avt", "result", SOURCE))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute literal-variable concat AVT");
    assert_eq!(
        results.by_request["literal-variable-concat-avt"].serialized,
        "<out style=\"border: solid red\"></out>"
    );
}
