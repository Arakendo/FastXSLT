use std::collections::HashMap;
#[cfg(test)]
use std::collections::HashSet;
use std::ops::Range;
use std::sync::Arc;

use crate::execution_control_experiment::{ControlFailure, InvocationControl, WorkDomain};
use crate::xml::quick_xml_experiment::{
    ExpandedName, NamespaceBinding, OwnedXmlEvent, ParsedDocument,
};

#[path = "whitespace_view.rs"]
mod whitespace_view;

#[cfg(test)]
#[path = "retained_owner_adaptation.rs"]
mod retained_owner_adaptation;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct NodeId(usize);

#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(crate) enum CapacityCheckpoint {
    BeforeSpanScan { events: usize },
    AfterSpanScan { events: usize },
    SpanScanProgress { visited: usize },
    BeforeReserve { slots: usize },
    AfterReserve { slots: usize },
    BeforeFreeze { slots: usize },
    AfterFreeze { slots: usize },
}

impl NodeId {
    pub(crate) const fn index(self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeKind {
    Document,
    Element,
    Attribute,
    Text,
    Comment,
    ProcessingInstruction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceLocation {
    pub(crate) resource: String,
    pub(crate) span: Range<usize>,
}

#[derive(Debug, Clone)]
struct Node {
    kind: NodeKind,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    attributes: Vec<NodeId>,
    namespaces: Vec<NamespaceBinding>,
    name: Option<ExpandedName>,
    prefix: Option<String>,
    value: Option<String>,
    location: SourceLocation,
    document_order: Option<usize>,
}

#[derive(Debug)]
pub(crate) struct Document {
    // Logical prepared origin survives views and the complete derivation oracle.
    origin: Arc<()>,
    nodes: Arc<Vec<Node>>,
    root: NodeId,
    child_overrides: Option<Arc<HashMap<NodeId, Box<[NodeId]>>>>,
    id_index: Arc<HashMap<String, Vec<NodeId>>>,
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DocumentCapacityAnatomy {
    pub(crate) document_header: usize,
    pub(crate) node_records: usize,
    // Detail within node_records; not additional terms in total_capacity_bytes.
    pub(crate) node_count: usize,
    pub(crate) node_capacity: usize,
    pub(crate) node_record_size: usize,
    pub(crate) live_node_records: usize,
    pub(crate) unused_node_records: usize,
    pub(crate) child_ids: usize,
    pub(crate) live_child_ids: usize,
    pub(crate) attribute_ids: usize,
    pub(crate) live_attribute_ids: usize,
    pub(crate) expanded_name_locals: usize,
    pub(crate) expanded_name_namespaces: usize,
    pub(crate) prefixes: usize,
    pub(crate) values: usize,
    pub(crate) namespace_records: usize,
    pub(crate) live_namespace_records: usize,
    pub(crate) namespace_prefixes: usize,
    pub(crate) namespace_uris: usize,
    pub(crate) location_resources: usize,
    pub(crate) id_index_keys: usize,
    pub(crate) id_index_nodes: usize,
    pub(crate) local_name_occurrences: usize,
    pub(crate) unique_local_names: usize,
    pub(crate) namespace_occurrences: usize,
    pub(crate) unique_namespaces: usize,
    pub(crate) value_occurrences: usize,
    pub(crate) unique_values: usize,
    pub(crate) resource_occurrences: usize,
    pub(crate) unique_resources: usize,
}

#[cfg(test)]
impl DocumentCapacityAnatomy {
    pub(crate) const fn total_capacity_bytes(self) -> usize {
        self.document_header
            + self.node_records
            + self.child_ids
            + self.attribute_ids
            + self.expanded_name_locals
            + self.expanded_name_namespaces
            + self.prefixes
            + self.values
            + self.namespace_records
            + self.namespace_prefixes
            + self.namespace_uris
            + self.location_resources
            + self.id_index_keys
            + self.id_index_nodes
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum BuildFailure {
    UnexpectedEnd,
    UnclosedElement,
    Control(ControlFailure),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum StringValueVisitFailure<SinkFailure> {
    Control(ControlFailure),
    Sink(SinkFailure),
}

impl Document {
    /// Generic immutable relationship reference, with no stylesheet semantics.
    /// Used by private stylesheet preprocessing; grants no new resource authority.
    pub(crate) fn view_filtering_children(
        &self,
        keep: impl Fn(NodeId, NodeId) -> bool,
        control: &mut InvocationControl,
    ) -> Result<Self, ControlFailure> {
        let mut overrides = HashMap::new();
        for index in 0..self.nodes.len() {
            control.charge(WorkDomain::XdmNode, 1)?;
            let parent = NodeId(index);
            let children = self.children(parent);
            control.charge(WorkDomain::XdmNode, children.len())?;
            if children.iter().any(|child| !keep(parent, *child)) {
                // Charge the retained relationship capacity before allocation.
                control.charge(WorkDomain::XdmNode, children.len())?;
                let visible: Vec<_> = children
                    .iter()
                    .copied()
                    .filter(|child| keep(parent, *child))
                    .collect();
                overrides.insert(parent, visible.into_boxed_slice());
            } else if self
                .child_overrides
                .as_ref()
                .is_some_and(|map| map.contains_key(&parent))
            {
                control.charge(WorkDomain::XdmNode, children.len())?;
                overrides.insert(parent, children.to_vec().into_boxed_slice());
            }
        }
        Ok(Self {
            origin: self.origin.clone(),
            nodes: self.nodes.clone(),
            root: self.root,
            child_overrides: (!overrides.is_empty()).then(|| Arc::new(overrides)),
            id_index: self.id_index.clone(),
        })
    }

    pub(crate) fn retain_effective_owner(
        &self,
        control: &mut InvocationControl,
    ) -> Result<Arc<Self>, ControlFailure> {
        control.charge(WorkDomain::XdmNode, 1)?;
        Ok(Arc::new(Self {
            origin: self.origin.clone(),
            nodes: self.nodes.clone(),
            root: self.root,
            child_overrides: self.child_overrides.clone(),
            id_index: self.id_index.clone(),
        }))
    }

    pub(crate) fn same_effective_storage(&self, other: &Self) -> bool {
        self.same_origin(other)
            && Arc::ptr_eq(&self.nodes, &other.nodes)
            && match (&self.child_overrides, &other.child_overrides) {
                (None, None) => true,
                (Some(left), Some(right)) => Arc::ptr_eq(left, right),
                _ => false,
            }
    }

    pub(crate) fn same_origin(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.origin, &other.origin)
    }

    #[allow(
        clippy::too_many_lines,
        reason = "keeping the private event-to-tree state machine together makes ownership auditable"
    )]
    pub(crate) fn from_parsed(parsed: ParsedDocument) -> Result<Self, BuildFailure> {
        let mut control = InvocationControl::unbounded();
        Self::from_parsed_controlled(parsed, &mut control)
    }

    #[allow(
        clippy::too_many_lines,
        reason = "keeping the private event-to-tree state machine together makes ownership auditable"
    )]
    pub(crate) fn from_parsed_controlled(
        parsed: ParsedDocument,
        control: &mut InvocationControl,
    ) -> Result<Self, BuildFailure> {
        Self::construct_controlled(
            parsed,
            control,
            #[cfg(test)]
            false,
            #[cfg(test)]
            None,
            #[cfg(test)]
            false,
        )
    }

    #[cfg(test)]
    pub(crate) fn from_parsed_with_presized_node_capacity(
        parsed: ParsedDocument,
        control: &mut InvocationControl,
    ) -> Result<Self, BuildFailure> {
        Self::construct_controlled(parsed, control, true, None, false)
    }

    #[cfg(test)]
    pub(crate) fn from_parsed_with_capacity_observer(
        parsed: ParsedDocument,
        control: &mut InvocationControl,
        presize: bool,
        observer: &mut dyn FnMut(CapacityCheckpoint),
    ) -> Result<Self, BuildFailure> {
        Self::construct_controlled(parsed, control, presize, Some(observer), false)
    }

    #[cfg(test)]
    pub(crate) fn from_parsed_with_capacity_polls(
        parsed: ParsedDocument,
        control: &mut InvocationControl,
        presize: bool,
        freeze: bool,
        observer: Option<&mut dyn FnMut(CapacityCheckpoint)>,
    ) -> Result<Self, BuildFailure> {
        if freeze {
            Self::freeze_with_observer(parsed, control, observer, true)
        } else {
            Self::construct_controlled(parsed, control, presize, observer, true)
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "keeping the private event-to-tree state machine together makes ownership auditable"
    )]
    fn construct_controlled(
        parsed: ParsedDocument,
        control: &mut InvocationControl,
        #[cfg(test)] presize: bool,
        #[cfg(test)] mut observer: Option<&mut dyn FnMut(CapacityCheckpoint)>,
        #[cfg(test)] bounded_polls: bool,
    ) -> Result<Self, BuildFailure> {
        #[cfg(test)]
        if let Some(observer) = observer.as_mut() {
            observer(CapacityCheckpoint::BeforeSpanScan {
                events: parsed.events.len(),
            });
        }
        #[cfg(test)]
        let mut planned_nodes = Some(1_usize);
        #[cfg(test)]
        let mut previous_text = false;
        #[cfg(not(test))]
        let document_end = parsed
            .events
            .iter()
            .map(|event| event_span(event).end)
            .max()
            .unwrap_or(0);
        #[cfg(test)]
        let document_end = {
            let mut document_end = 0;
            for (event_index, event) in parsed.events.iter().enumerate() {
                #[cfg(test)]
                if bounded_polls && event_index.is_multiple_of(256) {
                    control
                        .poll_capacity_cancellation()
                        .map_err(BuildFailure::Control)?;
                }
                #[cfg(test)]
                if presize {
                    let additional = match event {
                        OwnedXmlEvent::Start { attributes, .. } => attributes.len().checked_add(1),
                        OwnedXmlEvent::End { .. } => Some(0),
                        OwnedXmlEvent::Text { .. } if previous_text => Some(0),
                        _ => Some(1),
                    };
                    planned_nodes = planned_nodes.and_then(|count| {
                        additional.and_then(|additional| count.checked_add(additional))
                    });
                    previous_text = matches!(event, OwnedXmlEvent::Text { .. });
                }
                document_end = document_end.max(event_span(event).end);
                #[cfg(test)]
                {
                    if bounded_polls && let Some(observer) = observer.as_mut() {
                        observer(CapacityCheckpoint::SpanScanProgress {
                            visited: event_index + 1,
                        });
                    }
                }
            }
            document_end
        };
        #[cfg(test)]
        if let Some(observer) = observer.as_mut() {
            observer(CapacityCheckpoint::AfterSpanScan {
                events: parsed.events.len(),
            });
        }
        #[cfg(test)]
        if bounded_polls {
            control
                .poll_capacity_cancellation()
                .map_err(BuildFailure::Control)?;
        }
        control
            .charge(WorkDomain::XdmNode, 1)
            .map_err(BuildFailure::Control)?;
        let mut result = Self {
            origin: Arc::new(()),
            nodes: Arc::new(vec![Node {
                kind: NodeKind::Document,
                parent: None,
                children: Vec::new(),
                attributes: Vec::new(),
                namespaces: Vec::new(),
                name: None,
                prefix: None,
                value: None,
                location: SourceLocation {
                    resource: parsed.resource.clone(),
                    span: 0..document_end,
                },
                document_order: None,
            }]),
            root: NodeId(0),
            child_overrides: None,
            id_index: Arc::new(HashMap::new()),
        };
        let mut ancestors = vec![result.root];

        #[cfg(test)]
        if presize
            && let Some(planned_nodes) = planned_nodes
            && control.permits_xdm_capacity_reservation(planned_nodes - 1)
        {
            if let Some(observer) = observer.as_mut() {
                observer(CapacityCheckpoint::BeforeReserve {
                    slots: planned_nodes,
                });
            }
            // Reserve uninitialized slots within the existing node ceiling, not
            // admitted nodes. Materialization still charges each node first.
            if bounded_polls {
                control
                    .poll_capacity_cancellation()
                    .map_err(BuildFailure::Control)?;
            }
            result.nodes_mut().reserve_exact(planned_nodes - 1);
            if let Some(observer) = observer.as_mut() {
                observer(CapacityCheckpoint::AfterReserve {
                    slots: result.nodes.capacity(),
                });
            }
            if bounded_polls {
                control
                    .poll_capacity_cancellation()
                    .map_err(BuildFailure::Control)?;
            }
        }

        for event in parsed.events {
            match event {
                OwnedXmlEvent::Start {
                    name,
                    prefix,
                    attributes,
                    namespaces,
                    span,
                } => {
                    control
                        .charge(WorkDomain::XdmNode, 1)
                        .map_err(BuildFailure::Control)?;
                    let parent = *ancestors.last().expect("document ancestor is retained");
                    let element = result.push_child(
                        parent,
                        NodeKind::Element,
                        Some(name),
                        None,
                        &parsed.resource,
                        span.clone(),
                    );
                    result.nodes_mut()[element.0].prefix = prefix;
                    result.nodes_mut()[element.0].namespaces = namespaces;
                    for attribute in attributes {
                        control
                            .charge(WorkDomain::XdmNode, 1)
                            .map_err(BuildFailure::Control)?;
                        let id_value = attribute.is_id.then(|| attribute.value.clone());
                        let attribute_id = result.push_node(Node {
                            kind: NodeKind::Attribute,
                            parent: Some(element),
                            children: Vec::new(),
                            attributes: Vec::new(),
                            namespaces: Vec::new(),
                            name: Some(attribute.name),
                            prefix: attribute.prefix,
                            value: Some(attribute.value),
                            location: SourceLocation {
                                resource: parsed.resource.clone(),
                                span: attribute.span,
                            },
                            document_order: None,
                        });
                        result.nodes_mut()[element.0].attributes.push(attribute_id);
                        if let Some(id_value) = id_value {
                            Arc::make_mut(&mut result.id_index)
                                .entry(id_value)
                                .or_default()
                                .push(element);
                        }
                    }
                    ancestors.push(element);
                }
                OwnedXmlEvent::End { .. } => {
                    if ancestors.len() == 1 {
                        return Err(BuildFailure::UnexpectedEnd);
                    }
                    ancestors.pop();
                }
                OwnedXmlEvent::Text { value, span } => {
                    let parent = *ancestors.last().expect("document ancestor is retained");
                    if let Some(last) = result.nodes[parent.0].children.last().copied()
                        && result.nodes[last.0].kind == NodeKind::Text
                    {
                        result.nodes_mut()[last.0]
                            .value
                            .as_mut()
                            .expect("text nodes carry values")
                            .push_str(&value);
                        result.nodes_mut()[last.0].location.span.end = span.end;
                    } else {
                        control
                            .charge(WorkDomain::XdmNode, 1)
                            .map_err(BuildFailure::Control)?;
                        result.push_child(
                            parent,
                            NodeKind::Text,
                            None,
                            Some(value),
                            &parsed.resource,
                            span,
                        );
                    }
                }
                OwnedXmlEvent::Comment { value, span } => {
                    control
                        .charge(WorkDomain::XdmNode, 1)
                        .map_err(BuildFailure::Control)?;
                    let parent = *ancestors.last().expect("document ancestor is retained");
                    result.push_child(
                        parent,
                        NodeKind::Comment,
                        None,
                        Some(value),
                        &parsed.resource,
                        span,
                    );
                }
                OwnedXmlEvent::ProcessingInstruction {
                    target,
                    value,
                    span,
                } => {
                    control
                        .charge(WorkDomain::XdmNode, 1)
                        .map_err(BuildFailure::Control)?;
                    let parent = *ancestors.last().expect("document ancestor is retained");
                    result.push_child(
                        parent,
                        NodeKind::ProcessingInstruction,
                        Some(ExpandedName {
                            namespace: None,
                            local: target,
                        }),
                        Some(value),
                        &parsed.resource,
                        span,
                    );
                }
            }
        }

        if ancestors.len() != 1 {
            return Err(BuildFailure::UnclosedElement);
        }
        result.assign_document_order();
        Ok(result)
    }

    fn push_child(
        &mut self,
        parent: NodeId,
        kind: NodeKind,
        name: Option<ExpandedName>,
        value: Option<String>,
        resource: &str,
        span: Range<usize>,
    ) -> NodeId {
        let id = self.push_node(Node {
            kind,
            parent: Some(parent),
            children: Vec::new(),
            attributes: Vec::new(),
            namespaces: Vec::new(),
            name,
            prefix: None,
            value,
            location: SourceLocation {
                resource: resource.to_owned(),
                span,
            },
            document_order: None,
        });
        self.nodes_mut()[parent.0].children.push(id);
        id
    }

    #[cfg(test)]
    pub(crate) fn from_parsed_with_frozen_node_capacity(
        parsed: ParsedDocument,
        control: &mut InvocationControl,
    ) -> Result<Self, BuildFailure> {
        Self::freeze_with_observer(parsed, control, None, false)
    }

    #[cfg(test)]
    pub(crate) fn from_parsed_with_frozen_capacity_observer(
        parsed: ParsedDocument,
        control: &mut InvocationControl,
        observer: &mut dyn FnMut(CapacityCheckpoint),
    ) -> Result<Self, BuildFailure> {
        Self::freeze_with_observer(parsed, control, Some(observer), false)
    }

    #[cfg(test)]
    fn freeze_with_observer(
        parsed: ParsedDocument,
        control: &mut InvocationControl,
        mut observer: Option<&mut dyn FnMut(CapacityCheckpoint)>,
        bounded_polls: bool,
    ) -> Result<Self, BuildFailure> {
        let mut document = Self::construct_controlled(parsed, control, false, None, bounded_polls)?;
        if let Some(observer) = observer.as_mut() {
            observer(CapacityCheckpoint::BeforeFreeze {
                slots: document.node_count(),
            });
        }
        // Construction has succeeded, and nodes_mut requires exclusive storage.
        // No published document, relationship vector or semantic field changes.
        if bounded_polls {
            control
                .poll_capacity_cancellation()
                .map_err(BuildFailure::Control)?;
        }
        document.nodes_mut().shrink_to_fit();
        if let Some(observer) = observer.as_mut() {
            observer(CapacityCheckpoint::AfterFreeze {
                slots: document.nodes.capacity(),
            });
        }
        if bounded_polls {
            control
                .poll_capacity_cancellation()
                .map_err(BuildFailure::Control)?;
        }
        Ok(document)
    }

    fn push_node(&mut self, node: Node) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes_mut().push(node);
        id
    }

    fn nodes_mut(&mut self) -> &mut Vec<Node> {
        Arc::get_mut(&mut self.nodes).expect("XDM construction retains the only node-storage owner")
    }

    fn assign_document_order(&mut self) {
        let mut ordered = Vec::with_capacity(self.nodes.len());
        self.collect_document_order(self.root, &mut ordered);
        for (rank, id) in ordered.into_iter().enumerate() {
            self.nodes_mut()[id.0].document_order = Some(rank);
        }
    }

    fn collect_document_order(&self, id: NodeId, ordered: &mut Vec<NodeId>) {
        ordered.push(id);
        for attribute in &self.nodes[id.0].attributes {
            ordered.push(*attribute);
        }
        for child in &self.nodes[id.0].children {
            self.collect_document_order(*child, ordered);
        }
    }

    pub(crate) fn document_node(&self) -> NodeId {
        self.root
    }

    pub(crate) fn elements_with_id(&self, value: &str) -> &[NodeId] {
        self.id_index.get(value).map_or(&[], Vec::as_slice)
    }

    #[cfg(test)]
    pub(crate) fn derive_stripping_all_element_whitespace(
        &self,
        control: &mut InvocationControl,
    ) -> Result<Self, ControlFailure> {
        self.derive_stripping_element_whitespace(&[], control)
    }

    #[cfg(test)]
    pub(crate) fn derive_stripping_named_element_whitespace(
        &self,
        names: &[ExpandedName],
        control: &mut InvocationControl,
    ) -> Result<Self, ControlFailure> {
        self.derive_stripping_element_whitespace(names, control)
    }

    #[cfg(test)]
    pub(crate) fn derive_stripping_mixed_element_whitespace(
        &self,
        strip_all: bool,
        stripped_names: &[ExpandedName],
        preserved_names: &[ExpandedName],
        stripped_namespaces: &[String],
        preserved_namespaces: &[String],
        control: &mut InvocationControl,
    ) -> Result<Self, ControlFailure> {
        self.derive_stripping_element_whitespace_by(control, |name| {
            whitespace_view::whitespace_name_test_strips(
                name,
                strip_all,
                stripped_names,
                preserved_names,
                stripped_namespaces,
                preserved_namespaces,
            )
        })
    }

    #[cfg(test)]
    fn derive_stripping_element_whitespace(
        &self,
        names: &[ExpandedName],
        control: &mut InvocationControl,
    ) -> Result<Self, ControlFailure> {
        self.derive_stripping_element_whitespace_by(control, |name| {
            names.is_empty() || names.contains(name)
        })
    }

    #[cfg(test)]
    fn derive_stripping_element_whitespace_by(
        &self,
        control: &mut InvocationControl,
        should_strip: impl Fn(&ExpandedName) -> bool,
    ) -> Result<Self, ControlFailure> {
        let mut nodes = Vec::new();
        for node in self.nodes.iter() {
            control.charge(WorkDomain::XdmNode, 1)?;
            nodes.push(node.clone());
        }
        let mut derived = Self {
            origin: self.origin.clone(),
            nodes: Arc::new(nodes),
            root: self.root,
            child_overrides: None,
            id_index: Arc::new(self.id_index.as_ref().clone()),
        };
        let mut preserves_space = vec![false; self.nodes.len()];
        for index in 0..self.nodes.len() {
            if self.nodes[index].kind != NodeKind::Element {
                continue;
            }
            let parent_preserves = self.nodes[index]
                .parent
                .is_some_and(|parent| preserves_space[parent.0]);
            preserves_space[index] =
                self.element_preserves_xml_space(NodeId(index), parent_preserves);
            if preserves_space[index]
                || self.nodes[index]
                    .name
                    .as_ref()
                    .is_none_or(|name| !should_strip(name))
            {
                continue;
            }
            derived.nodes_mut()[index].children.retain(|child| {
                let child = &self.nodes[child.0];
                child.kind != NodeKind::Text
                    || !child.value.as_deref().is_some_and(is_xml_whitespace_only)
            });
        }
        Ok(derived)
    }

    fn element_preserves_xml_space(&self, element: NodeId, inherited: bool) -> bool {
        const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
        self.attributes(element)
            .iter()
            .find_map(|attribute| {
                let name = self.name(*attribute)?;
                (name.namespace.as_deref() == Some(XML_NAMESPACE) && name.local == "space").then(
                    || match self.value(*attribute) {
                        Some("preserve") => true,
                        Some("default") => false,
                        _ => inherited,
                    },
                )
            })
            .unwrap_or(inherited)
    }

    pub(crate) fn node_count(&self) -> usize {
        self.nodes.len()
    }

    #[cfg(any(test, feature = "workbench"))]
    pub(crate) fn owned_capacity_bytes(&self) -> usize {
        let mut total =
            Self::header_capacity_bytes() + self.nodes.capacity() * std::mem::size_of::<Node>();
        for node in self.nodes.iter() {
            total += node.children.capacity() * std::mem::size_of::<NodeId>();
            total += node.attributes.capacity() * std::mem::size_of::<NodeId>();
            if let Some(name) = &node.name {
                total += name.local.capacity();
                total += name.namespace.as_ref().map_or(0, String::capacity);
            }
            total += node.prefix.as_ref().map_or(0, String::capacity);
            total += node.value.as_ref().map_or(0, String::capacity);
            total += node.namespaces.capacity() * std::mem::size_of::<NamespaceBinding>();
            for binding in &node.namespaces {
                total += binding.prefix.as_ref().map_or(0, String::capacity);
                total += binding.namespace.capacity();
            }
            total += node.location.resource.capacity();
        }
        for (value, nodes) in self.id_index.iter() {
            total += value.capacity();
            total += nodes.capacity() * std::mem::size_of::<NodeId>();
        }
        total
    }

    fn header_capacity_bytes() -> usize {
        // The immutable ID map header now lives behind Arc rather than inline.
        // Count that header and the two Arc counters in the existing known-
        // capacity estimate; this remains neither allocator-exact nor RSS.
        std::mem::size_of::<Self>()
            + std::mem::size_of::<HashMap<String, Vec<NodeId>>>()
            + 2 * std::mem::size_of::<usize>()
    }

    #[cfg(test)]
    pub(crate) fn capacity_anatomy(&self) -> DocumentCapacityAnatomy {
        let mut anatomy = DocumentCapacityAnatomy {
            document_header: Self::header_capacity_bytes(),
            node_records: self.nodes.capacity() * std::mem::size_of::<Node>(),
            node_count: self.nodes.len(),
            node_capacity: self.nodes.capacity(),
            node_record_size: std::mem::size_of::<Node>(),
            live_node_records: self.nodes.len() * std::mem::size_of::<Node>(),
            unused_node_records: (self.nodes.capacity() - self.nodes.len())
                * std::mem::size_of::<Node>(),
            child_ids: 0,
            live_child_ids: 0,
            attribute_ids: 0,
            live_attribute_ids: 0,
            expanded_name_locals: 0,
            expanded_name_namespaces: 0,
            prefixes: 0,
            values: 0,
            namespace_records: 0,
            live_namespace_records: 0,
            namespace_prefixes: 0,
            namespace_uris: 0,
            location_resources: 0,
            id_index_keys: 0,
            id_index_nodes: 0,
            local_name_occurrences: 0,
            unique_local_names: 0,
            namespace_occurrences: 0,
            unique_namespaces: 0,
            value_occurrences: 0,
            unique_values: 0,
            resource_occurrences: 0,
            unique_resources: 0,
        };
        let mut local_names = HashSet::new();
        let mut namespaces = HashSet::new();
        let mut values = HashSet::new();
        let mut resources = HashSet::new();
        for node in self.nodes.iter() {
            anatomy.child_ids += node.children.capacity() * std::mem::size_of::<NodeId>();
            anatomy.live_child_ids += node.children.len() * std::mem::size_of::<NodeId>();
            anatomy.attribute_ids += node.attributes.capacity() * std::mem::size_of::<NodeId>();
            anatomy.live_attribute_ids += node.attributes.len() * std::mem::size_of::<NodeId>();
            if let Some(name) = &node.name {
                anatomy.expanded_name_locals += name.local.capacity();
                anatomy.local_name_occurrences += 1;
                local_names.insert(name.local.as_str());
                if let Some(namespace) = &name.namespace {
                    anatomy.expanded_name_namespaces += namespace.capacity();
                    anatomy.namespace_occurrences += 1;
                    namespaces.insert(namespace.as_str());
                }
            }
            anatomy.prefixes += node.prefix.as_ref().map_or(0, String::capacity);
            if let Some(value) = &node.value {
                anatomy.values += value.capacity();
                anatomy.value_occurrences += 1;
                values.insert(value.as_str());
            }
            anatomy.namespace_records +=
                node.namespaces.capacity() * std::mem::size_of::<NamespaceBinding>();
            anatomy.live_namespace_records +=
                node.namespaces.len() * std::mem::size_of::<NamespaceBinding>();
            for binding in &node.namespaces {
                anatomy.namespace_prefixes += binding.prefix.as_ref().map_or(0, String::capacity);
                anatomy.namespace_uris += binding.namespace.capacity();
                anatomy.namespace_occurrences += 1;
                namespaces.insert(binding.namespace.as_str());
            }
            anatomy.location_resources += node.location.resource.capacity();
            anatomy.resource_occurrences += 1;
            resources.insert(node.location.resource.as_str());
        }
        anatomy.unique_local_names = local_names.len();
        anatomy.unique_namespaces = namespaces.len();
        anatomy.unique_values = values.len();
        anatomy.unique_resources = resources.len();
        for (value, nodes) in self.id_index.iter() {
            anatomy.id_index_keys += value.capacity();
            anatomy.id_index_nodes += nodes.capacity() * std::mem::size_of::<NodeId>();
        }
        anatomy
    }

    pub(crate) fn kind(&self, id: NodeId) -> NodeKind {
        self.nodes[id.0].kind
    }

    pub(crate) fn name(&self, id: NodeId) -> Option<&ExpandedName> {
        self.nodes[id.0].name.as_ref()
    }

    pub(crate) fn prefix(&self, id: NodeId) -> Option<&str> {
        self.nodes[id.0].prefix.as_deref()
    }

    pub(crate) fn children(&self, id: NodeId) -> &[NodeId] {
        if let Some(children) = self
            .child_overrides
            .as_ref()
            .and_then(|overrides| overrides.get(&id))
        {
            return children;
        }
        &self.nodes[id.0].children
    }

    pub(crate) fn attributes(&self, id: NodeId) -> &[NodeId] {
        &self.nodes[id.0].attributes
    }

    pub(crate) fn namespace_declarations(&self, id: NodeId) -> &[NamespaceBinding] {
        &self.nodes[id.0].namespaces
    }

    pub(crate) fn in_scope_namespaces(&self, id: NodeId) -> Vec<NamespaceBinding> {
        let mut lineage = Vec::new();
        let mut current = Some(id);
        while let Some(node) = current {
            lineage.push(node);
            current = self.parent(node);
        }

        let mut in_scope = Vec::new();
        for node in lineage.into_iter().rev() {
            for binding in self.namespace_declarations(node) {
                in_scope.retain(|candidate: &NamespaceBinding| candidate.prefix != binding.prefix);
                in_scope.push(binding.clone());
            }
        }
        in_scope
    }

    pub(crate) fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.nodes[id.0].parent
    }

    pub(crate) fn value(&self, id: NodeId) -> Option<&str> {
        self.nodes[id.0].value.as_deref()
    }

    pub(crate) fn attribute_string_value_controlled(
        &self,
        id: NodeId,
        control: &mut InvocationControl,
    ) -> Result<Option<&str>, ControlFailure> {
        control.charge(WorkDomain::XdmStringValueNode, 1)?;
        let node = &self.nodes[id.0];
        Ok((node.kind == NodeKind::Attribute)
            .then_some(node.value.as_deref())
            .flatten())
    }

    pub(crate) fn location(&self, id: NodeId) -> &SourceLocation {
        &self.nodes[id.0].location
    }

    pub(crate) fn document_order(&self, id: NodeId) -> usize {
        self.nodes[id.0]
            .document_order
            .expect("owned XDM nodes have assigned document order")
    }

    pub(crate) fn string_value(&self, id: NodeId) -> String {
        let mut control = InvocationControl::unbounded();
        self.string_value_controlled(id, &mut control)
            .expect("unbounded private control cannot reject string-value work")
    }

    pub(crate) fn string_value_controlled(
        &self,
        id: NodeId,
        control: &mut InvocationControl,
    ) -> Result<String, ControlFailure> {
        let mut value = String::new();
        self.visit_string_value_controlled(id, control, &mut |part, _| {
            value.push_str(part);
            Ok::<_, std::convert::Infallible>(())
        })
        .map_err(|failure| match failure {
            StringValueVisitFailure::Control(failure) => failure,
            StringValueVisitFailure::Sink(never) => match never {},
        })?;
        Ok(value)
    }

    pub(crate) fn string_value_equals_controlled(
        &self,
        id: NodeId,
        expected: &str,
        control: &mut InvocationControl,
    ) -> Result<bool, ControlFailure> {
        // Preserve full traversal accounting even after the first mismatch.
        let mut remaining = Some(expected);
        self.visit_string_value_controlled(id, control, &mut |part, _| {
            remaining = remaining.and_then(|tail| tail.strip_prefix(part));
            Ok::<_, std::convert::Infallible>(())
        })
        .map_err(|failure| match failure {
            StringValueVisitFailure::Control(failure) => failure,
            StringValueVisitFailure::Sink(never) => match never {},
        })?;
        Ok(remaining == Some(""))
    }

    pub(crate) fn visit_string_value_controlled<SinkFailure>(
        &self,
        id: NodeId,
        control: &mut InvocationControl,
        sink: &mut impl FnMut(&str, &mut InvocationControl) -> Result<(), SinkFailure>,
    ) -> Result<(), StringValueVisitFailure<SinkFailure>> {
        control
            .charge(WorkDomain::XdmStringValueNode, 1)
            .map_err(StringValueVisitFailure::Control)?;
        let node = &self.nodes[id.0];
        match node.kind {
            NodeKind::Text
            | NodeKind::Attribute
            | NodeKind::Comment
            | NodeKind::ProcessingInstruction => {
                if let Some(value) = node.value.as_deref() {
                    sink(value, control).map_err(StringValueVisitFailure::Sink)?;
                }
            }
            NodeKind::Document | NodeKind::Element => {
                for child in self.children(id) {
                    self.visit_descendant_text_controlled(*child, control, sink)?;
                }
            }
        }
        Ok(())
    }

    fn visit_descendant_text_controlled<SinkFailure>(
        &self,
        id: NodeId,
        control: &mut InvocationControl,
        sink: &mut impl FnMut(&str, &mut InvocationControl) -> Result<(), SinkFailure>,
    ) -> Result<(), StringValueVisitFailure<SinkFailure>> {
        control
            .charge(WorkDomain::XdmStringValueNode, 1)
            .map_err(StringValueVisitFailure::Control)?;
        let node = &self.nodes[id.0];
        match node.kind {
            NodeKind::Text => {
                if let Some(value) = node.value.as_deref() {
                    sink(value, control).map_err(StringValueVisitFailure::Sink)?;
                }
            }
            NodeKind::Document | NodeKind::Element => {
                for child in self.children(id) {
                    self.visit_descendant_text_controlled(*child, control, sink)?;
                }
            }
            NodeKind::Attribute | NodeKind::Comment | NodeKind::ProcessingInstruction => {}
        }
        Ok(())
    }
}

pub(crate) fn is_xml_whitespace_only(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
}

fn event_span(event: &OwnedXmlEvent) -> Range<usize> {
    match event {
        OwnedXmlEvent::Start { span, .. }
        | OwnedXmlEvent::End { span, .. }
        | OwnedXmlEvent::Text { span, .. }
        | OwnedXmlEvent::Comment { span, .. }
        | OwnedXmlEvent::ProcessingInstruction { span, .. } => span.clone(),
    }
}

#[cfg(test)]
mod tests {
    use crate::xml::quick_xml_experiment::{ParseLimits, parse_document};

    use super::{Document, NodeKind};

    const LIMITS: ParseLimits = ParseLimits {
        max_events: 256,
        max_depth: 32,
    };

    #[test]
    fn golden_source_becomes_an_owned_document_with_identity_order_and_provenance() {
        let input = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../corpus/golden/hello/input.xml"
        ))
        .to_vec();
        let parsed = parse_document("golden:hello/input.xml", &input, LIMITS)
            .expect("golden source should parse");
        drop(input);

        let document = Document::from_parsed(parsed).expect("owned XDM should build");
        let greeting = document.nodes[document.root.0].children[0];
        let name = document.nodes[greeting.0]
            .children
            .iter()
            .copied()
            .find(|id| {
                document.nodes[id.0].kind == NodeKind::Element
                    && document.nodes[id.0]
                        .name
                        .as_ref()
                        .map(|name| name.local.as_str())
                        == Some("name")
            })
            .expect("name element should exist");

        assert_ne!(greeting, name);
        assert!(document.nodes[greeting.0].document_order < document.nodes[name.0].document_order);
        assert_eq!(document.parent(name), Some(greeting));
        assert_eq!(document.string_value(name), "FastXSLT");
        assert_eq!(
            document.nodes[name.0].location.resource,
            "golden:hello/input.xml"
        );
        assert!(!document.nodes[name.0].location.span.is_empty());
    }

    #[test]
    fn equal_nodes_keep_distinct_identity_and_attributes_are_not_children() {
        let parsed = parse_document(
            "memory:identity.xml",
            b"<root><same value='x'/><same value='x'/></root>",
            LIMITS,
        )
        .expect("identity fixture should parse");
        let document = Document::from_parsed(parsed).expect("owned XDM should build");
        let root = document.nodes[document.root.0].children[0];
        let elements: Vec<_> = document.nodes[root.0]
            .children
            .iter()
            .copied()
            .filter(|id| document.nodes[id.0].kind == NodeKind::Element)
            .collect();

        assert_ne!(elements[0], elements[1]);
        assert_eq!(document.nodes[elements[0].0].attributes.len(), 1);
        assert!(document.nodes[elements[0].0].children.is_empty());
        assert_eq!(
            document.string_value(document.nodes[elements[0].0].attributes[0]),
            "x"
        );
    }

    #[test]
    fn adjacent_text_and_references_coalesce_without_losing_semantics() {
        let parsed = parse_document(
            "memory:text.xml",
            b"<root>one&amp;<![CDATA[two]]>three</root>",
            LIMITS,
        )
        .expect("text fixture should parse");
        let document = Document::from_parsed(parsed).expect("owned XDM should build");
        let root = document.nodes[document.root.0].children[0];

        assert_eq!(document.nodes[root.0].children.len(), 1);
        assert_eq!(document.string_value(root), "one&twothree");
    }

    #[test]
    fn namespace_declarations_remain_owned_separately_from_attributes() {
        let parsed = parse_document(
            "memory:namespaces.xml",
            b"<root xmlns:p='urn:p' value='x'><child xmlns:q='urn:q'/></root>",
            LIMITS,
        )
        .expect("namespace fixture should parse");
        let document = Document::from_parsed(parsed).expect("owned XDM should build");
        let root = document.children(document.document_node())[0];
        let child = document.children(root)[0];

        assert_eq!(document.attributes(root).len(), 1);
        assert_eq!(document.namespace_declarations(root).len(), 1);
        assert_eq!(
            document.namespace_declarations(root)[0].prefix.as_deref(),
            Some("p")
        );
        assert_eq!(document.namespace_declarations(root)[0].namespace, "urn:p");
        assert_eq!(
            document.namespace_declarations(child)[0].prefix.as_deref(),
            Some("q")
        );
        assert_eq!(
            document.capacity_anatomy().total_capacity_bytes(),
            document.owned_capacity_bytes()
        );
    }

    #[cfg(feature = "allocation-observation")]
    #[test]
    #[ignore = "release-mode prepared-XDM retained-field anatomy and allocation probe"]
    fn measure_prepared_xdm_capacity_anatomy() {
        use std::fmt::Write as _;

        const ITEM_COUNT: usize = 1_000;
        let mut xml = String::from("<catalog xmlns:p='urn:items'>");
        for _ in 0..ITEM_COUNT {
            xml.push_str("<p:item p:code='same'>shared text</p:item>");
        }
        xml.push_str("</catalog>");
        let parsed = parse_document(
            "memory:prepared-xdm-anatomy.xml",
            xml.as_bytes(),
            ParseLimits {
                max_events: ITEM_COUNT * 3 + 2,
                max_depth: 3,
            },
        )
        .expect("representative repeated-name source should parse");
        let mut document = None;
        let allocations = allocation_counter::measure(|| {
            document = Some(Document::from_parsed(parsed).expect("prepared XDM should build"));
        });
        let document = document.expect("measurement retains the prepared XDM");
        let anatomy = document.capacity_anatomy();

        assert_eq!(document.node_count(), ITEM_COUNT * 3 + 2);
        assert_eq!(
            anatomy.total_capacity_bytes(),
            document.owned_capacity_bytes()
        );
        assert_eq!(anatomy.resource_occurrences, document.node_count());
        assert_eq!(anatomy.unique_resources, 1);
        assert!(anatomy.local_name_occurrences > anatomy.unique_local_names);
        assert!(anatomy.namespace_occurrences > anatomy.unique_namespaces);
        assert!(anatomy.value_occurrences > anatomy.unique_values);

        let mut observation = String::new();
        write!(
            observation,
            "items={ITEM_COUNT} source_bytes={} nodes={} anatomy={anatomy:?} total_capacity_bytes={} allocator_requested={allocations:?}",
            xml.len(),
            document.node_count(),
            anatomy.total_capacity_bytes()
        )
        .expect("write anatomy observation");
        println!("{observation}");
    }

    #[test]
    fn element_prefixes_remain_distinct_from_expanded_name_identity() {
        let parsed = parse_document(
            "memory:prefixes.xml",
            b"<root xmlns:one='urn:same' xmlns:two='urn:same'><one:item one:code='a'/><two:item two:code='b'/></root>",
            LIMITS,
        )
        .expect("prefix fixture should parse");
        let document = Document::from_parsed(parsed).expect("owned XDM should build");
        let root = document.children(document.document_node())[0];
        let children = document.children(root);

        assert_eq!(document.name(children[0]), document.name(children[1]));
        assert_eq!(document.prefix(children[0]), Some("one"));
        assert_eq!(document.prefix(children[1]), Some("two"));
        let first_attribute = document.attributes(children[0])[0];
        let second_attribute = document.attributes(children[1])[0];
        assert_eq!(
            document.name(first_attribute),
            document.name(second_attribute)
        );
        assert_eq!(document.prefix(first_attribute), Some("one"));
        assert_eq!(document.prefix(second_attribute), Some("two"));
    }

    #[test]
    fn controlled_string_value_sink_preserves_fragment_order_without_an_intermediate_value() {
        let parsed = parse_document(
            "memory:string-value-parts.xml",
            b"<root>one<part>two</part>three</root>",
            LIMITS,
        )
        .expect("fragment fixture should parse");
        let document = Document::from_parsed(parsed).expect("owned XDM should build");
        let root = document.nodes[document.root.0].children[0];
        let mut control = crate::execution_control_experiment::InvocationControl::unbounded();
        let mut fragments = Vec::new();

        document
            .visit_string_value_controlled(root, &mut control, &mut |part, _| {
                fragments.push(part.to_owned());
                Ok::<_, std::convert::Infallible>(())
            })
            .expect("unbounded fragment sink should succeed");

        assert_eq!(fragments, ["one", "two", "three"]);
        assert_eq!(fragments.concat(), document.string_value(root));
    }

    #[test]
    fn container_string_values_exclude_comments_and_processing_instructions() {
        let parsed = parse_document(
            "memory:string-value-node-kinds.xml",
            b"<root>one<!--comment--><?target instruction?><part>two</part>three</root>",
            LIMITS,
        )
        .expect("node-kind fixture should parse");
        let document = Document::from_parsed(parsed).expect("owned XDM should build");
        let root = document.nodes[document.root.0].children[0];
        let comment = document.nodes[root.0]
            .children
            .iter()
            .copied()
            .find(|node| document.kind(*node) == NodeKind::Comment)
            .expect("comment node");
        let instruction = document.nodes[root.0]
            .children
            .iter()
            .copied()
            .find(|node| document.kind(*node) == NodeKind::ProcessingInstruction)
            .expect("processing-instruction node");

        assert_eq!(
            document.string_value(document.document_node()),
            "onetwothree"
        );
        assert_eq!(document.string_value(root), "onetwothree");
        assert_eq!(document.string_value(comment), "comment");
        assert_eq!(document.string_value(instruction), "instruction");
    }

    #[test]
    fn derived_strip_all_reference_preserves_visible_identity_and_filters_relationships() {
        let parsed = parse_document(
            "memory:strip-reference.xml",
            b"<root>  <kept> value </kept>\n<empty/>tail</root>",
            LIMITS,
        )
        .expect("strip reference fixture should parse");
        let document = Document::from_parsed(parsed).expect("owned XDM should build");
        let root = document.children(document.document_node())[0];
        let original_children = document.children(root).to_vec();
        let kept = original_children
            .iter()
            .copied()
            .find(|node| {
                document
                    .name(*node)
                    .is_some_and(|name| name.local == "kept")
            })
            .expect("visible kept element");
        let mut control = crate::execution_control_experiment::InvocationControl::unbounded();

        let derived = document
            .derive_stripping_all_element_whitespace(&mut control)
            .expect("safe reference derivation should succeed");

        assert_eq!(derived.children(derived.document_node())[0], root);
        assert!(derived.children(root).contains(&kept));
        assert_eq!(derived.location(kept), document.location(kept));
        assert_eq!(document.children(root).len(), 5);
        assert_eq!(derived.children(root).len(), 3);
        assert_eq!(document.string_value(root), "   value \ntail");
        assert_eq!(derived.string_value(root), " value tail");
    }

    #[test]
    fn derived_strip_all_reference_is_bounded_and_cancellable() {
        let parsed = parse_document(
            "memory:strip-control.xml",
            b"<root>  <child/>  </root>",
            LIMITS,
        )
        .expect("strip control fixture should parse");
        let document = Document::from_parsed(parsed).expect("owned XDM should build");

        let mut limits = crate::execution_control_experiment::WorkLimits::unbounded();
        limits.xdm_nodes = 0;
        let mut bounded = crate::execution_control_experiment::InvocationControl::new(
            crate::execution_control_experiment::CancellationToken::new(),
            limits,
        );
        let failure = document
            .derive_stripping_all_element_whitespace(&mut bounded)
            .expect_err("zero XDM-node budget should stop reference construction");
        assert!(matches!(
            failure,
            crate::execution_control_experiment::ControlFailure::BudgetExhausted {
                domain: crate::execution_control_experiment::WorkDomain::XdmNode,
                ..
            }
        ));

        let mut cancelling = crate::execution_control_experiment::InvocationControl::unbounded()
            .cancelling_on_charge(crate::execution_control_experiment::WorkDomain::XdmNode, 0);
        let failure = document
            .derive_stripping_all_element_whitespace(&mut cancelling)
            .expect_err("cancellation should stop reference construction");
        assert_eq!(
            failure,
            crate::execution_control_experiment::ControlFailure::Cancelled {
                domain: crate::execution_control_experiment::WorkDomain::XdmNode,
            }
        );
    }
}
