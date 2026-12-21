//! Private physical encoders used by the test-only serialization byte lane.

use encoding_rs::{BIG5, Encoding, ISO_2022_JP, SHIFT_JIS};

use crate::execution_control_experiment::{InvocationControl, WorkDomain};
use crate::xslt::golden_semantics_experiment::OutputSettings;

use super::serialization::serialize_xml;
use super::{ExecutionFailure, FailureCategory, SemanticResult, control_failure, failure};

#[path = "reference_encoding.rs"]
mod reference_encoding;
pub(super) use reference_encoding::{encode_reference_xml, encode_us_ascii_text};

pub(super) fn encode_iso_8859_1_text(
    value: &str,
    request_id: &str,
) -> Result<Vec<u8>, ExecutionFailure> {
    value
        .chars()
        .map(|character| {
            u8::try_from(u32::from(character)).map_err(|_| {
                failure(
                    "FXSR1006",
                    FailureCategory::Unsupported,
                    Some(request_id),
                    format!(
                        "ISO-8859-1 cannot represent U+{:04X} in text output",
                        u32::from(character)
                    ),
                )
            })
        })
        .collect()
}

pub(super) fn encode_iso_8859_2_text(
    value: &str,
    request_id: &str,
) -> Result<Vec<u8>, ExecutionFailure> {
    value
        .chars()
        .map(|character| {
            encode_iso_8859_2_character(character).ok_or_else(|| {
                failure(
                    "FXSR1006",
                    FailureCategory::Unsupported,
                    Some(request_id),
                    format!(
                        "ISO-8859-2 cannot represent U+{:04X} in text output",
                        u32::from(character)
                    ),
                )
            })
        })
        .collect()
}

pub(super) fn encode_bounded_legacy(
    value: &str,
    request_id: &str,
    encoding: &str,
) -> Result<Vec<u8>, ExecutionFailure> {
    let selected = bounded_legacy_encoding(encoding).ok_or_else(|| {
        failure(
            "SESU0007",
            FailureCategory::Unsupported,
            Some(request_id),
            format!("the requested output encoding is not supported: {encoding}"),
        )
    })?;
    let (encoded, _, had_errors) = selected.encode(value);
    if had_errors {
        return Err(failure(
            "FXSR1006",
            FailureCategory::Unsupported,
            Some(request_id),
            format!(
                "{} cannot represent every character in the bounded serialized result",
                selected.name()
            ),
        ));
    }
    Ok(encoded.into_owned())
}

pub(super) fn is_bounded_legacy_encoding(encoding: &str) -> bool {
    bounded_legacy_encoding(encoding).is_some()
}

fn bounded_legacy_encoding(encoding: &str) -> Option<&'static Encoding> {
    if encoding.eq_ignore_ascii_case("SHIFT_JIS") || encoding.eq_ignore_ascii_case("SHIFT-JIS") {
        Some(SHIFT_JIS)
    } else if encoding.eq_ignore_ascii_case("BIG5") {
        Some(BIG5)
    } else if encoding.eq_ignore_ascii_case("ISO-2022-JP") {
        Some(ISO_2022_JP)
    } else {
        None
    }
}

const ISO_8859_2_UPPER: [char; 96] = [
    '\u{00A0}', '\u{0104}', '\u{02D8}', '\u{0141}', '\u{00A4}', '\u{013D}', '\u{015A}', '\u{00A7}',
    '\u{00A8}', '\u{0160}', '\u{015E}', '\u{0164}', '\u{0179}', '\u{00AD}', '\u{017D}', '\u{017B}',
    '\u{00B0}', '\u{0105}', '\u{02DB}', '\u{0142}', '\u{00B4}', '\u{013E}', '\u{015B}', '\u{02C7}',
    '\u{00B8}', '\u{0161}', '\u{015F}', '\u{0165}', '\u{017A}', '\u{02DD}', '\u{017E}', '\u{017C}',
    '\u{0154}', '\u{00C1}', '\u{00C2}', '\u{0102}', '\u{00C4}', '\u{0139}', '\u{0106}', '\u{00C7}',
    '\u{010C}', '\u{00C9}', '\u{0118}', '\u{00CB}', '\u{011A}', '\u{00CD}', '\u{00CE}', '\u{010E}',
    '\u{0110}', '\u{0143}', '\u{0147}', '\u{00D3}', '\u{00D4}', '\u{0150}', '\u{00D6}', '\u{00D7}',
    '\u{0158}', '\u{016E}', '\u{00DA}', '\u{0170}', '\u{00DC}', '\u{00DD}', '\u{0162}', '\u{00DF}',
    '\u{0155}', '\u{00E1}', '\u{00E2}', '\u{0103}', '\u{00E4}', '\u{013A}', '\u{0107}', '\u{00E7}',
    '\u{010D}', '\u{00E9}', '\u{0119}', '\u{00EB}', '\u{011B}', '\u{00ED}', '\u{00EE}', '\u{010F}',
    '\u{0111}', '\u{0144}', '\u{0148}', '\u{00F3}', '\u{00F4}', '\u{0151}', '\u{00F6}', '\u{00F7}',
    '\u{0159}', '\u{016F}', '\u{00FA}', '\u{0171}', '\u{00FC}', '\u{00FD}', '\u{0163}', '\u{02D9}',
];

fn encode_iso_8859_2_character(character: char) -> Option<u8> {
    let codepoint = u32::from(character);
    if codepoint < 0xA0 {
        return u8::try_from(codepoint).ok();
    }
    ISO_8859_2_UPPER
        .iter()
        .position(|candidate| *candidate == character)
        .and_then(|index| u8::try_from(index + 0xA0).ok())
}

#[cfg(test)]
pub(crate) fn decode_iso_8859_2_byte(byte: u8) -> char {
    if byte < 0xA0 {
        return char::from(byte);
    }
    ISO_8859_2_UPPER[usize::from(byte - 0xA0)]
}

pub(super) fn serialize_utf16_be(
    result: &SemanticResult,
    settings: &OutputSettings,
    request_id: &str,
    byte_limit: usize,
    control: &mut InvocationControl,
) -> Result<Vec<u8>, ExecutionFailure> {
    let declaration = if settings.omit_xml_declaration
        || matches!(settings.method.as_deref(), Some("text" | "html"))
    {
        ""
    } else {
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>"
    };
    let fixed_bytes = 2 + declaration.len() * 2;
    let body_bytes = byte_limit.checked_sub(fixed_bytes).ok_or_else(|| {
        failure(
            "FXSR0002",
            FailureCategory::Limit,
            Some(request_id),
            "serialized UTF-16 BOM/declaration exceeds the result byte limit",
        )
    })?;
    let mut body_settings = settings.clone();
    body_settings.encoding = Some("UTF-8".to_owned());
    body_settings.omit_xml_declaration = true;
    body_settings.standalone = None;
    body_settings.version = Some("1.0".to_owned());
    // One UTF-16 unit needs at most three UTF-8 bytes. Supplementary scalars
    // need two units and four bytes. This bounds staging without rejecting a
    // valid BMP-heavy result whose UTF-8 representation is larger than UTF-16.
    let staging_limit = (body_bytes / 2).saturating_mul(3);
    let body = serialize_xml(result, &body_settings, request_id, staging_limit, control)?;
    let mut required = fixed_bytes;
    for character in body.chars() {
        control
            .charge(WorkDomain::SerializedByte, 0)
            .map_err(|failure| control_failure(failure, request_id))?;
        let extra = character.len_utf16() * 2;
        if extra > byte_limit - required {
            return Err(failure(
                "FXSR0002",
                FailureCategory::Limit,
                Some(request_id),
                "serialized UTF-16 result exceeds the result byte limit",
            ));
        }
        required += extra;
    }
    control
        .charge(
            WorkDomain::SerializedByte,
            required.saturating_sub(body.len()),
        )
        .map_err(|failure| control_failure(failure, request_id))?;
    control
        .charge(WorkDomain::SerializedByte, 0)
        .map_err(|failure| control_failure(failure, request_id))?;
    let mut bytes = Vec::with_capacity(required);
    bytes.extend_from_slice(&[0xfe, 0xff]);
    for unit in declaration.encode_utf16().chain(body.encode_utf16()) {
        control
            .charge(WorkDomain::SerializedByte, 0)
            .map_err(|failure| control_failure(failure, request_id))?;
        bytes.extend_from_slice(&unit.to_be_bytes());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::{
        InvocationControl, decode_iso_8859_2_byte, encode_bounded_legacy, encode_iso_8859_2_text,
        encode_reference_xml,
    };

    #[test]
    fn bounded_legacy_encoders_preserve_representable_text_and_reject_other_characters() {
        let shift_jis = encode_bounded_legacy("日本語", "encoding-test", "SHIFT_JIS")
            .expect("representative Japanese text should encode as Shift_JIS");
        assert_eq!(
            encoding_rs::SHIFT_JIS
                .decode_without_bom_handling_and_without_replacement(&shift_jis)
                .as_deref(),
            Some("日本語")
        );

        let failure = encode_bounded_legacy("😀", "encoding-test", "SHIFT_JIS")
            .expect_err("the bounded lane must reject unrepresentable characters");
        assert_eq!(failure.code, "FXSR1006");
    }

    #[test]
    fn iso_8859_2_round_trips_representative_central_european_characters() {
        let encoded = encode_iso_8859_2_text("Ąčřůž", "encoding-test")
            .expect("representative ISO-8859-2 text should encode");
        assert_eq!(encoded, [0xA1, 0xE8, 0xF8, 0xF9, 0xBE]);
        assert_eq!(
            encoded
                .into_iter()
                .map(decode_iso_8859_2_byte)
                .collect::<String>(),
            "Ąčřůž"
        );
    }

    #[test]
    fn iso_8859_2_xml_references_unrepresentable_character_data() {
        assert_eq!(
            encode_reference_xml(
                "<out>€</out>",
                "encoding-test",
                "ISO-8859-2",
                String::new(),
                4096,
                &mut InvocationControl::unbounded()
            )
            .expect("XML content may use a character reference"),
            b"<out>&#x20AC;</out>"
        );
        assert!(encode_iso_8859_2_text("€", "encoding-test").is_err());
    }
}
