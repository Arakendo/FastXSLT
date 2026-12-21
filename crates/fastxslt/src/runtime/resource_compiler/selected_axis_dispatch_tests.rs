//! Selected source-axis dispatch, ordering and control tests.
use super::*;

#[path = "selected_axis_dispatch_tests/composition_tests.rs"]
mod composition;

#[path = "selected_axis_dispatch_tests/pattern_tests.rs"]
mod patterns;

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
                    "child::*[1][1]",
                    "child::node()",
                    "child::p:e",
                    "child::e/f",
                    "descendant::*[1][1]",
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
                    "descendant::*[1][1]",
                    "descendant::node()",
                    "descendant::p:e",
                    "descendant::e/f",
                    "ancestor::*[1][1]",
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
                    "self::*[1][1]",
                    "self::node()",
                    "self::p:r",
                    "self::r/e",
                    "parent::*[1][1]",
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
                    "parent::*[1][1]",
                    "parent::node()[1]",
                    "parent::p:r",
                    "parent::r/e",
                    "../child",
                    "ancestor::*[1][1]",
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
                    "preceding-sibling::*[1][1]",
                    "following-sibling::*[1][1]",
                    "preceding-sibling::node()",
                    "preceding-sibling::p:r",
                    "preceding-sibling::r/e",
                    "preceding::*[1][1]",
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
                    "ancestor::*[1][1]",
                    "ancestor-or-self::*[1][1]",
                    "ancestor::node()[1]",
                    "ancestor::p:r",
                    "ancestor::r/e",
                    "preceding::*[1][1]",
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
                    "preceding::*[1][1]",
                    "following::*[1][1]",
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

#[test]
fn selected_b20_two_parent_dispatch() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:parents",
            b"<r><m><c x='1'/></m></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, focus, expected) in [
            ("../..", "//c/@x", "m|x"),
            ("../..", "r/m/c", "r|c"),
            ("../..", "r", "|r"),
            (".", "//c/@x", "1|x"),
            (".", "r/m/c", "c|c"),
            (".", "r", "r|r"),
            ("..", "//c/@x", "c|x"),
            ("..", "r/m/c", "m|c"),
            ("..", "r", "DOC|r"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{focus}"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="name(.)"/></xsl:template><xsl:template match="/" mode="visit">DOC</xsl:template></xsl:stylesheet>"#
            );
            let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&program, &source, "parents", &mut measured).unwrap(),
                expected
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &program,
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
                    &program,
                    &source,
                    "cancel",
                    &mut InvocationControl::new(token, WorkLimits::unbounded())
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &program,
                    &source,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            for excluded in ["../../..", "../child", "../..[1]"] {
                let error = selected(&[(
                    PRINCIPAL,
                    &xml.replace(
                        &format!("select=\"{selection}\" mode"),
                        &format!("select=\"{excluded}\" mode"),
                    ),
                )])
                .unwrap_err();
                assert_eq!(error.category, FailureCategory::Unsupported);
            }
        }
    }
}

#[test]
fn selected_b20_indexed_wildcard_axes() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:indexed-axes",
            b"<r><a><p/><q/></a><m><x/><y xmlns='urn:y'><z/></y></m><b/><c/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("child::*[2]", "1/1:y;"),
            ("descendant::*[3]", "1/1:z;"),
            ("descendant-or-self::*[2]", "1/1:x;"),
            ("self::*[1]", "1/1:m;"),
            ("parent::*[1]", "1/1:r;"),
            ("ancestor::*[1]", "1/1:r;"),
            ("ancestor-or-self::*[1]", "1/1:m;"),
            ("ancestor-or-self::*[2]", "1/1:r;"),
            ("following-sibling::*[2]", "1/1:c;"),
            ("preceding-sibling::*[1]", "1/1:a;"),
            ("following::*[2]", "1/1:c;"),
            ("preceding::*[1]", "1/1:q;"),
            ("preceding::*[3]", "1/1:a;"),
            ("child::*[0]", ""),
            ("ancestor::*[99]", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&program, &source, "indexed", &mut measured).unwrap(),
                expected,
                "{selection}"
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &program,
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
                    &program,
                    &source,
                    "cancel",
                    &mut InvocationControl::new(token, WorkLimits::unbounded())
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &program,
                    &source,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            if selection == "child::*[2]" {
                for excluded in [
                    "child::x[1]",
                    "child::node()[1]",
                    "(child::*)[1]",
                    "child::*[1][1]",
                    "child::*[$p]",
                    "child::*[1+1]",
                    "child::*[1]/x",
                ] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &xml.replace(selection, excluded))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported
                    );
                }
            }
        }
    }
}

#[path = "selected_axis_dispatch_tests/copy_tests.rs"]
mod copy_tests;

#[path = "selected_axis_dispatch_tests/computed_attribute_tests.rs"]
mod computed_attribute_tests;

#[test]
fn selected_following_sibling_node_dispatch_preserves_order_and_focus() {
    use crate::execution_control_experiment::WorkDomain;
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    use std::fmt::Write as _;
    let source = composition::input(
        "<r a='empty-axis'><before/>before<center/> <!--c--><?go pi?><e/>after<tail/></r>",
    );
    let dispatch = r#"<xsl:apply-templates select="following-sibling::node()"/>"#;
    let mut templates = String::new();
    for (pattern, label, value) in [
        ("text()", "T", "."),
        ("comment()", "C", "."),
        ("processing-instruction()", "P", "."),
        ("*", "E", "name(.)"),
    ] {
        write!(templates, r#"<xsl:template match="{pattern}">{label}<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>=<xsl:value-of select="{value}"/>;</xsl:template>"#).unwrap();
    }
    for version in ["1.0", "2.0", "3.0"] {
        for (strip, expected) in [
            (
                "",
                "T1/6= ;C2/6=c;P3/6=pi;E4/6=e;T5/6=after;E6/6=tail;|center",
            ),
            (
                "<xsl:strip-space elements='*'/>",
                "C1/5=c;P2/5=pi;E3/5=e;T4/5=after;E5/5=tail;|center",
            ),
        ] {
            let sheet = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">{dispatch}<xsl:for-each select="r/@a">{dispatch}</xsl:for-each><xsl:for-each select="r/tail">{dispatch}</xsl:for-each><xsl:for-each select="r/center">{dispatch}|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template>{templates}</xsl:stylesheet>"#
            );
            let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
            composition::controls(&program, &source, expected);
            let mut cancelled =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 3);
            assert!(
                execute(&program, &source, "sibling-cancel", &mut cancelled)
                    .unwrap_err()
                    .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &program,
                    &source,
                    "sibling-reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
}

#[test]
fn selected_following_sibling_node_dispatch_exclusions() {
    let select = "following-sibling::node()";
    for (expression, attributes, content) in [
        (select, "mode='visit'", ""),
        (select, "", "<xsl:with-param name='p' select='1'/>"),
        (select, "", "<xsl:sort select='.'/>"),
        ("following-sibling::node()[1]", "", ""),
        ("following-sibling::node()/..", "", ""),
    ] {
        let sheet = format!(
            "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'><xsl:template match='/'><xsl:apply-templates select='{expression}' {attributes}>{content}</xsl:apply-templates></xsl:template></xsl:stylesheet>"
        );
        let err = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
        assert_eq!(err.code, "FXAR0031", "{expression} {attributes} {content}");
        assert_eq!(err.category, FailureCategory::Unsupported);
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn paired_path_element_uses_first_node_of_each_path() {
    use self::composition::{controls, input};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="/"><out><xsl:element name="{r/n}" namespace="{r/n/@uri}"/></out></xsl:template>
    </xsl:stylesheet>"#;
    for profile in [true, false] {
        let program = compiler_program(style, profile);
        for (xml, expected) in [
            (
                "<r><n uri=''>a</n><n uri='urn:b'>b</n></r>",
                "<out><a></a></out>",
            ),
            (
                "<r><n>a</n><n uri='urn:b'>b</n></r>",
                r#"<out><a xmlns="urn:b"></a></out>"#,
            ),
            (
                "<r><n uri='urn:c'>c</n></r>",
                r#"<out><c xmlns="urn:c"></c></out>"#,
            ),
        ] {
            controls(&program, &input(xml), expected);
        }
        let error = execute(
            &program,
            &input("<r><n uri='urn:v'>bad name</n></r>"),
            "invalid",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(error.contains("XTDE0820"), "{error}");
    }
    for other in [
        style.replace("1.0", "2.0"),
        style.replace("r/n/@uri", "r/m/@uri"),
        style.replace("r/n/@uri", "r/n/@*"),
        style.replace("{r/n}", "pre{r/n}"),
        style.replace(r#"}"/>"#, r#"}">body</xsl:element>"#),
        style.replace(r#"}"/>"#, r#"}" use-attribute-sets="x"/>"#),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn literal_element_namespace_path_observes_empty_and_reserved_namespaces() {
    use self::composition::{controls, input};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="/"><xsl:element name="_item" namespace="{r/n/@uri}"/></xsl:template>
    </xsl:stylesheet>"#;
    for profile in [true, false] {
        let program = compiler_program(style, profile);
        let reserved = input("<r><n uri='http://www.w3.org/2000/xmlns/'/></r>");
        let error = execute(
            &program,
            &reserved,
            "reserved",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(error.contains("XTDE0835"), "{error}");
        for (xml, expected) in [
            ("<r><n/></r>", "<_item></_item>"),
            ("<r><n uri=''/></r>", "<_item></_item>"),
            (
                "<r><n uri='urn:x'/><n uri='urn:y'/></r>",
                r#"<_item xmlns="urn:x"></_item>"#,
            ),
        ] {
            controls(&program, &input(xml), expected);
        }
    }
    for (old, new) in [
        ("1.0", "2.0"),
        ("_item", "p:item"),
        ("r/n/@uri", "r/@uri"),
        ("r/n/@uri", "r/n/@*"),
        ("{r/n/@uri}", "pre{r/n/@uri}"),
        (r#"}"/>"#, r#"}">content</xsl:element>"#),
        (r#"}"/>"#, r#"}" use-attribute-sets="set"/>"#),
    ] {
        let other = style.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn child_name_path_uses_stylesheet_prefix_unless_overridden() {
    use self::composition::{controls, input};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:style">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="r"><xsl:element name="{n}"/></xsl:template>
    </xsl:stylesheet>"#;
    let source = input("<r xmlns:p='urn:source'><n>p:item</n><n>other</n></r>");
    for profile in [true, false] {
        let program = compiler_program(style, profile);
        for (xml, code) in [
            ("<r xmlns:q='urn:source'><n>q:item</n></r>", "XTDE0830"),
            ("<r/>", "XTDE0820"),
        ] {
            let error = execute(
                &program,
                &input(xml),
                "invalid",
                &mut InvocationControl::unbounded(),
            )
            .unwrap_err();
            assert!(error.contains(code), "{error}");
        }
        controls(
            &program,
            &source,
            r#"<p:item xmlns:p="urn:style"></p:item>"#,
        );
        let explicit = style.replace(r#"{n}""#, r#"{n}" namespace="urn:override""#);
        let overridden = compiler_program(&explicit, profile);
        controls(
            &overridden,
            &source,
            r#"<p:item xmlns:p="urn:override"></p:item>"#,
        );
        controls(
            &overridden,
            &input("<r><n>item</n></r>"),
            r#"<item xmlns="urn:override"></item>"#,
        );
    }
    for (old, new) in [
        ("1.0", "2.0"),
        ("{n}", "{p:n}"),
        ("{n}", "{a/n}"),
        ("{n}", "{n}x"),
        (r#"}"/>"#, r#"}" namespace="{u}"/>"#),
        (r#"}"/>"#, r#"}">text</xsl:element>"#),
        (r#"}"/>"#, r#"}" use-attribute-sets="set"/>"#),
    ] {
        let other = style.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn computed_text_positions_follow_coalesced_children_and_restart_per_parent() {
    use self::composition::{controls, input};
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="/"><out><xsl:apply-templates/></out></xsl:template>
        <xsl:template match="group"><xsl:for-each select="text()">
            <xsl:element name="part{position()}"><xsl:value-of select="."/></xsl:element>
        </xsl:for-each></xsl:template>
    </xsl:stylesheet>"#;
    let source = input(
        "<r><group>A<![CDATA[B]]>C<skip>ignored</skip>D<!--c-->E</group><group>F</group></r>",
    );
    for profile in [true, false] {
        controls(
            &compiler_program(style, profile),
            &source,
            "<out><part1>ABC</part1><part2>D</part2><part3>E</part3><part1>F</part1></out>",
        );
    }
    for (old, new) in [
        ("1.0", "2.0"),
        ("text()", "*"),
        ("part{position()}", "{position()}"),
        ("part{position()}", "part{position()}x"),
        ("part{position()}", "part{last()}"),
        ("<xsl:element ", "<xsl:element namespace='urn:x' "),
        ("<xsl:value-of", "text<xsl:value-of"),
        (r#"select=".""#, r#"select="name()""#),
        ("<xsl:element ", "<xsl:sort/><xsl:element "),
    ] {
        let other = style.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}
