//! Selected source-axis dispatch, ordering and control tests.
use super::*;

#[test]
fn selected_b17_explicit_child_dispatch() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:children",
            b"<r>text<!--c--><?pi x?><e/><f/><e/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("child::*", "1/3:e;2/3:f;3/3:e;"),
            ("child::e", "1/2:e;2/2:e;"),
            ("child::missing", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="{selection}" mode="visit"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:template><xsl:template match="*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "child", &mut measured).unwrap(),
                expected
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &compiled,
                    &source,
                    "limit",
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
            if selection == "child::*" {
                for excluded in [
                    "child::*[1]",
                    "child::node()",
                    "child::p:e",
                    "child::e/f",
                    "descendant::*[1]",
                ] {
                    let refused = xml.replace("child::*", excluded);
                    let error = selected(&[(PRINCIPAL, &refused)]).unwrap_err();
                    assert_eq!(error.category, FailureCategory::Unsupported);
                    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}

#[test]
fn selected_b17_descendant_dispatch() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:descendants",
            b"<r>text<!--c--><?pi x?><e><f/></e><e/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("descendant::*", "1/3:e;2/3:f;3/3:e;"),
            ("descendant-or-self::*", "1/4:r;2/4:e;3/4:f;4/4:e;"),
            ("descendant::e", "1/2:e;2/2:e;"),
            ("descendant-or-self::e", "1/2:e;2/2:e;"),
            ("descendant-or-self::r", "1/1:r;"),
            ("descendant::r", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="{selection}" mode="visit"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:template><xsl:template match="*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "descendant", &mut measured).unwrap(),
                expected
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &compiled,
                    &source,
                    "limit",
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
            if selection == "descendant::*" {
                for excluded in [
                    "descendant::*[1]",
                    "descendant::node()",
                    "descendant::p:e",
                    "descendant::e/f",
                    "ancestor::*[1]",
                ] {
                    let error = selected(&[(PRINCIPAL, &xml.replace("descendant::*", excluded))])
                        .unwrap_err();
                    assert_eq!(error.category, FailureCategory::Unsupported);
                    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}

#[test]
fn selected_b17_self_dispatch() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:self",
            b"<r>text<e/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, context, expected) in [
            ("self::*", "element", "1/1:r;"),
            ("self::r", "element", "1/1:r;"),
            ("self::e", "element", ""),
            ("self::*", "document", ""),
            ("self::*", "text", ""),
        ] {
            let call = format!(r#"<xsl:apply-templates select="{selection}" mode="visit"/>"#);
            let body = match context {
                "element" => format!(r#"<xsl:for-each select="r">{call}</xsl:for-each>"#),
                "text" => format!(
                    r#"<xsl:for-each select="r"><xsl:for-each select="text()">{call}</xsl:for-each></xsl:for-each>"#
                ),
                _ => call,
            };
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/">{body}</xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:template><xsl:template match="*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "self", &mut measured).unwrap(),
                expected
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &compiled,
                    &source,
                    "limit",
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
            if selection == "self::*" && context == "element" {
                for excluded in [
                    "self::*[1]",
                    "self::node()",
                    "self::p:r",
                    "self::r/e",
                    "parent::*[1]",
                ] {
                    let error =
                        selected(&[(PRINCIPAL, &xml.replace("self::*", excluded))]).unwrap_err();
                    assert_eq!(error.category, FailureCategory::Unsupported);
                    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}

#[test]
fn selected_b18_parent_dispatch() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:parent",
            b"<r><e/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, context, expected) in [
            ("parent::*", "r/e", "1/1:r;"),
            ("parent::r", "r/e", "1/1:r;"),
            ("parent::missing", "r/e", ""),
            ("parent::*", "r", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{context}"><xsl:apply-templates select="{selection}" mode="visit"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:template><xsl:template match="*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "parent", &mut measured).unwrap(),
                expected
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &compiled,
                    &source,
                    "limit",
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
            if selection == "parent::*" && context == "r/e" {
                for excluded in [
                    "parent::*[1]",
                    "parent::node()",
                    "parent::p:r",
                    "parent::r/e",
                    "..",
                    "ancestor::*[1]",
                ] {
                    let error =
                        selected(&[(PRINCIPAL, &xml.replace("parent::*", excluded))]).unwrap_err();
                    assert_eq!(error.category, FailureCategory::Unsupported);
                    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}

#[test]
fn selected_b18_sibling_dispatch() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:siblings",
            b"<r><a/><!--c--><b/><m/>text<b/><?pi x?><c/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("preceding-sibling::*", "1/2:a;2/2:b;"),
            ("following-sibling::*", "1/2:b;2/2:c;"),
            ("preceding-sibling::b", "1/1:b;"),
            ("following-sibling::b", "1/1:b;"),
            ("preceding-sibling::missing", ""),
            ("following-sibling::missing", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:template><xsl:template match="*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "siblings", &mut measured).unwrap(),
                expected
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &compiled,
                    &source,
                    "limit",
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
            if selection == "preceding-sibling::*" {
                for excluded in [
                    "preceding-sibling::*[1]",
                    "following-sibling::*[1]",
                    "preceding-sibling::node()",
                    "preceding-sibling::p:r",
                    "preceding-sibling::r/e",
                    "preceding::*[1]",
                ] {
                    let error =
                        selected(&[(PRINCIPAL, &xml.replace("preceding-sibling::*", excluded))])
                            .unwrap_err();
                    assert_eq!(error.category, FailureCategory::Unsupported);
                    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}

#[test]
fn selected_b18_ancestor_dispatch() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:ancestors",
            b"<r><a><m/></a></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("ancestor::*", "1/2:r;2/2:a;"),
            ("ancestor-or-self::*", "1/3:r;2/3:a;3/3:m;"),
            ("ancestor::a", "1/1:a;"),
            ("ancestor-or-self::m", "1/1:m;"),
            ("ancestor::m", ""),
            ("ancestor-or-self::missing", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/a/m"><xsl:apply-templates select="{selection}" mode="visit"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:template><xsl:template match="*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "ancestors", &mut measured).unwrap(),
                expected
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &compiled,
                    &source,
                    "limit",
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
            if selection == "ancestor::*" {
                for excluded in [
                    "ancestor::*[1]",
                    "ancestor-or-self::*[1]",
                    "ancestor::node()",
                    "ancestor::p:r",
                    "ancestor::r/e",
                    "preceding::*[1]",
                ] {
                    let error = selected(&[(PRINCIPAL, &xml.replace("ancestor::*", excluded))])
                        .unwrap_err();
                    assert_eq!(error.category, FailureCategory::Unsupported);
                    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}

#[test]
fn selected_b18_document_axis_dispatch() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:document-axes",
            b"<r><a><b/></a><m><inside/></m><c><d/></c></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("preceding::*", "1/2:a;2/2:b;"),
            ("following::*", "1/2:c;2/2:d;"),
            ("preceding::b", "1/1:b;"),
            ("following::d", "1/1:d;"),
            ("preceding::r", ""),
            ("following::inside", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:template><xsl:template match="*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "document-axis", &mut measured).unwrap(),
                expected
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &compiled,
                    &source,
                    "limit",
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
            if selection == "preceding::*" {
                for excluded in [
                    "preceding::*[1]",
                    "following::*[1]",
                    "preceding::node()",
                    "preceding::p:r",
                    "preceding::r/e",
                ] {
                    let error = selected(&[(PRINCIPAL, &xml.replace("preceding::*", excluded))])
                        .unwrap_err();
                    assert_eq!(error.category, FailureCategory::Unsupported);
                    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}
