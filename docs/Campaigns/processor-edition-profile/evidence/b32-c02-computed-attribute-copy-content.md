# B32 C02 — Copying values into a computed attribute

Closed resource-control finding, 2026-12-05. The ordinary XSLT 1.0 compiler admits xsl:copy-of inside xsl:attribute. Its result_tree::materialize_xslt10_copy_of_attribute branch concatenates selected text and attribute values into a new string. It charges the result node and instruction, then appends each value without charging its bytes.

The existing computed-attribute fixture returned nodes="leftright" and source-attribute="kept" under a zero result-text-byte budget. It consumed zero units and retained 13 ASCII bytes. This path constructs new attributes and is separate from C01 copying existing attribute nodes. Scope proposed for review is to charge each qualifying UTF-8 value before appending, with exact/short boundaries, cancellation on a later append, recovery and separate profile replays.

The following temporary test ran inside golden_runtime_tests.rs. Its original source hash was restored after measurement.

```rust
#[test]

fn b32_constructor_probe() {

    const SOURCE: &str = "urn:fastxslt:computed-attribute-copy-of:source";

    const STYLESHEET: &str = "urn:fastxslt:computed-attribute-copy-of:stylesheet";

    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:attribute name="nodes"><xsl:copy-of select="doc/a/node()"/></xsl:attribute><xsl:attribute name="elements"><xsl:copy-of select="doc/a/b"/></xsl:attribute><xsl:attribute name="source-attribute"><xsl:copy-of select="doc/a/@mark"/></xsl:attribute></out></xsl:template></xsl:stylesheet>"#;

    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));

    resources

        .admit(

            SOURCE,

            b"<doc><a mark='kept'>left<b>ignored</b>right</a></doc>".to_vec(),

        )

        .expect("admit computed-attribute copy-of source");

    resources

        .admit(STYLESHEET, stylesheet.to_vec())

        .expect("admit computed-attribute copy-of stylesheet");

    let snapshot = resources.seal();

    let program = compile_resource(&snapshot, STYLESHEET)

        .expect("compile XSLT 1.0 computed-attribute copy-of recovery");

    let doc = Document::from_parsed(parse_document(SOURCE, b"<doc><a mark='kept'>left<b>ignored</b>right</a></doc>", XML_LIMITS).unwrap()).unwrap();

    let mut limits = WorkLimits::unbounded();

    limits.result_text_bytes = 0;

    let mut control = InvocationControl::new(CancellationToken::new(), limits);

    let result = super::execute_compiled_stylesheet_controlled_for_test(&program, &doc, "probe", &mut control);

    println!("result={result:?} charged={}", control.consumed(WorkDomain::ResultTextByte));

}
```
## Approved repair, 2026-12-05

The ordinary constructor now borrows each qualifying text or attribute value, charges its UTF-8 length, then appends it. The existing node-kind filter continues to skip element content. The permanent regression uses three fragments of two, two and three bytes. Limits of zero, three and six fail with FXCT0002, leaving zero, two and four bytes charged respectively. Cancellation at the second append returns FXCT0001 with two bytes charged. A fresh execution of the same compiled stylesheet with exactly seven bytes returns the expected attributes.

Workspace verification passed with 2,817 tests, and the official WASM target built. Both 3,173-case reports are byte-identical to C01. [Selected replay](b32-c02-selected-report-2026-12-05.txt), [ordinary replay](b32-c02-baseline-report-2026-12-05.txt), [verified run identity](b32-c02-run-identity-2026-12-05.json).
