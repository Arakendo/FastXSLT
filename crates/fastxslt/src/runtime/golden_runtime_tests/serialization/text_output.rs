use super::{
    InvocationControl, ResourceLimits, ResourceSetBuilder, ResultNode, SemanticResult,
    TransformSetBuilder, compile_resource, execute_transform_set, policy, request, serialize_xml,
};

#[test]
fn text_output_concatenates_descendant_text_without_markup_or_escaping() {
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: None,
                local: "root".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: Vec::new(),
            children: vec![
                ResultNode::Text("A < B & C".to_owned()),
                ResultNode::Element {
                    name: crate::xml::quick_xml_experiment::ExpandedName {
                        namespace: None,
                        local: "nested".to_owned(),
                    },
                    namespaces: Vec::new().into(),
                    attributes: Vec::new(),
                    children: vec![ResultNode::Text(" + nested".to_owned())],
                },
            ],
        }],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("text".to_owned()),
        version: None,
        html_version: None,
        encoding: None,
        media_type: None,
        doctype_system: None,
        doctype_public: None,
        include_content_type: Some(true),
        escape_uri_attributes: None,
        byte_order_mark: None,
        normalization_form: None,
        character_map: Vec::new(),
        undeclare_prefixes: None,
        standalone: None,
        suppress_indentation_elements: Vec::new(),
        cdata_section_elements: Vec::new(),
        omit_xml_declaration: false,
        indent: None,
    };
    let mut control = InvocationControl::unbounded();

    let serialized = serialize_xml(&result, &settings, "text", 4_096, &mut control)
        .expect("serialize text result");

    assert_eq!(serialized, "A < B & C + nested");

    let mut xml_only_parameters = settings;
    xml_only_parameters.standalone = Some("yes".to_owned());
    xml_only_parameters.doctype_system = Some("ignored.dtd".to_owned());
    xml_only_parameters.omit_xml_declaration = true;
    let serialized = serialize_xml(
        &result,
        &xml_only_parameters,
        "text-with-xml-parameters",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("text output should ignore XML-only declaration and doctype parameters");
    assert_eq!(serialized, "A < B & C + nested");
}

#[test]
fn processing_instruction_serializes_as_markup_but_not_as_text_value() {
    let result = SemanticResult {
        children: vec![ResultNode::ProcessingInstruction {
            target: "my-pi".to_owned(),
            value: "href=\"book.css\" type=\"text/css\"".to_owned(),
        }],
    };
    let mut settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("xml".to_owned()),
        version: None,
        html_version: None,
        encoding: None,
        media_type: None,
        doctype_system: None,
        doctype_public: None,
        include_content_type: None,
        escape_uri_attributes: None,
        byte_order_mark: None,
        normalization_form: None,
        character_map: Vec::new(),
        undeclare_prefixes: None,
        standalone: None,
        suppress_indentation_elements: Vec::new(),
        cdata_section_elements: Vec::new(),
        omit_xml_declaration: true,
        indent: None,
    };
    let mut control = InvocationControl::unbounded();
    assert_eq!(
        serialize_xml(&result, &settings, "pi", 4_096, &mut control)
            .expect("serialize processing instruction"),
        "<?my-pi href=\"book.css\" type=\"text/css\"?>"
    );

    settings.method = Some("html".to_owned());
    let mut control = InvocationControl::unbounded();
    assert_eq!(
        serialize_xml(&result, &settings, "pi-html", 4_096, &mut control)
            .expect("serialize HTML processing instruction"),
        "<?my-pi href=\"book.css\" type=\"text/css\">"
    );

    settings.method = Some("text".to_owned());
    let mut control = InvocationControl::unbounded();
    assert_eq!(
        serialize_xml(&result, &settings, "pi-text", 4_096, &mut control)
            .expect("serialize PI document string value"),
        ""
    );
}

#[test]
fn xslt10_text_output_drops_whitespace_only_template_boundaries_after_temporary_copy() {
    const SOURCE: &str = "urn:fastxslt:text-temporary-copy:source";
    const STYLESHEET: &str = "urn:fastxslt:text-temporary-copy:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 16_384, 32_768));
    resources
        .admit(
            SOURCE,
            b"<bookstore><book><title>Book 1</title></book></bookstore>".to_vec(),
        )
        .expect("admit source document");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/>
    <xsl:variable name="foo"><xsl:value-of select="/bookstore/book[1]/title"/><element/></xsl:variable>
	<xsl:template match="/">
        Start

        <p>
            <xsl:attribute name="attr"><xsl:copy-of select="$foo"/>, Book 2</xsl:attribute>
            <p2>&lt;element&gt;&amp;amp;</p2>
            <p3><xsl:value-of select="bookstore/book[1]/title"/>&lt;/element&gt;</p3>
            <xsl:copy-of select="$foo"/>
        </p>
    </xsl:template>
</xsl:stylesheet>"#
                .to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("text-temporary-copy", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute text output");

    assert_eq!(
        results.by_request["text-temporary-copy"].serialized,
        "\n        Start\n\n        <element>&amp;Book 1</element>Book 1"
    );
}
