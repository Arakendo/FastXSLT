//! Local tree admission pairs each constructor with its permitted reader.
use super::{
    CompileFailure, Document, NodeId, NodeKind, compiler, is_xslt_element, meaningful_children,
    optional_attribute, parameter_ncname,
};

pub(super) fn joined_text_read(doc: &Document, variable: NodeId, each: NodeId, name: &str) -> bool {
    if !parameter_ncname(name)
        || !is_xslt_element(doc, each, "for-each")
        || doc.attributes(each).len() != 1
        || !optional_attribute(doc, each, None, "select").is_some_and(parameter_ncname)
    {
        return false;
    }
    let [value] = *meaningful_children(doc, each).as_slice() else {
        return false;
    };
    if direct_value(doc, value) != Some(".") {
        return false;
    }
    let Some(parent) = matched_wrapper(doc, variable) else {
        return false;
    };
    let [first, text, read] = *meaningful_children(doc, parent).as_slice() else {
        return false;
    };
    first == variable
        && is_xslt_element(doc, text, "text")
        && doc.attributes(text).is_empty()
        && matches!(doc.children(text), [child] if doc.kind(*child) == NodeKind::Text)
        && direct_value(doc, read).and_then(|s| s.strip_prefix('$')) == Some(name)
}

fn matched_wrapper(doc: &Document, variable: NodeId) -> Option<NodeId> {
    let parent = doc.parent(variable)?;
    let rule = doc.parent(parent)?;
    if !is_xslt_element(doc, rule, "template")
        || doc.attributes(rule).len() != 1
        || !optional_attribute(doc, rule, None, "match").is_some_and(parameter_ncname)
        || meaningful_children(doc, rule) != [parent]
        || doc.name(parent).is_none_or(|n| n.namespace.is_some())
        || !doc.attributes(parent).is_empty()
    {
        return None;
    }
    Some(parent)
}

pub(super) fn literal_string_read(
    doc: &Document,
    variable: NodeId,
    literal: NodeId,
    name: &str,
) -> Result<bool, CompileFailure> {
    if !parameter_ncname(name)
        || doc.kind(literal) != NodeKind::Element
        || doc.name(literal).is_none_or(|n| n.namespace.is_some())
        || !doc.attributes(literal).is_empty()
    {
        return Ok(false);
    }
    let [value] = *meaningful_children(doc, literal).as_slice() else {
        return Ok(false);
    };
    let Some(parent) = matched_wrapper(doc, variable) else {
        return Ok(false);
    };
    let [first, read] = *meaningful_children(doc, parent).as_slice() else {
        return Ok(false);
    };
    Ok(first == variable
        && direct_value(doc, value).is_some_and(parameter_ncname)
        && direct_value(doc, read).and_then(|s| s.strip_prefix('$')) == Some(name)
        && !compiler::stylesheet_preprocessing::effective_xml_space_preserved(doc, variable)?)
}

fn direct_value(doc: &Document, node: NodeId) -> Option<&str> {
    if !is_xslt_element(doc, node, "value-of")
        || doc.attributes(node).len() != 1
        || !doc.children(node).is_empty()
    {
        return None;
    }
    optional_attribute(doc, node, None, "select")
}

pub(super) fn root_dispatch_copy_pair(
    document: &Document,
    variable: NodeId,
    name: &str,
) -> Result<bool, CompileFailure> {
    let Some(template) = document.parent(variable) else {
        return Ok(false);
    };
    if !is_xslt_element(document, template, "template")
        || document.attributes(template).len() != 1
        || optional_attribute(document, template, None, "match") != Some("/")
        || !parameter_ncname(name)
        || compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, variable)?
    {
        return Ok(false);
    }
    let children = meaningful_children(document, template);
    let [first, parent] = children.as_slice() else {
        return Ok(false);
    };
    if *first != variable
        || document.kind(*parent) != NodeKind::Element
        || document.name(*parent).is_none_or(|n| n.namespace.is_some())
        || !document.attributes(*parent).is_empty()
    {
        return Ok(false);
    }
    let readers = meaningful_children(document, *parent);
    let [copy] = readers.as_slice() else {
        return Ok(false);
    };
    Ok(is_xslt_element(document, *copy, "copy-of")
        && document.attributes(*copy).len() == 1
        && document.children(*copy).is_empty()
        && optional_attribute(document, *copy, None, "select").and_then(|v| v.strip_prefix('$'))
            == Some(name))
}
