//! Compiles template invocation, arguments, selection, and mode controls.

use crate::xdm::owned_tree_experiment::{Document, NodeId, NodeKind, SourceLocation};
use crate::xpath::path_experiment::{
    parse_location_path, parse_qualified_child_path, parse_xslt10_location_path,
    strip_enclosing_path_parentheses,
};
use crate::xslt::golden_semantics_experiment::{
    ApplySelection, Instruction, NodeTest, TemplateArgument, TemplateArgumentValue,
    Xslt10ApplyUnionPart, Xslt10ContentArgument, Xslt10ContentTextBinding,
};

use super::super::normalize_variable_qname;
use super::super::variable_filtered_path_compiler::parse as parse_variable_filtered_path;
use super::value_expression_compiler::{
    compile_template_argument_binary_numeric, compile_value_expression, compile_xslt10_concat,
    compile_xslt10_sum_path, compile_xslt10_variable_path,
    parse_xslt10_variable_position_selection,
};
use super::{
    CompileFailure, effective_default_mode, effective_xpath_default_namespace,
    ensure_no_meaningful_children, ensure_only_attributes, invalid, is_ascii_ncname,
    is_xslt_element, map_path_failure, meaningful_children, normalize_named_template_name,
    optional_attribute, required_attribute, split_top_level_union, unsupported,
    uses_xslt10_compatibility, xpath_string_literal,
};

pub(super) fn compile_apply_imports(
    document: &Document,
    element: NodeId,
) -> Result<Instruction, CompileFailure> {
    ensure_only_attributes(document, element, &[], "xsl:apply-imports")?;
    Ok(Instruction::ApplyImports {
        arguments: compile_with_params(document, element, "xsl:apply-imports", false)?,
        location: document.location(element).clone(),
    })
}

pub(super) fn compile_apply_templates(
    document: &Document,
    element: NodeId,
) -> Result<Instruction, CompileFailure> {
    compile_apply_templates_with_selection(document, element, &mut parse_apply_selection)
}

pub(super) fn compile_apply_templates_with_selection(
    document: &Document,
    element: NodeId,
    lower_selection: &mut impl FnMut(
        &Document,
        NodeId,
        &str,
        SourceLocation,
    ) -> Result<ApplySelection, CompileFailure>,
) -> Result<Instruction, CompileFailure> {
    compile_apply_templates_with_lowerers(
        document,
        element,
        lower_selection,
        &mut super::compile_sort_keys,
    )
}

pub(super) fn compile_apply_templates_with_sorts(
    document: &Document,
    element: NodeId,
    lower_sorts: &mut impl FnMut(
        &Document,
        NodeId,
    ) -> Result<
        (
            Vec<crate::xslt::golden_semantics_experiment::SortKey>,
            Vec<NodeId>,
        ),
        CompileFailure,
    >,
) -> Result<Instruction, CompileFailure> {
    compile_apply_templates_with_lowerers(
        document,
        element,
        &mut parse_apply_selection,
        lower_sorts,
    )
}

pub(super) fn compile_apply_templates_with_lowerers(
    document: &Document,
    element: NodeId,
    lower_selection: &mut impl FnMut(
        &Document,
        NodeId,
        &str,
        SourceLocation,
    ) -> Result<ApplySelection, CompileFailure>,
    lower_sorts: &mut impl FnMut(
        &Document,
        NodeId,
    ) -> Result<
        (
            Vec<crate::xslt::golden_semantics_experiment::SortKey>,
            Vec<NodeId>,
        ),
        CompileFailure,
    >,
) -> Result<Instruction, CompileFailure> {
    ensure_only_attributes(
        document,
        element,
        &["select", "mode", "default-mode"],
        "xsl:apply-templates",
    )?;
    let location = document.location(element).clone();
    let (sorts, sort_nodes) = lower_sorts(document, element)?;
    let select = optional_attribute(document, element, None, "select")
        .map(|expression| lower_selection(document, element, expression, location.clone()))
        .transpose()?;
    if matches!(
        select,
        Some(
            ApplySelection::Xslt10SourceDocumentsDescendants { .. }
                | ApplySelection::Xslt10SourceDocumentsChildren { .. }
                | ApplySelection::Xslt10SourceDocumentsPath { .. }
        )
    ) && sorts.iter().any(|sort| {
        !matches!(
            select,
            Some(ApplySelection::Xslt10SourceDocumentsDescendants { .. })
        ) || !matches!(
            sort.select,
            crate::xslt::golden_semantics_experiment::SortSelect::Xslt10PathSubstringAfter { .. }
        )
    }) {
        return Err(unsupported(
            "FXXP1003",
            "the admitted multi-document apply-templates slice sorts only by substring-after(.)",
            document.location(element),
        ));
    }
    let mode = match optional_attribute(document, element, None, "mode") {
        Some("#unnamed") => None,
        Some(mode) => Some(parse_apply_mode(document, element, mode)?),
        None => compile_effective_default_mode(document, element)?,
    };
    Ok(Instruction::ApplyTemplates {
        select,
        sorts,
        mode,
        arguments: compile_with_params_excluding(
            document,
            element,
            "xsl:apply-templates",
            false,
            &sort_nodes,
        )?,
        location,
    })
}

fn compile_effective_default_mode(
    document: &Document,
    element: NodeId,
) -> Result<Option<String>, CompileFailure> {
    match effective_default_mode(document, element) {
        Some("#unnamed") | None => Ok(None),
        Some(mode) => parse_mode(document, element, mode).map(Some),
    }
}

pub(super) fn compile_with_params(
    document: &Document,
    parent: NodeId,
    parent_label: &str,
    allow_fallback: bool,
) -> Result<Vec<TemplateArgument>, CompileFailure> {
    compile_with_params_excluding(document, parent, parent_label, allow_fallback, &[])
}

fn compile_with_params_excluding(
    document: &Document,
    parent: NodeId,
    parent_label: &str,
    allow_fallback: bool,
    excluded: &[NodeId],
) -> Result<Vec<TemplateArgument>, CompileFailure> {
    let mut arguments = Vec::new();
    for child in meaningful_children(document, parent) {
        if excluded.contains(&child) {
            continue;
        }
        if allow_fallback && is_xslt_element(document, child, "fallback") {
            ensure_only_attributes(document, child, &[], "xsl:fallback")?;
            continue;
        }
        if !is_xslt_element(document, child, "with-param") {
            return Err(invalid(
                "XTSE0010",
                format!("{parent_label} permits only xsl:with-param children"),
                document.location(child),
            ));
        }
        ensure_only_attributes(document, child, &["name", "select", "as"], "xsl:with-param")?;
        let lexical_name = required_attribute(document, child, None, "name")?;
        let argument_name = normalize_template_argument_name(document, child, lexical_name)?;
        if arguments
            .iter()
            .any(|argument: &TemplateArgument| argument.name == argument_name)
        {
            return Err(invalid(
                "FXST0013",
                format!("invalid or duplicate template argument: {lexical_name}"),
                document.location(child),
            ));
        }
        let value = if let Some(select) = optional_attribute(document, child, None, "select") {
            ensure_no_meaningful_children(document, child, "xsl:with-param")?;
            compile_selected_argument_value(document, child, select)?
        } else if let Some(sequence_type) = optional_attribute(document, child, None, "as") {
            compile_typed_argument(document, child, sequence_type)?
        } else {
            compile_content_argument_value(document, child)?
        };
        arguments.push(TemplateArgument {
            name: argument_name,
            value,
            location: document.location(child).clone(),
        });
    }
    Ok(arguments)
}

fn compile_typed_argument(
    document: &Document,
    element: NodeId,
    sequence_type: &str,
) -> Result<TemplateArgumentValue, CompileFailure> {
    let trimmed = sequence_type.trim();
    let optional = trimmed.ends_with('?');
    let item = trimmed.strip_suffix('?').unwrap_or(trimmed);
    let Some((prefix, local)) = item
        .split_once(':')
        .map(|(prefix, local)| (prefix.trim(), local.trim()))
    else {
        return Err(unsupported(
            "FXST1033",
            "the private typed xsl:with-param slice supports xs:string and xs:string?",
            document.location(element),
        ));
    };
    if local != "string"
        || namespace_for_prefix(document, element, prefix)
            != Some("http://www.w3.org/2001/XMLSchema")
    {
        return Err(unsupported(
            "FXST1033",
            "the private typed xsl:with-param slice supports xs:string and xs:string?",
            document.location(element),
        ));
    }
    if meaningful_children(document, element).is_empty() {
        return if optional {
            Ok(TemplateArgumentValue::EmptySequence)
        } else {
            Err(invalid(
                "XTTE0590",
                "an empty xsl:with-param constructor does not satisfy xs:string",
                document.location(element),
            ))
        };
    }
    match compile_content_argument_value(document, element)? {
        TemplateArgumentValue::Text(value) => Ok(TemplateArgumentValue::Text(value)),
        TemplateArgumentValue::Xslt10ConstructedContent(nodes) => {
            Ok(TemplateArgumentValue::ConstructedString(nodes))
        }
        _ => Err(unsupported(
            "FXST1033",
            "the private typed xs:string xsl:with-param slice supports literal constructed content",
            document.location(element),
        )),
    }
}

fn compile_selected_argument_value(
    document: &Document,
    element: NodeId,
    select: &str,
) -> Result<TemplateArgumentValue, CompileFailure> {
    // A complete string literal retains its XPath type even when its contents
    // could be folded as a number inside an arithmetic expression.
    if let Some(value) = xpath_string_literal(select.trim_matches([' ', '\t', '\r', '\n'])) {
        return Ok(TemplateArgumentValue::Text(value.to_owned()));
    }
    if let Some(value) = compile_xslt10_concat_argument(document, element, select)? {
        return Ok(value);
    }
    if let Some(expression) = compile_template_argument_binary_numeric(
        document,
        element,
        select,
        document.location(element),
    ) {
        return Ok(TemplateArgumentValue::BinaryNumeric(Box::new(expression)));
    }
    if let Some((variable, path)) =
        compile_xslt10_variable_path(document, element, select, document.location(element))?
    {
        return Ok(TemplateArgumentValue::SourceVariablePath { variable, path });
    }
    if uses_xslt10_compatibility(document, element)
        && let Some(variable) = select
            .trim()
            .strip_prefix("string(")
            .and_then(|argument| argument.strip_suffix(')'))
            .map(str::trim)
            .and_then(|argument| argument.strip_prefix('$'))
    {
        let variable = normalize_variable_qname(document, element, variable).map_err(|_| {
            invalid(
                "FXXP0002",
                format!("invalid variable reference: {select}"),
                document.location(element),
            )
        })?;
        return Ok(TemplateArgumentValue::Xslt10VariableString(variable));
    }
    if let Some(variable) = select.strip_prefix('$') {
        let variable = if uses_xslt10_compatibility(document, element) {
            normalize_variable_qname(document, element, variable).map_err(|_| {
                invalid(
                    "FXXP0002",
                    format!("invalid variable reference: {select}"),
                    document.location(element),
                )
            })?
        } else {
            if !is_ascii_ncname(variable) {
                return Err(invalid(
                    "FXXP0002",
                    format!("invalid variable reference: {select}"),
                    document.location(element),
                ));
            }
            variable.to_owned()
        };
        return Ok(TemplateArgumentValue::Variable(variable));
    }
    if let Some(value) = compile_immediate_argument_value(document, element, select) {
        return Ok(value);
    }
    if select.trim().starts_with("count(")
        && crate::xpath::path_experiment::qualified_nodes::recognizes_namespace_axis(select)
        && let super::ValueExpression::NamespacePathScalar {
            path,
            kind: crate::xslt::golden_semantics_experiment::NamespaceScalarKind::Count,
            ..
        } = super::namespace_focus_compiler::compile_scalar(
            select,
            document.location(element),
            uses_xslt10_compatibility(document, element),
        )?
    {
        return Ok(TemplateArgumentValue::NamespaceCount(path));
    }
    if let Some(value) = compile_xslt10_argument_path_union_count(document, element, select)? {
        return Ok(value);
    }
    if let Some(path) =
        compile_xslt10_sum_path(document, element, select, document.location(element))?
    {
        return Ok(TemplateArgumentValue::Xslt10SumPath(path));
    }
    if let Some(comparison) = compile_source_path_string_comparison(document, element, select)? {
        return Ok(comparison);
    }
    parse_location_path(select, document.location(element).clone())
        .map(TemplateArgumentValue::SourcePath)
        .map_err(|_| {
            unsupported(
                "FXXP1011",
                format!("unsupported template argument expression: {select}"),
                document.location(element),
            )
        })
}

fn compile_immediate_argument_value(
    document: &Document,
    element: NodeId,
    select: &str,
) -> Option<TemplateArgumentValue> {
    if let Ok(value) = select.parse::<i64>() {
        return Some(TemplateArgumentValue::Integer(value));
    }
    match select.trim() {
        "true()" => Some(TemplateArgumentValue::Boolean(true)),
        "false()" => Some(TemplateArgumentValue::Boolean(false)),
        "position()" => Some(TemplateArgumentValue::ContextPosition),
        "last()" => Some(TemplateArgumentValue::ContextSize),
        "name()" | "name(.)" => Some(TemplateArgumentValue::ContextNodeName),
        "string-length()" | "string-length(.)" => Some(
            TemplateArgumentValue::ContextNodeStringLength(document.location(element).clone()),
        ),
        "current()" => Some(TemplateArgumentValue::CurrentSourceNode),
        _ => None,
    }
}

fn compile_xslt10_concat_argument(
    document: &Document,
    element: NodeId,
    select: &str,
) -> Result<Option<TemplateArgumentValue>, CompileFailure> {
    if !uses_xslt10_compatibility(document, element) {
        return Ok(None);
    }
    compile_xslt10_concat(document, element, select, document.location(element)).map(|expression| {
        expression.map(|value| TemplateArgumentValue::Xslt10Concat(Box::new(value)))
    })
}

fn compile_xslt10_argument_path_union_count(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<TemplateArgumentValue>, CompileFailure> {
    if !uses_xslt10_compatibility(document, element) {
        return Ok(None);
    }
    let Some(argument) = expression
        .trim()
        .strip_prefix("count(")
        .and_then(|argument| argument.strip_suffix(')'))
    else {
        return Ok(None);
    };
    let Some(alternatives) = split_top_level_union(argument) else {
        return Ok(None);
    };
    if alternatives.len() > 8 {
        return Err(unsupported(
            "FXXP1011",
            "the admitted template-argument count() union is limited to eight paths",
            document.location(element),
        ));
    }
    let alternatives = alternatives
        .into_iter()
        .map(str::trim)
        .map(|path| {
            parse_xslt10_location_path(path, document.location(element).clone())
                .map_err(map_path_failure)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(TemplateArgumentValue::Xslt10CountPathUnion(
        alternatives,
    )))
}

fn compile_source_path_string_comparison(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<TemplateArgumentValue>, CompileFailure> {
    let (left, right, equal) = if let Some((left, right)) = expression.split_once("!=") {
        (left.trim(), right.trim(), false)
    } else if let Some((left, right)) = expression.split_once('=') {
        (left.trim(), right.trim(), true)
    } else {
        return Ok(None);
    };
    if left.is_empty()
        || right.is_empty()
        || left.contains(['=', '!'])
        || right.contains(['=', '!'])
    {
        return Ok(None);
    }
    let location = document.location(element).clone();
    let left = parse_selection_path(document, element, left, location.clone())?;
    let right = parse_selection_path(document, element, right, location)?;
    Ok(Some(TemplateArgumentValue::SourcePathStringComparison {
        left,
        right: Box::new(right),
        equal,
    }))
}

pub(super) const CURRENT_NAME_CHILDREN: &str = "//*[name()=name(current())]/*";

pub(super) fn parse_apply_selection(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: SourceLocation,
) -> Result<ApplySelection, CompileFailure> {
    parse_apply_selection_with_id_compatibility(
        document,
        element,
        expression,
        location,
        uses_xslt10_compatibility(document, element),
    )
}

// Only ID lookup uses this explicit compatibility input. Other selection families
// retain their existing guards; callers must separately admit their bounded grammar.
pub(super) fn parse_apply_selection_with_id_compatibility(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: SourceLocation,
    legacy_id_lookup: bool,
) -> Result<ApplySelection, CompileFailure> {
    let expression = if uses_xslt10_compatibility(document, element) {
        strip_enclosing_path_parentheses(expression.trim())
    } else {
        expression
    };
    if uses_xslt10_compatibility(document, element)
        && expression.split_whitespace().collect::<String>() == CURRENT_NAME_CHILDREN
    {
        return Ok(ApplySelection::Xslt10ChildrenOfSameNameElementsAsCurrent);
    }
    if uses_xslt10_compatibility(document, element)
        && let Some(variable) = parse_xslt10_children_of_variable_named_elements(expression)
    {
        return Ok(ApplySelection::Xslt10ChildrenOfSameNameElementsAsVariable(
            variable,
        ));
    }
    if uses_xslt10_compatibility(document, element) {
        if let Some(selection) =
            parse_xslt10_muenchian_key_group(document, element, expression, &location)?
        {
            return Ok(selection);
        }
        if let Some(selection) =
            parse_xslt10_key_selection(document, element, expression, &location)?
        {
            return Ok(selection);
        }
    }
    if legacy_id_lookup
        && let Some(lookup) =
            super::value_expression_compiler::compile_xslt10_id_lookup(expression, &location)?
    {
        return Ok(ApplySelection::Xslt10IdLookup(Box::new(lookup)));
    }
    if let Some(selection) = compile_document_selection(document, element, expression)? {
        return Ok(selection);
    }
    if let Some(selection) = parse_apply_union(document, element, expression, &location)? {
        return Ok(selection);
    }
    if uses_xslt10_compatibility(document, element)
        && let Some(selection) =
            parse_grouped_path_union_suffix(document, element, expression, &location)?
    {
        return Ok(selection);
    }
    if let Some((start, end)) = expression.split_once(" to ").and_then(|(start, end)| {
        Some((
            start.trim().parse::<i64>().ok()?,
            end.trim().parse::<i64>().ok()?,
        ))
    }) {
        return Ok(ApplySelection::AtomicIntegerRange { start, end });
    }
    if let Some(selection) =
        parse_xslt10_path_union_position(document, element, expression, &location)?
    {
        return Ok(selection);
    }
    if let Some(selection) =
        parse_xslt10_variable_positional_selection(document, element, expression)?
    {
        return Ok(selection);
    }
    if let Some(selection) =
        parse_xslt10_variable_node_set_comparison(document, element, expression, &location)?
    {
        return Ok(selection);
    }
    if let Some(path) = parse_variable_filtered_path(expression) {
        return Ok(ApplySelection::VariableFilteredElementPath(path));
    }
    if let Some(path) = parse_source_variable_path(document, element, expression, location.clone())
    {
        return path;
    }
    if let Some(path) = parse_temporary_path(document, element, expression) {
        return path;
    }
    if let Some(variable) = expression.strip_prefix('$').and_then(|name| {
        if uses_xslt10_compatibility(document, element) {
            normalize_variable_qname(document, element, name).ok()
        } else {
            is_ascii_ncname(name).then(|| name.to_owned())
        }
    }) {
        return Ok(ApplySelection::VariableSequence(variable));
    }
    if let Some(variable) = expression
        .strip_prefix('$')
        .and_then(|value| value.strip_suffix("/*"))
        .filter(|name| is_ascii_ncname(name))
    {
        return Ok(ApplySelection::GlobalTemporaryChildren(variable.to_owned()));
    }
    let node_test = match expression {
        "comment()" => Some(NodeTest::Comment),
        "processing-instruction()" => Some(NodeTest::ProcessingInstruction),
        "node()" => Some(NodeTest::AnyNode),
        _ => None,
    };
    if let Some(node_test) = node_test {
        return Ok(ApplySelection::ChildNodes(node_test));
    }
    if is_ascii_ncname(expression) {
        if let Some(namespace) = effective_xpath_default_namespace(document, element) {
            return Ok(ApplySelection::ChildElement(expanded_name(
                Some(namespace),
                expression,
            )));
        }
    }
    if let Some(local) = expression
        .strip_prefix("//")
        .filter(|name| is_ascii_ncname(name))
    {
        if let Some(namespace) = effective_xpath_default_namespace(document, element) {
            return Ok(ApplySelection::DescendantElement(expanded_name(
                Some(namespace),
                local,
            )));
        }
    }
    if let Some(attribute) = expression
        .strip_prefix('@')
        .filter(|name| is_ascii_ncname(name))
    {
        return Ok(ApplySelection::Attribute(expanded_name(None, attribute)));
    }
    if expression == "/" {
        return parse_location_path(expression, location)
            .map(ApplySelection::LocationPath)
            .map_err(map_path_failure);
    }
    if effective_xpath_default_namespace(document, element).is_some() {
        return Err(unsupported(
            "FXST1027",
            "xpath-default-namespace on non-simple apply-templates paths is outside the private expanded-name path slice",
            &location,
        ));
    }
    parse_selection_path(document, element, expression, location).map(ApplySelection::LocationPath)
}

fn compile_document_selection(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<ApplySelection>, CompileFailure> {
    if let Some(selection) = compile_literal_document_selection(document, element, expression)? {
        return Ok(Some(selection));
    }
    if let Some(selection) = compile_literal_document_path_selection(document, element, expression)?
    {
        return Ok(Some(selection));
    }
    if uses_xslt10_compatibility(document, element) {
        return compile_source_documents_descendant_selection(document, element, expression);
    }
    Ok(None)
}

pub(super) fn compile_source_documents_descendant_selection(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<ApplySelection>, CompileFailure> {
    compile_source_documents_selection(document, element, expression, false)
}

pub(super) fn compile_source_document_root_selection(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<ApplySelection>, CompileFailure> {
    let Some(argument) = expression
        .trim()
        .strip_prefix("document(")
        .and_then(|body| body.strip_suffix(')'))
    else {
        return Ok(None);
    };
    if argument.trim().starts_with(['\'', '"']) {
        return Ok(None);
    }
    compile_source_documents_selection(document, element, expression.trim(), true)
}

fn compile_source_documents_selection(
    document: &Document,
    element: NodeId,
    expression: &str,
    allow_root: bool,
) -> Result<Option<ApplySelection>, CompileFailure> {
    let Some(argument_and_tail) = expression.strip_prefix("document(") else {
        return Ok(None);
    };
    let mut depth = 0_usize;
    let mut quote = None;
    let mut close = None;
    for (index, character) in argument_and_tail.char_indices() {
        if let Some(active) = quote {
            if character == active {
                quote = None;
            }
            continue;
        }
        match character {
            '\'' | '"' => quote = Some(character),
            '(' => depth += 1,
            ')' if depth == 0 => {
                close = Some(index);
                break;
            }
            ')' => depth -= 1,
            _ => {}
        }
    }
    let Some(close) = close else {
        return Ok(None);
    };
    let argument = argument_and_tail[..close].trim();
    if argument.is_empty() {
        return Ok(None);
    }
    let tail = &argument_and_tail[close + 1..];
    let arguments =
        crate::xpath::static_string_experiment::split_arguments(argument, 2).unwrap_or_default();
    match arguments.as_slice() {
        [references] => {
            let references =
                parse_xslt10_location_path(references.trim(), document.location(element).clone())
                    .map_err(map_path_failure)?;
            if allow_root && tail.is_empty() {
                Ok(Some(ApplySelection::Xslt10SourceDocumentsPath {
                    references,
                    path: parse_selection_path(
                        document,
                        element,
                        "/",
                        document.location(element).clone(),
                    )?,
                }))
            } else if let Some(name) = tail
                .strip_prefix("//")
                .filter(|name| !name.is_empty() && !name.contains('/'))
            {
                let name = super::super::compile_expanded_qname(
                    document,
                    element,
                    name,
                    "document() descendant name test",
                )?;
                Ok(Some(ApplySelection::Xslt10SourceDocumentsDescendants {
                    references,
                    name,
                }))
            } else if tail.starts_with('/') && tail.len() > 1 {
                Ok(Some(ApplySelection::Xslt10SourceDocumentsPath {
                    references,
                    path: parse_selection_path(
                        document,
                        element,
                        tail,
                        document.location(element).clone(),
                    )?,
                }))
            } else {
                Ok(None)
            }
        }
        [references, base] if tail == "/*" => {
            Ok(Some(ApplySelection::Xslt10SourceDocumentsChildren {
                references: parse_xslt10_location_path(
                    references.trim(),
                    document.location(element).clone(),
                )
                .map_err(map_path_failure)?,
                base: parse_xslt10_location_path(base.trim(), document.location(element).clone())
                    .map_err(map_path_failure)?,
            }))
        }
        _ => Ok(None),
    }
}

fn compile_literal_document_path_selection(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<ApplySelection>, CompileFailure> {
    let Some(argument_and_tail) = expression.strip_prefix("document(") else {
        return Ok(None);
    };
    let Some(quote) = argument_and_tail
        .chars()
        .next()
        .filter(|quote| matches!(quote, '\'' | '"'))
    else {
        return Ok(None);
    };
    let Some(closing_quote) = argument_and_tail[1..].find(quote).map(|index| index + 1) else {
        return Ok(None);
    };
    let reference = &argument_and_tail[1..closing_quote];
    let Some(tail) = argument_and_tail[closing_quote + quote.len_utf8()..]
        .strip_prefix(')')
        .filter(|tail| tail.starts_with('/') && tail.len() > 1)
    else {
        return Ok(None);
    };
    let reference = crate::xslt::golden_semantics_experiment::DocumentRootReference {
        base: document.location(element).resource.clone(),
        reference: reference.to_owned(),
        descendant_name: None,
    };
    if uses_xslt10_compatibility(document, element)
        && let Some((path, predicate)) = tail.rsplit_once("[@")
        && let Some(predicate) = predicate.strip_suffix(']')
        && let Some((attribute, variable)) = predicate.split_once("=$")
        && !path.is_empty()
        && !attribute.is_empty()
        && !variable.is_empty()
        && !attribute.contains(['=', '[', ']'])
        && !variable.contains(['=', '[', ']'])
    {
        return Ok(Some(
            ApplySelection::Xslt10LiteralDocumentVariableFilteredPath {
                reference,
                path: super::parse_copy_of_literal_document_path(document, element, path)?,
                attribute: super::super::compile_expanded_qname(
                    document,
                    element,
                    attribute,
                    "document() attribute predicate",
                )?,
                variable: normalize_variable_qname(document, element, variable)?,
            },
        ));
    }
    Ok(Some(ApplySelection::LiteralDocumentPath {
        reference,
        path: parse_selection_path(document, element, tail, document.location(element).clone())?,
    }))
}

fn parse_xslt10_muenchian_key_group(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<ApplySelection>, CompileFailure> {
    let Some(open) = expression.find('[') else {
        return Ok(None);
    };
    let Some(predicate) = expression[open + 1..].strip_suffix(']') else {
        return Ok(None);
    };
    let Some(predicate) = compact_xpath_whitespace(predicate) else {
        return Ok(None);
    };
    let key = predicate
        .strip_prefix("count(.|")
        .and_then(|value| value.strip_suffix(")=1"))
        .or_else(|| {
            predicate
                .strip_prefix("generate-id()=generate-id(")
                .and_then(|value| value.strip_suffix(')'))
        })
        .or_else(|| {
            predicate
                .strip_prefix("generate-id(")
                .and_then(|value| value.strip_suffix(")=generate-id()"))
        })
        .filter(|value| value.starts_with("key(") && value.ends_with("[1]"));
    let Some(key) = key else {
        return Ok(None);
    };
    let selection = expression[..open].trim();
    let selection = if selection.starts_with("key(") {
        crate::xslt::golden_semantics_experiment::Xslt10MuenchianSelection::KeyLookup(Box::new(
            super::value_expression_compiler::compile_xslt10_literal_key_lookup(
                document, element, selection, location,
            )?,
        ))
    } else {
        crate::xslt::golden_semantics_experiment::Xslt10MuenchianSelection::LocationPath(
            parse_selection_path(document, element, selection, location.clone())?,
        )
    };
    let first = super::value_expression_compiler::compile_xslt10_literal_key_lookup(
        document, element, key, location,
    )?;
    Ok(Some(ApplySelection::Xslt10MuenchianKeyGroup {
        selection,
        first: Box::new(first),
    }))
}

fn compact_xpath_whitespace(expression: &str) -> Option<String> {
    let mut quote = None;
    let mut compact = String::with_capacity(expression.len());
    for character in expression.chars() {
        match quote {
            Some(active) if character == active => {
                quote = None;
                compact.push(character);
            }
            None if matches!(character, '\'' | '"') => {
                quote = Some(character);
                compact.push(character);
            }
            None if character.is_ascii_whitespace() => {}
            Some(_) | None => compact.push(character),
        }
    }
    quote.is_none().then_some(compact)
}

fn parse_literal_document_selection(expression: &str) -> Option<(&str, Option<&str>, bool)> {
    let argument_and_tail = expression.strip_prefix("document(")?;
    let quote = *argument_and_tail.as_bytes().first()?;
    if !matches!(quote, b'\'' | b'"') {
        return None;
    }
    let closing_quote = argument_and_tail.as_bytes()[1..]
        .iter()
        .position(|byte| *byte == quote)?
        + 1;
    let reference = &argument_and_tail[1..closing_quote];
    let tail = argument_and_tail[closing_quote + 1..].strip_prefix(')')?;
    let (child, descendant) = if tail.is_empty() {
        (None, false)
    } else if let Some(descendant) = tail.strip_prefix("//") {
        if !descendant.is_empty() && !descendant.contains('/') {
            (Some(descendant), true)
        } else {
            return None;
        }
    } else {
        let child = tail.strip_prefix('/')?;
        if child == "*" || is_ascii_ncname(child) {
            (Some(child), false)
        } else {
            return None;
        }
    };
    Some((reference, child, descendant))
}

fn compile_literal_document_selection(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<ApplySelection>, CompileFailure> {
    let Some((reference, child, descendant)) = parse_literal_document_selection(expression) else {
        return Ok(None);
    };
    let descendant_name = descendant
        .then(|| {
            super::super::compile_expanded_qname(
                document,
                element,
                child.expect("descendant has a name"),
                "document() descendant name test",
            )
        })
        .transpose()?;
    let reference = crate::xslt::golden_semantics_experiment::DocumentRootReference {
        base: document.location(element).resource.clone(),
        reference: reference.to_owned(),
        descendant_name: descendant_name.clone(),
    };
    Ok(Some(match (child, descendant) {
        (Some(_), true) => ApplySelection::LiteralDocumentDescendants {
            reference,
            name: descendant_name.expect("descendant selection has an expanded name"),
        },
        (None, false) => ApplySelection::LiteralDocumentRoot(reference),
        (Some("*"), false) => ApplySelection::LiteralDocumentChildren {
            reference,
            name: None,
        },
        (Some(local), false) => ApplySelection::LiteralDocumentChildren {
            reference,
            name: Some(expanded_name(None, local)),
        },
        (None, true) => unreachable!("descendant selection requires a name"),
    }))
}

fn parse_xslt10_children_of_variable_named_elements(expression: &str) -> Option<String> {
    let expression = expression.trim();
    let variable = expression
        .strip_prefix("//*[name()")?
        .trim_start()
        .strip_prefix('=')?
        .trim_start()
        .strip_prefix('$')?
        .strip_suffix("/*")?
        .strip_suffix(']')?
        .trim();
    is_ascii_ncname(variable).then(|| variable.to_owned())
}

fn parse_apply_union(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<ApplySelection>, CompileFailure> {
    let Some(alternatives) = split_top_level_union(expression) else {
        return Ok(None);
    };
    let mut variable = None;
    let mut paths = Vec::new();
    for alternative in alternatives.into_iter().map(str::trim) {
        if alternative.is_empty() {
            return Err(invalid(
                "XPST0003",
                "xsl:apply-templates path union contains an empty alternative",
                location,
            ));
        }
        if let Some(name) = alternative
            .strip_prefix('$')
            .filter(|name| is_ascii_ncname(name))
        {
            if let Some(existing) = variable.as_deref() {
                if existing != name {
                    return Err(unsupported(
                        "FXXP1001",
                        "xsl:apply-templates union supports at most one distinct source-node variable",
                        location,
                    ));
                }
            } else {
                variable = Some(name.to_owned());
            }
        } else {
            paths.push(parse_selection_path(
                document,
                element,
                alternative,
                location.clone(),
            )?);
        }
    }
    Ok(Some(if let Some(variable) = variable {
        if paths.is_empty() {
            ApplySelection::VariableSequence(variable)
        } else {
            ApplySelection::VariablePathUnion {
                variable,
                alternatives: paths,
            }
        }
    } else {
        ApplySelection::PathUnion(paths)
    }))
}

fn parse_grouped_path_union_suffix(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<ApplySelection>, CompileFailure> {
    let Some((union, suffix)) = grouped_union_and_suffix(expression) else {
        return Ok(None);
    };
    let Some(alternatives) = split_top_level_union(union) else {
        return Ok(None);
    };
    if alternatives.len() > 8 {
        return Err(unsupported(
            "FXXP1023",
            "the admitted XSLT 1.0 grouped path union is limited to eight alternatives",
            location,
        ));
    }
    let paths = alternatives
        .into_iter()
        .map(|alternative| {
            parse_selection_path(
                document,
                element,
                &format!("{}{suffix}", alternative.trim()),
                location.clone(),
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(ApplySelection::PathUnion(paths)))
}

fn grouped_union_and_suffix(expression: &str) -> Option<(&str, &str)> {
    let expression = expression.trim();
    if !expression.starts_with('(') {
        return None;
    }
    let mut depth = 0usize;
    let mut quote = None;
    for (index, character) in expression.char_indices() {
        match quote {
            Some(active) if character == active => quote = None,
            None if matches!(character, '\'' | '"') => quote = Some(character),
            None if character == '(' => depth += 1,
            None if character == ')' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    let suffix = expression[index + 1..].trim_start();
                    return suffix
                        .starts_with('/')
                        .then_some((&expression[1..index], suffix));
                }
            }
            Some(_) | None => {}
        }
    }
    None
}

fn parse_xslt10_path_union_position(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<ApplySelection>, CompileFailure> {
    if !uses_xslt10_compatibility(document, element) {
        return Ok(None);
    }
    let Some(expression) = expression.trim().strip_prefix('(') else {
        return Ok(None);
    };
    let Some((union, predicate)) = expression.split_once(")[") else {
        return Ok(None);
    };
    let Some(predicate) = predicate.strip_suffix(']') else {
        return Ok(None);
    };
    let alternatives = split_top_level_union(union).unwrap_or_else(|| vec![union]);
    if alternatives.len() > 8 || alternatives.iter().any(|path| path.contains('$')) {
        return Ok(None);
    }
    let Some(position) = super::value_expression_compiler::parse_xslt10_node_position(predicate)
    else {
        return Ok(None);
    };
    let alternatives = alternatives
        .into_iter()
        .map(str::trim)
        .map(|path| parse_selection_path(document, element, path, location.clone()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(ApplySelection::Xslt10PathUnionPosition {
        alternatives,
        position,
    }))
}

fn parse_xslt10_variable_positional_selection(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<ApplySelection>, CompileFailure> {
    if !uses_xslt10_compatibility(document, element) {
        return Ok(None);
    }
    if let Some(selection) = parse_xslt10_variable_union_position(document, element, expression)? {
        return Ok(Some(selection));
    }
    if let Some((variable, position)) =
        super::value_expression_compiler::parse_xslt10_variable_node_position(expression)
    {
        return Ok(Some(ApplySelection::Xslt10VariableNodePosition {
            variable: normalize_variable_qname(document, element, variable)?,
            position,
        }));
    }
    Ok(
        parse_xslt10_variable_position_selection(expression).map(
            |(variable, position_variable)| ApplySelection::Xslt10VariablePosition {
                variable: variable.to_owned(),
                position_variable: position_variable.to_owned(),
            },
        ),
    )
}

fn parse_xslt10_variable_union_position(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<ApplySelection>, CompileFailure> {
    let expression = expression.trim();
    let Some(expression) = expression.strip_prefix('(') else {
        return Ok(None);
    };
    let Some((union, predicate)) = expression.split_once(")[") else {
        return Ok(None);
    };
    let Some(predicate) = predicate.strip_suffix(']') else {
        return Ok(None);
    };
    let Some(alternatives) = split_top_level_union(union) else {
        return Ok(None);
    };
    if alternatives.len() > 8 {
        return Ok(None);
    }
    let mut variables = Vec::with_capacity(alternatives.len());
    for alternative in alternatives {
        let Some(variable) = alternative.trim().strip_prefix('$') else {
            return Ok(None);
        };
        variables.push(normalize_variable_qname(document, element, variable)?);
    }
    let Some(position) = super::value_expression_compiler::parse_xslt10_node_position(predicate)
    else {
        return Ok(None);
    };
    Ok(Some(ApplySelection::Xslt10VariableUnionPosition {
        variables,
        position,
    }))
}

fn parse_xslt10_variable_node_set_comparison(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<ApplySelection>, CompileFailure> {
    if !uses_xslt10_compatibility(document, element) {
        return Ok(None);
    }
    let Some(body) = expression.trim().strip_suffix(']') else {
        return Ok(None);
    };
    let Some((selection, predicate)) = body.split_once('[') else {
        return Ok(None);
    };
    let Some((left, right)) = predicate.split_once('=') else {
        return Ok(None);
    };
    let (variable, comparison) = if let Some(variable) = left.trim().strip_prefix('$') {
        (variable, right.trim())
    } else if let Some(variable) = right.trim().strip_prefix('$') {
        (variable, left.trim())
    } else {
        return Ok(None);
    };
    if !is_ascii_ncname(variable) || selection.trim().is_empty() || comparison.is_empty() {
        return Ok(None);
    }
    let selection = parse_selection_path(document, element, selection.trim(), location.clone())?;
    let comparison = parse_selection_path(document, element, comparison, location.clone())?;
    Ok(Some(ApplySelection::Xslt10VariableNodeSetComparisonPath {
        selection,
        variable: normalize_variable_qname(document, element, variable)?,
        comparison,
    }))
}

fn parse_xslt10_key_selection(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<ApplySelection>, CompileFailure> {
    if let Some(alternatives) = split_top_level_union(expression) {
        return compile_xslt10_apply_union(document, element, &alternatives, location).map(Some);
    }
    if expression.trim_start().starts_with("key(") {
        let lookup = super::value_expression_compiler::compile_xslt10_literal_key_lookup(
            document, element, expression, location,
        )?;
        return Ok(Some(ApplySelection::Xslt10KeyLookup(Box::new(lookup))));
    }
    Ok(None)
}

// Callers own edition and admission. Both routes lower the same split operands.
pub(super) fn compile_xslt10_apply_union(
    document: &Document,
    element: NodeId,
    alternatives: &[&str],
    location: &SourceLocation,
) -> Result<ApplySelection, CompileFailure> {
    if alternatives.len() > 8 {
        return Err(unsupported(
            "FXXP1023",
            "the admitted XSLT 1.0 apply-templates union is limited to eight alternatives",
            location,
        ));
    }
    if alternatives
        .iter()
        .all(|alternative| alternative.trim_start().starts_with("key("))
    {
        let lookups = alternatives
            .iter()
            .copied()
            .map(|alternative| {
                super::value_expression_compiler::compile_xslt10_literal_key_lookup(
                    document,
                    element,
                    alternative,
                    location,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(ApplySelection::Xslt10KeyUnion(lookups));
    }
    let mut compiled = Vec::with_capacity(alternatives.len());
    for alternative in alternatives.iter().copied().map(str::trim) {
        if alternative.is_empty() {
            return Err(invalid(
                "XPST0003",
                "xsl:apply-templates path union contains an empty alternative",
                location,
            ));
        }
        if alternative.starts_with("key(") {
            compiled.push(Xslt10ApplyUnionPart::Key(Box::new(
                super::value_expression_compiler::compile_xslt10_literal_key_lookup(
                    document,
                    element,
                    alternative,
                    location,
                )?,
            )));
        } else if alternative.starts_with("id(") {
            let lookup =
                super::value_expression_compiler::compile_xslt10_id_lookup(alternative, location)?
                    .expect("id() prefix was checked");
            compiled.push(Xslt10ApplyUnionPart::Id(Box::new(lookup)));
        } else if alternative.starts_with("document(") {
            let Some(ApplySelection::LiteralDocumentPath { reference, path }) =
                compile_literal_document_path_selection(document, element, alternative)?
            else {
                return Err(unsupported(
                    "FXXP1001",
                    "this union branch requires a literal document child path",
                    location,
                ));
            };
            compiled.push(Xslt10ApplyUnionPart::LiteralDocumentPath { reference, path });
        } else if let Some(variable) = alternative
            .strip_prefix('$')
            .filter(|name| is_ascii_ncname(name))
        {
            compiled.push(Xslt10ApplyUnionPart::Variable(variable.to_owned()));
        } else {
            compiled.push(Xslt10ApplyUnionPart::Path(parse_selection_path(
                document,
                element,
                alternative,
                location.clone(),
            )?));
        }
    }
    Ok(ApplySelection::Xslt10MixedUnion(compiled))
}

fn parse_source_variable_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: SourceLocation,
) -> Option<Result<ApplySelection, CompileFailure>> {
    let (variable, path) = expression.strip_prefix('$')?.split_once('/')?;
    let xslt10_compatibility = uses_xslt10_compatibility(document, element);
    let xslt10_descendant_path = xslt10_compatibility && path.starts_with('/') && path.len() > 1;
    let qualified_variable = variable.contains(':');
    let admitted = path.contains('[')
        || xslt10_descendant_path
        || (xslt10_compatibility && qualified_variable);
    if !admitted {
        return None;
    }
    let Ok(variable) = normalize_variable_qname(document, element, variable) else {
        return Some(Err(invalid(
            "FXXP0002",
            format!("invalid variable reference in path: ${variable}"),
            &location,
        )));
    };
    let descendant_path;
    let path = if xslt10_descendant_path {
        descendant_path = format!(".//{}", &path[1..]);
        descendant_path.as_str()
    } else {
        path
    };
    Some(
        parse_selection_path(document, element, path, location)
            .map(|path| ApplySelection::SourceVariablePath { variable, path }),
    )
}

fn parse_selection_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: SourceLocation,
) -> Result<crate::xpath::path_experiment::LocationPath, CompileFailure> {
    let parsed = if uses_xslt10_compatibility(document, element) {
        parse_xslt10_location_path(expression, location.clone())
    } else {
        parse_location_path(expression, location.clone())
    };
    match parsed {
        Ok(path) => Ok(path),
        Err(crate::xpath::path_experiment::PathFailure::Unsupported { .. })
            if expression.contains(':') && !expression.contains("::") =>
        {
            parse_qualified_child_path(expression, location, |prefix| {
                namespace_for_prefix(document, element, prefix).map(str::to_owned)
            })
            .map_err(map_path_failure)
        }
        Err(failure) => Err(map_path_failure(failure)),
    }
}

fn parse_temporary_path(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Option<Result<ApplySelection, CompileFailure>> {
    let (variable, path) = expression.strip_prefix('$')?.split_once('/')?;
    if !is_ascii_ncname(variable) || path.is_empty() || path == "*" {
        return None;
    }
    let steps = path
        .split('/')
        .map(|step| parse_temporary_path_step(document, element, step))
        .collect::<Result<Vec<_>, _>>();
    Some(steps.map(|steps| ApplySelection::TemporaryPath {
        variable: variable.to_owned(),
        steps,
    }))
}

fn parse_temporary_path_step(
    document: &Document,
    element: NodeId,
    step: &str,
) -> Result<crate::xml::quick_xml_experiment::ExpandedName, CompileFailure> {
    if is_ascii_ncname(step) {
        return Ok(expanded_name(
            effective_xpath_default_namespace(document, element),
            step,
        ));
    }
    let Some((prefix, local)) = step.split_once(':').filter(|(prefix, local)| {
        is_ascii_ncname(prefix) && is_ascii_ncname(local) && !local.contains(':')
    }) else {
        return Err(unsupported(
            "FXXP1003",
            format!("unsupported temporary-tree path step: {step}"),
            document.location(element),
        ));
    };
    let namespace = namespace_for_prefix(document, element, prefix).ok_or_else(|| {
        invalid(
            "FXXP0002",
            format!("unbound prefix in temporary-tree path: {prefix}"),
            document.location(element),
        )
    })?;
    Ok(expanded_name(Some(namespace), local))
}

fn expanded_name(
    namespace: Option<&str>,
    local: &str,
) -> crate::xml::quick_xml_experiment::ExpandedName {
    crate::xml::quick_xml_experiment::ExpandedName {
        namespace: namespace.map(str::to_owned),
        local: local.to_owned(),
    }
}

pub(super) fn parse_apply_mode(
    document: &Document,
    element: NodeId,
    mode: &str,
) -> Result<String, CompileFailure> {
    if matches!(mode, "#current" | "#default") {
        Ok(mode.to_owned())
    } else {
        parse_mode(document, element, mode)
    }
}

pub(super) fn parse_mode(
    document: &Document,
    element: NodeId,
    mode: &str,
) -> Result<String, CompileFailure> {
    if is_ascii_ncname(mode) {
        return Ok(mode.to_owned());
    }
    if let Some((prefix, local)) = mode.split_once(':').filter(|(prefix, local)| {
        is_ascii_ncname(prefix) && is_ascii_ncname(local) && !local.contains(':')
    }) {
        let namespace = namespace_for_prefix(document, element, prefix).ok_or_else(|| {
            invalid(
                "FXST0031",
                format!("unbound prefix in mode name: {prefix}"),
                document.location(element),
            )
        })?;
        return Ok(format!("Q{{{namespace}}}{local}"));
    }
    Err(invalid(
        "XTSE0550",
        format!("invalid mode name: {mode}"),
        document.location(element),
    ))
}

fn namespace_for_prefix<'a>(
    document: &'a Document,
    element: NodeId,
    prefix: &str,
) -> Option<&'a str> {
    if prefix == "xml" {
        return Some("http://www.w3.org/XML/1998/namespace");
    }
    let mut current = Some(element);
    while let Some(node) = current {
        if let Some(binding) = document
            .namespace_declarations(node)
            .iter()
            .find(|binding| binding.prefix.as_deref() == Some(prefix))
        {
            return Some(binding.namespace.as_str());
        }
        current = document.parent(node);
    }
    None
}

pub(super) fn parse_template_modes(
    document: &Document,
    element: NodeId,
    mode: &str,
) -> Result<Vec<String>, CompileFailure> {
    let names = mode.split_whitespace().collect::<Vec<_>>();
    if names.is_empty()
        || (uses_xslt10_compatibility(document, element) && names.len() != 1)
        || (uses_xslt10_compatibility(document, element)
            && names.iter().any(|name| name.starts_with('#')))
        || names.iter().enumerate().any(|(index, name)| {
            names[..index].contains(name) || (*name == "#all" && names.len() != 1)
        })
    {
        return Err(invalid(
            "XTSE0550",
            "template mode must be a valid non-empty mode list",
            document.location(element),
        ));
    }
    names
        .into_iter()
        .map(|name| {
            if matches!(name, "#all" | "#default" | "#unnamed") {
                Ok(name.to_owned())
            } else {
                parse_mode(document, element, name)
            }
        })
        .collect()
}

pub(super) fn compile_call_template(
    document: &Document,
    element: NodeId,
) -> Result<Instruction, CompileFailure> {
    compile_call_template_with_content(document, element, &mut compile_content_argument_value)
}

pub(super) fn compile_call_template_with_content(
    document: &Document,
    element: NodeId,
    content: &mut impl FnMut(&Document, NodeId) -> Result<TemplateArgumentValue, CompileFailure>,
) -> Result<Instruction, CompileFailure> {
    ensure_only_attributes(document, element, &["name"], "xsl:call-template")?;
    let name = normalize_named_template_name(
        document,
        element,
        required_attribute(document, element, None, "name")?,
    )?;
    let mut arguments = Vec::new();
    for child in meaningful_children(document, element) {
        if !is_xslt_element(document, child, "with-param") {
            return Err(invalid(
                "XTSE0010",
                "xsl:call-template permits only xsl:with-param children",
                document.location(child),
            ));
        }
        ensure_only_attributes(document, child, &["name", "select", "as"], "xsl:with-param")?;
        let lexical_name = required_attribute(document, child, None, "name")?;
        let argument_name = normalize_template_argument_name(document, child, lexical_name)?;
        if arguments
            .iter()
            .any(|argument: &TemplateArgument| argument.name == argument_name)
        {
            return Err(invalid(
                "FXST0013",
                format!("invalid or duplicate template argument: {lexical_name}"),
                document.location(child),
            ));
        }
        let value = if let Some(select) = optional_attribute(document, child, None, "select") {
            ensure_no_meaningful_children(document, child, "xsl:with-param")?;
            compile_selected_argument_value(document, child, select)?
        } else if let Some(sequence_type) = optional_attribute(document, child, None, "as") {
            compile_typed_argument(document, child, sequence_type)?
        } else {
            content(document, child)?
        };
        arguments.push(TemplateArgument {
            name: argument_name,
            value,
            location: document.location(child).clone(),
        });
    }
    Ok(Instruction::CallTemplate {
        name,
        arguments,
        location: document.location(element).clone(),
    })
}

fn normalize_template_argument_name(
    document: &Document,
    element: NodeId,
    lexical_name: &str,
) -> Result<String, CompileFailure> {
    if uses_xslt10_compatibility(document, element) {
        normalize_variable_qname(document, element, lexical_name).map_err(|_| {
            invalid(
                "FXST0013",
                format!("invalid template argument name: {lexical_name}"),
                document.location(element),
            )
        })
    } else {
        if !is_ascii_ncname(lexical_name) {
            return Err(invalid(
                "FXST0013",
                format!("invalid template argument name: {lexical_name}"),
                document.location(element),
            ));
        }
        Ok(lexical_name.to_owned())
    }
}

pub(super) fn compile_content_argument_value(
    document: &Document,
    element: NodeId,
) -> Result<TemplateArgumentValue, CompileFailure> {
    const MAX_CONTENT_BINDINGS: usize = 64;

    let children = super::super::stylesheet_preprocessing::constructor_children(document, element)?;
    if children
        .iter()
        .all(|node| document.kind(*node) == NodeKind::Text)
    {
        return Ok(TemplateArgumentValue::Text(
            children
                .iter()
                .map(|node| document.value(*node).unwrap_or_default())
                .collect(),
        ));
    }
    if children.iter().all(|node| {
        document.kind(*node) == NodeKind::Text
            || (document.kind(*node) == NodeKind::Element
                && document.name(*node).is_some_and(|name| {
                    name.namespace.as_deref() != Some(super::super::XSLT_NAMESPACE)
                }))
    }) {
        return Ok(TemplateArgumentValue::Xslt10ConstructedContent(
            super::super::compile_constructed_children(document, element)?,
        ));
    }
    if let Some((value_of, binding_nodes)) = children.split_last()
        && is_xslt_element(document, *value_of, "value-of")
        && binding_nodes.len() <= MAX_CONTENT_BINDINGS
    {
        let mut bindings = Vec::with_capacity(binding_nodes.len());
        for binding_node in binding_nodes {
            if !is_xslt_element(document, *binding_node, "variable") {
                return Err(unsupported(
                    "FXST1033",
                    "the private XSLT 1.0 call-template argument constructor permits only text-tree variable bindings before its final xsl:value-of",
                    document.location(*binding_node),
                ));
            }
            let binding = super::compile_variable(document, *binding_node)?;
            let Instruction::Xslt10TextTreeVariable { name, value, .. } = binding else {
                return Err(unsupported(
                    "FXST1033",
                    "the private XSLT 1.0 call-template argument constructor permits only text-only local variable bindings",
                    document.location(*binding_node),
                ));
            };
            if bindings
                .iter()
                .any(|binding: &Xslt10ContentTextBinding| binding.name == name)
            {
                return Err(invalid(
                    "FXST0017",
                    format!("duplicate local variable binding: ${name}"),
                    document.location(*binding_node),
                ));
            }
            bindings.push(Xslt10ContentTextBinding { name, value });
        }
        ensure_only_attributes(document, *value_of, &["select"], "xsl:value-of")?;
        ensure_no_meaningful_children(document, *value_of, "xsl:value-of")?;
        let select = required_attribute(document, *value_of, None, "select")?;
        let value =
            compile_value_expression(document, *value_of, select, document.location(*value_of))?;
        return Ok(TemplateArgumentValue::Xslt10Content(Box::new(
            Xslt10ContentArgument {
                bindings,
                value: Box::new(value),
            },
        )));
    }
    if let [for_each] = children.as_slice()
        && is_xslt_element(document, *for_each, "for-each")
    {
        return Ok(TemplateArgumentValue::ForEachPathStringContent(
            super::computed_attribute_compiler::compile_for_each_string_value_path(
                document, *for_each,
            )?,
        ));
    }
    if uses_xslt10_compatibility(document, element) {
        const MAX_SEQUENCE_CONSTRUCTOR_CHILDREN: usize = 64;
        if children.len() > MAX_SEQUENCE_CONSTRUCTOR_CHILDREN {
            return Err(unsupported(
                "FXST1033",
                format!(
                    "the private XSLT 1.0 template-argument sequence constructor is limited to {MAX_SEQUENCE_CONSTRUCTOR_CHILDREN} children"
                ),
                document.location(element),
            ));
        }
        return Ok(TemplateArgumentValue::Xslt10SequenceConstructor(
            super::compile_sequence(document, element)?.into_boxed_slice(),
        ));
    }
    Err(unsupported(
        "FXST1033",
        "the private call-template argument content slice permits literal text or one admitted value constructor",
        document.location(element),
    ))
}
