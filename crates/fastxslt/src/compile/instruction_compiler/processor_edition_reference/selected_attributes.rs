//! Check original children independently of shared duplicate and late-attribute recovery.
use super::{
    CompileFailure, Document, NodeId, NodeKind, compiler, is_ascii_ncname, is_xslt_element,
    meaningful_children, optional_attribute, refusal,
};

pub(super) fn validate(
    document: &Document,
    parent: NodeId,
    eligible_parent: bool,
) -> Result<(), CompileFailure> {
    if !document
        .children(parent)
        .iter()
        .any(|node| is_xslt_element(document, *node, "attribute"))
    {
        return Ok(());
    }
    if !eligible_parent
        || compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, parent)?
    {
        return Err(refusal(document, parent));
    }

    let literal = !is_xslt_element(document, parent, "element");
    let mut names = Vec::new();
    for (position, child) in meaningful_children(document, parent)
        .into_iter()
        .enumerate()
    {
        if !is_xslt_element(document, child, "attribute") {
            continue;
        }
        let name = optional_attribute(document, child, None, "name").unwrap_or_default();
        if position != names.len()
            || names.len() >= 8
            || !is_ascii_ncname(name)
            || name == "xmlns"
            || names.contains(&name)
            || (literal && optional_attribute(document, parent, None, name).is_some())
            || optional_attribute(document, child, None, "namespace")
                .is_some_and(|uri| !uri.is_empty())
            || document.attributes(child).iter().any(|attr| {
                let n = document.name(*attr).expect("attribute name");
                n.namespace.is_some() || !matches!(n.local.as_str(), "name" | "namespace")
            })
            || meaningful_children(document, child)
                .iter()
                .any(|node| document.kind(*node) != NodeKind::Text)
        {
            return Err(refusal(document, parent));
        }
        names.push(name);
    }
    Ok(())
}
