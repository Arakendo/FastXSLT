use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

const SHEET: &str = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
<xsl:output method="text"/>
<xsl:variable name="tree" xml:space="preserve"><a> <!--gap--><b><xsl:value-of select="r/item"/></b> </a></xsl:variable>
<xsl:template match="/"><out><xsl:value-of select="$tree"/></out></xsl:template>
</xsl:stylesheet>"#;

#[test]
fn source_global_space_first_value_and_control_isolation() {
    for (space, pad) in [("preserve", " "), ("default", "")] {
        let xml = SHEET.replace("preserve", space);
        let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
        assert_eq!(program.processor, ProcessorPolicyStamp::Xslt10Reference);
        assert_eq!(
            program.preprocessing,
            StylesheetPreprocessingStamp::StrictXslt10Reference
        );
        for (input, expected) in [
            ("<r><item>first</item><item>second</item></r>", "first"),
            ("<r/>", ""),
            ("<r><item>new</item></r>", "new"),
        ] {
            let source = Document::from_parsed(
                parse_document(
                    "urn:source",
                    input.as_bytes(),
                    super::super::super::XML_LIMITS,
                )
                .unwrap(),
            )
            .unwrap();
            let expected = format!("{pad}{expected}{pad}");
            let run = |c: &mut InvocationControl| execute(&program, &source, "source-tree", c);
            let mut measured = InvocationControl::unbounded();
            assert_eq!(run(&mut measured).unwrap(), expected);
            for domain in [
                WorkDomain::XdmNode,
                WorkDomain::XdmStringValueNode,
                WorkDomain::XPathNodeVisit,
            ] {
                let used = measured.consumed(domain);
                assert!(used > 0);
                for limit in [used - 1, used] {
                    let mut limits = WorkLimits::unbounded();
                    match domain {
                        WorkDomain::XdmNode => limits.xdm_nodes = limit,
                        WorkDomain::XdmStringValueNode => limits.xdm_string_value_nodes = limit,
                        WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                        _ => unreachable!(),
                    }
                    let result = run(&mut InvocationControl::new(
                        CancellationToken::new(),
                        limits,
                    ));
                    if limit == used {
                        assert_eq!(result.unwrap(), expected);
                    } else {
                        assert!(result.unwrap_err().contains("FXCT0002"));
                    }
                }
                assert!(
                    run(&mut InvocationControl::unbounded().cancelling_on_charge(domain, used - 1))
                        .unwrap_err()
                        .contains("FXCT0001")
                );
            }
            assert_eq!(run(&mut InvocationControl::unbounded()).unwrap(), expected);
        }
    }
}

#[test]
fn source_global_stays_standalone_and_string_only() {
    for xml in [
        SHEET.replace("1.0", "2.0"),
        SHEET.replace("xsl:variable", "xsl:param"),
        SHEET.replace("r/item", "r/item[1]"),
        SHEET.replace("r/item", "$tree"),
        SHEET.replace("r/item", "a/b/c/d/e/f/g/h/i"),
        SHEET.replace("<a>", "<a xsl:version='2.0'>"),
        SHEET.replace("<b>", "<b a='{.}'>"),
        SHEET.replace("$tree", "string($tree)"),
        SHEET.replace("<out>", "<out><xsl:variable name='tree' select='1'/>"),
        SHEET.replace("<xsl:template", "<xsl:param name='extra'/><xsl:template"),
        SHEET.replace("</b>", "<xsl:value-of select='r/other'/></b>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{xml}"
        );
    }
    for edge in ["include", "import"] {
        let xml = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:{edge} href="part.xsl"/></xsl:stylesheet>"#
        );
        assert_eq!(
            selected(&[
                (PRINCIPAL, &xml),
                ("https://example.invalid/part.xsl", SHEET)
            ])
            .unwrap_err()
            .category,
            FailureCategory::Unsupported
        );
    }
}
