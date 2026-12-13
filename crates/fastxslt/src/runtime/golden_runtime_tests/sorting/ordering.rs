//! Stable ordering, numeric comparison, and language-sensitive text sorting.

use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_sort_orders_for_each_and_apply_templates_with_stable_multiple_keys() {
    const SOURCE: &str = "urn:fastxslt:xslt10-sort:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-sort:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="/"><xsl:variable name="constant-key" select="'same'"/><out>
          <numbers><xsl:for-each select="doc/item"><xsl:sort select="@rank" data-type="number"/><xsl:value-of select="@name"/></xsl:for-each></numbers>
          <names><xsl:apply-templates select="doc/item" mode="named"><xsl:sort select="@group"/><xsl:sort select="@name" order="descending"/></xsl:apply-templates></names>
          <positions><xsl:for-each select="doc/item"><xsl:sort select="position()" data-type="number" order="descending"/><xsl:value-of select="@name"/></xsl:for-each></positions>
          <node-names><xsl:for-each select="doc/names/*"><xsl:sort select="name(.)"/><xsl:value-of select="name()"/><xsl:text>|</xsl:text></xsl:for-each></node-names>
          <local-names><xsl:for-each select="doc/local-names/*"><xsl:sort select="local-name(.)"/><xsl:value-of select="name()"/><xsl:text>|</xsl:text></xsl:for-each></local-names>
          <attribute-names><xsl:for-each select="doc/names/@*"><xsl:sort select="name(.)"/><xsl:value-of select="name()"/><xsl:text>|</xsl:text></xsl:for-each></attribute-names>
          <lengths><xsl:for-each select="doc/lengths/*"><xsl:sort select="string-length(.)" data-type="number"/><xsl:value-of select="name()"/><xsl:text>|</xsl:text></xsl:for-each></lengths>
          <counts><xsl:for-each select="doc/counts/*"><xsl:sort select="count(*)" data-type="number"/><xsl:value-of select="name()"/><xsl:text>|</xsl:text></xsl:for-each></counts>
          <number-conversion><xsl:for-each select="doc/number-conversion/n"><xsl:sort select="number(@x)"/><xsl:value-of select="@x"/><xsl:text>|</xsl:text></xsl:for-each></number-conversion>
          <variable-key><xsl:for-each select="doc/item"><xsl:sort select="$constant-key"/><xsl:value-of select="@name"/><xsl:text>|</xsl:text></xsl:for-each></variable-key>
        </out></xsl:template>
        <xsl:template match="item" mode="named"><xsl:value-of select="@name"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc xmlns:p="urn:p"><item rank="10" group="b" name="one"/><item rank="2" group="a" name="two"/><item rank="2" group="a" name="three"/><item rank="3" group="a" name="XML"/><names p:c="3" b="2" a="1"><p:c/><b/><a/></names><local-names><p:z/><b/><p:a/></local-names><lengths><ccc>123</ccc><b>1</b><aa>12</aa></lengths><counts><c3><i/><i/><i/></c3><c1><i/></c1><c2><i/><i/></c2></counts><number-conversion><n x="3"/><n x="2"/><n x="a"/><n x="1"/></number-conversion></doc>"#.to_vec(),
        )
        .expect("admit sorting source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit sorting stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile xsl:sort");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xslt10-sort", "result", SOURCE))
        .expect("admit sorting request");

    let results = execute_transform_set(builder.seal()).expect("execute xsl:sort");
    assert_eq!(
        results.by_request["xslt10-sort"].serialized,
        "<out><numbers>twothreeXMLone</numbers><names>XMLtwothreeone</names><positions>XMLthreetwoone</positions><node-names>a|b|p:c|</node-names><local-names>p:a|b|p:z|</local-names><attribute-names>a|b|p:c|</attribute-names><lengths>b|aa|ccc|</lengths><counts>c1|c2|c3|</counts><number-conversion>1|2|3|a|</number-conversion><variable-key>one|two|three|XML|</variable-key></out>"
    );
}

#[test]
fn xslt10_numeric_sort_uses_xpath_number_lexicals_and_equal_zero_keys() {
    const SOURCE: &str = "urn:fastxslt:xslt10-numeric-sort:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-numeric-sort:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/n"><xsl:sort data-type="number"/><xsl:value-of select="."/><xsl:text>|</xsl:text></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><n>+16</n><n>+15</n><n>0</n><n>-0</n></doc>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile XSLT 1.0 numeric sort");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "xslt10-numeric-sort",
            "numeric-sort-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute XSLT 1.0 numeric sort");

    assert_eq!(
        results.by_request["xslt10-numeric-sort"].serialized,
        "<out>+16|+15|0|-0|</out>"
    );
}

#[test]
fn xslt10_sort_resolves_variable_data_type_and_order() {
    const SOURCE: &str = "urn:fastxslt:xslt10-variable-sort-control:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-variable-sort-control:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><xsl:variable name="type" select="'number'"/><xsl:variable name="direction" select="'descending'"/><out><xsl:for-each select="doc/n"><xsl:sort data-type="{$type}" order="{$direction}"/><xsl:value-of select="."/><xsl:text>|</xsl:text></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc><n>2</n><n>10</n><n>1</n></doc>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile variable sort controls");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "xslt10-variable-sort-control",
            "variable-sort-control-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute variable sort controls");

    assert_eq!(
        results.by_request["xslt10-variable-sort-control"].serialized,
        "<out>10|2|1|</out>"
    );
}

#[test]
fn xslt10_sort_orders_a_source_node_variable_selection() {
    const SOURCE: &str = "urn:fastxslt:xslt10-variable-selection-sort:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-variable-selection-sort:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><xsl:variable name="nodes" select="doc/n"/><out><xsl:for-each select="$nodes"><xsl:sort data-type="number" order="descending"/><xsl:value-of select="."/><xsl:text>|</xsl:text></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc><n>2</n><n>10</n><n>1</n></doc>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile variable-selection sort");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "xslt10-variable-selection-sort",
            "variable-selection-sort-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute variable-selection sort");

    assert_eq!(
        results.by_request["xslt10-variable-selection-sort"].serialized,
        "<out>10|2|1|</out>"
    );
}

#[test]
fn xslt10_numeric_sort_ignores_static_language_and_case_order() {
    const SOURCE: &str = "urn:fastxslt:xslt10-numeric-sort-collation:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-numeric-sort-collation:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/n"><xsl:sort data-type="number" lang="fr" case-order="lower-first"/><xsl:value-of select="."/><xsl:text>|</xsl:text></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc><n>10</n><n>2</n><n>1</n></doc>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile numeric sort");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "xslt10-numeric-sort-collation",
            "numeric-sort-collation-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute numeric sort");

    assert_eq!(
        results.by_request["xslt10-numeric-sort-collation"].serialized,
        "<out>1|2|10|</out>"
    );
}

#[test]
fn xslt10_text_sort_honors_static_and_variable_case_order() {
    const SOURCE: &str = "urn:fastxslt:xslt10-text-case-order:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-text-case-order:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 12_288, 20_480));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:variable name="lower" select="'lower-first'"/><xsl:variable name="language" select="'en'"/><xsl:variable name="country" select="'US'"/><xsl:for-each select="doc/n"><xsl:sort lang="en" case-order="upper-first"/><xsl:value-of select="."/><xsl:text>|</xsl:text></xsl:for-each><xsl:text>/</xsl:text><xsl:for-each select="doc/n"><xsl:sort lang="en-US" case-order="{$lower}"/><xsl:value-of select="."/><xsl:text>|</xsl:text></xsl:for-each><xsl:text>/</xsl:text><xsl:for-each select="doc/n"><xsl:sort lang="{concat($language, '-', $country)}"/><xsl:value-of select="."/><xsl:text>|</xsl:text></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><n>prefix</n><n>preFIX</n><n>Alpha</n><n>alpha</n></doc>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile text case order");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "xslt10-text-case-order",
            "text-case-order-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute text case order");

    assert_eq!(
        results.by_request["xslt10-text-case-order"].serialized,
        "Alpha|alpha|preFIX|prefix|/alpha|Alpha|prefix|preFIX|/alpha|Alpha|prefix|preFIX|"
    );
}

#[test]
fn xslt10_text_sort_uses_bounded_language_whitespace_and_turkish_i_weights() {
    const SOURCE: &str = "urn:fastxslt:xslt10-text-language:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-text-language:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 16_384, 24_576));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="doc/word"><xsl:sort lang="en" case-order="lower-first"/><xsl:value-of select="."/><xsl:text>|</xsl:text></xsl:for-each><xsl:text>/</xsl:text><xsl:for-each select="doc/i"><xsl:sort lang="en" case-order="upper-first"/><xsl:value-of select="."/><xsl:text>|</xsl:text></xsl:for-each><xsl:text>/</xsl:text><xsl:for-each select="doc/i"><xsl:sort lang="tr" case-order="lower-first"/><xsl:value-of select="."/><xsl:text>|</xsl:text></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            "<doc><word>bar far</word><word>bAr\n\tfar</word><word>bar fAr</word><i>ı</i><i>I</i><i>i</i><i>İ</i></doc>"
                .as_bytes()
                .to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile language sort");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "xslt10-text-language",
            "text-language-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute language sort");

    assert_eq!(
        results.by_request["xslt10-text-language"].serialized,
        "bar far|bar fAr|bAr\n\tfar|/I|i|ı|İ|/ı|I|i|İ|"
    );
}
