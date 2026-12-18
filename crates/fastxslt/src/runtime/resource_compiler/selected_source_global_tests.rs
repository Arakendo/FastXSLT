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
            check_tree(&program, input, &format!("{pad}{expected}{pad}"));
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

fn check_tree(program: &StylesheetProgram, input: &str, expected: &str) {
    check_tree_read(program, input, expected, WorkDomain::XdmStringValueNode);
}

fn check_tree_read(
    program: &StylesheetProgram,
    input: &str,
    expected: &str,
    read_domain: WorkDomain,
) {
    let source = Document::from_parsed(
        parse_document(
            "urn:source",
            input.as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();

    let run = |c: &mut InvocationControl| execute(program, &source, "source-tree", c);
    let mut measured = InvocationControl::unbounded();
    assert_eq!(run(&mut measured).unwrap(), expected);
    for domain in [WorkDomain::XdmNode, read_domain, WorkDomain::XPathNodeVisit] {
        let used = measured.consumed(domain);
        assert!(used > 0);
        for limit in [used - 1, used] {
            let mut limits = WorkLimits::unbounded();
            match domain {
                WorkDomain::XdmNode => limits.xdm_nodes = limit,
                WorkDomain::XdmStringValueNode => limits.xdm_string_value_nodes = limit,
                WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                WorkDomain::XPathOperation => limits.xpath_operations = limit,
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

const GLOBAL_STRING: &str = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
<xsl:output method="text"/>
<xsl:variable name="tree"><xsl:value-of select="r/item"/></xsl:variable>
<xsl:template match="r"><out><xsl:value-of select="string($tree)"/></out></xsl:template>
</xsl:stylesheet>"#;

#[test]
fn global_tree_string_uses_root_focus_and_first_node() {
    for profile in [false, true] {
        let program = compiler_program(GLOBAL_STRING, profile);
        check_tree(
            &program,
            "<r><item>α<n>β</n>γ</item><item>skip</item></r>",
            "αβγ",
        );
        check_tree(&program, "<r/>", "");
        check_tree(&program, "<r><item>new</item></r>", "new");
        check_tree(
            &compiler_program(&GLOBAL_STRING.replace("r/item", "r"), profile),
            "<r>one<a>two</a></r>",
            "onetwo",
        );
    }
}

#[test]
fn global_tree_string_keeps_other_consumers_guarded() {
    for bad in [
        GLOBAL_STRING.replace("r/item", "r/item/sub"),
        GLOBAL_STRING.replace("string($tree)", "number($tree)"),
        GLOBAL_STRING.replace("string($tree)", "boolean($tree)"),
        GLOBAL_STRING.replace("string($tree)", "$tree"),
        GLOBAL_STRING.replace("string($tree)", "string($other)"),
        GLOBAL_STRING.replace("<out>", r#"<out a="{$tree}">"#),
        GLOBAL_STRING.replace("<out>", r#"<out><xsl:value-of select="$tree"/>"#),
        GLOBAL_STRING.replace(
            "<out>",
            r#"<xsl:variable name="tree" select="'other'"/><out>"#,
        ),
        GLOBAL_STRING.replace("xsl:variable", "xsl:param"),
        GLOBAL_STRING.replace(
            "<xsl:template",
            r#"<xsl:template match="other"/><xsl:template"#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
    for edge in ["include", "import"] {
        let root = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:{edge} href="part.xsl"/></xsl:stylesheet>"#
        );
        assert_eq!(
            selected(&[
                (PRINCIPAL, &root),
                ("https://example.invalid/part.xsl", GLOBAL_STRING)
            ])
            .unwrap_err()
            .category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn global_tree_number_converts_document_root_string_value() {
    let sheet = GLOBAL_STRING
        .replace("r/item", "r")
        .replace("string($tree)", "number($tree)");
    for profile in [false, true] {
        let program = compiler_program(&sheet, profile);
        check_tree(&program, "<r> -1<n>2</n>.50 </r>", "-12.5");
        check_tree(&program, "<r>invalid</r>", "NaN");
        check_tree(&program, "<r/>", "NaN");
        check_tree(&program, "<r>0</r>", "0");
        check_tree(
            &compiler_program(&sheet.replace("select=\"r\"", "select=\"item\""), profile),
            "<r><item>7</item></r>",
            "NaN",
        );
    }
}

#[test]
fn global_tree_boolean_observes_the_root_even_when_no_text_was_constructed() {
    let sheet = GLOBAL_STRING
        .replace("r/item", "r")
        .replace("string($tree)", "boolean($tree)");
    for profile in [false, true] {
        let program = compiler_program(&sheet, profile);
        for input in ["<r>text</r>", "<r>0</r>", "<r>false</r>", "<r/>"] {
            check_tree_read(&program, input, "true", WorkDomain::XPathOperation);
        }
        let absent = sheet.replace("select=\"r\"", "select=\"missing\"");
        check_tree_read(
            &compiler_program(&absent, profile),
            "<r/>",
            "true",
            WorkDomain::XPathOperation,
        );
    }
    for bad in [
        sheet.replace("boolean($tree)", "boolean($other)"),
        sheet.replace("boolean($tree)", "not($tree)"),
        sheet.replace("<out>", r#"<out><xsl:value-of select="string($tree)"/>"#),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}
