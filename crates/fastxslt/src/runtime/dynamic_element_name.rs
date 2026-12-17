//! Runtime `QName` resolution for path-valued computed-element names.

use std::sync::Arc;

use crate::execution_control_experiment::InvocationControl;
use crate::xdm::owned_tree_experiment::SourceLocation;
use crate::xml::quick_xml_experiment::{ExpandedName, NamespaceBinding};
use crate::xpath::path_experiment::{LocationPath, evaluate_location_path_controlled};
use crate::xslt::golden_semantics_experiment::{DynamicElementName, DynamicNamespaceValue};

use super::runtime_context::{RuntimeVariables, SequenceInputs};
use super::{
    ExecutionFailure, FailureCategory, SequenceContext, control_failure, failure_at,
    required_source_context,
};

#[derive(Clone, Copy)]
pub(super) struct DynamicElementNameRequest<'a> {
    pub(super) xslt10_compatibility: bool,
    pub(super) name: &'a DynamicElementName,
    pub(super) variables: &'a RuntimeVariables,
    pub(super) namespace_override: Option<&'a DynamicNamespaceValue>,
    pub(super) static_namespaces: &'a [NamespaceBinding],
    pub(super) location: &'a SourceLocation,
}

pub(super) fn resolve_dynamic_element_name(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    request: DynamicElementNameRequest<'_>,
    control: &mut InvocationControl,
) -> Result<(ExpandedName, Arc<[NamespaceBinding]>), ExecutionFailure> {
    let lexical = match request.name {
        DynamicElementName::Literal(value) => value.clone(),
        DynamicElementName::Path(path) => path_name_value(inputs, execution, path, control)?,
        DynamicElementName::SourceVariablePath { variable, path } => {
            super::dynamic_attribute_name::source_variable_path_name_value(
                inputs,
                request.variables,
                variable,
                path,
                request.location,
                control,
            )?
        }
        DynamicElementName::FocusPosition { prefix, suffix } => {
            format!("{prefix}{}{suffix}", execution.focus_position)
        }
        DynamicElementName::VariableAvt(parts) => {
            super::dynamic_attribute_name::variable_avt_value(
                inputs,
                request.variables,
                parts,
                execution.focus_position,
                request.location,
                control,
            )?
        }
    };
    let namespace_override =
        resolve_dynamic_element_namespace(inputs, execution, request.namespace_override, control)?;
    resolve_lexical_element_name(
        &lexical,
        namespace_override.as_deref(),
        request.static_namespaces,
        request.xslt10_compatibility,
        request.location,
        inputs.request_id,
    )
}

pub(super) fn resolve_dynamic_element_namespace(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    namespace: Option<&DynamicNamespaceValue>,
    control: &mut InvocationControl,
) -> Result<Option<String>, ExecutionFailure> {
    namespace
        .map(|namespace| match namespace {
            DynamicNamespaceValue::Static(value) => Ok(value.clone()),
            DynamicNamespaceValue::Path(path) => path_name_value(inputs, execution, path, control),
        })
        .transpose()
}

fn path_name_value(
    inputs: &SequenceInputs<'_>,
    execution: SequenceContext<'_>,
    path: &LocationPath,
    control: &mut InvocationControl,
) -> Result<String, ExecutionFailure> {
    let (source, context) = required_source_context(inputs, execution.node)?;
    let selected = evaluate_location_path_controlled(source, context, path, control)
        .map_err(|failure| control_failure(failure, inputs.request_id))?;
    Ok(selected
        .first()
        .map(|node| source.string_value(*node))
        .unwrap_or_default())
}

/// Static `QName` expansion for `xsl:element` when no namespace AVT is present.
pub(super) fn element_namespace(
    prefix: Option<&str>,
    bindings: &[NamespaceBinding],
) -> Option<String> {
    if prefix == Some("xml") {
        return Some("http://www.w3.org/XML/1998/namespace".to_owned());
    }
    bindings
        .iter()
        .find(|binding| binding.prefix.as_deref() == prefix)
        .filter(|binding| !binding.namespace.is_empty())
        .map(|binding| binding.namespace.clone())
}

pub(super) fn resolve_lexical_element_name(
    lexical: &str,
    namespace_override: Option<&str>,
    static_namespaces: &[NamespaceBinding],
    xslt10_compatibility: bool,
    location: &SourceLocation,
    request_id: &str,
) -> Result<(ExpandedName, Arc<[NamespaceBinding]>), ExecutionFailure> {
    const XMLNS_NAMESPACE: &str = "http://www.w3.org/2000/xmlns/";
    if namespace_override == Some(XMLNS_NAMESPACE) {
        return Err(dynamic_name_failure(
            "XTDE0835",
            "xsl:element cannot construct a name in the reserved xmlns namespace",
            location,
            request_id,
        ));
    }
    let (prefix, local) = match lexical.split_once(':') {
        Some((prefix, local))
            if is_ascii_ncname(prefix) && is_ascii_ncname(local) && !local.contains(':') =>
        {
            (Some(prefix), local)
        }
        None if is_ascii_ncname(lexical) => (None, lexical),
        _ => {
            return Err(dynamic_name_failure(
                "XTDE0820",
                "xsl:element name AVT did not produce a lexical QName",
                location,
                request_id,
            ));
        }
    };
    if xslt10_compatibility && let Some(namespace) = namespace_override {
        const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
        let prefix = if namespace == XML_NAMESPACE {
            Some("xml")
        } else {
            prefix.filter(|prefix| !matches!(*prefix, "xml" | "xmlns"))
        };
        let namespaces: Arc<[NamespaceBinding]> = if namespace.is_empty() {
            Arc::from([])
        } else {
            Arc::from([NamespaceBinding {
                prefix: prefix.map(str::to_owned),
                namespace: namespace.to_owned(),
            }])
        };
        return Ok((
            ExpandedName {
                namespace: (!namespace.is_empty()).then(|| namespace.to_owned()),
                local: local.to_owned(),
            },
            namespaces,
        ));
    }
    let namespace = match namespace_override {
        Some("") if prefix.is_some() => {
            return Err(dynamic_name_failure(
                "XTDE0835",
                "a prefixed xsl:element name cannot use an empty namespace",
                location,
                request_id,
            ));
        }
        Some("") => None,
        Some(namespace) => Some(namespace.to_owned()),
        None => element_namespace(prefix, static_namespaces),
    };
    if prefix.is_some() && namespace.is_none() {
        return Err(dynamic_name_failure(
            "XTDE0830",
            "xsl:element dynamic name uses an unbound prefix",
            location,
            request_id,
        ));
    }
    let namespaces: Arc<[NamespaceBinding]> = match (prefix, namespace.as_deref()) {
        (Some(prefix), Some(namespace)) => Arc::from([NamespaceBinding {
            prefix: Some(prefix.to_owned()),
            namespace: namespace.to_owned(),
        }]),
        (None, Some(namespace)) => Arc::from([NamespaceBinding {
            prefix: None,
            namespace: namespace.to_owned(),
        }]),
        _ => Arc::from([]),
    };
    Ok((
        ExpandedName {
            namespace,
            local: local.to_owned(),
        },
        namespaces,
    ))
}

fn dynamic_name_failure(
    code: &'static str,
    detail: &'static str,
    location: &SourceLocation,
    request_id: &str,
) -> ExecutionFailure {
    failure_at(
        code,
        FailureCategory::Invalid,
        Some(request_id),
        location.clone(),
        detail,
    )
}

fn is_ascii_ncname(value: &str) -> bool {
    crate::xml::names::is_ncname(value)
}
