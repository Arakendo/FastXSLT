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

fn text_only(doc: &Document, binding: NodeId) -> bool {
    matches!(doc.children(binding), [text] if doc.kind(*text) == NodeKind::Text
        && doc.value(*text).is_some_and(|s| !s.trim().is_empty()))
}

// Local and global text constructors keep their tree type. Only direct
// string reads are allowed in the two independent matched rules.
fn shadowed_text_rules(doc: &Document, root: NodeId, binding: NodeId, name: &str) -> bool {
    let mut first = None;
    let mut named = 0;
    let mut text_rule = false;
    let mut shadow = false;
    for rule in meaningful_children(doc, root) {
        if rule == binding || is_xslt_element(doc, rule, "output") {
            continue;
        }
        if !is_xslt_element(doc, rule, "template") || doc.attributes(rule).len() != 1 {
            return false;
        }
        let Some(pattern) = optional_attribute(doc, rule, None, "match") else {
            return false;
        };
        if pattern == "text()" && !text_rule && doc.children(rule).is_empty() {
            text_rule = true;
            continue;
        }
        if named == 2 || !super::parameter_ncname(pattern) || first == Some(pattern) {
            return false;
        }
        first = Some(pattern);
        named += 1;
        let each = match meaningful_children(doc, rule).as_slice() {
            [each] => *each,
            [local, each]
                if is_xslt_element(doc, *local, "variable")
                    && doc.attributes(*local).len() == 1
                    && optional_attribute(doc, *local, None, "name") == Some(name)
                    && text_only(doc, *local) =>
            {
                shadow = true;
                *each
            }
            _ => return false,
        };
        let mut reads = 0;
        if !is_xslt_element(doc, each, "for-each")
            || doc.attributes(each).len() != 1
            || !optional_attribute(doc, each, None, "select").is_some_and(super::parameter_ncname)
            || !literal_sequence(doc, each, 0, &mut |_, expr| {
                reads += 1;
                match reads {
                    1 => expr.strip_prefix('$') == Some(name),
                    2 => expr == "text()",
                    _ => false,
                }
            })
            || reads != 2
        {
            return false;
        }
    }
    named == 2 && text_rule && shadow
}

// Declaration order is immaterial. Only the root rule may read this tree,
// and the subsequent dispatch cannot pass it on to another rule.
fn read_before_dispatch(doc: &Document, root: NodeId, binding: NodeId, name: &str) -> bool {
    let mut seen_root = false;
    for rule in meaningful_children(doc, root) {
        if rule == binding || is_xslt_element(doc, rule, "output") {
            continue;
        }
        if !is_xslt_element(doc, rule, "template") || doc.attributes(rule).len() != 1 {
            return false;
        }
        let Some(pattern) = optional_attribute(doc, rule, None, "match") else {
            return false;
        };
        if pattern == "/" && !seen_root {
            let [read, apply] = *meaningful_children(doc, rule).as_slice() else {
                return false;
            };
            if !is_xslt_element(doc, read, "value-of")
                || doc.attributes(read).len() != 1
                || !doc.children(read).is_empty()
                || optional_attribute(doc, read, None, "select").and_then(|s| s.strip_prefix('$'))
                    != Some(name)
                || !is_xslt_element(doc, apply, "apply-templates")
                || doc.attributes(apply).len() != 1
                || !doc.children(apply).is_empty()
                || !optional_attribute(doc, apply, None, "select")
                    .is_some_and(|s| s.len() <= 4096 && super::named_child_pair(s))
            {
                return false;
            }
            seen_root = true;
        } else if super::parameter_ncname(pattern) {
            if !literal_sequence(doc, rule, 0, &mut |_, expr| super::parameter_ncname(expr)) {
                return false;
            }
        } else if !doc.children(rule).is_empty()
            || pattern.starts_with('@')
            || !super::selected_namespace_wildcard_pattern(pattern)
        {
            return false;
        }
    }
    seen_root
}

// Text content constructs a temporary tree. Prove all uses are direct
// string reads without conferring the atomic global-string slot.
fn direct_text_global(doc: &Document, root: NodeId, binding: NodeId) -> bool {
    let parameter = is_xslt_element(doc, binding, "param");
    if doc.attributes(root).len() != 1
        || optional_attribute(doc, root, None, "version") != Some("1.0")
        || !(parameter || is_xslt_element(doc, binding, "variable"))
        || doc.attributes(binding).len() != 1
        || !text_only(doc, binding)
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
    if !parameter
        && !qualified
        && (shadowed_text_rules(doc, root, binding, name)
            || read_before_dispatch(doc, root, binding, name))
    {
        return true;
    }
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

fn iteration_binding(doc: &Document, binding: NodeId) -> bool {
    is_xslt_element(doc, binding, "variable")
        && doc.attributes(binding).len() == 2
        && doc.children(binding).is_empty()
        && optional_attribute(doc, binding, None, "select").is_some_and(|path| {
            path.len() <= 4096
                && path.is_ascii()
                && path.split_once('/').is_some_and(|(first, rest)| {
                    is_ascii_ncname(first) && super::named_child_pair(rest)
                })
        })
}

fn filtered_iteration(doc: &Document, binding: NodeId, template: NodeId, out: NodeId) -> bool {
    let Some((parent, step)) = optional_attribute(doc, binding, None, "select")
        .filter(|s| s.len() <= 4096 && s.is_ascii())
        .and_then(|s| s.strip_prefix('/'))
        .and_then(|s| s.split_once('/'))
    else {
        return false;
    };
    if !is_ascii_ncname(parent)
        || !super::value_admission::child_attribute_equality(step)
        || doc.attributes(binding).len() != 2
        || !doc.children(binding).is_empty()
        || doc.attributes(template).len() != 1
        || optional_attribute(doc, template, None, "match").and_then(|s| s.strip_prefix('/'))
            != Some(parent)
        || doc.name(out).is_none_or(|n| n.namespace.is_some())
        || !doc.attributes(out).is_empty()
    {
        return false;
    }
    let Some(name) =
        optional_attribute(doc, binding, None, "name").filter(|s| super::parameter_ncname(s))
    else {
        return false;
    };
    let [each] = *meaningful_children(doc, out).as_slice() else {
        return false;
    };
    let [value, text] = *meaningful_children(doc, each).as_slice() else {
        return false;
    };
    is_xslt_element(doc, each, "for-each")
        && doc.attributes(each).len() == 1
        && optional_attribute(doc, each, None, "select").and_then(|s| s.strip_prefix('$'))
            == Some(name)
        && is_xslt_element(doc, value, "value-of")
        && doc.attributes(value).len() == 1
        && doc.children(value).is_empty()
        && optional_attribute(doc, value, None, "select").is_some_and(super::parameter_ncname)
        && is_xslt_element(doc, text, "text")
        && doc.attributes(text).is_empty()
        && matches!(doc.children(text), [child] if doc.kind(*child) == NodeKind::Text)
}

// A principal-source node set can be borrowed directly only while its
// consumer stays on that source. Prove all declarations and the sole reader
// together, before the shared compiler checks duplicate expanded names.
pub(super) fn iteration(doc: &Document, root: NodeId) -> bool {
    if doc.attributes(root).len() != 1
        || optional_attribute(doc, root, None, "version") != Some("1.0")
    {
        return false;
    }
    let mut bindings = Vec::new();
    let mut template = None;
    for child in meaningful_children(doc, root) {
        if is_xslt_element(doc, child, "output") {
            continue;
        }
        if is_xslt_element(doc, child, "template") && template.is_none() {
            template = Some(child);
        } else if bindings.len() < 3 && is_xslt_element(doc, child, "variable") {
            bindings.push(child);
        } else {
            return false;
        }
    }
    let Some(template) = template else {
        return false;
    };
    let [each] = *meaningful_children(doc, template).as_slice() else {
        return false;
    };
    if !bindings
        .iter()
        .all(|&binding| iteration_binding(doc, binding))
    {
        return matches!(bindings.as_slice(), [binding] if filtered_iteration(doc, *binding, template, each));
    }
    let Some(reference) =
        optional_attribute(doc, each, None, "select").and_then(|s| s.strip_prefix('$'))
    else {
        return false;
    };
    let qualified = bindings.len() > 1;
    if qualified {
        let Some(key) = expanded_text_name(doc, each, reference) else {
            return false;
        };
        let mut found = false;
        for binding in bindings {
            let Some(name) = optional_attribute(doc, binding, None, "name")
                .and_then(|name| expanded_text_name(doc, binding, name))
            else {
                return false;
            };
            found |= name == key;
        }
        if !found {
            return false;
        }
    } else if !matches!(bindings.as_slice(), [binding] if super::parameter_ncname(reference)
        && optional_attribute(doc, *binding, None, "name") == Some(reference))
    {
        return false;
    }
    let mut reads = 0;
    doc.attributes(template).len() == 1
        && optional_attribute(doc, template, None, "match") == Some("/")
        && is_xslt_element(doc, each, "for-each")
        && doc.attributes(each).len() == 1
        && literal_sequence(doc, each, 0, &mut |_, select| {
            reads += 1;
            select == "node()" || (!qualified && select == ".")
        })
        && reads == 1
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
