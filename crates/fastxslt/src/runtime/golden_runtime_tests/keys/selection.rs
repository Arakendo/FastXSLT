use super::{
    FailureCategory, ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_local_key_variable_retains_source_nodes_for_copying() {
    const SOURCE: &str = "urn:fastxslt:key-variable:source";
    const LEGACY: &str = "urn:fastxslt:key-variable:legacy";
    const MODERN: &str = "urn:fastxslt:key-variable:modern";
    let body = r#"<xsl:output method="xml" omit-xml-declaration="yes"/><xsl:key name="codes" match="item" use="@code"/><xsl:template match="/"><xsl:variable name="selected" select="key('codes', 'b')"/><out><xsl:copy-of select="$selected"/></out></xsl:template>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 12_288, 24_576));
    resources
        .admit(
            SOURCE,
            br#"<doc><item code="a"/><item code="b">selected</item></doc>"#.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            LEGACY,
            format!(r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit legacy stylesheet");
    resources
        .admit(
            MODERN,
            format!(r#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit modern stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, LEGACY).expect("compile XSLT 1.0 key variable");
    let modern = compile_resource(&snapshot, MODERN)
        .expect_err("the XSLT 1.0 binding must not select modern key semantics");
    assert_eq!(modern.code, "FXXP1008");
    assert_eq!(modern.category, FailureCategory::Unsupported);
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-variable", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute key variable");
    assert_eq!(
        results.by_request["key-variable"].serialized,
        "<out><item code=\"b\">selected</item></out>"
    );
}

#[test]
fn xslt10_key_lookup_has_node_set_effective_boolean_value() {
    const SOURCE: &str = "urn:fastxslt:key-boolean:source";
    const LEGACY: &str = "urn:fastxslt:key-boolean:legacy";
    const MODERN: &str = "urn:fastxslt:key-boolean:modern";
    let body = r#"<xsl:output method="text"/><xsl:key name="annotations" match="annotation" use="@of"/><xsl:template match="/"><xsl:apply-templates select="doc/item"/></xsl:template><xsl:template match="item"><xsl:choose><xsl:when test="key('annotations', @id)"><xsl:text>found:</xsl:text></xsl:when><xsl:otherwise><xsl:text>missing:</xsl:text></xsl:otherwise></xsl:choose><xsl:value-of select="@id"/><xsl:text>|</xsl:text></xsl:template>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 12_288, 24_576));
    resources
        .admit(
            SOURCE,
            br#"<doc><item id="a"/><item id="b"/><annotation of="a"/></doc>"#.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            LEGACY,
            format!(r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit legacy stylesheet");
    resources
        .admit(
            MODERN,
            format!(r#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit modern stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, LEGACY).expect("compile XSLT 1.0 key boolean");
    let modern = compile_resource(&snapshot, MODERN)
        .expect_err("modern key effective boolean value remains unsupported");
    assert_eq!(modern.code, "FXXP1002");
    assert_eq!(modern.category, FailureCategory::Unsupported);
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-boolean", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute key boolean");

    assert_eq!(
        results.by_request["key-boolean"].serialized,
        "found:a|missing:b|"
    );
}

#[test]
fn xslt10_key_lookup_current_context_path_uses_the_call_focus() {
    const SOURCE: &str = "urn:fastxslt:key-current-path:source";
    const STYLESHEET: &str = "urn:fastxslt:key-current-path:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:key name="places" match="town" use="@state"/><xsl:template match="/"><xsl:for-each select="doc/town[@name='first']"><xsl:for-each select="key('places', current()/@state)"><xsl:value-of select="@name"/><xsl:text>|</xsl:text></xsl:for-each></xsl:for-each></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><town name='first' state='AZ'/><town name='second' state='CA'/><town name='third' state='AZ'/></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("key-current-path", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["key-current-path"].serialized,
        "first|third|"
    );
}

#[test]
fn xslt10_key_node_consumers_preserve_document_order_identity_and_focus() {
    const SOURCE: &str = "urn:fastxslt:key-for-each:source";
    const STYLESHEET: &str = "urn:fastxslt:key-for-each:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:key name="codes" match="item" use="@code"/><xsl:key name="codes" match="entry" use="@code"/><xsl:template match="/"><out><each><xsl:for-each select="key('codes', 'x')"><xsl:value-of select="position()"/><xsl:text>/</xsl:text><xsl:value-of select="last()"/><xsl:text>:</xsl:text><xsl:value-of select="@name"/><xsl:text>;</xsl:text></xsl:for-each></each><applied><xsl:apply-templates select="key('codes', 'x')" mode="keyed"/></applied><filtered><xsl:apply-templates select="key('codes', 'x')[position()=2]" mode="keyed"/></filtered><positions><xsl:value-of select="key('codes', 'x')[1]/@name"/><xsl:text>|</xsl:text><xsl:value-of select="key('codes', 'x')[last()]/@name"/><xsl:text>|</xsl:text><xsl:value-of select="key('codes', 'x')[last()=position()]/@name"/></positions><copied><xsl:copy-of select="key('codes', 'x')"/></copied></out></xsl:template><xsl:template match="item" mode="keyed"><xsl:value-of select="position()"/><xsl:text>/</xsl:text><xsl:value-of select="last()"/><xsl:text>:</xsl:text><xsl:value-of select="@name"/><xsl:text>;</xsl:text></xsl:template><xsl:template match="entry" mode="keyed"><xsl:value-of select="position()"/><xsl:text>/</xsl:text><xsl:value-of select="last()"/><xsl:text>:</xsl:text><xsl:value-of select="@name"/><xsl:text>;</xsl:text></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item code='x' name='a'/><entry code='x' name='b'/><item code='x' name='c'/></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-for-each", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["key-for-each"].serialized,
        "<out><each>1/3:a;2/3:b;3/3:c;</each><applied>1/3:a;2/3:b;3/3:c;</applied><filtered>1/1:b;</filtered><positions>a|c|c</positions><copied><item code=\"x\" name=\"a\"></item><entry code=\"x\" name=\"b\"></entry><item code=\"x\" name=\"c\"></item></copied></out>"
    );
}

#[test]
fn xslt10_key_descendant_tail_stays_relative_to_each_selected_node() {
    const SOURCE: &str = "urn:fastxslt:key-descendant-tail:source";
    const STYLESHEET: &str = "urn:fastxslt:key-descendant-tail:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:key name="groups" match="group" use="@code"/><xsl:template match="/"><out><xsl:for-each select="key('groups', 'selected')//item"><xsl:value-of select="."/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><group code='selected'><item>A</item><nested><item>B</item></nested></group><group code='ignored'><item>C</item></group><group code='selected'><item>D</item></group></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile key descendant tail");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("key-descendant-tail", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute key descendant tail");

    assert_eq!(
        results.by_request["key-descendant-tail"].serialized,
        "<out>ABD</out>"
    );
}

#[test]
fn xslt10_key_variable_values_preserve_atomic_and_node_set_conversion() {
    const SOURCE: &str = "urn:fastxslt:key-variable:source";
    const STYLESHEET: &str = "urn:fastxslt:key-variable:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="wanted">x</xsl:variable><xsl:key name="codes" match="item" use="@code"/><xsl:template match="/"><xsl:variable name="queries" select="doc/query"/><out><text><xsl:for-each select="key('codes', $wanted)"><xsl:value-of select="@name"/></xsl:for-each></text><nodes><xsl:for-each select="key('codes', $queries)"><xsl:value-of select="@name"/><xsl:text>;</xsl:text></xsl:for-each></nodes><path><xsl:for-each select="key('codes', doc/query)"><xsl:value-of select="@name"/><xsl:text>;</xsl:text></xsl:for-each></path><contexts><xsl:for-each select="doc/query"><xsl:for-each select="key('codes', .)"><xsl:value-of select="@name"/><xsl:text>;</xsl:text></xsl:for-each></xsl:for-each></contexts></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><query>x</query><query>y</query><item code='x' name='a'/><item code='y' name='b'/><item code='z' name='c'/></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-variable", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["key-variable"].serialized,
        "<out><text>a</text><nodes>a;b;</nodes><path>a;b;</path><contexts>a;b;</contexts></out>"
    );
}

#[test]
fn xslt10_count_key_lookup_uses_the_shared_ordered_node_selection() {
    const SOURCE: &str = "urn:fastxslt:key-count:source";
    const STYLESHEET: &str = "urn:fastxslt:key-count:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:key name="codes" match="item" use="@code"/><xsl:template match="/"><xsl:variable name="wanted" select="doc/query"/><out><static><xsl:value-of select="count(key('codes', 'x'))"/></static><nodes><xsl:value-of select="count(key('codes', $wanted))"/></nodes><middle><xsl:value-of select="count(key('codes', 'x')[2])"/></middle><xsl:for-each select="doc/query"><n><xsl:value-of select="count(key('codes', .))"/></n></xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><query>x</query><query>y</query><item code='x'/><item code='y'/><item code='x'/></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-count", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["key-count"].serialized,
        "<out><static>2</static><nodes>3</nodes><middle>1</middle><n>2</n><n>1</n></out>"
    );
}

#[test]
fn xslt10_key_attribute_predicate_filters_the_ordered_selection() {
    const SOURCE: &str = "urn:fastxslt:key-attribute-predicate:source";
    const STYLESHEET: &str = "urn:fastxslt:key-attribute-predicate:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:key name="prices" match="price" use="@group"/><xsl:template match="/"><out><xsl:for-each select="key('prices', 'a')[@kind='sale']"><xsl:value-of select="."/></xsl:for-each><xsl:value-of select="count(key('prices', 'a')[@kind='sale'])"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><price group='a' kind='regular'>1</price><price group='a' kind='sale'>2</price><price group='a' kind='sale'>3</price></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-attribute-predicate", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["key-attribute-predicate"].serialized,
        "<out>232</out>"
    );
}

#[test]
fn xslt10_key_union_deduplicates_and_restores_document_order() {
    const SOURCE: &str = "urn:fastxslt:key-union:source";
    const STYLESHEET: &str = "urn:fastxslt:key-union:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:key name="first" match="item" use="@a"/><xsl:key name="second" match="item" use="@b"/><xsl:template match="/"><out><xsl:apply-templates select="key('second', 'yes') | key('first', 'yes')"/></out></xsl:template><xsl:template match="item"><xsl:value-of select="@name"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item a='yes' name='a'/><item a='yes' b='yes' name='b'/><item b='yes' name='c'/></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-union", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(results.by_request["key-union"].serialized, "<out>abc</out>");
}

#[test]
fn xslt10_mixed_key_path_and_variable_union_restores_document_order() {
    const SOURCE: &str = "urn:fastxslt:mixed-key-union:source";
    const STYLESHEET: &str = "urn:fastxslt:mixed-key-union:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:key name="selected" match="item" use="@selected"/><xsl:template match="/"><xsl:variable name="first" select="doc/item[1]"/><out><xsl:apply-templates select="key('selected', 'yes') | doc/item[4] | $first"/></out></xsl:template><xsl:template match="item"><xsl:value-of select="@name"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item name='a'/><item selected='yes' name='b'/><item selected='yes' name='c'/><item name='d'/></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("mixed-key-union", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["mixed-key-union"].serialized,
        "<out>abcd</out>"
    );
}

#[test]
fn xslt10_nested_key_lookup_uses_inner_selected_node_strings() {
    const SOURCE: &str = "urn:fastxslt:nested-key:source";
    const STYLESHEET: &str = "urn:fastxslt:nested-key:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:key name="groups" match="group" use="title"/><xsl:key name="items" match="item" use="@mark"/><xsl:template match="/"><out><xsl:for-each select="key('items', key('groups', 'chosen')/mark)"><xsl:value-of select="."/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><group><title>chosen</title><mark>a</mark><mark>c</mark></group><item mark='a'>A</item><item mark='b'>B</item><item mark='c'>C</item></doc>".to_vec(),
        )
        .expect("admit nested-key source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit nested-key stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile nested key lookup");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("nested-key", "result", SOURCE))
        .expect("admit nested-key request");

    let results = execute_transform_set(builder.seal()).expect("execute nested key lookup");

    assert_eq!(results.by_request["nested-key"].serialized, "<out>AC</out>");
}

#[test]
fn xslt10_generate_id_key_avt_uses_first_selected_source_node_identity() {
    const SOURCE: &str = "urn:fastxslt:key-identity-avt:source";
    const STYLESHEET: &str = "urn:fastxslt:key-identity-avt:stylesheet";
    let stylesheet = br##"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:key name="cities" match="city" use="@name"/><xsl:template match="/"><out><xsl:apply-templates select="doc/place"/></out></xsl:template><xsl:template match="place"><a href="#{generate-id(key('cities', .))}"><xsl:value-of select="."/></a></xsl:template></xsl:stylesheet>"##;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><place>seattle</place><place>missing</place><city name='seattle'/></doc>"
                .to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-identity-avt", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["key-identity-avt"].serialized,
        "<out><a href=\"#fastxsltPrincipalN6\">seattle</a><a href=\"#\">missing</a></out>"
    );
}
