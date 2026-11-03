//! Bounded filtered source-node comparisons through the shared evaluator.
use super::*;

fn comparison(version: &str, expression: &str) -> Result<StylesheetProgram, ExecutionFailure> {
    let xml = format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="doc"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
    );
    selected(&[(PRINCIPAL, &xml)])
}

#[test]
fn selected_b22_filtered_node_set_comparisons() {
    let source = Document::from_parsed(parse_document("urn:comparison", "<doc><j a='x'>first</j><j a='x'>second</j><j a='y'>first</j><j a='z'>雪</j><j a='q'>雪</j><j xmlns='urn:no' a='n'>first</j><j xmlns:p='urn:p' p:a='n'>first</j><j a=''>empty</j></doc>".as_bytes(), super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("j[@a='x'] = j[@a='x']", "true"),
            ("j[@a='x'] != j[@a='x']", "true"),
            ("j[@a='x'] = j[@a='y']", "true"),
            ("j[@a='x'] != j[@a='y']", "true"),
            ("j[@a='y'] != j[@a='y']", "false"),
            ("j[@a='z'] = j[@a='q']", "true"),
            ("j[@a='missing'] = j[@a='missing']", "false"),
            ("j[@a='missing'] != j[@a='x']", "false"),
            ("j[@a='x'] != j[@a='missing']", "false"),
            ("j[@a='n'] = j[@a='y']", "false"),
            ("j[@a=''] = j[@a='']", "true"),
        ] {
            let compiled = comparison(version, expression).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "compare", &mut measured).unwrap(),
                expected,
                "{version}: {expression}"
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &compiled,
                    &source,
                    "budget",
                    &mut InvocationControl::new(CancellationToken::new(), limits),
                );
                if limit == used {
                    assert_eq!(result.unwrap(), expected);
                } else {
                    assert!(result.unwrap_err().contains("FXCT0002"));
                }
            }
            let token = CancellationToken::new();
            token.cancel();
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::new(token, WorkLimits::unbounded())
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
        for excluded in [
            "j[@a='x'] &lt; j[@a='y']",
            "j = j",
            "j[@a='x'] = 'first'",
            "j[@a='x'][1] = j[@a='y']",
            "j[@a='x']/j = j[@a='y']",
            "p:j[@a='x'] = j[@a='y']",
            "j[@p:a='x'] = j[@a='y']",
            "j[@a='x'] = $v",
            "j[@a=1] = j[@a=2]",
        ] {
            let error = comparison(version, excluded).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{excluded}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}
