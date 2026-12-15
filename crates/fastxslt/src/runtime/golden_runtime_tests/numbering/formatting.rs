//! Number value conversion, formatting tokens, locale and grouping.

use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_number_bare_names_are_child_steps_even_for_float_spellings() {
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4096, 8192));
    resources.admit("urn:sheet", br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="r"><xsl:number value="NaN" format="(01)"/>|<xsl:number value="inf"/>|<xsl:number value="Infinity"/>|<xsl:number value="'Infinity'"/>|<xsl:number value="NAN"/></xsl:template>
    </xsl:stylesheet>"#.to_vec()).unwrap();
    resources
        .admit(
            "urn:source",
            b"<r><NaN>2.5</NaN><NaN>8</NaN><inf>4</inf><Infinity>5</Infinity></r>".to_vec(),
        )
        .unwrap();
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, "urn:sheet").unwrap();
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4096));
    builder
        .add(request("bare", "result", "urn:source"))
        .unwrap();
    let results = execute_transform_set(builder.seal()).unwrap();
    assert_eq!(results.by_request["bare"].serialized, "(03)|4|5|NaN|NaN");
}

#[test]
fn xslt10_number_e24_recovers_converted_numbers_before_formatting() {
    const STYLE: &str = "urn:number:e24";
    const SOURCE: &str = "urn:number:source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4096, 8192));
    let mut sheet = String::from(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/">"#,
    );
    for value in [
        "'abc'",
        "0 div 0",
        "1 div 0",
        "-1 div 0",
        "-1.5",
        "0",
        "-0",
        "0.42",
        "0.499999",
        "0.49999999999999994",
        "0.5",
        "1.5",
        "'2.5'",
        "'1e2'",
        "'+3'",
        "'&#xa0;2'",
        "' 3 '",
    ] {
        use std::fmt::Write;
        write!(sheet, r#"<xsl:number value="{value}" format="(001)"/>|"#).unwrap();
    }
    sheet.push_str(r#"<xsl:variable name="flag" select="'abc'"/><xsl:number value="$flag" format="(001)"/></xsl:template></xsl:stylesheet>"#);
    resources.admit(STYLE, sheet.into_bytes()).unwrap();
    resources.admit(SOURCE, b"<r/>".to_vec()).unwrap();
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLE).unwrap();
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4096));
    builder.add(request("e24", "result", SOURCE)).unwrap();
    let results = execute_transform_set(builder.seal()).unwrap();
    assert_eq!(
        results.by_request["e24"].serialized,
        "NaN|NaN|Infinity|-Infinity|-1.5|0|0|0.42|0.499999|0.49999999999999994|(001)|(002)|(003)|NaN|NaN|NaN|(003)|NaN"
    );
}

#[test]
fn xslt10_number_applies_bounded_decimal_format_tokens() {
    const STYLESHEET: &str = "urn:fastxslt:number-format";
    const SOURCE: &str = "urn:fastxslt:number-format-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:number value="position()" format="01"/>|<xsl:number value="12" format="(001) "/>|<xsl:number value="'bad'" format="[1]"/>|<xsl:for-each select="doc/n"><xsl:number value="." format="(1) "/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc><n> 7 </n><n>bad</n></doc>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile xsl:number format");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("number-format", "number-format-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute xsl:number format");

    assert_eq!(
        results.by_request["number-format"].serialized,
        "<out>01|(012) |NaN|(7) NaN</out>"
    );
}

#[test]
fn xslt10_number_value_converts_the_first_selected_node() {
    const STYLESHEET: &str = "urn:fastxslt:number-path-value";
    const SOURCE: &str = "urn:fastxslt:number-path-value-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/n"><xsl:number value="value" format="(1) "/>|</xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><n><value>6.5</value><value>99</value></n><n><value>bad</value></n><n/></doc>"
                .to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile path-valued number");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("number-path-value", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute path-valued number");

    assert_eq!(
        results.by_request["number-path-value"].serialized,
        "<out>(7) |NaN|NaN|</out>"
    );
}

#[test]
fn modern_number_value_retains_formatted_non_number_oracle() {
    const STYLESHEET: &str = "urn:fastxslt:modern-number-oracle";
    const SOURCE: &str = "urn:fastxslt:modern-number-oracle-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="3.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:number value="'bad'" format="[1]"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile modern xsl:number oracle");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("modern-number", "result", SOURCE))
        .expect("admit request");
    let results = execute_transform_set(builder.seal()).expect("execute modern number oracle");
    assert_eq!(
        results.by_request["modern-number"].serialized,
        "<out>[NaN]</out>"
    );
}

#[test]
fn xslt10_number_reuses_focus_aware_checked_arithmetic() {
    const STYLESHEET: &str = "urn:fastxslt:number-focus-arithmetic";
    const SOURCE: &str = "urn:fastxslt:number-focus-arithmetic-source";
    let stylesheet = br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/n"><xsl:number value="(floor(position() div 12)*50)+(position() mod 12)-1"/><xsl:text>|</xsl:text></xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit focus-arithmetic number stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><n/><n/><n/><n/><n/><n/><n/><n/><n/><n/><n/><n/><n/></doc>".to_vec(),
        )
        .expect("admit focus-arithmetic number source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile numeric value plan");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("number-focus-arithmetic", "result", SOURCE))
        .expect("admit number request");

    let results = execute_transform_set(builder.seal()).expect("execute numeric value plan");

    assert_eq!(
        results.by_request["number-focus-arithmetic"].serialized,
        "<out>0|1|2|3|4|5|6|7|8|9|10|49|50|</out>"
    );
}

#[test]
fn xslt10_number_accepts_locale_hints_when_the_selected_sequence_is_invariant() {
    const SOURCE: &str = "urn:fastxslt:xslt10-number-language:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-number-language:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            "<xsl:stylesheet version=\"1.0\" xmlns:xsl=\"http://www.w3.org/1999/XSL/Transform\"><xsl:output method=\"text\"/><xsl:template match=\"/\"><xsl:number value=\"27\" format=\"A\" lang=\"sv\" letter-value=\"traditional\"/>|<xsl:number value=\"7\" format=\"丁\" lang=\"ko\" letter-value=\"alphabetic\"/></xsl:template></xsl:stylesheet>".as_bytes().to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile locale hints over invariant numbering sequences");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("number-language", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute numbering");

    assert_eq!(results.by_request["number-language"].serialized, "AA|7");
}

#[test]
fn xslt10_number_applies_latin_greek_and_roman_format_tokens() {
    const STYLESHEET: &str = "urn:fastxslt:number-named-format";
    const SOURCE: &str = "urn:fastxslt:number-named-format-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:number value="1" format="A"/>|<xsl:number value="26" format="a"/>|<xsl:number value="27" format="A-"/>|<xsl:number value="4" format="(I)" letter-value="alphabetic"/>|<xsl:number value="19" format="i" letter-value="alphabetic"/>|<xsl:number value="25" format="α" letter-value="alphabetic"/>|<xsl:number value="26" format="α" letter-value="alphabetic"/></out></xsl:template></xsl:stylesheet>"#.as_bytes().to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile named number formats");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "number-named-format",
            "number-named-format-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute named number formats");

    assert_eq!(
        results.by_request["number-named-format"].serialized,
        "<out>A|z|AA-|(IV)|xix|ω|αα</out>"
    );
}

#[test]
fn xslt10_number_falls_back_from_unsupported_or_empty_format_tokens() {
    const STYLESHEET: &str = "urn:fastxslt:number-format-fallback";
    const SOURCE: &str = "urn:fastxslt:number-format-fallback-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:number value="27" format=""/>|<xsl:number value="27" format="@א@" letter-value="alphabetic"/>|<xsl:number value="27" format="*ア"/>|<xsl:number value="27" format="*"/></out></xsl:template></xsl:stylesheet>"#.as_bytes().to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile number fallbacks");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "number-format-fallback",
            "number-format-fallback-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute number fallbacks");

    assert_eq!(
        results.by_request["number-format-fallback"].serialized,
        "<out>27|@27@|*27|*27*</out>"
    );
}

#[test]
fn xslt10_number_uses_the_default_separator_with_one_or_no_format_tokens() {
    const STYLESHEET: &str = "urn:fastxslt:number-single-token-separator";
    const SOURCE: &str = "urn:fastxslt:number-single-token-separator-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="a/b/c"/></out></xsl:template><xsl:template match="c"><xsl:number level="multiple" count="a|b|c" format=";1"/>|<xsl:number level="multiple" count="a|b|c" format="A="/>|<xsl:number level="multiple" count="a|b|c" format="*"/>|<xsl:number level="multiple" count="missing" format="="/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<a><b><c/></b></a>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile separator reuse");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "number-single-token-separator",
            "number-single-token-separator-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute separator reuse");

    assert_eq!(
        results.by_request["number-single-token-separator"].serialized,
        "<out>;1.1.1|A.A.A=|*1.1.1*|==</out>"
    );
}

#[test]
fn xslt10_number_resolves_a_named_template_format_parameter_per_call() {
    const STYLESHEET: &str = "urn:fastxslt:number-dynamic-format";
    const SOURCE: &str = "urn:fastxslt:number-dynamic-format-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:call-template name="emit"><xsl:with-param name="format">A. </xsl:with-param></xsl:call-template><xsl:call-template name="emit"><xsl:with-param name="format">(001)</xsl:with-param></xsl:call-template></out></xsl:template><xsl:template name="emit"><xsl:param name="format">1. </xsl:param><xsl:number value="27" format="{$format}"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit dynamic number-format stylesheet");
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile dynamic number-format plan");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("number-dynamic-format", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute dynamic number formats");

    assert_eq!(
        results.by_request["number-dynamic-format"].serialized,
        "<out>AA. (027)</out>"
    );
}

#[test]
fn xslt10_multiple_number_applies_compiled_token_and_separator_sequence() {
    const STYLESHEET: &str = "urn:fastxslt:number-token-sequence";
    const SOURCE: &str = "urn:fastxslt:number-token-sequence-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates/></out></xsl:template><xsl:template match="a"><n><xsl:number level="multiple" format="(A--1)"/></n><xsl:apply-templates/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<a><a/><a><a/></a></a>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile number token sequence");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "number-token-sequence",
            "number-token-sequence-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute number token sequence");

    assert_eq!(
        results.by_request["number-token-sequence"].serialized,
        "<out><n>(A)</n><n>(A--1)</n><n>(A--2)</n><n>(A--2--1)</n></out>"
    );
}

#[test]
fn xslt10_number_applies_static_decimal_grouping() {
    const STYLESHEET: &str = "urn:fastxslt:number-grouping";
    const SOURCE: &str = "urn:fastxslt:number-grouping-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:number value="12345" format="000001" grouping-separator="," grouping-size="3"/>|<xsl:number value="12345" grouping-separator=","/>|<xsl:number value="12345" grouping-size="2"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile number grouping");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("number-grouping", "number-grouping-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute number grouping");

    assert_eq!(
        results.by_request["number-grouping"].serialized,
        "<out>012,345|12345|12345</out>"
    );
}

#[test]
fn xslt10_number_resolves_dynamic_grouping_avts() {
    const STYLESHEET: &str = "urn:fastxslt:number-dynamic-grouping";
    const SOURCE: &str = "urn:fastxslt:number-dynamic-grouping-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="format" select="'000001'"/><xsl:variable name="grouping-size" select="2"/><xsl:variable name="grouping-separator" select="','"/><xsl:template match="/"><out><xsl:number value="12345" format="{$format}" grouping-separator="{concat($grouping-separator, '')}" grouping-size="{$grouping-size + 1}"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile dynamic number grouping");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "number-dynamic-grouping",
            "number-dynamic-grouping-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute dynamic number grouping");

    assert_eq!(
        results.by_request["number-dynamic-grouping"].serialized,
        "<out>012,345</out>"
    );
}

#[test]
fn xslt10_number_resolves_dynamic_letter_value_language_and_literal_format_avts() {
    const STYLESHEET: &str = "urn:fastxslt:number-dynamic-controls";
    const SOURCE: &str = "urn:fastxslt:number-dynamic-controls-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:variable name="letter-val" select="'trad'"/><xsl:variable name="format" select="'א'"/><xsl:variable name="lang" select="'k'"/><xsl:template match="/"><xsl:number value="3999" format="{$format}" letter-value="{concat($letter-val, 'itional')}"/><xsl:text>|</xsl:text><xsl:number value="99999" format="{''}"/><xsl:text>|</xsl:text><xsl:number value="1000" format="{'丁'}" lang="{concat($lang, 'o')}"/></xsl:template></xsl:stylesheet>"#.as_bytes().to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile dynamic number controls");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "number-dynamic-controls",
            "number-dynamic-controls-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute dynamic number controls");

    assert_eq!(
        results.by_request["number-dynamic-controls"].serialized,
        "3999|99999|1000"
    );
}

#[test]
fn xslt10_number_converts_a_variable_value_to_number() {
    const STYLESHEET: &str = "urn:fastxslt:number-variable-value";
    const SOURCE: &str = "urn:fastxslt:number-variable-value-source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:call-template name="emit"><xsl:with-param name="number">12.6</xsl:with-param></xsl:call-template></out></xsl:template><xsl:template name="emit"><xsl:param name="number">1</xsl:param><xsl:number value="$number" format="01"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile variable number value");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "number-variable-value",
            "number-variable-value-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute variable number value");

    assert_eq!(
        results.by_request["number-variable-value"].serialized,
        "<out>13</out>"
    );
}
