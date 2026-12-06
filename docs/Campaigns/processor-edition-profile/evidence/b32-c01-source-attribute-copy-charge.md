# B32 C01 — Source attribute copy accounting

Status: closed after the approved repair on 2026-12-05. B32 remains at 23/30.

The selected entry compiled the stylesheet below. At a result-text-byte limit of zero, an attribute with 1 ASCII byte and another with 4,096 ASCII bytes both reached the serialized result. Both executions consumed zero ResultTextByte units. Other domains had unbounded limits in this probe.

The source attribute branch of execute_source_element_copy charges one result node and obtains an owned attribute value through source.string_value. S22 measured the total charge in a mixed result that also contained text, a comment and a PI. That test could pass while attribute replication consumed no units in the byte domain.

Scope of evidence is source attribute shallow copy. The probe does not measure total memory, serialized-byte limits or every attribute producer. Review the byte-accounting contract and comparable source/temporary copy paths before changing shared runtime behavior. Proposed disposition is to charge the copied value before creating its owned result buffer, pin exact/one-less UTF-8 byte limits and cancellation, and replay both profiles plus WASM. No thresholds, corpus credits or campaign obligations changed.

## Reproduction

Append this probe to selected_axis_dispatch_tests/copy_tests.rs and run `cargo test -p fastxslt --all-features b32_source_attribute_charge_probe -- --nocapture`. The temporary probe was removed after measurement and the original test source was verified against its S23 hash.

```rust
#[test]
fn b32_source_attribute_charge_probe() {
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="r/@a"><xsl:copy/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let compiled = selected(&[(PRINCIPAL, style)]).unwrap();
    for n in [1, 4096] {
        let v = "a".repeat(n);
        let src = input(&format!("<r a='{v}'/>"));
        let mut limits = WorkLimits::unbounded();
        limits.result_text_bytes = 0;
        let mut ctl = InvocationControl::new(CancellationToken::new(), limits);
        let result = execute(&compiled, &src, "attribute-only", &mut ctl);
        println!("payload={n} charged={} transferred={}", ctl.consumed(WorkDomain::ResultTextByte), result.as_ref().is_ok_and(|s| s.contains(&v)));
    }
}
```
## Repair on 2026-12-05

The maintainer authorized the bounded repair by directing work to continue. The shared runtime now borrows each copied attribute value and charges one result node followed by the UTF-8 value length. Both charges precede cloning the name and value. This covers direct and recursive source copying and equivalent temporary-tree copies. Existing selection, attachment and recovery rules still determine which attributes reach a result.

The permanent regression uses an attribute containing é水. Its five UTF-8 bytes exercise shallow copy and subtree copy. Each rejects limits of zero and four, succeeds at five, and records exactly five bytes. Cancellation at the first byte charge returns FXCT0001. The same compiled program then succeeds with fresh controls.

All 483 focused tests and 2,817 workspace tests passed. Both reports match S23 byte for byte. The official WASM build passed. [Selected replay](b32-c01-selected-report-2026-12-05.txt), [ordinary replay](b32-c01-baseline-report-2026-12-05.txt), [verified identity](b32-c01-run-identity-2026-12-05.json).
