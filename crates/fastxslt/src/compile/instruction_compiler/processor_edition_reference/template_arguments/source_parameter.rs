//! Conservative eligibility for supplied source arguments in small standalone modules.
use super::{
    Document, NodeId, child_node_argument, is_ascii_ncname, is_xslt_element, optional_attribute,
};
use crate::execution_control_experiment::{ControlFailure, InvocationControl, WorkDomain};

/// Prove only explicit argument kinds. Built-in dispatch can still omit the
/// parameter, so the shared variable iterator retains its dynamic type check.
pub(in super::super) fn source_parameter_rule(
    document: &Document,
    root: NodeId,
    control: &mut InvocationControl,
) -> Result<Option<NodeId>, ControlFailure> {
    if document.node_count() > 256 {
        return Ok(None);
    }
    for named in [false, true] {
        if let Some((rule, target, name)) = candidate_rule(document, root, named) {
            let mut check = DispatchCheck {
                document,
                target,
                name,
                named,
                found: false,
            };
            if check.visit(root, 0, control)? && check.found {
                return Ok(Some(rule));
            }
        }
    }
    Ok(None)
}

fn candidate_rule(document: &Document, root: NodeId, named: bool) -> Option<(NodeId, &str, &str)> {
    let mut candidate = None;
    for &rule in document.children(root) {
        if !is_xslt_element(document, rule, "template") || document.attributes(rule).len() != 1 {
            continue;
        }
        let Some(target) =
            optional_attribute(document, rule, None, if named { "name" } else { "match" })
                .filter(|s| is_ascii_ncname(s))
        else {
            continue;
        };
        for &child in document.children(rule) {
            if !is_xslt_element(document, child, "param") {
                continue;
            }
            let name =
                optional_attribute(document, child, None, "name").filter(|s| is_ascii_ncname(s))?;
            if candidate.is_some()
                || document.attributes(child).len() != 1
                || if named {
                    !document.children(child).is_empty()
                } else {
                    !matches!(document.children(child), [text] if document.kind(*text)==super::NodeKind::Text)
                }
            {
                return None;
            }
            candidate = Some((rule, target, name));
        }
    }
    candidate
}

struct DispatchCheck<'a> {
    document: &'a Document,
    target: &'a str,
    name: &'a str,
    named: bool,
    found: bool,
}

impl DispatchCheck<'_> {
    fn visit(
        &mut self,
        node: NodeId,
        depth: usize,
        control: &mut InvocationControl,
    ) -> Result<bool, ControlFailure> {
        control.charge(WorkDomain::XdmNode, 1)?;
        let doc = self.document;
        let call = is_xslt_element(doc, node, "call-template");
        let apply = is_xslt_element(doc, node, "apply-templates");
        if depth > 16
            || (call && !self.named)
            || (apply && self.named)
            || is_xslt_element(doc, node, "apply-imports")
        {
            return Ok(false);
        }
        if call || apply {
            let [arg] = doc.children(node) else {
                return Ok(false);
            };
            self.found = true;
            return Ok(
                optional_attribute(doc, node, None, if call { "name" } else { "select" })
                    == Some(self.target)
                    && is_xslt_element(doc, *arg, "with-param")
                    && doc.children(*arg).is_empty()
                    && optional_attribute(doc, *arg, None, "name") == Some(self.name)
                    && optional_attribute(doc, *arg, None, "select").is_some_and(|path| {
                        if call {
                            super::rooted_attribute_argument(path)
                        } else {
                            child_node_argument(doc, node, path)
                        }
                    }),
            );
        }
        for &child in doc.children(node) {
            if !self.visit(child, depth + 1, control)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
