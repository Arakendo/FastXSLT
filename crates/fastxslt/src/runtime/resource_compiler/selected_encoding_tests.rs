use super::*;
use crate::execution_control_experiment::WorkDomain;
use crate::runtime::golden_runtime_experiment::{execute_program, serialize_xml_bytes};

fn program(
    version: &str,
    encoding: &str,
    method: &str,
    body: &str,
) -> Result<StylesheetProgram, ExecutionFailure> {
    selected(&[(
        PRINCIPAL,
        &format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="{method}" encoding="{encoding}" omit-xml-declaration="yes"/><xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
        ),
    )])
}

#[path = "selected_encoding_tests/output_identifiers.rs"]
mod output_identifiers;

#[path = "selected_encoding_tests/implicit_cdata.rs"]
mod implicit_cdata;

fn source() -> Document {
    Document::from_parsed(
        parse_document(
            "urn:encoding-source",
            b"<r/>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn explicit_ascii_xml_preserves_the_declaration_and_byte_controls() {
    use crate::execution_control_experiment::{CancellationToken, WorkLimits};

    for encoding in ["US-ASCII", "us-Ascii"] {
        let sheet = output_stylesheet(
            "1.0",
            &format!("<xsl:output encoding='{encoding}' method='xml'/>"),
            "<out>A&amp;B</out>",
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let result = execute_program(
            &compiled,
            &source(),
            "ascii",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        let expected = format!(r#"<?xml version="1.0" encoding="{encoding}"?><out>A&amp;B</out>"#);
        let render = |limit, control: &mut InvocationControl| {
            serialize_xml_bytes(&result, &compiled.output, "ascii", limit, control)
        };
        let n = expected.len();
        assert_eq!(
            render(n - 1, &mut InvocationControl::unbounded())
                .unwrap_err()
                .code,
            "FXSR0002"
        );
        let mut short = InvocationControl::new(
            CancellationToken::new(),
            WorkLimits {
                serialized_bytes: n - 1,
                ..WorkLimits::unbounded()
            },
        );
        assert_eq!(render(n, &mut short).unwrap_err().code, "FXCT0002");
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::SerializedByte, 1);
        assert_eq!(render(n, &mut cancelled).unwrap_err().code, "FXCT0001");
        let mut control = InvocationControl::unbounded();
        assert_eq!(render(n, &mut control).unwrap(), expected.as_bytes());
        assert_eq!(control.consumed(WorkDomain::SerializedByte), n);
    }
}

#[test]
fn explicit_ascii_xml_rejects_non_ascii_and_unproved_output_combinations() {
    let declaration = "<xsl:output method='xml' encoding='US-ASCII'/>";
    let sheet = output_stylesheet("1.0", declaration, "<out>é</out>");
    let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
    let result = execute_program(
        &compiled,
        &source(),
        "ascii",
        &mut InvocationControl::unbounded(),
    )
    .unwrap();
    assert_eq!(
        serialize_xml_bytes(
            &result,
            &compiled.output,
            "ascii",
            4096,
            &mut InvocationControl::unbounded()
        )
        .unwrap_err()
        .code,
        "FXSR1009"
    );
    for other in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("method='xml'", ""),
        sheet.replace("method='xml'", "method='html'"),
        sheet.replace("method='xml'", "method='text'"),
        sheet.replace("method='xml'", "method='xml' cdata-section-elements='out'"),
        sheet.replace(
            declaration,
            &format!("{declaration}<xsl:output indent='no'/>"),
        ),
        sheet.replace("<out>", "<out xmlns='urn:q'>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
    let parent = output_stylesheet("1.0", "<xsl:include href='child.xsl'/>", "<r/>");
    assert_eq!(
        selected(&[
            (PRINCIPAL, &parent),
            ("https://example.invalid/child.xsl", &sheet)
        ])
        .unwrap_err()
        .category,
        FailureCategory::Unsupported
    );
}

#[test]
fn selected_latin1_bytes_and_guarded_encodings() {
    for version in ["1.0", "2.0", "3.0"] {
        for encoding in ["ISO-8859-1", "iso-8859-1"] {
            let compiled = program(version, encoding, "xml", "<out>é ‰</out>").unwrap();
            let result = execute_program(
                &compiled,
                &source(),
                "latin1",
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            let bytes = serialize_xml_bytes(
                &result,
                &compiled.output,
                "latin1",
                4096,
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            assert_eq!(bytes, b"<out>\xE9 &#x2030;</out>");
            // This slice does not relabel encoded bytes as a UTF-8 string.
            assert!(execute_compiled_stylesheet_for_test(&compiled, &source(), "string").is_err());
        }
        for encoding in [
            "UTF-16LE",
            "UTF-16BE",
            "ISO-8859-2",
            "US-ASCII",
            "unicode",
            "latin1",
        ] {
            let failure = program(version, encoding, "xml", "<out/>").unwrap_err();
            assert_eq!(failure.category, FailureCategory::Unsupported);
            assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_latin1_unrepresentable_content_and_reuse() {
    for (method, body) in [
        ("text", "<xsl:text>‰</xsl:text>"),
        ("xml", "<out><xsl:comment>‰</xsl:comment></out>"),
    ] {
        let compiled = program("2.0", "ISO-8859-1", method, body).unwrap();
        for _ in 0..2 {
            let result = execute_program(
                &compiled,
                &source(),
                "unrepresentable",
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            assert!(
                serialize_xml_bytes(
                    &result,
                    &compiled.output,
                    "unrepresentable",
                    4096,
                    &mut InvocationControl::unbounded()
                )
                .is_err()
            );
        }
    }
}

#[test]
fn selected_latin1_output_limits_cancel_and_reuse() {
    // ASCII keeps intermediate UTF-8 and final encoded lengths equal. The
    // existing serializer bounds both; this admission does not change that.
    let compiled = program("1.0", "ISO-8859-1", "xml", "<out>A</out>").unwrap();
    let result = execute_program(
        &compiled,
        &source(),
        "bounded",
        &mut InvocationControl::unbounded(),
    )
    .unwrap();
    let expected = serialize_xml_bytes(
        &result,
        &compiled.output,
        "bounded",
        4096,
        &mut InvocationControl::unbounded(),
    )
    .unwrap();
    for ceiling in [expected.len() - 1, expected.len()] {
        let actual = serialize_xml_bytes(
            &result,
            &compiled.output,
            "bounded",
            ceiling,
            &mut InvocationControl::unbounded(),
        );
        if ceiling == expected.len() {
            assert_eq!(actual.unwrap(), expected);
        } else {
            assert!(actual.is_err());
        }
    }
    let mut cancelled =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::SerializedByte, 1);
    assert_eq!(
        serialize_xml_bytes(&result, &compiled.output, "cancel", 4096, &mut cancelled)
            .unwrap_err()
            .code,
        "FXCT0001"
    );
    assert_eq!(
        serialize_xml_bytes(
            &result,
            &compiled.output,
            "reuse",
            4096,
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
}

#[test]
#[ignore = "manual B03 UTF-16 serializer ceiling observation"]
fn selected_encoding_utf16_ceiling_observation() {
    // Compile only currently admitted UTF-8. The private settings clone probes
    // the existing byte serializer, not a newly admitted processor profile.
    let body = format!("<out>{}</out>", "x".repeat(8192));
    let compiled = program("1.0", "UTF-8", "xml", &body).unwrap();
    let result = execute_program(
        &compiled,
        &source(),
        "probe",
        &mut InvocationControl::unbounded(),
    )
    .unwrap();
    let mut settings = compiled.output.clone();
    settings.encoding = Some("UTF-16".to_owned());
    let mut control = InvocationControl::unbounded();
    let failure = serialize_xml_bytes(&result, &settings, "probe", 16, &mut control).unwrap_err();
    assert_eq!(failure.code, "FXSR0002");
    println!(
        "UTF16_CEILING_OBSERVATION ceiling=16 payload=8192 serialized_work={} failure={}",
        control.consumed(WorkDomain::SerializedByte),
        failure.code
    );
    // Do not assert late work as required behavior: a repair should reduce it.
    assert!(program("1.0", "UTF-16LE", "xml", "<out/>").is_err());
}

#[test]
fn selected_utf16_byte_admission_is_case_insensitive_and_not_string_output() {
    let expected: Vec<u8> = [0xfe, 0xff]
        .into_iter()
        .chain("<out>é中😀</out>".encode_utf16().flat_map(u16::to_be_bytes))
        .collect();
    for version in ["1.0", "2.0", "3.0"] {
        for encoding in ["UTF-16", "utf-16"] {
            let compiled = program(version, encoding, "xml", "<out>é中😀</out>").unwrap();
            let result = execute_program(
                &compiled,
                &source(),
                "utf16",
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            assert_eq!(
                serialize_xml_bytes(
                    &result,
                    &compiled.output,
                    "utf16",
                    expected.len(),
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            assert!(execute_compiled_stylesheet_for_test(&compiled, &source(), "string").is_err());
        }
    }
}

#[test]
fn shared_utf16_bounded_staging_preserves_unicode_and_limits() {
    for (method, body, expected_body) in [
        ("xml", "<out>Aé中😀</out>", "<out>Aé中😀</out>"),
        ("text", "<xsl:text>中中中😀</xsl:text>", "中中中😀"),
        ("text", "<xsl:text/>", ""),
    ] {
        let compiled = program("1.0", "UTF-8", method, body).unwrap();
        let result = execute_program(
            &compiled,
            &source(),
            "utf16",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        for omit in [false, true] {
            let mut settings = compiled.output.clone();
            settings.encoding = Some("UTF-16".to_owned());
            settings.omit_xml_declaration = omit;
            let declaration = if omit || method == "text" {
                ""
            } else {
                "<?xml version=\"1.0\" encoding=\"UTF-16\"?>"
            };
            let expected: Vec<u8> = [0xfe, 0xff]
                .into_iter()
                .chain(
                    format!("{declaration}{expected_body}")
                        .encode_utf16()
                        .flat_map(u16::to_be_bytes),
                )
                .collect();
            for ceiling in [0, 1, expected.len() - 1, expected.len(), usize::MAX] {
                let actual = serialize_xml_bytes(
                    &result,
                    &settings,
                    "utf16",
                    ceiling,
                    &mut InvocationControl::unbounded(),
                );
                if ceiling < expected.len() {
                    assert_eq!(actual.unwrap_err().code, "FXSR0002");
                } else {
                    assert_eq!(actual.unwrap(), expected);
                }
            }
            let mut cancelled =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::SerializedByte, 1);
            assert_eq!(
                serialize_xml_bytes(&result, &settings, "cancel", expected.len(), &mut cancelled,)
                    .unwrap_err()
                    .code,
                "FXCT0001"
            );
            let mut measured = InvocationControl::unbounded();
            serialize_xml_bytes(&result, &settings, "charge", expected.len(), &mut measured)
                .unwrap();
            let charged = measured.consumed(WorkDomain::SerializedByte);
            for budget in [charged - 1, charged] {
                let mut limits = crate::execution_control_experiment::WorkLimits::unbounded();
                limits.serialized_bytes = budget;
                let mut bounded = InvocationControl::new(
                    crate::execution_control_experiment::CancellationToken::new(),
                    limits,
                );
                let actual =
                    serialize_xml_bytes(&result, &settings, "budget", expected.len(), &mut bounded);
                if budget == charged {
                    assert_eq!(actual.unwrap(), expected);
                } else {
                    assert_eq!(actual.unwrap_err().category, FailureCategory::Limit);
                }
            }
            assert_eq!(
                serialize_xml_bytes(
                    &result,
                    &settings,
                    "reuse",
                    expected.len(),
                    &mut InvocationControl::unbounded(),
                )
                .unwrap(),
                expected
            );
        }
    }
}

#[test]
fn shared_utf16_small_ceiling_stops_large_body_before_retention() {
    let compiled = program(
        "1.0",
        "UTF-8",
        "xml",
        &format!("<out>{}</out>", "x".repeat(8192)),
    )
    .unwrap();
    let result = execute_program(
        &compiled,
        &source(),
        "bounded",
        &mut InvocationControl::unbounded(),
    )
    .unwrap();
    let mut settings = compiled.output.clone();
    settings.encoding = Some("UTF-16".to_owned());
    let mut control = InvocationControl::unbounded();
    assert_eq!(
        serialize_xml_bytes(&result, &settings, "bounded", 16, &mut control)
            .unwrap_err()
            .code,
        "FXSR0002"
    );
    // This fixture emits character-sized chunks: bounded staging now stops
    // near the ceiling, rather than serializing all 8 KiB before rejection.
    assert!(control.consumed(WorkDomain::SerializedByte) < 64);
}

fn output_stylesheet(version: &str, declarations: &str, body: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{declarations}<xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
    )
}

#[test]
fn selected_cdata_xml_bytes_and_controls() {
    use crate::execution_control_experiment::{CancellationToken, WorkLimits};
    let body = r#"<out><data>é中😀&lt;&amp;]]&gt;</data><other>&lt;&amp;</other><data xmlns="urn:other">&lt;&amp;</data></out>"#;
    let expected = r#"<out><data><![CDATA[é中😀<&]]]]><![CDATA[>]]></data><other>&lt;&amp;</other><data xmlns="urn:other">&lt;&amp;</data></out>"#.as_bytes();
    for version in ["1.0", "2.0", "3.0"] {
        for encoding in ["", "encoding='UTF-8'", "encoding='utf-8'"] {
            let output = format!(
                "<xsl:output method='xml' {encoding} omit-xml-declaration='yes' cdata-section-elements='data'/>"
            );
            let sheet = output_stylesheet(version, &output, body);
            let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
            let result = execute_program(
                &compiled,
                &source(),
                "cdata",
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            let render = |limit, control: &mut InvocationControl| {
                serialize_xml_bytes(&result, &compiled.output, "cdata-bytes", limit, control)
            };
            for budget in [expected.len(), expected.len() - 1] {
                let mut control = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        serialized_bytes: budget,
                        ..WorkLimits::unbounded()
                    },
                );
                let bytes = render(expected.len(), &mut control);
                if budget == expected.len() {
                    assert_eq!(bytes.unwrap(), expected);
                } else {
                    assert_eq!(bytes.unwrap_err().code, "FXCT0002");
                }
            }
            assert_eq!(
                render(expected.len() - 1, &mut InvocationControl::unbounded())
                    .unwrap_err()
                    .code,
                "FXSR0002"
            );
            let mut cancel =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::SerializedByte, 5);
            assert_eq!(
                render(expected.len(), &mut cancel).unwrap_err().code,
                "FXCT0001"
            );
            assert_eq!(
                render(expected.len(), &mut InvocationControl::unbounded()).unwrap(),
                expected
            );
        }
    }
}

#[test]
fn selected_cdata_xml_declaration_bounds() {
    for version in ["1.0", "2.0", "3.0"] {
        let overlong = format!("method='xml' cdata-section-elements='{}'", "x".repeat(4097));
        for properties in [
            if version == "1.0" {
                "cdata-section-elements='data other'"
            } else {
                "cdata-section-elements='data'"
            },
            "method='html' cdata-section-elements='data'",
            "method='text' cdata-section-elements='data'",
            "method='xml' cdata-section-elements='data other third'",
            "method='xml' cdata-section-elements='data data'",
            "method='xml' cdata-section-elements='data p:other' xmlns:p='urn:t'",
            "method='xml' cdata-section-elements='data other' xmlns='urn:t'",
            "method='text' cdata-section-elements='data other'",
            "method='xml' encoding='UTF-16' cdata-section-elements='data other'",
            "method='xml' cdata-section-elements='xml:data'",
            "method='xml' cdata-section-elements='xmlns:data'",
            "method='xml' cdata-section-elements='data' normalization-form='NFC'",
            "method='xml' encoding='UTF-16' cdata-section-elements='data'",
            "method='xml' cdata-section-elements='é'",
            overlong.as_str(),
        ] {
            let sheet =
                output_stylesheet(version, &format!("<xsl:output {properties}/>"), "<data/>");
            let failure = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
            assert_eq!(
                failure.category,
                FailureCategory::Unsupported,
                "{properties}"
            );
            assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_cdata_pair_respects_composition_and_byte_limits() {
    const CHILD: &str = "https://example.invalid/child.xsl";
    let child = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" cdata-section-elements="test"/></xsl:stylesheet>"#;
    let body = "<out><example>&lt;</example><other>&amp;</other><test>Ω&amp;</test></out>";
    let expected = "<out><example><![CDATA[<]]></example><other>&amp;</other><test><![CDATA[Ω&]]></test></out>".as_bytes();
    for (link, names) in [
        ("", "example test"),
        ("<xsl:include href='child.xsl'/>", "example"),
        ("<xsl:import href='child.xsl'/>", "example test"),
    ] {
        let output = format!(
            "{link}<xsl:output method='xml' omit-xml-declaration='yes' cdata-section-elements='{names}'/>"
        );
        let sheet = output_stylesheet("1.0", &output, body);
        let compiled = selected(&[(PRINCIPAL, &sheet), (CHILD, child)]).unwrap();
        assert_eq!(compiled.output.cdata_section_elements.len(), 2);
        let result = execute_program(
            &compiled,
            &source(),
            "pair",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        let render = |limit, control: &mut InvocationControl| {
            serialize_xml_bytes(&result, &compiled.output, "pair", limit, control)
        };
        assert_eq!(
            render(expected.len() - 1, &mut InvocationControl::unbounded())
                .unwrap_err()
                .code,
            "FXSR0002"
        );
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::SerializedByte, 5);
        assert_eq!(
            render(expected.len(), &mut cancel).unwrap_err().code,
            "FXCT0001"
        );
        let mut control = InvocationControl::unbounded();
        assert_eq!(render(expected.len(), &mut control).unwrap(), expected);
        assert_eq!(control.consumed(WorkDomain::SerializedByte), expected.len());
    }
}

#[test]
fn selected_cdata_xml_effective_graph_settings() {
    const CHILD: &str = "https://example.invalid/child.xsl";
    let cdata = "<xsl:output method='xml' cdata-section-elements='data'/>";
    for (link, parent_output, child_output, admitted) in [
        ("import", "<xsl:output method='text'/>", cdata, false),
        ("import", "<xsl:output method='html'/>", cdata, false),
        ("import", "<xsl:output encoding='UTF-16'/>", cdata, false),
        (
            "include",
            "<xsl:output encoding='ISO-8859-1'/>",
            cdata,
            false,
        ),
        (
            "include",
            cdata,
            "<xsl:output method='xml' cdata-section-elements='other third'/>",
            false,
        ),
        (
            "import",
            cdata,
            "<xsl:output method='xml' cdata-section-elements='other third'/>",
            false,
        ),
        (
            "import",
            "<xsl:output encoding='UTF-8' omit-xml-declaration='yes'/>",
            cdata,
            true,
        ),
        (
            "include",
            "<xsl:output encoding='UTF-8' omit-xml-declaration='yes'/>",
            cdata,
            true,
        ),
    ] {
        let parent = output_stylesheet(
            "1.0",
            &format!("<xsl:{link} href='child.xsl'/>{parent_output}"),
            "<data>Ω</data>",
        );
        let child = format!(
            "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='2.0'>{child_output}</xsl:stylesheet>"
        );
        let compiled = selected(&[(PRINCIPAL, &parent), (CHILD, &child)]);
        if admitted {
            let compiled = compiled.unwrap();
            let result = execute_program(
                &compiled,
                &source(),
                "graph",
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            assert_eq!(
                serialize_xml_bytes(
                    &result,
                    &compiled.output,
                    "graph",
                    256,
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "<data><![CDATA[Ω]]></data>".as_bytes()
            );
        } else {
            assert_eq!(
                compiled.unwrap_err().category,
                FailureCategory::Unsupported,
                "{link} {parent_output} {child_output}"
            );
        }
    }
}

#[test]
fn selected_xml_version_bytes_and_controls() {
    use crate::execution_control_experiment::{CancellationToken, WorkLimits};
    for version in ["1.0", "2.0", "3.0"] {
        for (omit, expected) in [
            (
                "no",
                r#"<?xml version="1.0" encoding="UTF-8"?><result>Ω</result>"#,
            ),
            ("yes", "<result>Ω</result>"),
        ] {
            for encoding in ["", "encoding='utf-8'"] {
                for property in ["", "version='1.0'"] {
                    let decl = format!(
                        "<xsl:output method='xml' {property} {encoding} omit-xml-declaration='{omit}'/>"
                    );
                    let sheet = output_stylesheet(version, &decl, "<result>Ω</result>");
                    let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
                    assert_eq!(compiled.declared_version, version);
                    assert_eq!(
                        compiled.output.version.as_deref(),
                        (!property.is_empty()).then_some("1.0")
                    );
                    let result = execute_program(
                        &compiled,
                        &source(),
                        "xml-version",
                        &mut InvocationControl::unbounded(),
                    )
                    .unwrap();
                    let render = |limit, control: &mut InvocationControl| {
                        serialize_xml_bytes(
                            &result,
                            &compiled.output,
                            "xml-version",
                            limit,
                            control,
                        )
                    };
                    for limit in [expected.len(), expected.len() - 1] {
                        let mut control = InvocationControl::new(
                            CancellationToken::new(),
                            WorkLimits {
                                serialized_bytes: limit,
                                ..WorkLimits::unbounded()
                            },
                        );
                        let bytes = render(expected.len(), &mut control);
                        if limit == expected.len() {
                            assert_eq!(bytes.unwrap(), expected.as_bytes());
                        } else {
                            assert_eq!(bytes.unwrap_err().code, "FXCT0002");
                        }
                    }
                    assert_eq!(
                        render(expected.len() - 1, &mut InvocationControl::unbounded())
                            .unwrap_err()
                            .code,
                        "FXSR0002"
                    );
                    let mut cancelled = InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::SerializedByte, 2);
                    assert_eq!(
                        render(expected.len(), &mut cancelled).unwrap_err().code,
                        "FXCT0001"
                    );
                    assert_eq!(
                        render(expected.len(), &mut InvocationControl::unbounded()).unwrap(),
                        expected.as_bytes()
                    );
                }
            }
        }
        let sheet = output_stylesheet(
            version,
            "<xsl:output method='xml' version='1.0' omit-xml-declaration='true'/>",
            "<result>Ω</result>",
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]);
        if version == "1.0" {
            assert_eq!(compiled.unwrap_err().code, "XTSE0020");
        } else {
            let compiled = compiled.unwrap();
            assert!(!compiled.output.omit_xml_declaration);
            assert!(
                !compiled
                    .output_specified_properties
                    .iter()
                    .any(|p| p == "omit-xml-declaration")
            );
        }
    }
}

#[test]
fn selected_xml_version_declaration_exclusions() {
    for version in ["1.0", "2.0", "3.0"] {
        for properties in [
            "version='1.0'",
            "method='html' version='1.0'",
            "method='text' version='1.0'",
            "method='xml' version='1.1'",
            "method='xml' version='1.00'",
            "method='xml' version='{$value}'",
            "method='xml' version='1.0' encoding='UTF-16'",
            "method='xml' version='1.0' encoding='ISO-8859-1'",
            "method='xml' version='1.0' name='secondary'",
        ] {
            let sheet =
                output_stylesheet(version, &format!("<xsl:output {properties}/>"), "<out/>");
            let err = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
            assert_eq!(err.category, FailureCategory::Unsupported, "{properties}");
            assert_eq!(err.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_xml_version_effective_graph_settings() {
    const CHILD: &str = "https://example.invalid/child.xsl";
    let versioned = "<xsl:output method='xml' version='1.0'/>";
    let utf8 = "<xsl:output encoding='UTF-8'/>";
    for (link, parent_output, child_output, error_code) in [
        ("include", utf8, versioned, None),
        ("import", versioned, utf8, None),
        ("import", versioned, versioned, None),
        ("import", utf8, versioned, Some("FXST1024")),
        ("include", versioned, versioned, Some("FXST1018")),
        (
            "include",
            "<xsl:output method='html'/>",
            versioned,
            Some("FXST1018"),
        ),
        (
            "import",
            versioned,
            "<xsl:output encoding='ISO-8859-1'/>",
            Some("FXAR0031"),
        ),
        (
            "include",
            versioned,
            "<xsl:output encoding='UTF-16'/>",
            Some("FXAR0031"),
        ),
    ] {
        let parent = output_stylesheet(
            "2.0",
            &format!("<xsl:{link} href='child.xsl'/>{parent_output}"),
            "<data>Ω</data>",
        );
        let child = format!(
            "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'>{child_output}</xsl:stylesheet>"
        );
        let compiled = selected(&[(PRINCIPAL, &parent), (CHILD, &child)]);
        if let Some(expected) = error_code {
            let error = compiled.unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported);
            assert_eq!(
                error.code, expected,
                "{link} {parent_output} {child_output}"
            );
        } else {
            let compiled = compiled.unwrap();
            assert_eq!(compiled.output.version.as_deref(), Some("1.0"));
            let result = execute_program(
                &compiled,
                &source(),
                "graph",
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            assert_eq!(
                serialize_xml_bytes(
                    &result,
                    &compiled.output,
                    "graph",
                    256,
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                r#"<?xml version="1.0" encoding="UTF-8"?><data>Ω</data>"#.as_bytes()
            );
        }
    }
}

#[test]
fn selected_text_media_type_retains_metadata_and_utf8_bytes() {
    use crate::execution_control_experiment::{CancellationToken, WorkLimits};
    let expected = "<&é😀".as_bytes();
    let boundary = format!("{}/{}", "A".repeat(127), "z".repeat(127));
    for version in ["1.0", "2.0", "3.0"] {
        for encoding in ["", "encoding='UTF-8'"] {
            for media in [
                None,
                Some("text/plain"),
                Some("X-Doc2/Part-9"),
                Some(boundary.as_str()),
            ] {
                let property = media
                    .map(|value| format!("media-type='{value}'"))
                    .unwrap_or_default();
                let output = format!("<xsl:output method='text' {encoding} {property}/>");
                let sheet = output_stylesheet(version, &output, "<out>&lt;&amp;<n>é😀</n></out>");
                let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
                assert_eq!(compiled.output.media_type.as_deref(), media);
                assert_eq!(
                    compiled
                        .output_specified_properties
                        .iter()
                        .any(|p| p == "media-type"),
                    media.is_some()
                );
                let result = execute_program(
                    &compiled,
                    &source(),
                    "text-media",
                    &mut InvocationControl::unbounded(),
                )
                .unwrap();
                let render = |cap, control: &mut InvocationControl| {
                    serialize_xml_bytes(&result, &compiled.output, "text-media", cap, control)
                };
                for cap in [0, expected.len() - 1] {
                    assert_eq!(
                        render(cap, &mut InvocationControl::unbounded())
                            .unwrap_err()
                            .code,
                        "FXSR0002"
                    );
                    let mut limited = InvocationControl::new(
                        CancellationToken::new(),
                        WorkLimits {
                            serialized_bytes: cap,
                            ..WorkLimits::unbounded()
                        },
                    );
                    assert_eq!(
                        render(expected.len(), &mut limited).unwrap_err().code,
                        "FXCT0002"
                    );
                }
                let mut cancel = InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::SerializedByte, 1);
                assert_eq!(
                    render(expected.len(), &mut cancel).unwrap_err().code,
                    "FXCT0001"
                );
                let mut exact = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        serialized_bytes: expected.len(),
                        ..WorkLimits::unbounded()
                    },
                );
                assert_eq!(render(expected.len(), &mut exact).unwrap(), expected);
                assert_eq!(exact.consumed(WorkDomain::SerializedByte), expected.len());
            }
        }
    }
}

#[test]
fn selected_text_media_type_declaration_guards() {
    let long_type = format!("{}/x", "A".repeat(128));
    let long_subtype = format!("x/{}", "Z".repeat(128));
    for value in [
        "",
        "plain",
        "/plain",
        "text/",
        "text/x/y",
        "1text/plain",
        "text/9plain",
        "text/-plain",
        "text/plain; charset=utf-8",
        "text/π",
        "text/a+b",
        " text/plain",
        long_type.as_str(),
        long_subtype.as_str(),
    ] {
        let decl = format!("<xsl:output method='text' media-type='{value}'/>");
        let sheet = output_stylesheet("1.0", &decl, "ok");
        let err = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
        assert_eq!(err.code, "FXAR0031", "{value}");
        assert_eq!(err.category, FailureCategory::Unsupported);
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
    for attributes in [
        "",
        "method='xml'",
        "method='html'",
        "method='text' encoding='UTF-16'",
        "method='text' encoding='ISO-8859-1'",
        "method='text' name='secondary'",
    ] {
        let decl = format!("<xsl:output {attributes} media-type='text/plain'/>");
        let sheet = output_stylesheet("2.0", &decl, "ok");
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{attributes}"
        );
    }
}

#[test]
fn selected_text_media_type_effective_graph_settings() {
    const CHILD: &str = "https://example.invalid/media.xsl";
    let media = "<xsl:output method='text' media-type='X-Custom/Plain'/>";
    for (link, parent_output, child_output, expected_error) in [
        ("include", "<xsl:output encoding='UTF-8'/>", media, None),
        ("import", media, "<xsl:output encoding='UTF-8'/>", None),
        (
            "import",
            media,
            "<xsl:output encoding='UTF-16'/>",
            Some("FXAR0031"),
        ),
        (
            "include",
            "<xsl:output encoding='ISO-8859-1'/>",
            media,
            Some("FXAR0031"),
        ),
        (
            "import",
            "<xsl:output method='html'/>",
            media,
            Some("FXST1024"),
        ),
        (
            "include",
            "<xsl:output method='html'/>",
            media,
            Some("FXST1018"),
        ),
    ] {
        let parent = output_stylesheet(
            "2.0",
            &format!("<xsl:{link} href='media.xsl'/>{parent_output}"),
            "<out>ok</out>",
        );
        let child = format!(
            "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'>{child_output}</xsl:stylesheet>"
        );
        let compiled = selected(&[(PRINCIPAL, &parent), (CHILD, &child)]);
        if let Some(code) = expected_error {
            let err = compiled.unwrap_err();
            assert_eq!(err.category, FailureCategory::Unsupported);
            assert_eq!(err.code, code, "{link} {parent_output} {child_output}");
        } else {
            let compiled = compiled.unwrap();
            assert_eq!(
                compiled.output.media_type.as_deref(),
                Some("X-Custom/Plain")
            );
            assert_eq!(
                execute_compiled_stylesheet_for_test(&compiled, &source(), "graph").unwrap(),
                "ok"
            );
        }
    }
}

#[test]
fn selected_xml_standalone_headers_and_byte_controls() {
    use crate::execution_control_experiment::{CancellationToken, WorkLimits};

    for version in ["1.0", "2.0", "3.0"] {
        for standalone in ["yes", "no"] {
            for encoding in ["", "encoding='UTF-8'", "encoding='uTf-8'"] {
                let output =
                    format!("<xsl:output standalone='{standalone}' {encoding} method='xml'/>");
                let sheet = output_stylesheet(version, &output, "<out>éΩ</out>");
                let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
                assert_eq!(compiled.output.standalone.as_deref(), Some(standalone));
                assert_eq!(
                    compiled
                        .output_specified_properties
                        .iter()
                        .any(|name| name == "encoding"),
                    !encoding.is_empty()
                );
                let expected = format!(
                    r#"<?xml version="1.0" encoding="UTF-8" standalone="{standalone}"?><out>éΩ</out>"#
                );
                let result = execute_program(
                    &compiled,
                    &source(),
                    "standalone",
                    &mut InvocationControl::unbounded(),
                )
                .unwrap();
                let render = |cap, control: &mut InvocationControl| {
                    serialize_xml_bytes(&result, &compiled.output, "standalone", cap, control)
                };
                for cap in [0, expected.len() - 1] {
                    assert_eq!(
                        render(cap, &mut InvocationControl::unbounded())
                            .unwrap_err()
                            .code,
                        "FXSR0002"
                    );
                    let mut control = InvocationControl::new(
                        CancellationToken::new(),
                        WorkLimits {
                            serialized_bytes: cap,
                            ..WorkLimits::unbounded()
                        },
                    );
                    assert_eq!(
                        render(expected.len(), &mut control).unwrap_err().code,
                        "FXCT0002"
                    );
                }
                let mut cancel = InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::SerializedByte, 2);
                assert_eq!(
                    render(expected.len(), &mut cancel).unwrap_err().code,
                    "FXCT0001"
                );
                let mut exact = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        serialized_bytes: expected.len(),
                        ..WorkLimits::unbounded()
                    },
                );
                assert_eq!(
                    render(expected.len(), &mut exact).unwrap(),
                    expected.as_bytes()
                );
                assert_eq!(exact.consumed(WorkDomain::SerializedByte), expected.len());
            }
        }
    }
}

#[test]
fn selected_xml_standalone_refuses_adjacent_declarations() {
    for attrs in [
        "standalone='yes'",
        "method='html' standalone='yes'",
        "method='text' standalone='no'",
        "method='xml' standalone='omit'",
        "method='xml' standalone='YES'",
        "method='xml' standalone=' yes '",
        "method='xml' standalone=''",
        "method='xml' standalone='no' omit-xml-declaration='no'",
        "method='xml' standalone='no' encoding='UTF-16'",
        "method='xml' standalone='no' encoding='ISO-8859-1'",
        "method='xml' standalone='no' encoding='UTF8'",
        "method='xml' standalone='no' encoding='UTF-8' omit-xml-declaration='no'",
        "method='xml' standalone='yes' encoding='UTF-8' version='1.0'",
        "method='xml' standalone='yes' version='1.0'",
    ] {
        let sheet = output_stylesheet("3.0", &format!("<xsl:output {attrs}/>"), "<out/>");
        let err = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
        assert_eq!(err.code, "FXAR0031", "{attrs}");
        assert_eq!(err.category, FailureCategory::Unsupported);
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn selected_xml_standalone_effective_graph_settings() {
    const CHILD: &str = "https://example.invalid/child.xsl";
    let standalone = "<xsl:output method='xml' standalone='yes'/>";
    for (link, parent_output, child_output, accepted) in [
        (
            "include",
            "<xsl:output encoding='UTF-8'/>",
            standalone,
            true,
        ),
        ("import", standalone, "<xsl:output encoding='UTF-8'/>", true),
        ("import", "<xsl:output method='text'/>", standalone, false),
        (
            "import",
            standalone,
            "<xsl:output encoding='ISO-8859-1'/>",
            false,
        ),
        (
            "include",
            "<xsl:output encoding='UTF-16'/>",
            standalone,
            false,
        ),
        ("include", "<xsl:output method='html'/>", standalone, false),
        (
            "include",
            "<xsl:output omit-xml-declaration='yes'/>",
            standalone,
            false,
        ),
    ] {
        let parent = output_stylesheet(
            "2.0",
            &format!("<xsl:{link} href='child.xsl'/>{parent_output}"),
            "<out>Ω</out>",
        );
        let child = format!(
            "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'>{child_output}</xsl:stylesheet>"
        );
        let compiled = selected(&[(PRINCIPAL, &parent), (CHILD, &child)]);
        if accepted {
            let compiled = compiled.unwrap();
            assert_eq!(compiled.output.standalone.as_deref(), Some("yes"));
            assert_eq!(
                execute_compiled_stylesheet_for_test(&compiled, &source(), "graph").unwrap(),
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><out>Ω</out>"#
            );
        } else {
            let err = compiled.unwrap_err();
            assert_eq!(
                err.category,
                FailureCategory::Unsupported,
                "{link} {parent_output} {child_output}"
            );
        }
    }
}

#[test]
fn selected_cdata_xml_expanded_target_and_controls() {
    use crate::execution_control_experiment::{CancellationToken, WorkLimits};
    let body = r#"<out><q:data xmlns:q="urn:target">é&lt;&amp;</q:data><p:data xmlns:p="urn:other">&lt;</p:data><data xmlns="urn:target">&amp;</data><data>&lt;</data><other xmlns="urn:target">&lt;</other></out>"#;
    let expected = r#"<out><q:data xmlns:q="urn:target"><![CDATA[é<&]]></q:data><p:data xmlns:p="urn:other">&lt;</p:data><data xmlns="urn:target"><![CDATA[&]]></data><data>&lt;</data><other xmlns="urn:target">&lt;</other></out>"#.as_bytes();
    for properties in [
        "xmlns:p='urn:target' cdata-section-elements='p:data'",
        "xmlns='urn:target' cdata-section-elements='data'",
    ] {
        let output = format!("<xsl:output method='xml' omit-xml-declaration='yes' {properties}/>");
        let sheet = output_stylesheet("1.0", &output, body);
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let result = execute_program(
            &compiled,
            &source(),
            "expanded-cdata",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        let render = |control: &mut InvocationControl| {
            serialize_xml_bytes(
                &result,
                &compiled.output,
                "expanded-cdata",
                expected.len(),
                control,
            )
        };
        for cap in [0, expected.len() - 1, expected.len()] {
            let mut control = InvocationControl::new(
                CancellationToken::new(),
                WorkLimits {
                    serialized_bytes: cap,
                    ..WorkLimits::unbounded()
                },
            );
            if cap == expected.len() {
                assert_eq!(render(&mut control).unwrap(), expected);
                assert_eq!(control.consumed(WorkDomain::SerializedByte), cap);
            } else {
                assert_eq!(render(&mut control).unwrap_err().code, "FXCT0002");
            }
        }
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::SerializedByte, 5);
        assert_eq!(render(&mut cancel).unwrap_err().code, "FXCT0001");
        assert_eq!(
            render(&mut InvocationControl::unbounded()).unwrap(),
            expected
        );
    }
}

#[test]
fn selected_cdata_xml_qualified_name_limits_and_unbound_prefix() {
    let sheet_for = |name: &str| {
        output_stylesheet(
            "1.0",
            &format!("<xsl:output method='xml' xmlns:p='urn:t' cdata-section-elements='{name}'/>"),
            "<out/>",
        )
    };
    let local = "x".repeat(4094);
    let sheet = sheet_for(&format!("p:{local}"));
    let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
    assert_eq!(compiled.output.cdata_section_elements[0].local, local);
    for name in [
        format!("p:{local}x"),
        "p:x:other".into(),
        ":x".into(),
        "p:".into(),
        "p:x p:y".into(),
    ] {
        let sheet = sheet_for(&name);
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{name}"
        );
    }
    let sheet = sheet_for("unknown:data");
    let err = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
    assert_eq!(err.code, "FXST1020");
    assert_eq!(err.location.unwrap().resource, PRINCIPAL);
}

#[test]
fn selected_cdata_xml_graph_counts_expanded_targets() {
    const CHILD: &str = "https://example.invalid/child.xsl";
    for link in ["include", "import"] {
        let parent = output_stylesheet(
            "1.0",
            &format!(
                "<xsl:{link} href='child.xsl'/><xsl:output method='xml' xmlns:p='urn:t' cdata-section-elements='p:data'/>"
            ),
            "<out/>",
        );
        for (uri, name, accept) in [
            ("urn:t", "data", true),
            ("urn:other", "data", false),
            ("urn:t", "other", false),
        ] {
            let child = format!(
                "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='2.0'><xsl:output method='xml' xmlns:q='{uri}' cdata-section-elements='q:{name}'/></xsl:stylesheet>"
            );
            let compiled = selected(&[(PRINCIPAL, &parent), (CHILD, &child)]);
            if accept {
                let compiled = compiled.unwrap();
                let targets = &compiled.output.cdata_section_elements;
                assert_eq!(targets.len(), 1);
                assert_eq!(targets[0].namespace.as_deref(), Some("urn:t"));
                assert_eq!(targets[0].local, "data");
            } else {
                assert_eq!(
                    compiled.unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{link} {uri} {name}"
                );
            }
        }
    }
}

#[test]
fn foreign_output_attributes_do_not_override_unqualified_options() {
    use crate::execution_control_experiment::{CancellationToken, WorkLimits};
    let sheet = output_stylesheet(
        "1.0",
        "<xsl:output xmlns:p='urn:p' method='xml' indent='no' p:method='text'/>",
        "<out>水&amp;</out>",
    );
    for (key, value) in [
        ("method", "text"),
        ("encoding", "US-ASCII"),
        ("indent", "yes"),
        ("name", "other"),
        ("omit-xml-declaration", "yes"),
    ] {
        let local = sheet.replace("p:method='text'", &format!("p:{key}='{value}'"));
        let inherited = local
            .replace(" xmlns:p='urn:p'", "")
            .replace("version=", "xmlns:p='urn:p' version=")
            .replace("indent='no'", "indent='yes'");
        for (xml, indent, ns) in [
            (&local, false, ""),
            (&inherited, true, " xmlns:p=\"urn:p\""),
        ] {
            let expected =
                format!(r#"<?xml version="1.0" encoding="UTF-8"?><out{ns}>水&amp;</out>"#);
            for profile in [false, true] {
                let program = compiler_program(xml, profile);
                assert_eq!(program.output.indent, Some(indent));
                let result = execute_program(
                    &program,
                    &source(),
                    "foreign",
                    &mut InvocationControl::unbounded(),
                )
                .unwrap();
                let render = |control: &mut InvocationControl| {
                    serialize_xml_bytes(
                        &result,
                        &program.output,
                        "foreign",
                        expected.len() + 32,
                        control,
                    )
                };
                let limited = |serialized_bytes| {
                    InvocationControl::new(
                        CancellationToken::new(),
                        WorkLimits {
                            serialized_bytes,
                            ..WorkLimits::unbounded()
                        },
                    )
                };
                assert_eq!(
                    render(&mut limited(expected.len() - 1)).unwrap_err().code,
                    "FXCT0002"
                );
                let mut cancel = InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::SerializedByte, 0);
                assert_eq!(render(&mut cancel).unwrap_err().code, "FXCT0001");
                assert_eq!(
                    render(&mut limited(expected.len())).unwrap(),
                    expected.as_bytes()
                );
            }
        }
    }
    for other in [
        sheet.replace("p:method", "xml:lang"),
        sheet.replace("p:method", "xsl:method"),
        sheet.replace("p:method", "p:other='1' p:method"),
        sheet.replace("method='xml'", "method='text'"),
        sheet.replace("1.0", "2.0"),
        sheet.replace("</out>", "</out><other/>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
    let unknown = sheet.replace("p:method", "unknown");
    assert_eq!(
        selected(&[(PRINCIPAL, &unknown)]).unwrap_err().code,
        "XTSE0090"
    );
}
