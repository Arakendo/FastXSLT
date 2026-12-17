use super::*;

fn sheet(keys: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/><xsl:template match="/">
    <xsl:for-each select="r/n">{keys}<xsl:value-of select="@id"/></xsl:for-each>
    </xsl:template></xsl:stylesheet>"#
    )
}

#[test]
fn localized_context_keys_preserve_shared_order_and_stable_ties() {
    for (lang, words, ascending, descending) in [
        ("es", ["ch", "cz", "cz", "d"], "bcad", "dabc"),
        ("fr", ["eé", "ée", "ee", "ée"], "cbda", "abdc"),
        ("sv", ["ä", "ö", "z", "å"], "cdab", "badc"),
        ("tr", ["i", "I", "ı", "İ"], "bcda", "dabc"),
    ] {
        let mut xml = String::from("<r>");
        for (id, word) in ('a'..='d').zip(words) {
            use std::fmt::Write;
            write!(xml, "<n id='{id}'>{word}</n>").unwrap();
        }
        xml.push_str("</r>");
        let source = Document::from_parsed(
            parse_document(
                "urn:sort",
                xml.as_bytes(),
                crate::runtime::golden_runtime_experiment::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        for (key, expected) in [
            ("case-order='upper-first'", ascending),
            (
                "case-order='lower-first' order='descending' select='.' data-type='text'",
                descending,
            ),
        ] {
            let style = sheet(&format!("<xsl:sort {key} lang='{lang}'/>"));
            let program = selected(&[(PRINCIPAL, &style)]).unwrap();
            sort_controls(&program, &source, expected);
        }
    }
}

#[test]
fn localized_keys_require_one_static_context_sort_with_case_order() {
    let key = "<xsl:sort lang='sv' case-order='upper-first'/>";
    for candidate in [
        key.replace("sv", "sv-SE"),
        key.replace("sv", "{$language}"),
        key.replace("case-order='upper-first'", ""),
        key.replace("upper-first", "{$case}"),
        key.replace("lang=", "select='@id' lang="),
        format!("{key}<xsl:sort/>"),
        format!("<xsl:sort/>{key}"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(&candidate))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{candidate}"
        );
    }
    for excluded in [
        sheet(key)
            .replace("for-each", "apply-templates")
            .replace("<xsl:value-of select=\"@id\"/>", ""),
        sheet(key).replace("r/n", "r/n | r/m"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn english_language_case_variants_share_stable_context_order() {
    let source = Document::from_parsed(
        parse_document(
            "urn:sort:english",
            br#"<r><n id="B">banana</n><n id="A">apple</n><n id="C">apple</n></r>"#,
            crate::runtime::golden_runtime_experiment::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for lang in ["en", "En", "eN", "EN"] {
        let style = sheet(&format!("<xsl:sort lang='{lang}'/>"));
        sort_controls(&selected(&[(PRINCIPAL, &style)]).unwrap(), &source, "ACB");
    }
    for key in [
        "<xsl:sort lang='EN-us'/>",
        "<xsl:sort lang='EN' select='.'/>",
        "<xsl:sort lang='eN' case-order='upper-first'/>",
        "<xsl:sort lang='En'/><xsl:sort/>",
        "<xsl:sort/><xsl:sort lang='En'/>",
        "<xsl:sort lang='{$language}'/>",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(key))]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{key}"
        );
    }
}
