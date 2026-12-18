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

/// A name-only parent has no attribute sets or namespace override.
pub(super) fn computed_static(
    document: &Document,
    parent: NodeId,
    parent_name: &str,
) -> Result<bool, CompileFailure> {
    if document.attributes(parent).len() != 1 || !parent_name.is_ascii() || parent_name.len() > 4096
    {
        return Ok(false);
    }
    let kind = if parent_name.contains(':') {
        Parent::Prefixed
    } else {
        Parent::Unprefixed
    };
    static_attribute(document, parent, kind)
}

pub(super) fn literal_namespaced(
    document: &Document,
    parent: NodeId,
) -> Result<bool, CompileFailure> {
    if !document.attributes(parent).is_empty() || document.prefix(parent).is_some() {
        return Ok(false);
    }
    static_attribute(document, parent, Parent::Literal)
}

#[derive(Clone, Copy)]
enum Parent {
    Literal,
    Unprefixed,
    Prefixed,
}

fn static_attribute(
    document: &Document,
    parent: NodeId,
    kind: Parent,
) -> Result<bool, CompileFailure> {
    let children = meaningful_children(document, parent);
    // Inspect original instructions so duplicate or late recovery cannot
    // turn a different constructor into an eligible one.
    if matches!(kind, Parent::Unprefixed)
        && super::selected_numbering::number_position_pair(document, parent, &children)
    {
        return Ok(
            !compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, parent)?,
        );
    }
    let child = match children.as_slice() {
        [child] => child,
        [attribute, value]
            if matches!(kind, Parent::Unprefixed)
                && is_xslt_element(document, *value, "value-of")
                && document.attributes(*value).len() == 1
                && optional_attribute(document, *value, None, "select") == Some(".")
                && document.children(*value).is_empty() =>
        {
            return Ok(
                super::selected_numbering::numbered_attribute(document, parent, *attribute)
                    && !compiler::stylesheet_preprocessing::effective_xml_space_preserved(
                        document, parent,
                    )?,
            );
        }
        [first, second]
            if !matches!(kind, Parent::Unprefixed)
                && plain_then_namespaced(document, *first, *second) =>
        {
            second
        }
        _ => return Ok(false),
    };
    if !is_xslt_element(document, *child, "attribute") {
        return Ok(false);
    }
    let name = optional_attribute(document, *child, None, "name").unwrap_or_default();
    let explicit = optional_attribute(document, *child, None, "namespace");
    if matches!(kind, Parent::Literal) && matches!(name, "xml:lang" | "xml:space") {
        // The shared static QName resolver supplies the implicit xml binding.
        return Ok(document.attributes(*child).len() == 1
            && !compiler::stylesheet_preprocessing::effective_xml_space_preserved(
                document, parent,
            )?
            && matches!(document.children(*child), [text]
            if document.kind(*text) == NodeKind::Text
            && document.value(*text).is_some_and(|value| match name {
                "xml:space" => matches!(value, "default" | "preserve"),
                _ => !value.trim().is_empty(),
            })));
    }
    if name.len() > 4096
        || !name.is_ascii()
        || (matches!(kind, Parent::Prefixed) && name.contains(':'))
        || (!matches!(kind, Parent::Unprefixed)
            && (explicit.is_none() || meaningful_children(document, *child).is_empty()))
        || document.attributes(*child).len() != 1 + usize::from(explicit.is_some())
    {
        return Ok(false);
    }
    // An explicit empty override must never trigger lexical lookup.
    let uri = match name.split_once(':') {
        None if is_ascii_ncname(name) && name != "xmlns" => explicit,
        Some((prefix, local))
            if !matches!(prefix, "xml" | "xmlns")
                && is_ascii_ncname(prefix)
                && is_ascii_ncname(local)
                && local != "xmlns" =>
        {
            explicit.or_else(|| super::super::super::namespace_for_prefix(document, *child, prefix))
        }
        _ => None,
    };
    let Some(uri) = uri else { return Ok(false) };
    Ok(!uri.is_empty()
        && uri.len() <= 4096
        && !uri.contains(['{', '}'])
        && !uri.contains(char::is_whitespace)
        && !matches!(
            uri,
            "http://www.w3.org/XML/1998/namespace" | "http://www.w3.org/2000/xmlns/"
        )
        && !compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, parent)?
        && document
            .children(*child)
            .iter()
            .all(|node| document.kind(*node) == NodeKind::Text))
}

fn plain_then_namespaced(document: &Document, first: NodeId, second: NodeId) -> bool {
    let plain_name = |node| {
        optional_attribute(document, node, None, "name").filter(|name| {
            name.len() <= 4096 && name.is_ascii() && is_ascii_ncname(name) && *name != "xmlns"
        })
    };
    is_xslt_element(document, first, "attribute")
        && document.attributes(first).len() == 1
        && plain_name(first)
            .zip(plain_name(second))
            .is_some_and(|(a, b)| a != b)
        && document
            .children(first)
            .iter()
            .all(|node| document.kind(*node) == NodeKind::Text)
        && !meaningful_children(document, first).is_empty()
        && optional_attribute(document, second, None, "namespace").is_some()
}
