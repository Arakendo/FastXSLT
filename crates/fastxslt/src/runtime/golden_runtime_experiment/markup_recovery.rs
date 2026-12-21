//! Final admission for evaluated XSLT 1.0 comment and processing-instruction bodies.
use super::{ExecutionFailure, InvocationControl, ResultNode, WorkDomain, control_failure};

#[derive(Clone, Copy)]
enum Delimiter {
    Comment,
    ProcessingInstruction,
}

pub(super) fn processing_instruction(
    target: String,
    value: String,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<ResultNode, ExecutionFailure> {
    let value = recover(
        Delimiter::ProcessingInstruction,
        target.len(),
        value,
        request_id,
        control,
    )?;
    Ok(ResultNode::ProcessingInstruction { target, value })
}

pub(super) fn comment(
    value: String,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<ResultNode, ExecutionFailure> {
    recover(Delimiter::Comment, 0, value, request_id, control).map(ResultNode::Comment)
}

fn recover(
    delimiter: Delimiter,
    target_bytes: usize,
    value: String,
    request_id: &str,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    control
        .charge(WorkDomain::ResultNode, 1)
        .map_err(|failure| control_failure(failure, request_id))?;
    let mut extra = 0;
    visit_insertions(delimiter, &value, request_id, control, |_| extra += 1)?;
    // At most one insertion per byte of a String (len <= isize::MAX).
    let bytes = value.len() + extra;
    control
        .charge(
            WorkDomain::ResultTextByte,
            target_bytes.saturating_add(bytes),
        )
        .map_err(|failure| control_failure(failure, request_id))?;
    if extra == 0 {
        return Ok(value);
    }
    let mut recovered = String::with_capacity(bytes);
    let mut start = 0;
    visit_insertions(delimiter, &value, request_id, control, |end| {
        recovered.push_str(&value[start..end]);
        recovered.push(' ');
        start = end;
    })?;
    recovered.push_str(&value[start..]);
    Ok(recovered)
}

// Every insertion is after an ASCII delimiter byte, hence on a UTF-8 boundary.
// Inspect the next byte in the original string even at a block boundary.
fn visit_insertions(
    delimiter: Delimiter,
    value: &str,
    request_id: &str,
    control: &InvocationControl,
    mut insert: impl FnMut(usize),
) -> Result<(), ExecutionFailure> {
    const BLOCK: usize = 4096;
    for (block, bytes) in value.as_bytes().chunks(BLOCK).enumerate() {
        control
            .poll_cancellation(WorkDomain::ResultTextByte)
            .map_err(|failure| control_failure(failure, request_id))?;
        for (offset, &byte) in bytes.iter().enumerate() {
            let end = block * BLOCK + offset + 1;
            let next = value.as_bytes().get(end);
            if matches!(
                (delimiter, byte, next),
                (Delimiter::Comment, b'-', None | Some(b'-'))
                    | (Delimiter::ProcessingInstruction, b'?', Some(b'>'))
            ) {
                insert(end);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
fn recover_xslt10_comment_content(value: &str) -> String {
    let characters = value.chars().collect::<Vec<_>>();
    let mut recovered = String::with_capacity(value.len() + 1);
    for (index, character) in characters.iter().copied().enumerate() {
        recovered.push(character);
        if character == '-'
            && (characters.get(index + 1) == Some(&'-') || index + 1 == characters.len())
        {
            recovered.push(' ');
        }
    }
    recovered
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution_control_experiment::{CancellationToken, WorkLimits};

    fn limited(bytes: usize) -> InvocationControl {
        InvocationControl::new(
            CancellationToken::new(),
            WorkLimits {
                result_text_bytes: bytes,
                ..WorkLimits::unbounded()
            },
        )
    }

    #[cfg(feature = "allocation-observation")]
    #[test]
    fn dynamic_comment_refusal_scratch_does_not_scale_with_body() {
        for ch in ["a", "-"] {
            let mut peaks = Vec::new();
            for size in [1024, 1_048_576] {
                let body = ch.repeat(size);
                let mut control = limited(1);
                let stats = allocation_counter::measure(|| {
                    assert_eq!(
                        comment(body, "comment", &mut control).unwrap_err().code,
                        "FXCT0002"
                    );
                });
                peaks.push(stats.bytes_max);
            }
            println!("comment {ch}: {peaks:?}");
            assert_eq!(peaks[0], peaks[1]);
        }
    }

    #[test]
    fn recovery_matches_reference_and_charges_exactly_once() {
        for value in [
            String::new(),
            "é水".to_owned(),
            "-".to_owned(),
            "----".to_owned(),
            "a--b--é-".to_owned(),
            format!("{}--水-", "a".repeat(4095)),
            format!("{}水---", "x".repeat(4095)),
        ] {
            let expected = recover_xslt10_comment_content(&value);
            let mut no_node = InvocationControl::new(
                CancellationToken::new(),
                WorkLimits {
                    result_nodes: 0,
                    ..WorkLimits::unbounded()
                },
            );
            assert_eq!(
                comment(value.clone(), "test", &mut no_node)
                    .unwrap_err()
                    .code,
                "FXCT0002"
            );
            assert_eq!(no_node.consumed(WorkDomain::ResultTextByte), 0);
            if !expected.is_empty() {
                assert_eq!(
                    comment(value.clone(), "test", &mut limited(expected.len() - 1))
                        .unwrap_err()
                        .code,
                    "FXCT0002"
                );
            }
            for domain in [WorkDomain::ResultNode, WorkDomain::ResultTextByte] {
                let mut cancel = InvocationControl::unbounded().cancelling_on_charge(domain, 0);
                assert_eq!(
                    comment(value.clone(), "test", &mut cancel)
                        .unwrap_err()
                        .code,
                    "FXCT0001"
                );
            }
            let mut exact =
                limited(expected.len()).cancelling_on_charge(WorkDomain::ResultTextByte, 1);
            let actual = comment(value, "test", &mut exact).unwrap();
            assert!(matches!(actual, ResultNode::Comment(text) if text == expected));
            assert_eq!(exact.consumed(WorkDomain::ResultNode), 1);
            assert_eq!(exact.consumed(WorkDomain::ResultTextByte), expected.len());
        }
    }

    #[test]
    fn cancellation_during_recovery_stops_at_next_block() {
        let token = CancellationToken::new();
        let control = InvocationControl::new(token.clone(), WorkLimits::unbounded());
        let mut count = 0;
        let err = visit_insertions(
            Delimiter::Comment,
            &"-".repeat(8192),
            "test",
            &control,
            |_| {
                count += 1;
                token.cancel();
            },
        )
        .unwrap_err();
        assert_eq!(err.code, "FXCT0001");
        assert_eq!(count, 4096);
    }

    #[test]
    fn pi_recovery_includes_target_and_only_splits_close_delimiters() {
        for body in [
            String::new(),
            "?".to_owned(),
            "?>?>水--??>".to_owned(),
            format!("{}?>", "a".repeat(4095)),
        ] {
            let expected = body.replace("?>", "? >");
            let bytes = "tag".len() + expected.len();
            let run = |control: &mut InvocationControl| {
                processing_instruction("tag".into(), body.clone(), "pi", control)
            };
            assert_eq!(run(&mut limited(bytes - 1)).unwrap_err().code, "FXCT0002");
            for domain in [WorkDomain::ResultNode, WorkDomain::ResultTextByte] {
                let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 0);
                assert_eq!(run(&mut cancelled).unwrap_err().code, "FXCT0001");
            }
            let mut exact = limited(bytes).cancelling_on_charge(WorkDomain::ResultTextByte, 1);
            let actual = run(&mut exact).unwrap();
            assert!(
                matches!(actual, ResultNode::ProcessingInstruction {target, value} if target == "tag" && value == expected)
            );
            assert_eq!(exact.consumed(WorkDomain::ResultTextByte), bytes);
        }
    }

    #[cfg(feature = "allocation-observation")]
    #[test]
    fn pi_refusal_avoids_precharge_replacement() {
        for pattern in ["ab", "?>"] {
            let mut peaks = Vec::new();
            for size in [1024, 1_048_576] {
                let body = pattern.repeat(size / 2);
                let target = "tag".to_owned();
                let mut control = limited(1);
                let old = allocation_counter::measure(|| {
                    let value = body.replace("?>", "? >");
                    let err = super::super::construct_processing_instruction(
                        &target,
                        &value,
                        "pi",
                        &mut control,
                    )
                    .unwrap_err();
                    assert_eq!(err.code, "FXCT0002");
                });
                let mut control = limited(1);
                let new = allocation_counter::measure(|| {
                    let err = processing_instruction(target, body, "pi", &mut control).unwrap_err();
                    assert_eq!(err.code, "FXCT0002");
                });
                println!(
                    "pi {pattern} {size}: {} -> {}",
                    old.bytes_max, new.bytes_max
                );
                assert!(old.bytes_max >= size as u64);
                peaks.push(new.bytes_max);
            }
            assert_eq!(peaks[0], peaks[1]);
        }
    }
}
