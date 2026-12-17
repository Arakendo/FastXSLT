//! Admission only. Preprocessing owns whitespace and the shared constructor
//! compiler owns source selection and temporary-tree lowering.
use super::{
    Document, NodeId, NodeKind, is_ascii_ncname, is_xslt_element, meaningful_children,
    optional_attribute,
};

pub(super) fn explicit_space(doc: &Document, node: NodeId) -> bool {
    matches!(
        optional_attribute(
            doc,
            node,
            Some("http://www.w3.org/XML/1998/namespace"),
            "space"
        ),
        Some("default" | "preserve")
    )
}

pub(super) fn eligible(doc: &Document, root: NodeId, binding: NodeId) -> bool {
    if !is_xslt_element(doc, binding, "variable")
        || doc.attributes(binding).len() != 2
        || !explicit_space(doc, binding)
        || optional_attribute(doc, root, None, "version") != Some("1.0")
    {
        return false;
    }
    let Some(name) = optional_attribute(doc, binding, None, "name")
        .filter(|s| s.len() <= 4096 && is_ascii_ncname(s))
    else {
        return false;
    };
    let mut source_read = false;
    if !literal_sequence(doc, binding, 8, &mut |select| {
        if source_read {
            return false;
        }
        source_read = true;
        select.len() <= 4096
            && select.split('/').count() <= 8
            && select.split('/').all(is_ascii_ncname)
    }) || !source_read
    {
        return false;
    }
    // Do not expose a tree to consumers that assume an atomic global.
    let mut template_seen = false;
    let mut read = false;
    for child in meaningful_children(doc, root) {
        if child == binding
            || ["output", "strip-space", "preserve-space"]
                .iter()
                .any(|tag| is_xslt_element(doc, child, tag))
        {
            continue;
        }
        if template_seen
            || !is_xslt_element(doc, child, "template")
            || doc.attributes(child).len() != 1
            || optional_attribute(doc, child, None, "match") != Some("/")
        {
            return false;
        }
        template_seen = true;
        if !literal_sequence(doc, child, 8, &mut |select| {
            if !select.contains('$') {
                return true;
            }
            read = true;
            select.strip_prefix('$') == Some(name)
        }) {
            return false;
        }
    }
    read
}

fn literal_sequence(
    doc: &Document,
    node: NodeId,
    remaining: u8,
    accept: &mut impl FnMut(&str) -> bool,
) -> bool {
    doc.children(node)
        .iter()
        .copied()
        .all(|child| match doc.kind(child) {
            NodeKind::Text | NodeKind::Comment | NodeKind::ProcessingInstruction => true,
            NodeKind::Element if is_xslt_element(doc, child, "value-of") => {
                doc.attributes(child).len() == 1
                    && doc.children(child).is_empty()
                    && optional_attribute(doc, child, None, "select").is_some_and(&mut *accept)
            }
            NodeKind::Element => {
                remaining > 0
                    && doc.attributes(child).is_empty()
                    && doc
                        .name(child)
                        .is_some_and(|n| n.namespace.is_none() && is_ascii_ncname(&n.local))
                    && literal_sequence(doc, child, remaining - 1, accept)
            }
            _ => false,
        })
}
