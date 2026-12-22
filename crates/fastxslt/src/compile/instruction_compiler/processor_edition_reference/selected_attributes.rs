//! Check original children independently of shared duplicate and late-attribute recovery.
use super::{
    CompileFailure, Document, NodeId, NodeKind, compiler, is_ascii_ncname, is_xslt_element,
    meaningful_children, optional_attribute, refusal,
};

pub(super) fn local_text_path_pair(doc: &Document, literal: NodeId, local: &str) -> bool {
    let Some(template) = doc.parent(literal) else {
        return false;
    };
    let [binding, out] = *meaningful_children(doc, template).as_slice() else {
        return false;
    };
    out == literal && text_path_pair(doc, template, literal, binding, local)
}

// Check the entire standalone graph before granting its sole literal the
// same attribute validation as the local form. Declaration order is free.
pub(super) fn global_text_path_pair(doc: &Document, root: NodeId) -> bool {
    if doc.attributes(root).len() != 1
        || optional_attribute(doc, root, None, "version") != Some("1.0")
    {
        return false;
    }
    let mut members = meaningful_children(doc, root)
        .into_iter()
        .filter(|&child| !is_xslt_element(doc, child, "output"));
    let (Some(first), Some(second), None) = (members.next(), members.next(), members.next()) else {
        return false;
    };
    let (binding, template) = if is_xslt_element(doc, first, "variable") {
        (first, second)
    } else {
        (second, first)
    };
    let Some(name) = optional_attribute(doc, binding, None, "name") else {
        return false;
    };
    let [literal] = *meaningful_children(doc, template).as_slice() else {
        return false;
    };
    text_path_pair(doc, template, literal, binding, name)
}

// Both expressions are lowered by the shared literal attribute compiler.
// Prove the prefix is a text tree, never a parameter or node sequence.
fn text_path_pair(
    doc: &Document,
    template: NodeId,
    literal: NodeId,
    binding: NodeId,
    local: &str,
) -> bool {
    if !doc.children(literal).is_empty()
        || doc.attributes(literal).len() != 2
        || doc
            .name(literal)
            .is_none_or(|name| name.namespace.is_some())
        || !super::parameter_ncname(local)
    {
        return false;
    }
    if !is_xslt_element(doc, template, "template")
        || doc.attributes(template).len() != 1
        || !optional_attribute(doc, template, None, "match").is_some_and(super::parameter_ncname)
    {
        return false;
    }
    if !is_xslt_element(doc, binding, "variable")
        || doc.attributes(binding).len() != 1
        || optional_attribute(doc, binding, None, "name") != Some(local)
        || !matches!(doc.children(binding), [text] if doc.kind(*text) == NodeKind::Text
            && doc.value(*text).is_some_and(|s| !s.trim().is_empty()))
    {
        return false;
    }
    let mut prefix = false;
    let mut attribute = false;
    for &id in doc.attributes(literal) {
        if doc.name(id).is_none_or(|name| name.namespace.is_some()) {
            return false;
        }
        let Some(expr) = doc
            .value(id)
            .filter(|s| s.is_ascii() && s.len() <= 4096)
            .and_then(|s| s.strip_prefix('{')?.strip_suffix('}'))
        else {
            return false;
        };
        if let Some((name, child)) = expr.strip_prefix('$').and_then(|s| s.split_once("}/{")) {
            prefix = name == local && is_ascii_ncname(child);
        } else if let Some((child, name)) = expr.split_once("/@") {
            attribute = is_ascii_ncname(child) && is_ascii_ncname(name);
        }
    }
    prefix && attribute
}

// Keep list admission local to ordinary literals. Namespace alias validation
// still has its own, narrower single-prefix proof.
pub(super) fn literal_exclusions(doc: &Document, literal: NodeId) -> bool {
    if doc.attributes(literal).len() != 2 {
        return false;
    }
    if let Some(prefix) = optional_attribute(
        doc,
        literal,
        Some(super::XSLT_NAMESPACE),
        "extension-element-prefixes",
    ) {
        return doc.parent(literal).is_some_and(|rule| {
            is_xslt_element(doc, rule, "template")
                && doc.attributes(rule).len() == 1
                && optional_attribute(doc, rule, None, "match").is_some_and(super::parameter_ncname)
                && meaningful_children(doc, rule) == [literal]
                && empty_extension_literal(doc, literal, literal, prefix)
        });
    }
    let Some(list) = optional_attribute(
        doc,
        literal,
        Some(super::XSLT_NAMESPACE),
        "exclude-result-prefixes",
    )
    .filter(|s| s.len() <= 4096) else {
        return false;
    };
    let Some(name) = doc.name(literal) else {
        return false;
    };
    if let Some(uri) = name.namespace.as_deref() {
        return default_exclusion(doc, literal, literal, uri, list);
    }
    let mut tokens = list.split_ascii_whitespace();
    let valid = |prefix| ordinary_prefix(doc, literal, prefix);
    let empty = doc.children(literal).is_empty();
    let bound = match (tokens.next(), tokens.next(), tokens.next()) {
        (Some(a), Some(b), None) => a != b && valid(a) && valid(b),
        (Some(a), None, None) => !empty && valid(a),
        _ => false,
    };
    bound
        && (empty || qualified_literal_children(doc, literal))
        && doc.attributes(literal).iter().any(|&attr| {
            doc.name(attr)
                .is_some_and(|n| n.namespace.is_none() && n.local != "exclude-result-prefixes")
                && doc
                    .value(attr)
                    .is_some_and(|s| (empty || s.len() <= 4096) && !s.contains(['{', '}']))
        })
}

pub(super) fn constructor_exclusions(
    doc: &Document,
    literal: NodeId,
) -> Result<bool, CompileFailure> {
    if doc.attributes(literal).len() != 1 || doc.name(literal).is_none_or(|n| n.namespace.is_some())
    {
        return Ok(false);
    }
    let Some(list) = optional_attribute(
        doc,
        literal,
        Some(super::XSLT_NAMESPACE),
        "exclude-result-prefixes",
    )
    .filter(|list| list.len() <= 4096) else {
        return Ok(false);
    };
    if doc
        .parent(literal)
        .and_then(|rule| super::sole_literal_element(doc, rule))
        != Some(literal)
        || compiler::stylesheet_preprocessing::effective_xml_space_preserved(doc, literal)?
    {
        return Ok(false);
    }
    let [child] = *meaningful_children(doc, literal).as_slice() else {
        return Ok(false);
    };
    if ordinary_prefix(doc, literal, list) {
        return child_attribute_exclusion(doc, literal, child, list);
    }
    let mut tokens = list.split_ascii_whitespace();
    let (Some(a), Some(b), None) = (tokens.next(), tokens.next(), tokens.next()) else {
        return Ok(false);
    };
    let [inner] = *meaningful_children(doc, child).as_slice() else {
        return Ok(false);
    };
    let prefixes = (computed_prefix(doc, child), computed_prefix(doc, inner));
    Ok(a != b
        && ordinary_prefix(doc, literal, a)
        && ordinary_prefix(doc, literal, b)
        && doc.children(inner).is_empty()
        && (prefixes == (Some(a), Some(b)) || prefixes == (Some(b), Some(a))))
}

fn child_attribute_exclusion(
    doc: &Document,
    literal: NodeId,
    child: NodeId,
    prefix: &str,
) -> Result<bool, CompileFailure> {
    if doc.kind(child) != NodeKind::Element
        || !bare_literal(doc, child)?
        || !doc.namespace_declarations(child).is_empty()
    {
        return Ok(false);
    }
    let [attr] = *meaningful_children(doc, child).as_slice() else {
        return Ok(false);
    };
    let excluded = super::super::super::namespace_for_prefix(doc, literal, prefix);
    Ok(doc.namespace_declarations(attr).is_empty()
        && text_attribute_name(doc, attr).is_some()
        && optional_attribute(doc, attr, None, "namespace")
            .is_some_and(|uri| Some(uri) != excluded)
        && literal_namespaced(doc, child)?)
}

fn computed_prefix(doc: &Document, element: NodeId) -> Option<&str> {
    if !is_xslt_element(doc, element, "element")
        || doc.attributes(element).len() != 1
        || !doc.namespace_declarations(element).is_empty()
    {
        return None;
    }
    let name = optional_attribute(doc, element, None, "name")?;
    let (prefix, local) = name.split_once(':')?;
    (name.len() <= 4096 && is_ascii_ncname(local)).then_some(prefix)
}

// Empty content confines the declaration to namespace exclusion. No
// extension instruction or fallback is admitted by this proof.
fn empty_extension_literal(
    doc: &Document,
    declaration: NodeId,
    literal: NodeId,
    prefix: &str,
) -> bool {
    doc.kind(literal) == NodeKind::Element
        && doc.name(literal).is_some_and(|n| n.namespace.is_none())
        && doc.children(literal).is_empty()
        && prefix.len() <= 4096
        && ordinary_prefix(doc, declaration, prefix)
        && super::super::super::namespace_for_prefix(doc, declaration, prefix)
            .is_some_and(|uri| uri != super::XSLT_NAMESPACE)
        && doc.attributes(literal).iter().any(|&attr| {
            doc.name(attr)
                .is_some_and(|n| n.namespace.is_none() && n.local != "extension-element-prefixes")
                && doc
                    .value(attr)
                    .is_some_and(|s| s.len() <= 4096 && !s.contains(['{', '}']))
        })
}

fn ordinary_prefix(doc: &Document, element: NodeId, prefix: &str) -> bool {
    !matches!(prefix, "xml" | "xmlns") && super::bound_prefix(doc, element, prefix)
}

fn sole_matched_literal(doc: &Document, root: NodeId) -> Option<NodeId> {
    if doc.attributes(root).len() != 2
        || optional_attribute(doc, root, None, "version") != Some("1.0")
    {
        return None;
    }
    let [rule] = *meaningful_children(doc, root).as_slice() else {
        return None;
    };
    if !is_xslt_element(doc, rule, "template")
        || doc.attributes(rule).len() != 1
        || !doc.namespace_declarations(rule).is_empty()
        || !optional_attribute(doc, rule, None, "match").is_some_and(super::parameter_ncname)
    {
        return None;
    }
    let [literal] = *meaningful_children(doc, rule).as_slice() else {
        return None;
    };
    (doc.kind(literal) == NodeKind::Element
        && doc.namespace_declarations(literal).is_empty()
        && doc.attributes(literal).len() == 1)
        .then_some(literal)
}

pub(super) fn root_extension_exclusion(doc: &Document, root: NodeId, prefix: &str) -> bool {
    sole_matched_literal(doc, root)
        .is_some_and(|literal| empty_extension_literal(doc, root, literal, prefix))
}

pub(super) fn root_default_exclusion(doc: &Document, root: NodeId, list: &str) -> bool {
    list.len() <= 4096
        && sole_matched_literal(doc, root).is_some_and(|literal| {
            doc.name(literal)
                .and_then(|name| name.namespace.as_deref())
                .is_some_and(|uri| {
                    uri != super::XSLT_NAMESPACE && default_exclusion(doc, root, literal, uri, list)
                })
        })
}

fn default_exclusion(
    doc: &Document,
    declaration: NodeId,
    literal: NodeId,
    uri: &str,
    list: &str,
) -> bool {
    if list == "#default" {
        return unused_default_exclusion(doc, declaration, literal, uri);
    }
    // The literal itself needs the excluded default URI. The shared
    // namespace compiler retains that binding, but not its unused aliases.
    let mut tokens = list.split_ascii_whitespace();
    let (Some(a), Some(b), Some("#default"), None) =
        (tokens.next(), tokens.next(), tokens.next(), tokens.next())
    else {
        return false;
    };
    a != b
        && ordinary_prefix(doc, declaration, a)
        && ordinary_prefix(doc, declaration, b)
        && doc.prefix(literal).is_none()
        && doc.children(literal).is_empty()
        && super::super::super::namespace_for_prefix(doc, declaration, "") == Some(uri)
        && doc.attributes(literal).iter().any(|&attr| {
            doc.name(attr)
                .is_some_and(|n| n.namespace.is_none() && n.local != "exclude-result-prefixes")
                && doc
                    .value(attr)
                    .is_some_and(|s| s.len() <= 4096 && !s.contains(['{', '}']))
        })
}

fn unused_default_exclusion(
    doc: &Document,
    declaration: NodeId,
    literal: NodeId,
    uri: &str,
) -> bool {
    doc.children(literal).is_empty()
        && doc.prefix(literal).is_some()
        && uri != "http://www.w3.org/XML/1998/namespace"
        && super::super::super::namespace_for_prefix(doc, declaration, "")
            .is_some_and(|default| !default.is_empty() && default != uri)
        && doc.attributes(literal).iter().any(|&attr| {
            doc.name(attr).is_some_and(|name| {
                name.namespace.as_deref() == Some(uri)
                    && doc.value(attr).is_some_and(|value| {
                        super::static_qualified_literal(uri, &name.local, value)
                    })
            })
        })
}

fn qualified_literal_children(doc: &Document, parent: NodeId) -> bool {
    let children = meaningful_children(doc, parent);
    (1..=4).contains(&children.len())
        && children.into_iter().all(|child| {
            let Some(uri) = qualified_literal_uri(doc, child) else {
                return false;
            };
            match meaningful_children(doc, child).as_slice() {
                [] => true,
                [leaf] => {
                    qualified_literal_uri(doc, *leaf) == Some(uri) && doc.children(*leaf).is_empty()
                }
                _ => false,
            }
        })
}

fn qualified_literal_uri(doc: &Document, node: NodeId) -> Option<&str> {
    if doc.kind(node) != NodeKind::Element || !doc.attributes(node).is_empty() {
        return None;
    }
    doc.name(node)?.namespace.as_deref().filter(|uri| {
        !matches!(
            *uri,
            "" | super::XSLT_NAMESPACE | "http://www.w3.org/XML/1998/namespace"
        )
    })
}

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
    if matches!(kind, Parent::Unprefixed)
        && (late_after_markup(document, parent)? || loop_attribute(document, parent)?)
    {
        return Ok(true);
    }
    static_attribute(document, parent, kind)
}

// Leave evaluation and charging to the existing XSLT 1.0 path string plan.
fn loop_attribute(document: &Document, parent: NodeId) -> Result<bool, CompileFailure> {
    let children = meaningful_children(document, parent);
    let [attribute] = children.as_slice() else {
        return Ok(false);
    };
    if !is_xslt_element(document, *attribute, "attribute")
        || document.attributes(*attribute).len() != 1
        || static_instruction_name(document, *attribute).is_none_or(|name| name == "xmlns")
        || compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, parent)?
    {
        return Ok(false);
    }
    let content = meaningful_children(document, *attribute);
    let [iteration] = content.as_slice() else {
        return Ok(false);
    };
    if !is_xslt_element(document, *iteration, "for-each")
        || document.attributes(*iteration).len() != 1
        || !optional_attribute(document, *iteration, None, "select")
            .is_some_and(super::parameter_ncname)
    {
        return Ok(false);
    }
    let body = meaningful_children(document, *iteration);
    Ok(
        matches!(body.as_slice(), [value] if is_xslt_element(document, *value, "value-of")
        && document.attributes(*value).len() == 1
        && document.children(*value).is_empty()
        && optional_attribute(document, *value, None, "select") == Some(".")),
    )
}

fn static_instruction_name(document: &Document, element: NodeId) -> Option<&str> {
    optional_attribute(document, element, None, "name").filter(|name| super::parameter_ncname(name))
}

fn plain_text_attribute(document: &Document, attribute: NodeId) -> Option<&str> {
    (document.attributes(attribute).len() == 1)
        .then(|| text_attribute_name(document, attribute))
        .flatten()
}

fn text_attribute_name(document: &Document, attribute: NodeId) -> Option<&str> {
    if !is_xslt_element(document, attribute, "attribute")
        || !matches!(document.children(attribute),[text] if document.kind(*text)==NodeKind::Text)
    {
        return None;
    }
    static_instruction_name(document, attribute).filter(|name| *name != "xmlns")
}

fn bare_literal(document: &Document, parent: NodeId) -> Result<bool, CompileFailure> {
    Ok(document.attributes(parent).is_empty()
        && document
            .name(parent)
            .is_some_and(|name| name.namespace.is_none())
        && !compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, parent)?)
}

pub(super) fn single_value_attribute(
    doc: &Document,
    parent: NodeId,
) -> Result<bool, CompileFailure> {
    let Some(rule) = doc.parent(parent) else {
        return Ok(false);
    };
    if !is_xslt_element(doc, rule, "template")
        || doc.attributes(rule).len() != 1
        || meaningful_children(doc, rule) != [parent]
        || !bare_literal(doc, parent)?
    {
        return Ok(false);
    }
    // Inspect the original sequence before any late/duplicate attribute recovery.
    let children = meaningful_children(doc, parent);
    let Some((&attr, tail)) = children.split_first() else {
        return Ok(false);
    };
    if !is_xslt_element(doc, attr, "attribute")
        || doc.attributes(attr).len() != 1
        || static_instruction_name(doc, attr).is_none_or(|name| name == "xmlns")
    {
        return Ok(false);
    }
    let [value] = *meaningful_children(doc, attr).as_slice() else {
        return Ok(false);
    };
    match (optional_attribute(doc, rule, None, "match"), tail) {
        (Some("/"), []) => {
            // Shared text compilation validates the option. Only the string,
            // never the escaping marker, is retained in the attribute.
            return Ok(is_xslt_element(doc, value, "text")
                && doc.attributes(value).len() == 1
                && matches!(
                    optional_attribute(doc, value, None, "disable-output-escaping"),
                    Some("yes" | "no")
                )
                && matches!(doc.children(value),[text] if doc.kind(*text)==NodeKind::Text));
        }
        (Some(pattern), [leaf])
            if super::parameter_ncname(pattern)
                && doc.kind(*leaf) == NodeKind::Element
                && doc.children(*leaf).is_empty()
                && bare_literal(doc, *leaf)? => {}
        _ => return Ok(false),
    }
    Ok(is_xslt_element(doc, value, "value-of")
        && doc.attributes(value).len() == 1
        && doc.children(value).is_empty()
        && optional_attribute(doc, value, None, "select").is_some_and(|path| {
            path.len() <= 4096 && path.strip_prefix('@').is_some_and(super::parameter_ncname)
        }))
}

fn empty_named_element(document: &Document, child: NodeId) -> bool {
    is_xslt_element(document, child, "element")
        && document.attributes(child).len() == 1
        && static_instruction_name(document, child).is_some()
        && document.children(child).is_empty()
}

// Shared lowering retains the last leading value. Both overridden values
// and the late instruction must independently satisfy the same guard.
pub(super) fn replaced_before_element(
    document: &Document,
    parent: NodeId,
) -> Result<bool, CompileFailure> {
    if !bare_literal(document, parent)? {
        return Ok(false);
    }
    let children = meaningful_children(document, parent);
    let [leading @ .., child, late] = children.as_slice() else {
        return Ok(false);
    };
    let Some(name) = plain_text_attribute(document, *late) else {
        return Ok(false);
    };
    Ok((2..=4).contains(&leading.len())
        && empty_named_element(document, *child)
        && leading
            .iter()
            .all(|&node| plain_text_attribute(document, node) == Some(name)))
}

// Only the child survives shared recovery. Validate even the discarded
// namespace and value syntax on the original instructions.
pub(super) fn late_after_element(
    document: &Document,
    parent: NodeId,
) -> Result<bool, CompileFailure> {
    if !bare_literal(document, parent)? {
        return Ok(false);
    }
    let children = meaningful_children(document, parent);
    let [child, late @ ..] = children.as_slice() else {
        return Ok(false);
    };
    if !matches!(late.len(), 1 | 2)
        || !is_xslt_element(document, *child, "element")
        || document.attributes(*child).len() != 1
        || static_instruction_name(document, *child).is_none()
    {
        return Ok(false);
    }
    let content = meaningful_children(document, *child);
    if !matches!(content.as_slice(), [item] if document.kind(*item) == NodeKind::Text
        || plain_text_attribute(document, *item).is_some())
    {
        return Ok(false);
    }
    Ok(late.iter().all(|&attribute| {
        let Some(name) = text_attribute_name(document, attribute) else {
            return false;
        };
        document.attributes(attribute).len() == 1
            || (late.len() == 1
                && document.attributes(attribute).len() == 2
                && static_namespace_allowed(
                    document,
                    attribute,
                    name,
                    optional_attribute(document, attribute, None, "namespace"),
                ))
    }))
}

// Check the original nodes: shared legacy lowering discards late attributes
// before compiling their content, so it cannot establish eligibility for us.
fn late_after_markup(document: &Document, parent: NodeId) -> Result<bool, CompileFailure> {
    let children = meaningful_children(document, parent);
    let [first, markup, late, last] = children.as_slice() else {
        return Ok(false);
    };
    let Some((a, b)) =
        plain_text_attribute(document, *first).zip(plain_text_attribute(document, *late))
    else {
        return Ok(false);
    };
    let comment =
        is_xslt_element(document, *markup, "comment") && document.attributes(*markup).is_empty();
    let pi = is_xslt_element(document, *markup, "processing-instruction")
        && document.attributes(*markup).len() == 1
        && static_instruction_name(document, *markup)
            .is_some_and(|target| !target.eq_ignore_ascii_case("xml"));
    Ok(a != b
        && (comment || pi)
        && matches!(document.children(*markup),[text] if document.kind(*text)==NodeKind::Text)
        && empty_named_element(document, *last)
        && !compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, parent)?)
}

pub(super) fn literal_copy_of(document: &Document, parent: NodeId) -> Result<bool, CompileFailure> {
    if !document.attributes(parent).is_empty()
        || document
            .name(parent)
            .is_none_or(|name| name.namespace.is_some())
        || compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, parent)?
    {
        return Ok(false);
    }
    let children = meaningful_children(document, parent);
    let [attribute] = children.as_slice() else {
        return Ok(false);
    };
    if !is_xslt_element(document, *attribute, "attribute")
        || document.attributes(*attribute).len() != 1
        || !optional_attribute(document, *attribute, None, "name").is_some_and(|name| {
            name.len() <= 4096 && name.is_ascii() && is_ascii_ncname(name) && name != "xmlns"
        })
    {
        return Ok(false);
    }
    let content = meaningful_children(document, *attribute);
    let [copy] = content.as_slice() else {
        return Ok(false);
    };
    Ok(is_xslt_element(document, *copy, "copy-of")
        && document.attributes(*copy).len() == 1
        && document.children(*copy).is_empty()
        && optional_attribute(document, *copy, None, "select").is_some_and(|path| {
            path.len() <= 4096
                && path.is_ascii()
                && (path
                    .strip_suffix("/node()")
                    .is_some_and(super::named_child_pair)
                    || path
                        .strip_suffix("/text()")
                        .unwrap_or(path)
                        .split_once("//")
                        .is_some_and(|(a, b)| is_ascii_ncname(a) && is_ascii_ncname(b)))
        }))
}

pub(super) fn path_named_attribute(
    document: &Document,
    parent: NodeId,
) -> Result<bool, CompileFailure> {
    if !document.attributes(parent).is_empty()
        || (document.prefix(parent).is_none()
            && document
                .name(parent)
                .is_some_and(|name| name.namespace.is_some()))
        || compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, parent)?
    {
        return Ok(false);
    }
    let children = meaningful_children(document, parent);
    let [attribute] = children.as_slice() else {
        return Ok(false);
    };
    Ok(is_xslt_element(document, *attribute, "attribute")
        && document.attributes(*attribute).len() == 2
        && matches!(document.children(*attribute), [text] if document.kind(*text) == NodeKind::Text)
        && optional_attribute(document, *attribute, None, "namespace")
            .is_some_and(static_uri_allowed)
        && optional_attribute(document, *attribute, None, "name")
            .and_then(|name| name.strip_prefix('{')?.strip_suffix('}'))
            .is_some_and(|path| path.len() <= 4096 && super::named_child_pair(path)))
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
    let empty_prefixed = matches!(kind, Parent::Literal)
        && children.len() == 1
        && document.children(*child).is_empty()
        && document.name(parent).is_some_and(|n| n.namespace.is_none())
        && name.contains(':');
    if name.len() > 4096
        || !name.is_ascii()
        || (matches!(kind, Parent::Prefixed) && name.contains(':'))
        || (!matches!(kind, Parent::Unprefixed)
            && (explicit.is_none()
                || (!empty_prefixed && meaningful_children(document, *child).is_empty())))
        || document.attributes(*child).len() != 1 + usize::from(explicit.is_some())
    {
        return Ok(false);
    }
    Ok(static_namespace_allowed(document, *child, name, explicit)
        && !compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, parent)?
        && document
            .children(*child)
            .iter()
            .all(|node| document.kind(*node) == NodeKind::Text))
}

fn static_namespace_allowed(
    document: &Document,
    child: NodeId,
    name: &str,
    explicit: Option<&str>,
) -> bool {
    // An explicit empty override must never trigger lexical lookup.
    let uri = match name.split_once(':') {
        None if is_ascii_ncname(name) && name != "xmlns" => explicit,
        Some((prefix, local))
            if !matches!(prefix, "xml" | "xmlns")
                && is_ascii_ncname(prefix)
                && is_ascii_ncname(local)
                && local != "xmlns" =>
        {
            explicit.or_else(|| super::super::super::namespace_for_prefix(document, child, prefix))
        }
        _ => None,
    };
    uri.is_some_and(static_uri_allowed)
}

fn static_uri_allowed(uri: &str) -> bool {
    !uri.is_empty()
        && uri.len() <= 4096
        && !uri.contains(['{', '}'])
        && !uri.contains(char::is_whitespace)
        && !matches!(
            uri,
            "http://www.w3.org/XML/1998/namespace" | "http://www.w3.org/2000/xmlns/"
        )
}

pub(super) fn numbered_copy(
    document: &Document,
    copy: NodeId,
    children: &[NodeId],
) -> Result<bool, CompileFailure> {
    let [attribute, dispatch] = children else {
        return Ok(false);
    };
    let Some(template) = document.parent(copy) else {
        return Ok(false);
    };
    if !document.attributes(copy).is_empty()
        || !is_xslt_element(document, template, "template")
        || document.attributes(template).len() != 1
        || optional_attribute(document, template, None, "match") != Some("*")
        || meaningful_children(document, template) != [copy]
        || !is_xslt_element(document, *attribute, "attribute")
        || !is_xslt_element(document, *dispatch, "apply-templates")
        || !document.children(*dispatch).is_empty()
        || document.attributes(*dispatch).len() != 1
        || !optional_attribute(document, *dispatch, None, "select").is_some_and(copy_dispatch_union)
        || compiler::stylesheet_preprocessing::effective_xml_space_preserved(document, *attribute)?
    {
        return Ok(false);
    }
    let Some(name) = optional_attribute(document, *attribute, None, "name") else {
        return Ok(false);
    };
    let explicit = optional_attribute(document, *attribute, None, "namespace");
    if !name.is_ascii()
        || name.len() > 4096
        || document.attributes(*attribute).len() != 1 + usize::from(explicit.is_some())
        || !static_namespace_allowed(document, *attribute, name, explicit)
    {
        return Ok(false);
    }
    if let Some((prefix, _)) = name.split_once(':')
        && let Some(uri) = explicit
        && super::super::super::namespace_for_prefix(document, *attribute, prefix) != Some(uri)
    {
        return Ok(false);
    }
    let content = meaningful_children(document, *attribute);
    let [number] = content.as_slice() else {
        return Ok(false);
    };
    Ok(is_xslt_element(document, *number, "number")
        && document.attributes(*number).len() == 2
        && document.children(*number).is_empty()
        && optional_attribute(document, *number, None, "level") == Some("any")
        && optional_attribute(document, *number, None, "count") == Some("*"))
}

fn copy_dispatch_union(select: &str) -> bool {
    select.len() <= 4096
        && select.is_ascii()
        && select.split('|').count() == 4
        && ["@*", "node()", "comment()", "processing-instruction()"]
            .iter()
            .all(|step| select.split('|').any(|arm| arm.trim() == *step))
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
