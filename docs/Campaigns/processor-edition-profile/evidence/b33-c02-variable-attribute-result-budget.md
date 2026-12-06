# B33 C02 — Variable text retained in literal result attributes

Closed after repair and verification, 2026-12-05. S7 moved Lotus attribvaltemplate09 to `<setvar name="From" value="{$From}"/>`. The ordinary compiler accepts this expression. The selected profile already accepts a literal attribute whose entire expression is `concat('', $p)` with a visible binding. Both paths materialize variable text in the shared result builder.

A temporary Rust test supplied the global parameter `p` from the host, executed the compiled stylesheet with each result-text budget and inspected the owned attribute before serialization. The template constructed a single empty element with one attribute. All other work limits were unbounded. Empty text retained an empty attribute. With a nine-byte UTF-8 value, every tested lane retained the full value and charged zero. This measures semantic result retention. Final serialized output has its own budget.

## Observations

```text
b33-c02 profile=ordinary avt={$p} supplied=0 cap=0 charged=0 result=ok retained_attribute_bytes=0
b33-c02 profile=ordinary avt={$p} supplied=9 cap=0 charged=0 result=ok retained_attribute_bytes=9
b33-c02 profile=ordinary avt={$p} supplied=9 cap=8 charged=0 result=ok retained_attribute_bytes=9
b33-c02 profile=ordinary avt={$p} supplied=9 cap=9 charged=0 result=ok retained_attribute_bytes=9
b33-c02 profile=ordinary avt={concat('',$p)} supplied=0 cap=0 charged=0 result=ok retained_attribute_bytes=0
b33-c02 profile=ordinary avt={concat('',$p)} supplied=9 cap=0 charged=0 result=ok retained_attribute_bytes=9
b33-c02 profile=ordinary avt={concat('',$p)} supplied=9 cap=8 charged=0 result=ok retained_attribute_bytes=9
b33-c02 profile=ordinary avt={concat('',$p)} supplied=9 cap=9 charged=0 result=ok retained_attribute_bytes=9
b33-c02 profile=selected avt={concat('',$p)} supplied=0 cap=0 charged=0 result=ok retained_attribute_bytes=0
b33-c02 profile=selected avt={concat('',$p)} supplied=9 cap=0 charged=0 result=ok retained_attribute_bytes=9
b33-c02 profile=selected avt={concat('',$p)} supplied=9 cap=8 charged=0 result=ok retained_attribute_bytes=9
b33-c02 profile=selected avt={concat('',$p)} supplied=9 cap=9 charged=0 result=ok retained_attribute_bytes=9
```

## Reproduction

The following probe was temporarily appended to `runtime/resource_compiler/selected_entry_tests.rs` and run with `cargo test -p fastxslt --all-features b33_c02_host_global_literal_attribute_zero_limit_probe -- --nocapture`. The original file was restored and its hash verified against the S7 capture.

```rust
#[test]
fn b33_c02_host_global_literal_attribute_zero_limit_probe() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::runtime_context::InvocationParameter;
    use crate::runtime::golden_runtime_experiment::{MultipleMatchPolicy, ResultNode, execute_program_with_parameters};
    use crate::xdm::atomic_value_experiment::AtomicValue;
    use std::collections::BTreeMap;
    let source = Document::from_parsed(parse_document("urn:source", b"<r/>", super::super::XML_LIMITS).unwrap()).unwrap();
    for (profile, avt) in [("ordinary", "{$p}"), ("ordinary", "{concat('',$p)}"), ("selected", "{concat('',$p)}")] {
        let sheet = format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:param name="p" select="''"/><xsl:template match="/"><out a="{avt}"/></xsl:template></xsl:stylesheet>"#);
        let program = if profile == "ordinary" {
            let style = Document::from_parsed(parse_document(PRINCIPAL, sheet.as_bytes(), super::super::XML_LIMITS).unwrap()).unwrap();
            crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style).unwrap()
        } else {
            selected(&[(PRINCIPAL, &sheet)]).unwrap()
        };
        for (value, cap) in [("", 0), ("é中😀", 0), ("é中😀", 8), ("é中😀", 9)] {
            let parameters = BTreeMap::from([("p".to_owned(), InvocationParameter { value: AtomicValue::string(value).into(), tunnel: false })]);
            let mut control = InvocationControl::new(CancellationToken::new(), WorkLimits { result_text_bytes: cap, ..WorkLimits::unbounded() });
            let result = execute_program_with_parameters(&program, &source, &parameters, MultipleMatchPolicy::UseLast, "b33-c02", &mut control);
            let charged = control.consumed(WorkDomain::ResultTextByte);
            match result {
                Ok(tree) => {
                    let [ResultNode::Element { attributes, children, .. }] = tree.children.as_slice() else { panic!("expected one result element"); };
                    let [attr] = attributes.as_slice() else { panic!("expected one attribute"); };
                    assert_eq!(attr.name.local, "a");
                    assert_eq!(attr.value, value);
                    assert!(children.is_empty());
                    println!("b33-c02 profile={profile} avt={avt} supplied={} cap={cap} charged={charged} result=ok retained_attribute_bytes={}",value.len(),attr.value.len());
                }
                Err(error) => println!("b33-c02 profile={profile} avt={avt} supplied={} cap={cap} charged={charged} result={} domain={:?}",value.len(),error.code,error.work_domain),
            }
        }
    }
}
```

## Proposed repair boundary

Charge the UTF-8 bytes retained by these variable-backed literal result attributes before copying or reserving their payload. Distinguish retention of the finished attribute from expression evaluation and from serialized output. Test an empty value, exact and one-less limits, a nonempty concat prefix, cancellation, recovery and lexical shadowing. Check the existing selected concat path alongside the ordinary forms. Replay both profiles before resuming breadth. If other forms require a different ownership or accounting decision, bring that question back separately.

## Repair and focused verification

The shared result builder now borrows the lexical text of an existing string variable, computes the UTF-8 length including any concat decorations, and charges the result-text domain before reserving or copying the attribute payload. The canonical variable resolver preserves local shadowing and host-parameter precedence. Where XPath conversion itself produces an owned string, that string remains evaluation scratch until the retention charge succeeds. Processing-instruction target evaluation and serialization use their existing accounting.

The permanent test `variable_backed_attribute_retention_uses_result_text_budget` reproduced the original failure before the repair. It now checks ordinary whole-variable attributes and ordinary/selected concat attributes before serialization. A nine-byte value fails at zero and eight with `FXCT0002` in `ResultTextByte` and succeeds at nine with exactly nine charged. Empty text retains a present empty attribute at zero. Additional witnesses cover multibyte concat decorations, local shadowing, cancellation with `FXCT0001`, and reuse with fresh invocation controls.

Closed on 2026-12-05. Both profiles replayed all 3,173 cases with byte-identical reports relative to S7, including diagnostic dispositions. The 502 focused tests, 2,843 workspace tests, repository checks and official WASM build passed. [Selected report](b33-c02-selected-report-2026-12-05.txt), [ordinary report](b33-c02-baseline-report-2026-12-05.txt), [run identity](b33-c02-run-identity-2026-12-05.json).
