//! Limit alias admission to the literal constructors visited by shared rewriting.
use super::super::super::namespace_for_prefix;
use super::{
    CompileFailure, Document, NodeId, NodeKind, XSLT_NAMESPACE, is_ascii_ncname, is_xslt_element,
    meaningful_children, optional_attribute, refusal,
};

pub(super) fn validate(
    document: &Document,
    root: NodeId,
    alias: NodeId,
) -> Result<(), CompileFailure> {
    let reject = || refusal(document, alias);
    let prefix = |property| {
        optional_attribute(document, alias, None, property)
            .filter(|s| s.len() <= 4096 && is_ascii_ncname(s) && !matches!(*s, "xml" | "xmlns"))
            .ok_or_else(reject)
    };
    let source = prefix("stylesheet-prefix")?;
    let target = prefix("result-prefix")?;
    let uri = namespace_for_prefix(document, root, source).ok_or_else(reject)?;
    if uri.is_empty()
        || uri == XSLT_NAMESPACE
        || namespace_for_prefix(document, root, target) != Some(XSLT_NAMESPACE)
        || document
            .namespace_declarations(root)
            .iter()
            .filter(|binding| binding.namespace == uri)
            .count()
            != 1
        || !document.namespace_declarations(alias).is_empty()
        || document.attributes(alias).len() != 2
        || !meaningful_children(document, alias).is_empty()
    {
        return Err(reject());
    }

    let mut found = false;
    for child in meaningful_children(document, root) {
        if child == alias || is_xslt_element(document, child, "output") {
            continue;
        }
        if found
            || !is_xslt_element(document, child, "template")
            || document.attributes(child).len() != 1
            || optional_attribute(document, child, None, "match") != Some("/")
            || !document.namespace_declarations(child).is_empty()
            || !meaningful_children(document, child)
                .into_iter()
                .all(|node| flat_literal(document, node))
        {
            return Err(reject());
        }
        found = true;
    }
    found.then_some(()).ok_or_else(reject)
}

fn flat_literal(document: &Document, node: NodeId) -> bool {
    document.kind(node) == NodeKind::Text
        || (document.kind(node) == NodeKind::Element
            && document
                .name(node)
                .is_some_and(|n| n.namespace.as_deref() != Some(XSLT_NAMESPACE))
            && document.namespace_declarations(node).is_empty()
            && document.attributes(node).iter().all(|attr| {
                super::local_namespace_exclusion(document, node, *attr)
                    || (document
                        .name(*attr)
                        .is_some_and(|name| name.namespace.is_none())
                        && document
                            .value(*attr)
                            .is_some_and(|value| !value.contains(['{', '}'])))
            })
            && meaningful_children(document, node)
                .iter()
                .all(|n| document.kind(*n) == NodeKind::Text))
}
