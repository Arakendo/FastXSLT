use super::*;

#[test]
fn selected_b27_attribute_conjunction_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a id='A' x='yes' y='yes'/><a id='B' x='yes' y='no'/><a id='C' x='no' y='yes'/><a id='D' y='yes'/><a id='E' x='yes'/><a id='F' x='' y=''/><a id='G' x='yes' y='yes'/><p:a id='H' x='yes' y='yes'/><a id='I' p:x='yes' y='yes'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("a[@x='yes' and @y='yes']", "1/2:A;2/2:G;!r"),
                ("a[@y='yes' and @x='yes']", "1/2:A;2/2:G;!r"),
                ("a[@x='' and @y='']", "1/1:F;!r"),
                ("a[@missing='' and @y='yes']", "!r"),
            ] {
                let compiled = iteration_program(version, strip, selection).unwrap();
                super::super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "active-cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &source,
                        "reuse",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
            for selection in [
                "a[@x='yes' or @y=1]",
                "a[@x='yes' and @y='yes' and @z='yes']",
                "a[(@x='yes') and @y='yes']",
                "*[@x='yes' and @y='yes']",
                "a[@p:x='yes' and @y='yes']",
                "a[@x=1 and @y='yes']",
                "a[@x=$v and @y='yes']",
            ] {
                assert_eq!(
                    iteration_program(version, strip, selection)
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{selection}"
                );
            }
        }
    }
}

#[test]
fn selected_b27_attribute_disjunction_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a id='A' x='yes' y='yes'/><a id='B' x='yes' y='no'/><a id='C' x='no' y='yes'/><a id='D' y='yes'/><a id='E' x='yes'/><a id='F' x='' y=''/><a id='G' x='yes' y='yes'/><p:a id='H' x='yes' y='yes'/><a id='I' p:x='yes' y='yes'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                (
                    "a[@x='yes' or @y='yes']",
                    "1/7:A;2/7:B;3/7:C;4/7:D;5/7:E;6/7:G;7/7:I;!r",
                ),
                ("a[@x='no' or @y='no' or @x='']", "1/3:B;2/3:C;3/3:F;!r"),
                ("a[@missing='' or @x='']", "1/1:F;!r"),
                ("a[@missing='' or @x='absent']", "!r"),
                (
                    "a[@x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes']",
                    "1/4:A;2/4:B;3/4:E;4/4:G;!r",
                ),
            ] {
                let compiled = iteration_program(version, strip, selection).unwrap();
                super::super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "active-cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &source,
                        "reuse",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
            for selection in [
                "a[@x='yes' or @y=1]",
                "a[@x='yes' or @y='yes' and @z=1]",
                "a[(@x='yes') or @y=1]",
                "*[@x='yes' or @y='yes']",
                "a[@p:x='yes' or @y='yes']",
                "a[@x=$v or @y='yes']",
                "a[@x='yes' or @y='yes']/b",
                "a[@x='and or text' or @y='yes']",
                "a[@x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes']",
            ] {
                assert_eq!(
                    iteration_program(version, strip, selection)
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{selection}"
                );
            }
        }
    }
}

#[test]
fn selected_b27_attribute_mixed_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a id='A' x='yes' y='yes'/><a id='B' x='yes' y='no'/><a id='C' x='no' y='yes'/><a id='D' y='yes'/><a id='E' x='yes'/><a id='F' x='' y=''/><a id='G' x='yes' y='yes'/><p:a id='H' x='yes' y='yes'/><a id='I' p:x='yes' y='yes'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                (
                    "a[@x='yes' and @y='no' or @x='no' and @y='yes']",
                    "1/2:B;2/2:C;!r",
                ),
                (
                    "a[@x='no' or @x='yes' and @y='yes' or @x='']",
                    "1/4:A;2/4:C;3/4:F;4/4:G;!r",
                ),
                ("a[@missing='' and @y='yes' or @x='' and @y='']", "1/1:F;!r"),
                ("a[@missing='' and @y='yes' or @x='absent']", "!r"),
                (
                    "a[@x='yes' and @y='yes' or @x='yes' and @y='yes' or @x='yes' and @y='yes' or @x='yes' and @y='yes']",
                    "1/2:A;2/2:G;!r",
                ),
            ] {
                let compiled = iteration_program(version, strip, selection).unwrap();
                super::super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "active-cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &source,
                        "reuse",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
            for selection in [
                "a[@x='yes' or @y='yes' and @z=1]",
                "a[(@x='yes' or @y='yes') and @z=1]",
                "*[@x='yes' or @y='yes' and @z='yes']",
                "a[@p:x='yes' or @y='yes' and @z='yes']",
                "a[@x=$v or @y='yes' and @z='yes']",
                "a[@x='yes' or @y='yes' and @z='yes']/b",
                "a[@x='and or text' or @y='yes' and @z='yes']",
                "a[@x='yes' and @x='yes' and @x='yes' and @x='yes' and @x='yes' or @y='yes']",
                "a[@x='yes' and @x='yes' and @x='yes' or @y='yes' and @y='yes' and @y='yes' or @z='yes' and @z='yes' and @z='yes']",
            ] {
                assert_eq!(
                    iteration_program(version, strip, selection)
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{selection}"
                );
            }
        }
    }
}

#[test]
fn selected_b27_attribute_grouped_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a id='A' x='yes' y='yes'/><a id='B' x='yes' y='no'/><a id='C' x='no' y='yes'/><a id='D' y='yes'/><a id='E' x='yes'/><a id='F' x='' y=''/><a id='G' x='yes' y='yes'/><p:a id='H' x='yes' y='yes'/><a id='I' p:x='yes' y='yes'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                (
                    "a[((((((((@x='yes' or @x='yes'))))))))]",
                    "1/4:A;2/4:B;3/4:E;4/4:G;!r",
                ),
                (
                    "a[(@x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes')]",
                    "1/4:A;2/4:B;3/4:E;4/4:G;!r",
                ),
                (
                    "a[(@x='no' or @x='yes') and @y='yes']",
                    "1/3:A;2/3:C;3/3:G;!r",
                ),
                (
                    "a[@x='no' or (@x='yes' and @y='yes')]",
                    "1/3:A;2/3:C;3/3:G;!r",
                ),
                (
                    "a[(@x='yes' or @x='') and (@y='yes' or @y='')]",
                    "1/3:A;2/3:F;3/3:G;!r",
                ),
                (
                    "a[(@missing='' and @y='yes') or (@x='' and @y='')]",
                    "1/1:F;!r",
                ),
                ("a[(@missing='' or @x='absent') and @y='yes']", "!r"),
                (
                    "a[((@x='yes' or @x='no') and @y='yes') or @x='']",
                    "1/4:A;2/4:C;3/4:F;4/4:G;!r",
                ),
            ] {
                let compiled = iteration_program(version, strip, selection).unwrap();
                super::super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "active-cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &source,
                        "reuse",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
            for selection in [
                "a[(@x='yes' or @y='yes') and @z=1]",
                "*[@x='yes' or (@y='yes' and @z='yes')]",
                "a[@p:x='yes' or (@y='yes' and @z='yes')]",
                "a[@x=$v or (@y='yes' and @z='yes')]",
                "a[(@x='yes' or @y='yes')]/b",
                "a[(@x='yes' or contains(@y,'yes'))]",
                "a[(((((((((@x='yes' or @y='yes')))))))))]",
                "a[(@x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes' or @x='yes')]",
            ] {
                assert_eq!(
                    iteration_program(version, strip, selection)
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{selection}"
                );
            }
        }
    }
}

#[test]
fn selected_b27_attribute_existence_boolean_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a id='A' x='' y='false'/><a id='B' x='0'/><a id='C' y='yes'/><a id='D'/><a id='E' p:x='yes'/><p:a id='F' x='yes'/><a id='G' x='false' y='0'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("a[@x or @y]", "1/4:A;2/4:B;3/4:C;4/4:G;!r"),
                ("a[(@x or @y) and @y]", "1/3:A;2/3:C;3/3:G;!r"),
                ("a[@x or (@y and @missing)]", "1/3:A;2/3:B;3/3:G;!r"),
                ("a[@x or @y and @missing]", "1/3:A;2/3:B;3/3:G;!r"),
                ("a[@missing or @absent]", "!r"),
                ("a[((((((((@x or @x))))))))]", "1/3:A;2/3:B;3/3:G;!r"),
                (
                    "a[@x or @x or @x or @x or @x or @x or @x or @x]",
                    "1/3:A;2/3:B;3/3:G;!r",
                ),
            ] {
                let compiled = iteration_program(version, strip, selection).unwrap();
                super::super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "active-cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &source,
                        "reuse",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
            for selection in [
                "a[@x or @y='yes']",
                "a[@x or not(@y)]",
                "a[@x or $y]",
                "a[@p:x or @y]",
                "a[@* or @y]",
                "*[@x or @y]",
                "a[@x or y]",
                "a[@x or @y]/b",
                "a[(((((((((@x or @y)))))))))]",
                "a[@x or @x or @x or @x or @x or @x or @x or @x or @x]",
            ] {
                assert_eq!(
                    iteration_program(version, strip, selection)
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{selection}"
                );
            }
        }
    }
}
