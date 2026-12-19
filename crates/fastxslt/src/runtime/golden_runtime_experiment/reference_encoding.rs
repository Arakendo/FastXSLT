//! Measure and emit the same physical XML references. The serializer already
//! charged the declaration and UTF-8 body, so only net expansion is charged here.
use std::fmt::{self, Write as _};

use super::{
    ExecutionFailure, FailureCategory, InvocationControl, WorkDomain, control_failure,
    encode_iso_8859_2_character, failure,
};

enum Sink {
    Count(usize),
    Bytes(Vec<u8>),
}

impl Sink {
    fn extend_from_slice(&mut self, bytes: &[u8]) {
        match self {
            Self::Count(len) => *len = len.saturating_add(bytes.len()),
            Self::Bytes(out) => out.extend_from_slice(bytes),
        }
    }

    fn push(&mut self, byte: u8) {
        self.extend_from_slice(&[byte]);
    }

    fn reference(&mut self, character: char) {
        write!(self, "&#x{:X};", u32::from(character)).expect("infallible byte sink");
    }
}

impl fmt::Write for Sink {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.extend_from_slice(s.as_bytes());
        Ok(())
    }
}

pub(in crate::runtime::golden_runtime_experiment) fn encode_reference_xml(
    value: &str,
    request_id: &str,
    encoding: &str,
    declaration: String,
    byte_limit: usize,
    control: &mut InvocationControl,
) -> Result<Vec<u8>, ExecutionFailure> {
    let emit = |sink: &mut Sink, control: &InvocationControl| {
        if encoding.eq_ignore_ascii_case("US-ASCII") {
            encode_us_ascii_cdata(value, request_id, sink, control)
        } else if encoding.eq_ignore_ascii_case("ISO-8859-2") {
            encode_single_byte_xml(
                value,
                request_id,
                "ISO-8859-2",
                encode_iso_8859_2_character,
                sink,
                control,
            )
        } else {
            debug_assert!(encoding.eq_ignore_ascii_case("ISO-8859-1"));
            encode_single_byte_xml(
                value,
                request_id,
                "ISO-8859-1",
                |c| u8::try_from(u32::from(c)).ok(),
                sink,
                control,
            )
        }
    };
    let mut count = Sink::Count(0);
    emit(&mut count, control)?;
    let Sink::Count(len) = count else {
        unreachable!()
    };
    let expansion = len.saturating_sub(value.len());
    if expansion > 0 {
        control
            .charge(WorkDomain::SerializedByte, expansion)
            .map_err(|err| control_failure(err, request_id))?;
    }
    let total = declaration.len().saturating_add(len);
    if total > byte_limit || total > isize::MAX as usize {
        return Err(failure(
            "FXSR0002",
            FailureCategory::Limit,
            Some(request_id),
            format!("serialized result requires {total} bytes; limit is {byte_limit}"),
        ));
    }
    control
        .poll_cancellation(WorkDomain::SerializedByte)
        .map_err(|err| control_failure(err, request_id))?;
    let mut bytes = declaration.into_bytes();
    bytes.reserve_exact(len);
    let mut output = Sink::Bytes(bytes);
    emit(&mut output, control)?;
    let Sink::Bytes(bytes) = output else {
        unreachable!()
    };
    debug_assert_eq!(bytes.len(), total);
    Ok(bytes)
}

fn encode_us_ascii_cdata(
    value: &str,
    request_id: &str,
    output: &mut Sink,
    control: &InvocationControl,
) -> Result<(), ExecutionFailure> {
    let mut remaining = value;
    let mut in_cdata = false;
    while !remaining.is_empty() {
        control
            .poll_cancellation(WorkDomain::SerializedByte)
            .map_err(|err| control_failure(err, request_id))?;
        if remaining.starts_with("<![CDATA[") {
            output.extend_from_slice(b"<![CDATA[");
            remaining = &remaining[9..];
            in_cdata = true;
            continue;
        }
        if remaining.starts_with("]]>") {
            output.extend_from_slice(b"]]>");
            remaining = &remaining[3..];
            in_cdata = false;
            continue;
        }
        let character = remaining.chars().next().expect("nonempty remainder");
        remaining = &remaining[character.len_utf8()..];
        if character.is_ascii() {
            output.push(character as u8);
        } else if in_cdata {
            output.extend_from_slice(b"]]>");
            output.reference(character);
            output.extend_from_slice(b"<![CDATA[");
        } else {
            return Err(failure(
                "FXSR1009",
                FailureCategory::Unsupported,
                Some(request_id),
                "the bounded US-ASCII lane admits non-ASCII characters only inside selected CDATA text",
            ));
        }
    }
    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "the cohesive XML lexical-context state machine keeps encoding decisions local"
)]
fn encode_single_byte_xml(
    value: &str,
    request_id: &str,
    encoding: &str,
    encode: fn(char) -> Option<u8>,
    output: &mut Sink,
    control: &InvocationControl,
) -> Result<(), ExecutionFailure> {
    #[derive(Clone, Copy)]
    enum Context {
        Text,
        Tag,
        Attribute(char),
        Comment,
        ProcessingInstruction,
        Cdata,
        Declaration,
    }

    fn push_direct(
        output: &mut Sink,
        character: char,
        request_id: &str,
        context: &str,
        encoding: &str,
        encode: fn(char) -> Option<u8>,
    ) -> Result<(), ExecutionFailure> {
        let codepoint = u32::from(character);
        if let Some(byte) = encode(character) {
            output.push(byte);
            Ok(())
        } else {
            Err(failure(
                "FXSR1006",
                FailureCategory::Unsupported,
                Some(request_id),
                format!("{encoding} cannot represent U+{codepoint:04X} in serialized {context}"),
            ))
        }
    }

    let mut remaining = value;
    let mut context = Context::Text;
    while !remaining.is_empty() {
        control
            .poll_cancellation(WorkDomain::SerializedByte)
            .map_err(|err| control_failure(err, request_id))?;
        let transition = match context {
            Context::Text if remaining.starts_with("<![CDATA[") => {
                Some(("<![CDATA[", Context::Cdata))
            }
            Context::Text if remaining.starts_with("<!--") => Some(("<!--", Context::Comment)),
            Context::Text if remaining.starts_with("<?") => {
                Some(("<?", Context::ProcessingInstruction))
            }
            Context::Text if remaining.starts_with("<!") => Some(("<!", Context::Declaration)),
            Context::Text if remaining.starts_with('<') => Some(("<", Context::Tag)),
            Context::Comment if remaining.starts_with("-->") => Some(("-->", Context::Text)),
            Context::ProcessingInstruction if remaining.starts_with("?>") => {
                Some(("?>", Context::Text))
            }
            Context::Cdata if remaining.starts_with("]]>") => Some(("]]>", Context::Text)),
            Context::Declaration | Context::Tag if remaining.starts_with('>') => {
                Some((">", Context::Text))
            }
            _ => None,
        };
        if let Some((syntax, next)) = transition {
            output.extend_from_slice(syntax.as_bytes());
            remaining = &remaining[syntax.len()..];
            context = next;
            continue;
        }

        let character = remaining.chars().next().expect("nonempty remainder");
        remaining = &remaining[character.len_utf8()..];
        match context {
            Context::Text | Context::Attribute(_) if encode(character).is_none() => {
                output.reference(character);
            }
            Context::Cdata if encode(character).is_none() => {
                output.extend_from_slice(b"]]>");
                output.reference(character);
                output.extend_from_slice(b"<![CDATA[");
            }
            Context::Tag if matches!(character, '\'' | '"') => {
                output.push(character as u8);
                context = Context::Attribute(character);
            }
            Context::Attribute(delimiter) if character == delimiter => {
                output.push(character as u8);
                context = Context::Tag;
            }
            Context::Comment => {
                push_direct(output, character, request_id, "comment", encoding, encode)?;
            }
            Context::ProcessingInstruction => {
                push_direct(
                    output,
                    character,
                    request_id,
                    "processing instruction",
                    encoding,
                    encode,
                )?;
            }
            Context::Declaration => {
                push_direct(
                    output,
                    character,
                    request_id,
                    "declaration",
                    encoding,
                    encode,
                )?;
            }
            Context::Tag => {
                push_direct(
                    output,
                    character,
                    request_id,
                    "markup name",
                    encoding,
                    encode,
                )?;
            }
            Context::Text | Context::Attribute(_) | Context::Cdata => {
                push_direct(output, character, request_id, "content", encoding, encode)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution_control_experiment::{CancellationToken, WorkLimits};

    #[test]
    fn reference_expansion_preserves_aggregate_charge_and_control_failures() {
        let body = "<x><![CDATA[😀😀]]></x>";
        let expected = b"decl<x><![CDATA[]]>&#x1F600;<![CDATA[]]>&#x1F600;<![CDATA[]]></x>";
        let delta = expected.len() - body.len() - 4;
        for encoding in ["US-ASCII", "ISO-8859-1", "ISO-8859-2"] {
            let render = |limit, control: &mut InvocationControl| {
                encode_reference_xml(body, "probe", encoding, "decl".into(), limit, control)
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
            let mut exact = limited(delta);
            assert_eq!(render(expected.len(), &mut exact).unwrap(), expected);
            assert_eq!(exact.consumed(WorkDomain::SerializedByte), delta);
            assert_eq!(
                render(expected.len() - 1, &mut limited(delta))
                    .unwrap_err()
                    .code,
                "FXSR0002"
            );
            assert_eq!(
                render(expected.len(), &mut limited(delta - 1))
                    .unwrap_err()
                    .code,
                "FXCT0002"
            );
            let mut cancelled =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::SerializedByte, 0);
            assert_eq!(
                render(expected.len(), &mut cancelled).unwrap_err().code,
                "FXCT0001"
            );
            assert_eq!(
                render(expected.len(), &mut cancelled).unwrap_err().code,
                "FXCT0001"
            );
            assert_eq!(
                render(expected.len(), &mut limited(delta)).unwrap(),
                expected
            );
        }
    }

    #[cfg(feature = "allocation-observation")]
    #[test]
    fn rejected_reference_expansion_has_bounded_scratch() {
        for (encoding, character) in [("US-ASCII", "é"), ("ISO-8859-1", "€"), ("ISO-8859-2", "€")]
        {
            let body = format!("<x><![CDATA[{}]]></x>", character.repeat(65536));
            let mut control = InvocationControl::unbounded();
            let allocation = allocation_counter::measure(|| {
                let error = encode_reference_xml(
                    &body,
                    "probe",
                    encoding,
                    String::new(),
                    body.len(),
                    &mut control,
                )
                .unwrap_err();
                assert_eq!(error.code, "FXSR0002");
            });
            eprintln!(
                "{encoding} peak={} body={}",
                allocation.bytes_max,
                body.len()
            );
            assert!(allocation.bytes_max < 4096);
        }
    }
}
