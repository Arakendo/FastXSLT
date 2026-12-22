//! Direct attribute reads share expression evaluation with PI targets.
use super::*;

const SHEET: &str = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
<xsl:output omit-xml-declaration="yes"/>
<xsl:template match="row"><out id="{@ID}"/></xsl:template></xsl:stylesheet>"#;

#[test]
fn direct_source_attribute_charges_only_selected_utf8() {
    let source = input("<row xmlns:p='urn:x' p:ID='wrong' ID='雪&amp;'/>");
    assert!(parity_on(SHEET, &source, r#"<out id="雪&amp;"></out>"#, "雪&".len()) > 0);
    let program = compiler_program(SHEET, true);
    let mut limits = WorkLimits::unbounded();
    limits.result_text_bytes = 0;
    let mut zero = InvocationControl::new(CancellationToken::new(), limits);
    assert_eq!(
        execute(
            &program,
            &input("<row xmlns:p='urn:x' p:ID='wrong'/>"),
            "missing",
            &mut zero
        )
        .unwrap(),
        r#"<out id=""></out>"#
    );
}

#[test]
fn direct_source_attribute_pi_target_charges_once() {
    let style = SHEET.replace(
        r#"<out id="{@ID}"/>"#,
        r#"<xsl:processing-instruction name="{@ID}"/>"#,
    );
    let program = compiler_program(&style, false);
    let mut limits = WorkLimits::unbounded();
    limits.result_text_bytes = "target".len();
    let mut exact = InvocationControl::new(CancellationToken::new(), limits);
    assert_eq!(
        execute(&program, &input("<row ID='target'/>"), "pi", &mut exact).unwrap(),
        "<?target?>"
    );
    assert_eq!(exact.consumed(WorkDomain::ResultTextByte), "target".len());
}

#[cfg(feature = "allocation-observation")]
#[test]
fn direct_source_attribute_rejection_precedes_copy() {
    let program = compiler_program(SHEET, true);
    let mut peaks = Vec::new();
    for size in [1024, 1_048_576] {
        let source = input(&format!("<row ID='{}'/>", "a".repeat(size)));
        let mut limits = WorkLimits::unbounded();
        limits.result_text_bytes = 1;
        let mut denied = InvocationControl::new(CancellationToken::new(), limits);
        let stats = allocation_counter::measure(|| {
            let result = execute(&program, &source, "deny", &mut denied);
            assert!(matches!(result, Err(ref err) if err.contains("FXCT0002")));
        });
        assert_eq!(stats.bytes_current, 0);
        peaks.push(stats.bytes_max);
    }
    eprintln!("direct source attribute refusal peaks {peaks:?}");
    assert_eq!(peaks[0], peaks[1]);
}

#[test]
fn leading_computed_attribute_reads_only_unqualified_source_value() {
    let attr = r#"<xsl:attribute name="key"><xsl:value-of select="@ID"/></xsl:attribute>"#;
    let style = SHEET.replace(r#"<out id="{@ID}"/>"#, &format!("<out>{attr}<leaf/></out>"));
    let source = input("<row xmlns:p='urn:wrong' p:ID='wrong' ID='雪&amp;'/>");
    let expected = r#"<out key="雪&amp;"><leaf></leaf></out>"#;
    assert!(parity_on(&style, &source, expected, "雪&".len()) > 0);
    for profile in [true, false] {
        let program = compiler_program(&style, profile);
        let mut limits = WorkLimits::unbounded();
        limits.result_text_bytes = 0;
        let mut zero = InvocationControl::new(CancellationToken::new(), limits);
        assert_eq!(
            execute(
                &program,
                &input("<row xmlns:p='urn:x' p:ID='wrong'/>"),
                "missing",
                &mut zero
            )
            .unwrap(),
            r#"<out key=""><leaf></leaf></out>"#
        );
    }
    for changed in [
        style.replace("match=\"row\"", "match=\"*\""),
        style.replace("match=\"row\"", "match=\"row\" name='also'"),
        style.replace("select=", "disable-output-escaping='yes' select="),
        style.replace("@ID", "child/@ID"),
        style.replace("name=\"key\"", "name=\"key\" namespace='urn:key'"),
        style.replace(attr, &attr.repeat(2)),
        style
            .replace(attr, "")
            .replace("<leaf/>", &format!("<leaf/>{attr}")),
        style.replace("<leaf/>", "<leaf>extra</leaf>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{changed}"
        );
    }
}
