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

fn sole_value(doc: &Document, parent: NodeId) -> Option<&str> {
    let [value] = *meaningful_children(doc, parent).as_slice() else {
        return None;
    };
    if !is_xslt_element(doc, value, "value-of")
        || doc.attributes(value).len() != 1
        || !doc.children(value).is_empty()
    {
        return None;
    }
    optional_attribute(doc, value, None, "select").filter(|s| s.len() <= 4096 && s.is_ascii())
}

// This proof is confined to a standalone graph. No other template or
// attribute expression can consume the temporary tree as an atomic value.
pub(super) fn conversion_tree(doc: &Document, root: NodeId, binding: NodeId) -> bool {
    if !is_xslt_element(doc, binding, "variable")
        || doc.attributes(binding).len() != 1
        || doc.attributes(root).len() != 1
        || optional_attribute(doc, root, None, "version") != Some("1.0")
    {
        return false;
    }
    let Some(path) = sole_value(doc, binding) else {
        return false;
    };
    let single = is_ascii_ncname(path);
    if !single && !super::named_child_pair(path) {
        return false;
    }
    let Some(name) =
        optional_attribute(doc, binding, None, "name").filter(|s| super::parameter_ncname(s))
    else {
        return false;
    };
    let mut templates = meaningful_children(doc, root)
        .into_iter()
        .filter(|&child| child != binding && !is_xslt_element(doc, child, "output"));
    let Some(template) = templates.next() else {
        return false;
    };
    if templates.next().is_some()
        || !is_xslt_element(doc, template, "template")
        || doc.attributes(template).len() != 1
        || !optional_attribute(doc, template, None, "match").is_some_and(super::parameter_ncname)
    {
        return false;
    }
    let [out] = *meaningful_children(doc, template).as_slice() else {
        return false;
    };
    doc.kind(out) == NodeKind::Element
        && doc.attributes(out).is_empty()
        && doc.name(out).is_some_and(|n| n.namespace.is_none())
        && sole_value(doc, out).is_some_and(|expr| {
            if single {
                conversion_read(expr, name)
            } else {
                super::value_expression_compiler::parse_xslt10_variable_conversion(expr, "string")
                    == Some(name)
            }
        })
}

pub(super) fn conversion_read(expr: &str, name: &str) -> bool {
    use super::value_expression_compiler::{
        parse_variable_boolean_call, parse_xslt10_variable_conversion as conversion,
    };
    conversion(expr, "string") == Some(name)
        || conversion(expr, "number") == Some(name)
        || parse_variable_boolean_call(expr) == Some(name)
}

// Text content constructs a temporary tree. Prove all uses are direct
// string reads without conferring the atomic global-string slot.
fn direct_text_global(doc: &Document, root: NodeId, binding: NodeId) -> bool {
    let parameter = is_xslt_element(doc, binding, "param");
    if doc.attributes(root).len() != 1
        || optional_attribute(doc, root, None, "version") != Some("1.0")
        || !(parameter || is_xslt_element(doc, binding, "variable"))
        || doc.attributes(binding).len() != 1
        || !matches!(doc.children(binding), [text] if doc.kind(*text) == NodeKind::Text
            && doc.value(*text).is_some_and(|s| !s.trim().is_empty()))
    {
        return false;
    }
    let Some(name) = optional_attribute(doc, binding, None, "name") else {
        return false;
    };
    let qualified = name.contains(':');
    let expanded = if qualified {
        let Some(key) = expanded_text_name(doc, binding, name) else {
            return false;
        };
        Some(key)
    } else if super::parameter_ncname(name) {
        None
    } else {
        return false;
    };
    let mut others = meaningful_children(doc, root)
        .into_iter()
        .filter(|&node| node != binding && !is_xslt_element(doc, node, "output"));
    let Some(template) = others.next() else {
        return false;
    };
    if others.next().is_some()
        || !is_xslt_element(doc, template, "template")
        || doc.attributes(template).len() != 1
        || optional_attribute(doc, template, None, "match") != Some("/")
    {
        return false;
    }
    if !parameter && !qualified && comment_read(doc, template, name) {
        return true;
    }
    let mut read = false;
    literal_sequence(
        doc,
        template,
        u8::from(parameter && !qualified),
        &mut |site, select| {
            let Some(reference) = select.strip_prefix('$') else {
                return false;
            };
            read = true;
            match &expanded {
                None => reference == name,
                Some(key) => expanded_text_name(doc, site, reference).as_ref() == Some(key),
            }
        },
    ) && read
}

fn comment_read(doc: &Document, template: NodeId, name: &str) -> bool {
    let [out] = *meaningful_children(doc, template).as_slice() else {
        return false;
    };
    if !doc.attributes(out).is_empty()
        || !doc
            .name(out)
            .is_some_and(|n| n.namespace.is_none() && super::parameter_ncname(&n.local))
    {
        return false;
    }
    let [comment] = *meaningful_children(doc, out).as_slice() else {
        return false;
    };
    is_xslt_element(doc, comment, "comment")
        && doc.attributes(comment).is_empty()
        && sole_value(doc, comment).and_then(|select| select.strip_prefix('$')) == Some(name)
}

// Include the dollar sign in the expression ceiling. Use the compiler's
// namespace lookup at each site, including overrides on value-of itself.
fn expanded_text_name(doc: &Document, site: NodeId, name: &str) -> Option<String> {
    if name.len() >= 4096 || !name.is_ascii() || !name.contains(':') {
        return None;
    }
    super::compiler::normalize_variable_qname(doc, site, name).ok()
}

// Check the complete standalone shape. Shared global initialization owns
// dependency order and retains the target's atomic type.
fn forward_integer_alias(doc: &Document, root: NodeId, binding: NodeId) -> bool {
    let Some(target) = optional_attribute(doc, binding, None, "select")
        .and_then(|s| s.strip_prefix('$'))
        .filter(|s| super::parameter_ncname(s))
    else {
        return false;
    };
    let Some(name) =
        optional_attribute(doc, binding, None, "name").filter(|s| super::parameter_ncname(s))
    else {
        return false;
    };
    // Mixed pairs have a separate admission proof. Here both declarations
    // must be variables or both must allow host parameter overrides.
    let kind = if is_xslt_element(doc, binding, "param") {
        "param"
    } else {
        "variable"
    };
    let declaration = |node| {
        is_xslt_element(doc, node, kind)
            && doc.attributes(node).len() == 2
            && doc.children(node).is_empty()
    };
    if target == name
        || !declaration(binding)
        || doc.attributes(root).len() != 1
        || optional_attribute(doc, root, None, "version") != Some("1.0")
    {
        return false;
    }
    let mut members = meaningful_children(doc, root)
        .into_iter()
        .filter(|&node| !is_xslt_element(doc, node, "output"));
    let (Some(first), Some(second), Some(template), None) = (
        members.next(),
        members.next(),
        members.next(),
        members.next(),
    ) else {
        return false;
    };
    let mut read = false;
    first == binding
        && declaration(second)
        && optional_attribute(doc, second, None, "name") == Some(target)
        && optional_attribute(doc, second, None, "select")
            .is_some_and(super::selected_positive_integer_literal)
        && is_xslt_element(doc, template, "template")
        && doc.attributes(template).len() == 1
        && optional_attribute(doc, template, None, "match") == Some("/")
        && literal_sequence(doc, template, 0, &mut |_, select| {
            read = true;
            select.strip_prefix('$') == Some(name)
        })
        && read
}

pub(super) fn eligible(doc: &Document, root: NodeId, binding: NodeId) -> bool {
    if forward_integer_alias(doc, root, binding)
        || direct_text_global(doc, root, binding)
        || conversion_tree(doc, root, binding)
    {
        return true;
    }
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
    if !literal_sequence(doc, binding, 8, &mut |_, select| {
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
        if !literal_sequence(doc, child, 8, &mut |_, select| {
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
    accept: &mut impl FnMut(NodeId, &str) -> bool,
) -> bool {
    doc.children(node)
        .iter()
        .copied()
        .all(|child| match doc.kind(child) {
            NodeKind::Text | NodeKind::Comment | NodeKind::ProcessingInstruction => true,
            NodeKind::Element if is_xslt_element(doc, child, "value-of") => {
                doc.attributes(child).len() == 1
                    && doc.children(child).is_empty()
                    && optional_attribute(doc, child, None, "select")
                        .is_some_and(|select| accept(child, select))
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
