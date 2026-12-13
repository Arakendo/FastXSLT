use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_current_name_predicates_retain_the_outer_source_focus() {
    const SOURCE: &str = "urn:fastxslt:current-name-predicate:source";
    const STYLESHEET: &str = "urn:fastxslt:current-name-predicate:stylesheet";
    let stylesheet =
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="text"/>
      <xsl:template match="/"><xsl:apply-templates select="//*"/></xsl:template>
      <xsl:template match="*"><xsl:if test="not(descendant::*[name()=name(current())] | following::*[name()=name(current())])"><xsl:value-of select="name()"/>=<xsl:value-of select="count(/descendant::*[name()=name(current())])"/>:<xsl:for-each select="//*[name()=name(current())]/*"><xsl:value-of select="name()"/></xsl:for-each>;</xsl:if></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 16_384, 32_768));
    resources
        .admit(
            SOURCE,
            b"<doc><a><a xmlns='urn:inner'><x/></a></a><b/><a><y/><z/></a></doc>".to_vec(),
        )
        .expect("admit current-name-predicate source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit current-name-predicate stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile current-name predicates");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("current-name-predicate", "result", SOURCE))
        .expect("admit current-name-predicate request");

    let results = execute_transform_set(builder.seal()).expect("execute current-name predicates");
    assert_eq!(
        results.by_request["current-name-predicate"].serialized,
        "doc=1:aba;x=1:;b=1:;a=3:axyz;y=1:;z=1:;"
    );
}

#[test]
fn xslt10_current_name_and_attribute_predicate_selects_the_first_matching_descendant() {
    const SOURCE: &str = "urn:fastxslt:current-name-attribute:source";
    const STYLESHEET: &str = "urn:fastxslt:current-name-attribute:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item cell=\"1\">first</item><item cell=\"2\">second</item><other cell=\"2\">other</other><item cell=\"2\">later</item></doc>".to_vec(),
        )
        .expect("admit current-name attribute source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="doc/item[@cell='1']"/></xsl:template><xsl:template match="item"><xsl:value-of select="//*[name()=name(current()) and @cell='2']"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit current-name attribute stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile current-name and attribute predicate");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("current-name-attribute", "result", SOURCE))
        .expect("admit current-name attribute request");

    let results = execute_transform_set(builder.seal())
        .expect("execute current-name and attribute predicate");
    assert_eq!(
        results.by_request["current-name-attribute"].serialized,
        "second"
    );
}

#[test]
fn xslt10_current_name_attribute_predicate_compares_lexical_qnames() {
    const SOURCE: &str = "urn:fastxslt:current-name-attribute:source";
    const STYLESHEET: &str = "urn:fastxslt:current-name-attribute:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc><p:item xmlns:p="urn:a" cell="1"/><q:item xmlns:q="urn:a" cell="2">other prefix</q:item><p:item xmlns:p="urn:b" cell="2">rebound</p:item><p:item xmlns:p="urn:a" cell="2">later</p:item></doc>"#.to_vec(),
        )
        .expect("admit current-name attribute source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="doc/*[@cell='1']"/></xsl:template><xsl:template match="*"><xsl:value-of select="//*[name()=name(current()) and @cell='2']"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit current-name attribute stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile current-name and attribute predicate");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("current-name-attribute", "result", SOURCE))
        .expect("admit current-name attribute request");

    let results = execute_transform_set(builder.seal())
        .expect("execute current-name and attribute predicate");
    assert_eq!(
        results.by_request["current-name-attribute"].serialized,
        "rebound"
    );
}

#[test]
fn xslt10_current_name_predicate_preserves_function_name_tokens() {
    const STYLE: &str = "urn:current-name:tokens";
    for (comparison, valid) in [
        ("name () = name ( current () )", true),
        ("n ame()=name(current())", false),
        ("name()=na me(current())", false),
        ("name()=name(cur rent())", false),
    ] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:template match="/"><xsl:value-of select="//*[@brand='sand' and {comparison}]"/></xsl:template></xsl:stylesheet>"#
        );
        let mut resources = ResourceSetBuilder::new(ResourceLimits::new(1, 8192, 8192));
        resources.admit(STYLE, style.into_bytes()).unwrap();
        let compiled = compile_resource(&resources.seal(), STYLE);
        if valid {
            compiled.expect("spaces between XPath tokens are legal");
        } else {
            let failure = compiled.expect_err("split names fail during compilation");
            assert_eq!(failure.code, "XPST0003", "{comparison}");
        }
    }
}

#[test]
fn xslt10_local_node_set_predicate_compares_attribute_to_outer_current_name() {
    const SOURCE: &str = "urn:fastxslt:current-name-variable:source";
    const STYLESHEET: &str = "urn:fastxslt:current-name-variable:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<root><lookup><node Name=\"alpha\">A</node><node Name=\"beta\">B</node><node Name=\"gamma\">G</node></lookup><subjects><alpha/><beta/></subjects></root>".to_vec(),
        )
        .expect("admit current-name variable source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="root/subjects/*"><xsl:variable name="lookup" select="/root/lookup/node[@Name = name(current())]"/><xsl:value-of select="$lookup"/><xsl:text>|</xsl:text></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit current-name variable stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile current-name local node-set variable");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("current-name-variable", "result", SOURCE))
        .expect("admit current-name variable request");

    let results = execute_transform_set(builder.seal())
        .expect("execute current-name local node-set variable");
    assert_eq!(
        results.by_request["current-name-variable"].serialized,
        "A|B|"
    );
}
