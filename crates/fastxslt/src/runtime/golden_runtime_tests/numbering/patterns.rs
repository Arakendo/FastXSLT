//! Number selection by sibling position, level, count and from patterns.

use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_default_single_number_counts_matching_preceding_siblings() {
    const SOURCE: &str = "urn:fastxslt:xslt10-number:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-number:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="/"><out><xsl:for-each select="doc/item"><n><xsl:number level="single"/></n><p><xsl:number value="position()"/></p></xsl:for-each><values><xsl:number value="1999.499999"/>|<xsl:number value="1999.5"/>|<xsl:number value="'bad'"/>|<xsl:number value="0.42"/></values></out></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc><item/><other/><item/><item/></doc>".to_vec())
        .expect("admit numbering source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit numbering stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile xsl:number");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xslt10-number", "result", SOURCE))
        .expect("admit numbering request");

    let results = execute_transform_set(builder.seal()).expect("execute xsl:number");
    assert_eq!(
        results.by_request["xslt10-number"].serialized,
        "<out><n>1</n><p>1</p><n>2</n><p>2</p><n>3</n><p>3</p><values>1999|2000|NaN|0.42</values></out>"
    );
}

#[test]
fn xslt10_single_number_honors_static_count_and_from_patterns() {
    const STYLESHEET: &str = "urn:fastxslt:number-pattern";
    const SOURCE: &str = "urn:fastxslt:number-pattern-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/note | doc/chapter/*"/></out></xsl:template><xsl:template match="note"><n><xsl:number level="single" count="note" from="chapter" format="(01)"/></n></xsl:template><xsl:template match="inside"><n><xsl:number level="single" count="note" from="chapter"/></n></xsl:template><xsl:template match="other"/></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><note/><note/><chapter><note/><other/><note><inside/></note><note/></chapter></doc>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile number patterns");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("number-pattern", "number-pattern-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute number patterns");

    assert_eq!(
        results.by_request["number-pattern"].serialized,
        "<out><n>(01)</n><n>(02)</n><n>(01)</n><n>(02)</n><n>(03)</n></out>"
    );
}

#[test]
fn xslt10_single_number_counts_static_key_membership() {
    const STYLESHEET: &str = "urn:fastxslt:number-key-pattern";
    const SOURCE: &str = "urn:fastxslt:number-key-pattern-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:key name="selected" match="note" use="@flag"/><xsl:template match="/"><out><xsl:apply-templates select="doc/chapter/note"/></out></xsl:template><xsl:template match="note"><n><xsl:number count="key('selected','yes')" from="chapter"/></n></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            br#"<doc><chapter><note flag="yes"/><note flag="no"/><note flag="yes"/><note flag="yes"/></chapter></doc>"#.to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile key number pattern");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "number-key-pattern",
            "number-key-pattern-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute key number pattern");

    assert_eq!(
        results.by_request["number-key-pattern"].serialized,
        "<out><n>1</n><n></n><n>2</n><n>3</n></out>"
    );
}

#[test]
fn xslt10_single_number_requires_and_includes_the_from_boundary() {
    const STYLESHEET: &str = "urn:fastxslt:number-from-boundary";
    const SOURCE: &str = "urn:fastxslt:number-from-boundary-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/*/title"/></out></xsl:template><xsl:template match="title"><n><xsl:number level="single" count="section|chapter" from="section"/></n></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><section><title/></section><chapter><title/></chapter></doc>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile number boundary");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "number-from-boundary",
            "number-from-boundary-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute number boundary");

    assert_eq!(
        results.by_request["number-from-boundary"].serialized,
        "<out><n>1</n><n></n></out>"
    );
}

#[test]
fn xslt10_any_number_counts_document_order_and_resets_at_from_boundary() {
    const STYLESHEET: &str = "urn:fastxslt:any-number";
    const SOURCE: &str = "urn:fastxslt:any-number-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/chapter/a"/></out></xsl:template><xsl:template match="a"><n><xsl:number level="any" count="a" from="chapter"/></n></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><chapter><a/><b/><a/></chapter><chapter><a/></chapter></doc>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile level-any numbering");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("any-number", "any-number-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute level-any numbering");

    assert_eq!(
        results.by_request["any-number"].serialized,
        "<out><n>1</n><n>2</n><n>1</n></out>"
    );
}

#[test]
fn xslt10_any_number_formats_an_empty_number_list_without_a_zero_token() {
    const STYLESHEET: &str = "urn:fastxslt:any-number-empty";
    const SOURCE: &str = "urn:fastxslt:any-number-empty-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/chapter"/></out></xsl:template><xsl:template match="chapter"><xsl:number level="any" count="section" format="i."/><xsl:text>chapter</xsl:text></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc><chapter/></doc>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile empty any numbering");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "any-number-empty",
            "any-number-empty-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute empty any numbering");

    assert_eq!(
        results.by_request["any-number-empty"].serialized,
        "<out>.chapter</out>"
    );
}

#[test]
fn xslt10_multiple_number_formats_matching_ancestor_lineage() {
    const STYLESHEET: &str = "urn:fastxslt:multiple-number";
    const SOURCE: &str = "urn:fastxslt:multiple-number-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates/></out></xsl:template><xsl:template match="a"><n><xsl:number level="multiple"/></n><xsl:apply-templates/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<a><a/><a><a/></a></a>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile multiple numbering");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("multiple-number", "multiple-number-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute multiple numbering");

    assert_eq!(
        results.by_request["multiple-number"].serialized,
        "<out><n>1</n><n>1.1</n><n>1.2</n><n>1.2.1</n></out>"
    );
}

#[test]
fn xslt10_number_count_and_from_accept_static_pattern_unions() {
    const STYLESHEET: &str = "urn:fastxslt:number-union";
    const SOURCE: &str = "urn:fastxslt:number-union-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/chapter/*"/></out></xsl:template><xsl:template match="a"><n><xsl:number level="any" count="a | b" from="chapter | appendix"/></n></xsl:template><xsl:template match="b"><n><xsl:number level="multiple" count="a|b" from="chapter|appendix"/></n></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><chapter><a/><b/><a/></chapter><appendix><a/></appendix></doc>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile number unions");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("number-union", "number-union-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute number unions");

    assert_eq!(
        results.by_request["number-union"].serialized,
        "<out><n>1</n><n>2</n><n>3</n></out>"
    );
}

#[test]
fn number_pattern_element_kind() {
    const STYLESHEET: &str = "urn:fastxslt:number-element-kind";
    const SOURCE: &str = "urn:fastxslt:number-element-kind-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
                <xsl:output method="text"/>
                <xsl:template match="/">
                    <xsl:for-each select="doc/item">
                        <xsl:number level="single" count="item"/>
                        <xsl:text>/</xsl:text>
                        <xsl:number level="single" count="item[2]"/>
                        <xsl:text>;</xsl:text>
                    </xsl:for-each>
                    <xsl:text>@[</xsl:text>
                    <xsl:for-each select="doc/@item"><xsl:number level="single" count="item"/></xsl:for-each>
                    <xsl:text>]</xsl:text>
                </xsl:template>
            </xsl:stylesheet>"#.to_vec(),
        )
        .unwrap();
    resources
        .admit(
            SOURCE,
            br#"<doc item="x"><?item pi?><item/><item/></doc>"#.to_vec(),
        )
        .unwrap();
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).unwrap();
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder.add(request("kinds", "result", SOURCE)).unwrap();
    let results = execute_transform_set(builder.seal()).unwrap();
    assert_eq!(results.by_request["kinds"].serialized, "1/;2/1;@[]");
}

#[test]
fn xslt10_number_patterns_distinguish_nodes_elements_and_attributes() {
    const STYLESHEET: &str = "urn:fastxslt:number-node-kinds";
    const SOURCE: &str = "urn:fastxslt:number-node-kinds-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/a/@*"/><xsl:for-each select="doc/b"><after>[<xsl:number level="any" count="@*"/>]</after></xsl:for-each></out></xsl:template><xsl:template match="@*"><n><xsl:number level="any" count="node() | / | @*"/>:<xsl:number level="any"/></n></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            br#"<doc><a first="x" second="y"/><a first="z"/><b/></doc>"#.to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile node-kind patterns");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "number-node-kinds",
            "number-node-kinds-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute node-kind patterns");

    assert_eq!(
        results.by_request["number-node-kinds"].serialized,
        "<out><n>4:1</n><n>4:1</n><n>5:1</n><after>[]</after></out>"
    );
}

#[test]
fn xslt10_number_pattern_supports_exact_attribute_value_predicate() {
    const STYLESHEET: &str = "urn:fastxslt:number-attribute-predicate";
    const SOURCE: &str = "urn:fastxslt:number-attribute-predicate-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/chapter/note"/></out></xsl:template><xsl:template match="note"><n><xsl:number level="any" count="note[@flag='yes']" from="chapter"/></n></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            br#"<doc><chapter><note flag="yes"/><note flag="no"/><note flag="yes"/></chapter></doc>"#.to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile attribute predicate pattern");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "number-attribute-predicate",
            "number-attribute-predicate-result",
            SOURCE,
        ))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute attribute predicate pattern");

    assert_eq!(
        results.by_request["number-attribute-predicate"].serialized,
        "<out><n>1</n><n>1</n><n>2</n></out>"
    );
}

#[test]
fn xslt10_number_pattern_supports_bounded_sibling_position_predicates() {
    const STYLESHEET: &str = "urn:fastxslt:number-position-predicate";
    const SOURCE: &str = "urn:fastxslt:number-position-predicate-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/note"/></out></xsl:template><xsl:template match="note"><odd><xsl:number level="single" count="note[position() mod 2 = 1]"/></odd><second><xsl:number level="single" count="note[2]"/></second></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc><note/><note/><note/><note/></doc>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile position predicate patterns");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "number-position-predicate",
            "number-position-predicate-result",
            SOURCE,
        ))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute position predicate patterns");

    assert_eq!(
        results.by_request["number-position-predicate"].serialized,
        "<out><odd>1</odd><second></second><odd></odd><second>1</second><odd>2</odd><second></second><odd></odd><second></second></out>"
    );
}

#[test]
fn xslt10_number_pattern_supports_one_parent_child_relationship() {
    const STYLESHEET: &str = "urn:fastxslt:number-parent-child-pattern";
    const SOURCE: &str = "urn:fastxslt:number-parent-child-pattern-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/*/note"/></out></xsl:template><xsl:template match="note"><chapter><xsl:number count="chapter/note"/></chapter><first><xsl:number count="*/note[1]"/></first></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><chapter><note/><note/></chapter><appendix><note/></appendix></doc>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile parent-child patterns");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "number-parent-child-pattern",
            "number-parent-child-pattern-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute parent-child patterns");

    assert_eq!(
        results.by_request["number-parent-child-pattern"].serialized,
        "<out><chapter>1</chapter><first>1</first><chapter>2</chapter><first></first><chapter></chapter><first>1</first></out>"
    );
}
