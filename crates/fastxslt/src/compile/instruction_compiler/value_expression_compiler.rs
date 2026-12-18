//! Private typed compilation of `xsl:value-of` expressions.

use std::sync::Arc;

#[path = "formatted_key_sum_compiler.rs"]
mod formatted_key_sum_compiler;

#[path = "literal_document_value_compiler.rs"]
mod literal_document_value_compiler;

use literal_document_value_compiler::compile_xslt10_literal_document_path;

#[path = "grouped_path_union_compiler.rs"]
mod grouped_path_union_compiler;

pub(in crate::compile) use grouped_path_union_compiler::compile_generated_identity;

#[path = "concat_expression_compiler.rs"]
mod concat_expression_compiler;

pub(in crate::compile) use concat_expression_compiler::compile_xslt10_concat;

#[path = "id_expression_compiler.rs"]
mod id_expression_compiler;

pub(in crate::compile) use id_expression_compiler::compile_xslt10_id_lookup;

use super::super::normalize_variable_qname;
use super::{
    BooleanParseFailure, CaseConversionParseFailure, CompileCategory, CompileFailure,
    DeepEqualFailureKind, DefaultCollationParseFailure, Document, DurationComponentParseFailure,
    EffectiveBooleanFailure, EncodeForUriParseFailure, EscapeHtmlUriParseFailure, ExpandedName,
    FormatNumberFailureKind, IriToUriParseFailure, LocationPath, NodeId, PathFailure, PathStep,
    ScalarExpression, SequenceCardinalityParseFailure, SourceLocation, StringLengthParseFailure,
    ValueExpression, XSLT_NAMESPACE, boolean_expression_compiler, classify_atomic_path_operand,
    classify_missing_context, conditional_expression_compiler, effective_xpath_default_namespace,
    invalid, is_ascii_ncname, map_path_failure, namespace_for_prefix, optional_attribute,
    parse_case_conversion, parse_castable, parse_context_focus_equality, parse_decimal_sum_for,
    parse_deep_equal, parse_default_collation, parse_document_boolean, parse_duration_component,
    parse_encode_for_uri, parse_escape_html_uri, parse_focus_sum_for, parse_format_number,
    parse_generated_document_root, parse_generated_temporary_root, parse_integer_for,
    parse_iri_to_uri, parse_literal_comparison, parse_location_path, parse_qualified_child_path,
    parse_sequence_cardinality, parse_source_free_scalar, parse_string_length,
    parse_xslt10_location_path, recognizes_case_conversion, recognizes_deep_equal,
    recognizes_default_collation, recognizes_document_boolean, recognizes_duration_component,
    recognizes_encode_for_uri, recognizes_escape_html_uri, recognizes_iri_to_uri,
    recognizes_sequence_cardinality, recognizes_source_free_scalar, recognizes_string_length,
    split_top_level_union, unsupported, xpath_string_literal,
};
use crate::xpath::binary_numeric_experiment::{BinaryNumericNode, BinaryNumericOperator};
use crate::xslt::golden_semantics_experiment::{
    Xslt10ComposedPathTranslate, Xslt10ConcatExpression, Xslt10ConcatPart, Xslt10IdArgument,
    Xslt10IdLookup, Xslt10KeyLookup, Xslt10KeyName, Xslt10KeyNodePredicate, Xslt10KeyValue,
    Xslt10NodePosition, Xslt10NormalizedVariableTranslate, Xslt10PathStringFunction,
    Xslt10PathStringFunctionKind, Xslt10PathSubstring, Xslt10PathTranslate, Xslt10StringOperand,
    Xslt10TranslateOperand, Xslt10VariableStringFunction, Xslt10VariableSubstring,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ValueCompatibilityMode {
    Modern,
    Xslt10,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ValueStaticContext {
    compatibility: ValueCompatibilityMode,
}

impl ValueStaticContext {
    fn for_element(document: &Document, element: NodeId) -> Self {
        let mut current = Some(element);
        while let Some(node) = current {
            if let Some(version) =
                optional_attribute(document, node, Some(XSLT_NAMESPACE), "version")
            {
                return Self {
                    compatibility: if version == "1.0" {
                        ValueCompatibilityMode::Xslt10
                    } else {
                        ValueCompatibilityMode::Modern
                    },
                };
            }
            if document.name(node).is_some_and(|name| {
                name.namespace.as_deref() == Some(XSLT_NAMESPACE)
                    && matches!(name.local.as_str(), "stylesheet" | "transform")
            }) {
                return Self {
                    compatibility: if optional_attribute(document, node, None, "version")
                        == Some("1.0")
                    {
                        ValueCompatibilityMode::Xslt10
                    } else {
                        ValueCompatibilityMode::Modern
                    },
                };
            }
            current = document.parent(node);
        }
        Self {
            compatibility: ValueCompatibilityMode::Modern,
        }
    }
}

pub(super) const ROOTED_CURRENT_NAME_COUNT: &str = "count(/descendant::*[name()=name(current())])";

pub(in crate::compile::golden_stylesheet_experiment) fn compile_value_expression(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    let static_context = ValueStaticContext::for_element(document, element);
    compile_value_expression_with_mode(
        document,
        element,
        expression,
        location,
        static_context.compatibility,
    )
}

pub(super) fn compile_value_expression_with_mode(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
    compatibility: ValueCompatibilityMode,
) -> Result<ValueExpression, CompileFailure> {
    compile_value_expression_with_processor(
        document,
        element,
        expression,
        location,
        compatibility,
        crate::xslt::golden_semantics_experiment::ProcessorPolicyStamp::DeclarationDrivenBaseline,
    )
}

#[expect(
    clippy::too_many_lines,
    reason = "the ordered typed expression-family dispatch is one cohesive responsibility"
)]
pub(super) fn compile_value_expression_with_processor(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
    compatibility: ValueCompatibilityMode,
    processor: crate::xslt::golden_semantics_experiment::ProcessorPolicyStamp,
) -> Result<ValueExpression, CompileFailure> {
    let static_context = ValueStaticContext { compatibility };
    if compatibility == ValueCompatibilityMode::Xslt10
        && let Some(argument) = generated_node_argument(expression)
        && super::generated_source_identity_compiler::is_owned_operand(argument)
    {
        return super::generated_source_identity_compiler::compile(
            document, element, argument, location,
        )
        .map(Box::new)
        .map(ValueExpression::GeneratedSourceIdentity);
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) = grouped_path_union_compiler::compile_grouped_variable(
            document, element, expression, location,
        )?
    {
        return Ok(value);
    }
    if super::xslt10_static_introspection_compiler::system_property_arity_error(expression) {
        return Err(invalid(
            "XPST0017",
            "system-property requires exactly one argument",
            location,
        ));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) = grouped_path_union_compiler::compile_generated_identity(
            document, element, expression, location,
        )?
    {
        return Ok(ValueExpression::Xslt10GeneratedUnionPosition(Box::new(
            value,
        )));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) = id_expression_compiler::compile_node_name(expression, location)?
    {
        return Ok(value);
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && expression.trim_start().starts_with("key(")
    {
        return compile_xslt10_literal_key_lookup(document, element, expression, location)
            .map(|lookup| ValueExpression::Xslt10KeyLookup(Box::new(lookup)));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(argument) = compile_xslt10_id_lookup(expression, location)?
    {
        return Ok(ValueExpression::Xslt10IdLookup(Box::new(argument)));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) =
            compile_xslt10_literal_document_path(document, element, expression, location)?
    {
        return Ok(value);
    }
    if let Some(literal) = xpath_string_literal(expression.trim()) {
        return Ok(ValueExpression::LiteralString(literal.to_owned()));
    }
    // Resolve a direct number conversion before arithmetic recognizers can
    // interpret signs inside its quoted argument under an unqualified rule.
    if let Some(literal) =
        crate::xpath::constant_numeric_experiment::fold_number_conversion_with_string_rules(
            expression,
            processor
                == crate::xslt::golden_semantics_experiment::ProcessorPolicyStamp::Xslt10Reference,
        )
    {
        return Ok(ValueExpression::LiteralString(literal));
    }
    if crate::xpath::path_experiment::qualified_nodes::recognizes_namespace_axis(expression)
        && !(static_context.compatibility == ValueCompatibilityMode::Xslt10
            && (expression.trim_start().starts_with("concat(")
                || expression.trim_start().starts_with("contains(")))
    {
        return super::namespace_focus_compiler::compile_scalar(
            expression,
            location,
            static_context.compatibility == ValueCompatibilityMode::Xslt10,
        );
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) =
            super::xslt10_static_introspection_compiler::fold(document, element, expression)
    {
        return Ok(match value {
            super::xslt10_static_introspection_compiler::StaticIntrospectionValue::String(
                value,
            ) => ValueExpression::LiteralString(value),
            super::xslt10_static_introspection_compiler::StaticIntrospectionValue::Boolean(
                value,
            ) => ValueExpression::SourceFreeScalar(Box::new(ScalarExpression::Boolean(
                crate::xpath::constant_boolean_experiment::BooleanExpression::Constant(value),
            ))),
        });
    }
    if let Some(literal) = crate::xpath::static_string_experiment::fold_concat_with_compatibility(
        expression,
        static_context.compatibility == ValueCompatibilityMode::Xslt10,
    ) {
        return Ok(ValueExpression::LiteralString(literal));
    }
    if let Some(value) =
        crate::xpath::static_string_experiment::fold_binary_literal_function(expression)
    {
        return Ok(match value {
            crate::xpath::static_string_experiment::StaticStringFunctionValue::String(value) => {
                ValueExpression::LiteralString(value)
            }
            crate::xpath::static_string_experiment::StaticStringFunctionValue::Boolean(value) => {
                ValueExpression::SourceFreeScalar(Box::new(ScalarExpression::Boolean(
                    crate::xpath::constant_boolean_experiment::BooleanExpression::Constant(value),
                )))
            }
        });
    }
    if let Some(literal) =
        crate::xpath::static_string_experiment::fold_translate_literals(expression)
    {
        return Ok(ValueExpression::LiteralString(literal));
    }
    if let Some(literal) =
        crate::xpath::static_string_experiment::fold_substring_literals(expression)
    {
        return Ok(ValueExpression::LiteralString(literal));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(literal) =
            crate::xpath::static_string_experiment::fold_xslt10_substring_literals(expression)
    {
        return Ok(ValueExpression::LiteralString(literal));
    }
    if let Some(literal) = crate::xpath::static_string_experiment::fold_string_with_compatibility(
        expression,
        static_context.compatibility == ValueCompatibilityMode::Xslt10,
    ) {
        return Ok(ValueExpression::LiteralString(literal));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(literal) =
            crate::xpath::constant_numeric_experiment::fold_xslt10_literal_integral(expression)
    {
        return Ok(ValueExpression::LiteralString(literal));
    }
    if let Some(literal) = if static_context.compatibility == ValueCompatibilityMode::Xslt10 {
        crate::xpath::constant_numeric_experiment::fold_xslt10_integral_function(expression)
    } else {
        crate::xpath::constant_numeric_experiment::fold_integral_function(expression)
    } {
        return Ok(ValueExpression::LiteralString(literal));
    }
    if static_context.compatibility == ValueCompatibilityMode::Modern
        && let Some(literal) =
            crate::xpath::constant_numeric_experiment::fold_exact_integral_arithmetic(expression)
    {
        return Ok(ValueExpression::LiteralString(literal));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(literal) =
            crate::xpath::constant_numeric_experiment::fold_xslt10_finite_arithmetic(expression)
    {
        return Ok(ValueExpression::LiteralString(literal));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(literal) =
            crate::xpath::constant_numeric_experiment::fold_xslt10_numeric_literal(expression)
    {
        return Ok(ValueExpression::LiteralString(literal));
    }
    if let Some(value) =
        crate::xpath::constant_boolean_experiment::fold_exact_short_circuit(expression)
    {
        return Ok(ValueExpression::SourceFreeScalar(Box::new(
            ScalarExpression::Boolean(
                crate::xpath::constant_boolean_experiment::BooleanExpression::Constant(value),
            ),
        )));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) =
            crate::xpath::constant_boolean_experiment::fold_xpath10_mixed_equality(expression)
    {
        return Ok(ValueExpression::SourceFreeScalar(Box::new(
            ScalarExpression::Boolean(
                crate::xpath::constant_boolean_experiment::BooleanExpression::Constant(value),
            ),
        )));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) =
            crate::xpath::constant_boolean_experiment::fold_xpath10_ordered_literal_comparison(
                expression,
            )
    {
        return Ok(ValueExpression::SourceFreeScalar(Box::new(
            ScalarExpression::Boolean(
                crate::xpath::constant_boolean_experiment::BooleanExpression::Constant(value),
            ),
        )));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) =
            crate::xpath::constant_numeric_experiment::fold_xslt10_finite_comparison(expression)
    {
        return Ok(ValueExpression::SourceFreeScalar(Box::new(
            ScalarExpression::Boolean(
                crate::xpath::constant_boolean_experiment::BooleanExpression::Constant(value),
            ),
        )));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) =
            crate::xpath::constant_numeric_experiment::fold_xslt10_non_finite_comparison(expression)
    {
        return Ok(ValueExpression::SourceFreeScalar(Box::new(
            ScalarExpression::Boolean(
                crate::xpath::constant_boolean_experiment::BooleanExpression::Constant(value),
            ),
        )));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) =
            crate::xpath::constant_numeric_experiment::fold_xslt10_non_finite_division(expression)
    {
        return Ok(match value {
            crate::xpath::constant_numeric_experiment::Xslt10NonFiniteValue::Boolean(value) => {
                ValueExpression::SourceFreeScalar(Box::new(ScalarExpression::Boolean(
                    crate::xpath::constant_boolean_experiment::BooleanExpression::Constant(value),
                )))
            }
            crate::xpath::constant_numeric_experiment::Xslt10NonFiniteValue::Lexical(value) => {
                ValueExpression::LiteralString(value.to_owned())
            }
        });
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) =
            crate::xpath::constant_numeric_experiment::fold_xslt10_nan_composition(expression)
    {
        return Ok(match value {
            crate::xpath::constant_numeric_experiment::Xslt10NonFiniteValue::Boolean(value) => {
                ValueExpression::SourceFreeScalar(Box::new(ScalarExpression::Boolean(
                    crate::xpath::constant_boolean_experiment::BooleanExpression::Constant(value),
                )))
            }
            crate::xpath::constant_numeric_experiment::Xslt10NonFiniteValue::Lexical(value) => {
                ValueExpression::LiteralString(value.to_owned())
            }
        });
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) =
            crate::xpath::constant_numeric_experiment::fold_xslt10_nested_string_number_equality(
                expression,
            )
    {
        return Ok(ValueExpression::SourceFreeScalar(Box::new(
            ScalarExpression::Boolean(
                crate::xpath::constant_boolean_experiment::BooleanExpression::Constant(value),
            ),
        )));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) =
            crate::xpath::constant_numeric_experiment::fold_xslt10_static_string_number(expression)
    {
        return Ok(ValueExpression::LiteralString(value));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some((numerator, denominator)) = parse_xslt10_variable_division_string(expression)
    {
        return Ok(ValueExpression::Xslt10VariableDivisionString {
            numerator: numerator.to_owned(),
            denominator: denominator.to_owned(),
        });
    }
    if let Some(value) = compile_binary_numeric_path(expression, location, static_context) {
        return Ok(value);
    }
    if let Some(value) =
        crate::xpath::constant_numeric_experiment::fold_boolean_number_equality(expression)
    {
        return Ok(ValueExpression::SourceFreeScalar(Box::new(
            ScalarExpression::Boolean(
                crate::xpath::constant_boolean_experiment::BooleanExpression::Constant(value),
            ),
        )));
    }
    if let Some(value) =
        crate::xpath::constant_numeric_experiment::fold_integral_equality(expression)
    {
        return Ok(ValueExpression::SourceFreeScalar(Box::new(
            ScalarExpression::Boolean(
                crate::xpath::constant_boolean_experiment::BooleanExpression::Constant(value),
            ),
        )));
    }
    if let Some(value) = compile_integral_function_path(
        document,
        element,
        expression,
        location,
        static_context.compatibility,
    )? {
        return Ok(value);
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(inner) = expression
            .trim()
            .strip_prefix("number(")
            .and_then(|value| value.strip_suffix(')'))
        && inner.trim_start().starts_with("format-number(")
    {
        return Ok(ValueExpression::Xslt10NumberOfFormatNumber(
            compile_format_number(document, element, inner.trim(), location, true)?,
        ));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(variable) = parse_xslt10_variable_conversion(expression, "string")
    {
        return Ok(ValueExpression::Xslt10VariableString(variable.to_owned()));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(variable) = parse_xslt10_variable_conversion(expression, "number")
    {
        return Ok(ValueExpression::Xslt10VariableNumber(variable.to_owned()));
    }
    if static_context.compatibility == ValueCompatibilityMode::Modern
        && let Some(variable) = parse_xslt10_variable_conversion(expression, "number")
    {
        return Ok(ValueExpression::VariableNumber {
            variable: variable.to_owned(),
            location: location.clone(),
        });
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some((variable, position)) = parse_xslt10_variable_node_position(expression)
    {
        return Ok(ValueExpression::Xslt10VariableNodePosition {
            variable: normalize_variable_qname(document, element, variable)?,
            position,
        });
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some((selection, position, suffix)) =
            compile_xslt10_grouped_position_path(document, element, expression, location)?
    {
        return Ok(ValueExpression::Xslt10GroupedPositionPath {
            selection,
            position,
            suffix,
        });
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some((path, variable)) = compile_xslt10_descendant_child_variable_position_path(
            document, element, expression, location,
        )?
    {
        return Ok(ValueExpression::Xslt10DescendantChildVariablePositionPath { path, variable });
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some((path, variable, explicit_position_comparison)) =
            compile_xslt10_variable_position_path(document, element, expression, location)?
    {
        return Ok(ValueExpression::Xslt10VariablePositionPath {
            path,
            variable,
            explicit_position_comparison,
        });
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some((variable, path)) =
            compile_xslt10_variable_path(document, element, expression, location)?
    {
        return Ok(ValueExpression::Xslt10VariablePath { variable, path });
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some((haystack, needle)) =
            compile_xslt10_concat_contains(document, element, expression, location)?
    {
        return Ok(ValueExpression::Xslt10ConcatContains {
            haystack: Box::new(haystack),
            needle: Box::new(needle),
        });
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) = compile_variable_contains(expression, |_| true)
    {
        return Ok(value);
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(function) = compile_xslt10_variable_string_function(expression)
    {
        return Ok(ValueExpression::Xslt10VariableStringFunction(Box::new(
            function,
        )));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(function) =
            compile_xslt10_path_string_function(document, element, expression, location)?
    {
        return Ok(ValueExpression::Xslt10PathStringFunction(Box::new(
            function,
        )));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(variable) = parse_xslt10_variable_conversion(expression, "sum")
    {
        return Ok(ValueExpression::Xslt10VariableSum(variable.to_owned()));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(argument) = expression
            .trim()
            .strip_prefix("sum(")
            .and_then(|s| s.strip_suffix(')'))
        && argument.trim_start().starts_with("key(")
    {
        return compile_xslt10_literal_key_lookup(document, element, argument.trim(), location)
            .map(|lookup| ValueExpression::Xslt10SumKeyLookup(Box::new(lookup)));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(path) = compile_xslt10_sum_path(document, element, expression, location)?
    {
        return Ok(ValueExpression::Xslt10SumPath(path));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) =
            super::composed_string_compiler::compile(document, element, expression, location)?
    {
        return Ok(ValueExpression::Xslt10ComposedString(Box::new(value)));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(substring) = compile_xslt10_variable_substring(expression)
    {
        return Ok(ValueExpression::Xslt10VariableSubstring(Box::new(
            substring,
        )));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(substring) =
            compile_xslt10_path_substring(document, element, expression, location)?
    {
        return Ok(ValueExpression::Xslt10PathSubstring(Box::new(substring)));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(translate) =
            compile_xslt10_normalized_variable_translate(expression, |_, _, _| true)
    {
        return Ok(ValueExpression::Xslt10NormalizedVariableTranslate(
            Box::new(translate),
        ));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(translate) =
            compile_xslt10_composed_path_translate(document, element, expression, location)?
    {
        return Ok(ValueExpression::Xslt10ComposedPathTranslate(Box::new(
            translate,
        )));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(translate) =
            compile_xslt10_path_translate(document, element, expression, location)?
    {
        return Ok(ValueExpression::Xslt10PathTranslate(Box::new(translate)));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(concat) = compile_xslt10_concat(document, element, expression, location)?
    {
        return Ok(ValueExpression::Xslt10Concat(Box::new(concat)));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) = compile_xslt10_string_numeric_expression(
            document,
            element,
            expression,
            location,
            static_context,
        )?
    {
        return Ok(value);
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(comparison) =
            compile_xslt10_number_path_comparison(document, element, expression, location)?
    {
        return Ok(comparison);
    }
    if let Some(path) = compile_number_path(document, element, expression, location)? {
        return Ok(
            if static_context.compatibility == ValueCompatibilityMode::Xslt10 {
                ValueExpression::Xslt10FirstNodeNumberPath(path)
            } else {
                ValueExpression::NumberPath(path)
            },
        );
    }
    if let Some(path) = compile_string_path(document, element, expression, location) {
        return Ok(match static_context.compatibility {
            ValueCompatibilityMode::Modern => ValueExpression::StringPath(path),
            ValueCompatibilityMode::Xslt10 => ValueExpression::Xslt10FirstNodeStringPath(path),
        });
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(value) =
            grouped_path_union_compiler::compile(document, element, expression, location)?
    {
        return Ok(value);
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(alternatives) =
            compile_xslt10_first_node_path_union(document, element, expression, location)?
    {
        return Ok(ValueExpression::Xslt10FirstNodePathUnion(alternatives));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(alternatives) = compile_xslt10_name_union_last(expression, location)
    {
        return Ok(ValueExpression::Xslt10NodeNamePathUnionLast(alternatives));
    }
    if let Some(path) = compile_name_path(document, element, expression, location) {
        let path = path?;
        return Ok(match static_context.compatibility {
            ValueCompatibilityMode::Modern => ValueExpression::NodeNamePath(path),
            ValueCompatibilityMode::Xslt10 => ValueExpression::Xslt10FirstNodeNamePath(path),
        });
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && expression.split_whitespace().collect::<String>() == ROOTED_CURRENT_NAME_COUNT
    {
        return Ok(ValueExpression::Xslt10CountDescendantsSameNameAsCurrent);
    }
    if let Some(failure) = classify_atomic_path_operand(expression, location.clone()) {
        return Err(CompileFailure {
            code: failure.standard_code,
            category: CompileCategory::Invalid,
            detail: failure.detail,
            location: failure.location,
        });
    }
    if let Some(count) = compile_count_value(
        document,
        element,
        expression,
        location,
        static_context.compatibility,
    )? {
        return Ok(count);
    }
    if let Some(conditional) =
        conditional_expression_compiler::compile_value(document, element, expression, location)?
    {
        return Ok(conditional);
    }
    if matches!(
        expression.trim(),
        "normalize-space()" | "normalize-space(.)"
    ) {
        return Ok(ValueExpression::ContextNodeNormalizedString);
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(variable) = expression
            .trim()
            .strip_prefix("normalize-space($")
            .and_then(|value| value.strip_suffix(')'))
            .filter(|variable| is_ascii_ncname(variable))
    {
        return Ok(ValueExpression::Xslt10NormalizedVariable(
            variable.to_owned(),
        ));
    }
    if let Some(normalized) = compile_normalize_space_path(
        document,
        element,
        expression,
        location,
        static_context.compatibility,
    ) {
        return Ok(normalized);
    }
    if is_zero_argument_function(expression, "string-length") {
        return Ok(ValueExpression::ContextNodeStringLength(location.clone()));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(argument) = expression
            .trim()
            .strip_prefix("string-length(")
            .and_then(|value| value.strip_suffix(')'))
            .filter(|value| has_balanced_parentheses(value))
        && let Some(path) = compile_string_path(document, element, argument, location)
            .or_else(|| compile_string_path_argument(document, element, argument, location))
    {
        return Ok(ValueExpression::Xslt10FirstNodeStringLengthPath(path));
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some((variable, factor)) =
            parse_xslt10_variable_string_length_times_integer(expression)
    {
        return Ok(ValueExpression::Xslt10VariableStringLengthTimes {
            variable: variable.to_owned(),
            factor,
        });
    }
    if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(variable) = parse_xslt10_variable_string_length(expression)
    {
        return Ok(ValueExpression::Xslt10VariableStringLength(
            variable.to_owned(),
        ));
    }
    if expression.trim() == "position()" {
        return Ok(ValueExpression::ContextPosition(location.clone()));
    }
    if expression.trim() == "last()" {
        return Ok(ValueExpression::ContextSize(location.clone()));
    }
    if let Some((left, right)) = parse_context_focus_equality(expression) {
        return Ok(ValueExpression::ContextFocusEquals {
            left,
            right,
            location: location.clone(),
        });
    }
    if let Some(language) = crate::xpath::language_experiment::parse_literal(expression) {
        return Ok(ValueExpression::ContextLanguageMatches(language));
    }
    if let Some(comparison) = parse_literal_comparison(expression) {
        return Ok(ValueExpression::SourceFreeScalar(Box::new(
            ScalarExpression::Boolean(comparison),
        )));
    }
    Ok(if recognizes_duration_component(expression) {
        compile_duration_component_value(expression, location)?
    } else if recognizes_string_length(expression) {
        compile_string_length_value(expression, location)?
    } else if recognizes_case_conversion(expression) {
        compile_case_conversion_value(expression, location)?
    } else if recognizes_iri_to_uri(expression) {
        compile_iri_to_uri_value(expression, location)?
    } else if recognizes_encode_for_uri(expression) {
        compile_encode_for_uri_value(expression, location)?
    } else if recognizes_escape_html_uri(expression) {
        compile_escape_html_uri_value(expression, location)?
    } else if recognizes_default_collation(expression) {
        compile_default_collation_value(expression, location)?
    } else if recognizes_deep_equal(expression) {
        compile_deep_equal_value(expression, location)?
    } else if let Some(path) = compile_empty_location_path(expression, location)? {
        path
    } else if let Some(variable) = parse_variable_empty_call(expression) {
        ValueExpression::VariableIsEmpty(variable.to_owned())
    } else if let Some(variable) = parse_variable_instance_of_string(document, element, expression)?
    {
        ValueExpression::VariableIsString(variable)
    } else if let Some(variable) = parse_temporary_descendant_names(document, element, expression)?
    {
        ValueExpression::TemporaryDescendantNames(variable)
    } else if let Some((variable, name)) =
        parse_temporary_descendant_untyped_element(document, element, expression)?
    {
        ValueExpression::TemporaryDescendantIsUntypedElement { variable, name }
    } else if let Some((variable, value)) = parse_variable_string_value_equality(expression) {
        ValueExpression::VariableStringValueEquals {
            variable: variable.to_owned(),
            value: value.to_owned(),
        }
    } else if recognizes_sequence_cardinality(expression) {
        compile_sequence_cardinality_value(expression, location)?
    } else if recognizes_document_boolean(expression) {
        compile_document_boolean_value(expression, location)?
    } else if let Some(variable) = parse_variable_boolean_call(expression) {
        ValueExpression::VariableEffectiveBooleanValue(variable.to_owned())
    } else if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some((variable, value, equal)) = parse_xslt10_variable_boolean_comparison(expression)
    {
        ValueExpression::Xslt10VariableBooleanComparison {
            variable: variable.to_owned(),
            value,
            equal,
        }
    } else if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some((left, right, equal)) =
            parse_xslt10_variable_string_variables_comparison(expression)
    {
        ValueExpression::Xslt10VariableStringVariablesComparison {
            left: left.to_owned(),
            right: right.to_owned(),
            equal,
        }
    } else if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some((left, right, equal)) =
            boolean_expression_compiler::parse_xslt10_source_path_comparison(expression)
        && let Ok(left) = parse_location_path(left, location.clone())
        && let Ok(right) = parse_location_path(right, location.clone())
    {
        ValueExpression::Xslt10SourcePathStringComparison {
            left,
            right: Box::new(right),
            equal,
        }
    } else if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(comparison) = parse_xslt10_variable_atomic_comparison(expression)
    {
        comparison
    } else if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some((left, right)) = parse_xslt10_variable_boolean_and(expression)
    {
        ValueExpression::Xslt10VariableBooleanAnd {
            left: normalize_variable_qname(document, element, left)?,
            right: normalize_variable_qname(document, element, right)?,
        }
    } else if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(path) = compile_xslt10_current_path(expression, location)?
    {
        ValueExpression::Xslt10CurrentPredicatePath(path)
    } else if static_context.compatibility == ValueCompatibilityMode::Xslt10
        && let Some(predicate) = parse_xslt10_same_name_attribute_descendants(expression)
            .map_err(|detail| invalid("XPST0003", detail, location))?
    {
        predicate.lower()
    } else if expression.contains('[')
        && let Ok(path) = match static_context.compatibility {
            ValueCompatibilityMode::Modern => parse_location_path(expression, location.clone()),
            ValueCompatibilityMode::Xslt10 => {
                parse_xslt10_location_path(expression, location.clone())
            }
        }
    {
        match static_context.compatibility {
            ValueCompatibilityMode::Modern => ValueExpression::LocationPath(path),
            ValueCompatibilityMode::Xslt10 => ValueExpression::Xslt10FirstNodeLocationPath(path),
        }
    } else if recognizes_source_free_scalar(expression) {
        compile_source_free_scalar_value(expression, location)?
    } else if expression.contains(" castable as ") {
        ValueExpression::Castable(Box::new(parse_castable(expression, location).map_err(
            |failure| CompileFailure {
                code: "FXXP1007",
                category: CompileCategory::Unsupported,
                detail: failure.detail,
                location: failure.location,
            },
        )?))
    } else if expression.trim_start().starts_with("format-number(")
        && expression.contains("sum(for $")
    {
        ValueExpression::DecimalSumFor(Box::new(
            parse_decimal_sum_for(expression, location).map_err(|failure| CompileFailure {
                code: "FXXP1006",
                category: CompileCategory::Unsupported,
                detail: failure.detail,
                location: failure.location,
            })?,
        ))
    } else if expression.trim_start().starts_with("format-number(") {
        if static_context.compatibility == ValueCompatibilityMode::Xslt10
            && let Some(value) =
                formatted_key_sum_compiler::compile(document, element, expression, location)?
        {
            return Ok(value);
        }
        ValueExpression::FormatNumber(compile_format_number(
            document,
            element,
            expression,
            location,
            static_context.compatibility == ValueCompatibilityMode::Xslt10,
        )?)
    } else if expression.trim_start().starts_with("sum(for $") {
        ValueExpression::FocusSumFor(Box::new(
            parse_focus_sum_for(expression, location).map_err(|failure| CompileFailure {
                code: "FXXP1005",
                category: CompileCategory::Unsupported,
                detail: failure.detail,
                location: failure.location,
            })?,
        ))
    } else if expression.trim_start().starts_with("for $") {
        ValueExpression::IntegerFor(Box::new(
            parse_integer_for(expression, location.clone()).map_err(|failure| CompileFailure {
                code: "FXXP1004",
                category: CompileCategory::Unsupported,
                detail: failure.detail,
                location: failure.location,
            })?,
        ))
    } else if let Some((left, right)) =
        boolean_expression_compiler::generated_node_identity_test(expression)
    {
        let left = parse_location_path(left, location.clone()).map_err(map_path_failure)?;
        let right = parse_location_path(right, location.clone()).map_err(map_path_failure)?;
        if static_context.compatibility == ValueCompatibilityMode::Xslt10 {
            ValueExpression::Xslt10FirstNodeIdentityEqual { left, right }
        } else {
            ValueExpression::NodeIdentityEqual { left, right }
        }
    } else if let Some(root) = compile_root_value(
        document,
        element,
        expression,
        location,
        static_context.compatibility,
    )? {
        root
    } else if matches!(expression.trim(), "name()" | "name(.)") {
        ValueExpression::ContextNodeName
    } else if expression.trim() == "name(..)" {
        let path = parse_location_path("..", location.clone()).map_err(map_path_failure)?;
        match static_context.compatibility {
            ValueCompatibilityMode::Modern => ValueExpression::NodeNamePath(path),
            ValueCompatibilityMode::Xslt10 => ValueExpression::Xslt10FirstNodeNamePath(path),
        }
    } else if matches!(expression.trim(), "local-name()" | "local-name(.)") {
        ValueExpression::ContextNodeLocalName
    } else if let Some(path) =
        compile_expanded_name_path(document, element, expression, "local-name", location)
    {
        let path = path?;
        match static_context.compatibility {
            ValueCompatibilityMode::Modern => ValueExpression::NodeLocalNamePath(path),
            ValueCompatibilityMode::Xslt10 => ValueExpression::Xslt10FirstNodeLocalNamePath(path),
        }
    } else if matches!(expression.trim(), "namespace-uri()" | "namespace-uri(.)") {
        ValueExpression::ContextNodeNamespaceUri
    } else if let Some(path) =
        compile_expanded_name_path(document, element, expression, "namespace-uri", location)
    {
        let path = path?;
        match static_context.compatibility {
            ValueCompatibilityMode::Modern => ValueExpression::NodeNamespaceUriPath(path),
            ValueCompatibilityMode::Xslt10 => {
                ValueExpression::Xslt10FirstNodeNamespaceUriPath(path)
            }
        }
    } else if matches!(expression.trim(), "string()" | "string(.)") {
        compile_location_path_or_missing_context(document, element, ".", location, static_context)?
    } else if expression.trim() == "upper-case(.)" {
        ValueExpression::UpperCaseContextString
    } else if let Some((literal, variable)) = parse_literal_variable_concat(expression) {
        ValueExpression::LiteralVariableConcat { literal, variable }
    } else if static_context.compatibility == ValueCompatibilityMode::Modern
        && let Some((variable, literal)) = parse_variable_literal_concat(expression)
    {
        ValueExpression::VariableLiteralConcat {
            variable,
            literal,
            location: location.clone(),
        }
    } else if let Some(variable) = expression.strip_prefix('$') {
        let variable = normalize_variable_qname(document, element, variable).map_err(|_| {
            invalid(
                "FXXP0002",
                format!("invalid variable reference: {expression}"),
                location,
            )
        })?;
        if static_context.compatibility == ValueCompatibilityMode::Xslt10 {
            ValueExpression::Xslt10VariableString(variable)
        } else {
            ValueExpression::Variable(variable)
        }
    } else {
        compile_location_path_or_missing_context(
            document,
            element,
            expression,
            location,
            static_context,
        )?
    })
}

fn parse_variable_empty_call(expression: &str) -> Option<&str> {
    expression
        .trim()
        .strip_prefix("empty(")
        .and_then(|argument| argument.strip_suffix(')'))
        .map(str::trim)
        .and_then(|argument| argument.strip_prefix('$'))
        .filter(|name| is_ascii_ncname(name))
}

fn parse_variable_instance_of_string(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<String>, CompileFailure> {
    let Some((variable, sequence_type)) = expression.trim().split_once(" instance of ") else {
        return Ok(None);
    };
    let Some(variable) = variable.trim().strip_prefix('$') else {
        return Ok(None);
    };
    let Some((prefix, local)) = sequence_type.trim().split_once(':') else {
        return Ok(None);
    };
    if local.trim() != "string"
        || namespace_for_prefix(document, element, prefix.trim())
            != Some("http://www.w3.org/2001/XMLSchema")
    {
        return Ok(None);
    }
    normalize_variable_qname(document, element, variable.trim()).map(Some)
}

fn parse_temporary_descendant_names(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<String>, CompileFailure> {
    let Some(variable) = expression.trim().strip_suffix("//name()") else {
        return Ok(None);
    };
    let Some(variable) = variable.trim().strip_prefix('$') else {
        return Ok(None);
    };
    normalize_variable_qname(document, element, variable.trim()).map(Some)
}

fn parse_temporary_descendant_untyped_element(
    document: &Document,
    element: NodeId,
    expression: &str,
) -> Result<Option<(String, ExpandedName)>, CompileFailure> {
    let Some((path, sequence_type)) = expression.trim().split_once(" instance of ") else {
        return Ok(None);
    };
    let Some(type_test) = sequence_type
        .trim()
        .strip_prefix("element(")
        .and_then(|value| value.strip_suffix(')'))
    else {
        return Ok(None);
    };
    let Some((element_name, type_name)) = type_test.split_once(',') else {
        return Ok(None);
    };
    let Some((type_prefix, type_local)) = type_name.trim().split_once(':') else {
        return Ok(None);
    };
    if type_local != "untyped"
        || namespace_for_prefix(document, element, type_prefix)
            != Some("http://www.w3.org/2001/XMLSchema")
    {
        return Ok(None);
    }
    let Some((variable, descendant_name)) = path.trim().split_once("//") else {
        return Ok(None);
    };
    let Some(variable) = variable.trim().strip_prefix('$') else {
        return Ok(None);
    };
    let variable = normalize_variable_qname(document, element, variable.trim())?;
    let descendant_name = descendant_name.trim();
    if descendant_name != element_name.trim() || !is_ascii_ncname(descendant_name) {
        return Ok(None);
    }
    let name = ExpandedName {
        namespace: effective_xpath_default_namespace(document, element).map(str::to_owned),
        local: descendant_name.to_owned(),
    };
    Ok(Some((variable, name)))
}

fn parse_variable_string_value_equality(expression: &str) -> Option<(&str, &str)> {
    let (left, right) = expression.trim().split_once(" eq ")?;
    let variable = left.trim().strip_prefix('$')?;
    let value = xpath_string_literal(right.trim())?;
    is_ascii_ncname(variable).then_some((variable, value))
}

fn compile_xslt10_concat_contains(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<(Xslt10ConcatExpression, Xslt10ConcatExpression)>, CompileFailure> {
    let Some(arguments) = expression
        .trim()
        .strip_prefix("contains(")
        .and_then(|value| value.strip_suffix(')'))
        .and_then(|value| crate::xpath::static_string_experiment::split_arguments(value, 2))
        .filter(|arguments| arguments.len() == 2)
    else {
        return Ok(None);
    };
    let Some(haystack) = compile_xslt10_concat(document, element, arguments[0], location)? else {
        return Ok(None);
    };
    let Some(needle) = compile_xslt10_concat(document, element, arguments[1], location)? else {
        return Ok(None);
    };
    Ok(Some((haystack, needle)))
}

fn compile_format_number(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
    admit_xslt10_paths: bool,
) -> Result<Box<crate::xpath::format_number_experiment::FormatNumberExpression>, CompileFailure> {
    let mut format =
        parse_format_number(expression, location, admit_xslt10_paths).map_err(|failure| {
            let (code, category) = match failure.kind {
                FormatNumberFailureKind::InvalidArity => ("XPST0017", CompileCategory::Invalid),
                FormatNumberFailureKind::InvalidSyntax => ("XPST0003", CompileCategory::Invalid),
                FormatNumberFailureKind::Unsupported => ("FXXP1009", CompileCategory::Unsupported),
            };
            CompileFailure {
                code,
                category,
                detail: failure.detail,
                location: failure.location,
            }
        })?;
    if let Some(lexical) = format.requested_format_lexical().map(str::to_owned) {
        let name = super::super::compile_expanded_qname(
            document,
            element,
            &lexical,
            "format-number decimal-format name",
        )?;
        format.set_requested_format(name);
    }
    if let Some(variable) = format.requested_format_variable().map(str::to_owned) {
        format
            .set_requested_format_variable(normalize_variable_qname(document, element, &variable)?);
        format.set_static_namespaces(document.in_scope_namespaces(element));
    }
    Ok(Box::new(format))
}

pub(in crate::compile) fn compile_xslt10_literal_key_lookup(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Xslt10KeyLookup, CompileFailure> {
    compile_xslt10_key_lookup(document, element, expression, location, 0)
}

fn compile_xslt10_key_lookup(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
    nesting_depth: usize,
) -> Result<Xslt10KeyLookup, CompileFailure> {
    const MAX_NESTING_DEPTH: usize = 4;
    let expression = expression.trim();
    let close = closing_function_parenthesis(expression).ok_or_else(|| {
        invalid(
            "XPST0003",
            "key() requires a closed two-argument call",
            location,
        )
    })?;
    let arguments = &expression[4..close];
    if top_level_argument_count(arguments).is_some_and(|count| count != 2) {
        return Err(invalid(
            "XPST0017",
            "key() requires exactly two arguments",
            location,
        ));
    }
    let (name, value) = split_key_arguments(arguments).ok_or_else(|| {
        unsupported(
            "FXXP1023",
            "the admitted key() slice requires two structurally complete arguments",
            location,
        )
    })?;
    let name = compile_xslt10_key_name(document, element, name, location)?;
    let value = if value.trim_start().starts_with("key(") {
        if nesting_depth >= MAX_NESTING_DEPTH {
            return Err(unsupported(
                "FXXP1023",
                "nested key() lookup depth exceeds the admitted limit of four",
                location,
            ));
        }
        Xslt10KeyValue::NestedLookup(Box::new(compile_xslt10_key_lookup(
            document,
            element,
            value,
            location,
            nesting_depth + 1,
        )?))
    } else {
        compile_xslt10_key_value(document, element, value, location)?.ok_or_else(|| {
            unsupported(
                "FXXP1023",
                "the admitted key() slice requires a literal key name and a static atomic, variable, context-path, or nested-key lookup value",
                location,
            )
        })?
    };
    let (predicate, suffix) =
        parse_xslt10_key_predicate(document, element, expression[close + 1..].trim())?;
    let tail = if suffix.is_empty() {
        None
    } else {
        let path = if let Some(descendant) = suffix.strip_prefix("//") {
            format!(".//{descendant}")
        } else if let Some(child) = suffix.strip_prefix('/') {
            child.to_owned()
        } else {
            return Err(unsupported(
                "FXXP1023",
                "the first key() slice supports only a location-path tail",
                location,
            ));
        };
        Some(parse_xslt10_location_path(&path, location.clone()).map_err(map_path_failure)?)
    };
    Ok(Xslt10KeyLookup {
        name,
        value,
        predicate,
        tail,
        location: location.clone(),
    })
}

fn compile_xslt10_key_name(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Xslt10KeyName, CompileFailure> {
    if let Some(name) = xpath_string_literal(expression) {
        return super::super::compile_expanded_qname(document, element, name, "key() name")
            .map(Xslt10KeyName::Static);
    }
    if let Some(name) = expression
        .strip_prefix('$')
        .filter(|name| is_ascii_ncname(name))
    {
        return Ok(Xslt10KeyName::Variable {
            name: name.to_owned(),
            static_namespaces: Arc::from(document.in_scope_namespaces(element)),
        });
    }
    if let Some(expression) = compile_xslt10_concat(document, element, expression, location)?
        && expression.parts.iter().all(|part| {
            matches!(
                part,
                Xslt10ConcatPart::Literal(_) | Xslt10ConcatPart::Variable(_)
            )
        })
    {
        return Ok(Xslt10KeyName::Concat {
            expression,
            static_namespaces: Arc::from(document.in_scope_namespaces(element)),
        });
    }
    Err(unsupported(
        "FXXP1023",
        "the admitted key() name is a string literal, one unqualified variable reference, or a literal/variable concat()",
        location,
    ))
}

fn top_level_argument_count(arguments: &str) -> Option<usize> {
    if arguments.trim().is_empty() {
        return Some(0);
    }
    let mut depth = 0_usize;
    let mut quote = None;
    let mut count = 1_usize;
    for character in arguments.chars() {
        if let Some(delimiter) = quote {
            if character == delimiter {
                quote = None;
            }
            continue;
        }
        match character {
            '\'' | '"' => quote = Some(character),
            '(' => depth += 1,
            ')' => depth = depth.checked_sub(1)?,
            ',' if depth == 0 => count += 1,
            _ => {}
        }
    }
    (depth == 0 && quote.is_none()).then_some(count)
}

fn parse_xslt10_key_predicate<'a>(
    document: &Document,
    element: NodeId,
    expression: &'a str,
) -> Result<(Option<Xslt10KeyNodePredicate>, &'a str), CompileFailure> {
    let Some(predicate) = expression.strip_prefix('[') else {
        return Ok((None, expression));
    };
    let Some((predicate, suffix)) = predicate.split_once(']') else {
        return Ok((None, expression));
    };
    let predicate = predicate.trim();
    let predicate = if matches!(predicate, "last()" | "last()=position()") {
        Some(Xslt10KeyNodePredicate::Last)
    } else if let Some((name, value)) = parse_xslt10_key_attribute_predicate(predicate) {
        Some(Xslt10KeyNodePredicate::AttributeEquals {
            name: super::super::compile_expanded_qname(
                document,
                element,
                name,
                "key() predicate attribute",
            )?,
            value,
        })
    } else {
        predicate
            .strip_prefix("position()=")
            .unwrap_or(predicate)
            .trim()
            .parse::<usize>()
            .ok()
            .map(Xslt10KeyNodePredicate::Position)
    };
    Ok(predicate.map_or((None, expression), |predicate| {
        (Some(predicate), suffix.trim())
    }))
}

fn parse_xslt10_key_attribute_predicate(predicate: &str) -> Option<(&str, String)> {
    let (name, value) = predicate.split_once('=')?;
    let name = name.trim().strip_prefix('@')?;
    let value = value.trim();
    for delimiter in ['\'', '"'] {
        if let Some(value) = value
            .strip_prefix(delimiter)
            .and_then(|value| value.strip_suffix(delimiter))
            .filter(|value| !value.contains(delimiter))
        {
            return Some((name, value.to_owned()));
        }
    }
    None
}

fn closing_function_parenthesis(expression: &str) -> Option<usize> {
    let mut quote = None;
    let mut depth = 0_usize;
    for (offset, character) in expression.char_indices().skip(3) {
        if matches!(character, '\'' | '"') {
            if quote == Some(character) {
                quote = None;
            } else if quote.is_none() {
                quote = Some(character);
            }
            continue;
        }
        if quote.is_some() {
            continue;
        }
        match character {
            '(' => depth += 1,
            ')' if depth == 1 => return Some(offset),
            ')' => depth = depth.checked_sub(1)?,
            _ => {}
        }
    }
    None
}

fn split_key_arguments(arguments: &str) -> Option<(&str, &str)> {
    let mut quote = None;
    let mut depth = 0_usize;
    for (offset, character) in arguments.char_indices() {
        if matches!(character, '\'' | '"') {
            if quote == Some(character) {
                quote = None;
            } else if quote.is_none() {
                quote = Some(character);
            }
        } else if quote.is_none() {
            match character {
                '(' => depth += 1,
                ')' => depth = depth.checked_sub(1)?,
                ',' if depth == 0 => {
                    let name = arguments[..offset].trim();
                    let value = arguments[offset + 1..].trim();
                    return (!name.is_empty() && !value.is_empty()).then_some((name, value));
                }
                _ => {}
            }
        }
    }
    None
}

fn compile_xslt10_key_value(
    document: &Document,
    element: NodeId,
    value: &str,
    location: &SourceLocation,
) -> Result<Option<Xslt10KeyValue>, CompileFailure> {
    if let Some(variable) = value
        .strip_prefix('$')
        .filter(|variable| is_ascii_ncname(variable))
    {
        Ok(Some(Xslt10KeyValue::Variable(variable.to_owned())))
    } else if let Some(value) = xpath_string_literal(value) {
        Ok(Some(Xslt10KeyValue::Static(value.to_owned())))
    } else if let Some(expression) = compile_binary_numeric_node(value, location, false, true)
        && let Some(value) = crate::xpath::binary_numeric_experiment::fold_source_free(&expression)
    {
        Ok(Some(Xslt10KeyValue::Static(value)))
    } else if let Some(concat) = compile_xslt10_concat(document, element, value, location)? {
        Ok(Some(Xslt10KeyValue::Concat(Box::new(concat))))
    } else if let Some(path) = value.trim().strip_prefix("current()/") {
        Ok(parse_xslt10_location_path(path, location.clone())
            .ok()
            .map(Xslt10KeyValue::ContextPath))
    } else {
        Ok(parse_xslt10_location_path(value, location.clone())
            .ok()
            .map(Xslt10KeyValue::ContextPath))
    }
}

fn parse_xslt10_variable_string_length(expression: &str) -> Option<&str> {
    let variable = expression
        .trim()
        .strip_prefix("string-length(")?
        .strip_suffix(')')?
        .trim()
        .strip_prefix('$')?;
    is_ascii_ncname(variable).then_some(variable)
}

fn parse_xslt10_variable_string_length_times_integer(expression: &str) -> Option<(&str, usize)> {
    let (left, operator, right) = crate::xpath::binary_numeric_experiment::split_paths(expression)?;
    if operator != crate::xpath::binary_numeric_experiment::BinaryNumericOperator::Multiply {
        return None;
    }
    let variable = left
        .trim()
        .strip_prefix("string-length(")?
        .strip_suffix(')')?
        .trim()
        .strip_prefix("string(")?
        .strip_suffix(')')?
        .trim()
        .strip_prefix('$')?;
    let factor = right.trim().parse().ok()?;
    (is_ascii_ncname(variable) && factor > 0).then_some((variable, factor))
}

pub(super) fn parse_variable_boolean_call(expression: &str) -> Option<&str> {
    let variable = expression
        .trim()
        .strip_prefix("boolean(")?
        .strip_suffix(')')?
        .trim()
        .strip_prefix('$')?;
    is_ascii_ncname(variable).then_some(variable)
}

pub(super) fn parse_xslt10_variable_conversion<'a>(
    expression: &'a str,
    function: &str,
) -> Option<&'a str> {
    let variable = expression
        .trim()
        .strip_prefix(function)?
        .trim_start_matches([' ', '\t', '\r', '\n'])
        .strip_prefix('(')?
        .strip_suffix(')')?
        .trim()
        .strip_prefix('$')?;
    is_ascii_ncname(variable).then_some(variable)
}

fn parse_xslt10_variable_division_string(expression: &str) -> Option<(&str, &str)> {
    let expression = expression.trim();
    let division = expression
        .strip_prefix("string(")
        .and_then(|value| value.strip_suffix(')'))
        .unwrap_or(expression);
    let (numerator, operator, denominator) =
        crate::xpath::binary_numeric_experiment::split_paths(division)?;
    if operator != BinaryNumericOperator::Divide {
        return None;
    }
    let numerator = numerator.trim().strip_prefix('$')?;
    let denominator = denominator.trim().strip_prefix('$')?;
    (is_ascii_ncname(numerator) && is_ascii_ncname(denominator)).then_some((numerator, denominator))
}

pub(super) fn compile_xslt10_variable_position_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<(LocationPath, String, bool)>, CompileFailure> {
    let expression = expression.trim();
    let Some(body) = expression.strip_suffix(']') else {
        return Ok(None);
    };
    let Some(open) = body.rfind('[') else {
        return Ok(None);
    };
    let path = body[..open].trim();
    // Applying the predicate after evaluating an arbitrary multi-step path is
    // not equivalent to XPath's per-step predicate focus.  Admit only the
    // single child-step shape until the general path plan can retain that
    // focus boundary.
    if path.contains('/') {
        return Ok(None);
    }
    let predicate = body[open + 1..].trim();
    let Some((variable, explicit_position_comparison)) =
        parse_variable_position_predicate(predicate)
    else {
        return Ok(None);
    };
    let mut path = parse_location_path(path, location.clone()).map_err(map_path_failure)?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    Ok(Some((
        path,
        variable.to_owned(),
        explicit_position_comparison,
    )))
}

fn compile_xslt10_descendant_child_variable_position_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<(LocationPath, String)>, CompileFailure> {
    let expression = expression.trim();
    let Some(body) = expression.strip_suffix(']') else {
        return Ok(None);
    };
    let Some((path, predicate)) = body.rsplit_once('[') else {
        return Ok(None);
    };
    let Some(child_name) = path.trim().strip_prefix(".//") else {
        return Ok(None);
    };
    let Some(variable) = predicate.trim().strip_prefix('$') else {
        return Ok(None);
    };
    if !is_ascii_ncname(child_name) || !is_ascii_ncname(variable) {
        return Ok(None);
    }
    let mut path = parse_location_path(path.trim(), location.clone()).map_err(map_path_failure)?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        apply_default_namespace(&mut path, namespace);
    }
    Ok(Some((path, variable.to_owned())))
}

fn compile_xslt10_grouped_position_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<
    Option<(
        LocationPath,
        crate::xslt::golden_semantics_experiment::Xslt10PositionOperand,
        LocationPath,
    )>,
    CompileFailure,
> {
    use crate::xslt::golden_semantics_experiment::Xslt10PositionOperand;
    let expression = expression.trim();
    let Some(selection_end) = matching_outer_parenthesis(expression) else {
        return Ok(None);
    };
    let selection = crate::xpath::path_experiment::strip_enclosing_path_parentheses(
        expression[1..selection_end].trim(),
    );
    let remainder = expression[selection_end + 1..].trim();
    let Some((predicate, suffix)) = remainder
        .strip_prefix('[')
        .and_then(|value| value.split_once("]/"))
    else {
        return Ok(None);
    };
    let position = if let Some(variable) = predicate.trim().strip_prefix('$') {
        Xslt10PositionOperand::Variable(normalize_variable_qname(document, element, variable)?)
    } else if crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(predicate)
        .is_some()
    {
        Xslt10PositionOperand::Literal(predicate.trim().to_owned())
    } else {
        return Ok(None);
    };
    if selection.is_empty() || suffix.trim().is_empty() || suffix.trim_start().starts_with('/') {
        return Ok(None);
    }
    let mut selection =
        parse_location_path(selection, location.clone()).map_err(map_path_failure)?;
    let mut suffix =
        parse_location_path(suffix.trim(), location.clone()).map_err(map_path_failure)?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        apply_default_namespace(&mut selection, namespace);
        apply_default_namespace(&mut suffix, namespace);
    }
    Ok(Some((selection, position, suffix)))
}

fn matching_outer_parenthesis(expression: &str) -> Option<usize> {
    if !expression.starts_with('(') {
        return None;
    }
    let mut quote = None;
    let mut depth = 0_usize;
    for (offset, character) in expression.char_indices() {
        if matches!(character, '\'' | '"') {
            if quote == Some(character) {
                quote = None;
            } else if quote.is_none() {
                quote = Some(character);
            }
            continue;
        }
        if quote.is_some() {
            continue;
        }
        match character {
            '(' => depth += 1,
            ')' if depth == 1 => return Some(offset),
            ')' => depth = depth.checked_sub(1)?,
            _ => {}
        }
    }
    None
}

fn apply_default_namespace(path: &mut LocationPath, namespace: &str) {
    for step in &mut path.steps {
        if let PathStep::ChildNamed(local) = step {
            *step = PathStep::ChildExpandedName(ExpandedName {
                namespace: Some(namespace.to_owned()),
                local: local.clone(),
            });
        }
    }
}

pub(super) fn parse_variable_position_predicate(predicate: &str) -> Option<(&str, bool)> {
    let predicate = predicate.trim();
    if let Some(variable) = predicate
        .strip_prefix('$')
        .filter(|name| is_ascii_ncname(name))
    {
        return Some((variable, false));
    }
    let (left, right) = predicate.split_once('=')?;
    let variable = if left.trim() == "position()" {
        right.trim().strip_prefix('$')?
    } else if right.trim() == "position()" {
        left.trim().strip_prefix('$')?
    } else {
        return None;
    };
    is_ascii_ncname(variable).then_some((variable, true))
}

pub(super) fn compile_xslt10_variable_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<(String, LocationPath)>, CompileFailure> {
    let expression = expression.trim();
    let Some((variable, relative)) = expression
        .strip_prefix('$')
        .and_then(|value| value.split_once('/'))
    else {
        return Ok(None);
    };
    let valid_name = is_ascii_ncname(variable)
        || variable
            .split_once(':')
            .is_some_and(|(prefix, local)| is_ascii_ncname(prefix) && is_ascii_ncname(local));
    if !valid_name || relative.is_empty() {
        return Ok(None);
    }
    let variable = normalize_variable_qname(document, element, variable)?;
    let descendant_path;
    let relative = if let Some(descendant) = relative.strip_prefix('/') {
        descendant_path = format!(".//{descendant}");
        descendant_path.as_str()
    } else {
        relative
    };
    let mut path = parse_location_path(relative, location.clone()).map_err(map_path_failure)?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    Ok(Some((variable, path)))
}

pub(super) fn compile_xslt10_path_string_function(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<Xslt10PathStringFunction>, CompileFailure> {
    let expression = expression.trim();
    let Some((kind, arguments)) = [
        (Xslt10PathStringFunctionKind::Contains, "contains("),
        (Xslt10PathStringFunctionKind::StartsWith, "starts-with("),
        (
            Xslt10PathStringFunctionKind::SubstringBefore,
            "substring-before(",
        ),
        (
            Xslt10PathStringFunctionKind::SubstringAfter,
            "substring-after(",
        ),
    ]
    .into_iter()
    .find_map(|(kind, prefix)| {
        expression
            .strip_prefix(prefix)
            .and_then(|value| value.strip_suffix(')'))
            .map(|arguments| (kind, arguments))
    }) else {
        return Ok(None);
    };
    let Some(arguments) = crate::xpath::static_string_experiment::split_arguments(arguments, 2)
    else {
        return Ok(None);
    };
    let [path, operand] = arguments.as_slice() else {
        return Ok(None);
    };
    let operand = operand.trim();
    let mut path = parse_location_path(path.trim(), location.clone()).map_err(map_path_failure)?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    let operand = if let Some(literal) = xpath_string_literal(operand) {
        Xslt10StringOperand::Literal(literal.to_owned())
    } else if kind == Xslt10PathStringFunctionKind::Contains {
        let mut operand =
            parse_location_path(operand, location.clone()).map_err(map_path_failure)?;
        if let Some(namespace) = effective_xpath_default_namespace(document, element) {
            for step in &mut operand.steps {
                if let PathStep::ChildNamed(local) = step {
                    *step = PathStep::ChildExpandedName(ExpandedName {
                        namespace: Some(namespace.to_owned()),
                        local: local.clone(),
                    });
                }
            }
        }
        Xslt10StringOperand::Path(operand)
    } else {
        return Ok(None);
    };
    Ok(Some(Xslt10PathStringFunction {
        kind,
        path,
        operand,
    }))
}

fn compile_xslt10_variable_string_function(
    expression: &str,
) -> Option<Xslt10VariableStringFunction> {
    let expression = expression.trim();
    let (kind, arguments) = [
        (Xslt10PathStringFunctionKind::Contains, "contains("),
        (Xslt10PathStringFunctionKind::StartsWith, "starts-with("),
        (
            Xslt10PathStringFunctionKind::SubstringBefore,
            "substring-before(",
        ),
        (
            Xslt10PathStringFunctionKind::SubstringAfter,
            "substring-after(",
        ),
    ]
    .into_iter()
    .find_map(|(kind, prefix)| {
        expression
            .strip_prefix(prefix)
            .and_then(|value| value.strip_suffix(')'))
            .map(|arguments| (kind, arguments))
    })?;
    let arguments = crate::xpath::static_string_experiment::split_arguments(arguments, 2)?;
    let [variable, operand] = arguments.as_slice() else {
        return None;
    };
    let variable = variable.trim().strip_prefix('$')?;
    if !is_ascii_ncname(variable) {
        return None;
    }
    Some(Xslt10VariableStringFunction {
        kind,
        variable: variable.to_owned(),
        operand: xpath_string_literal(operand)?.to_owned(),
    })
}

pub(super) fn compile_xslt10_sum_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<LocationPath>, CompileFailure> {
    let Some(argument) = expression
        .trim()
        .strip_prefix("sum(")
        .and_then(|value| value.strip_suffix(')'))
        .map(str::trim)
        .filter(|argument| !argument.is_empty() && !argument.starts_with('$'))
    else {
        return Ok(None);
    };
    let mut path = parse_location_path(argument, location.clone()).map_err(map_path_failure)?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    Ok(Some(path))
}

pub(super) fn compile_xslt10_path_substring(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<Xslt10PathSubstring>, CompileFailure> {
    let Some(arguments) = expression
        .trim()
        .strip_prefix("substring(")
        .and_then(|value| value.strip_suffix(')'))
    else {
        return Ok(None);
    };
    let Some(arguments) = crate::xpath::static_string_experiment::split_arguments(arguments, 3)
    else {
        return Ok(None);
    };
    let [path, start, remainder @ ..] = arguments.as_slice() else {
        return Ok(None);
    };
    if remainder.len() > 1 {
        return Ok(None);
    }
    let Some(start) = crate::xpath::static_string_experiment::parse_finite_number(start) else {
        return Ok(None);
    };
    let length = match remainder.first() {
        Some(length) => {
            let Some(length) = crate::xpath::static_string_experiment::parse_finite_number(length)
            else {
                return Ok(None);
            };
            Some(length.to_bits())
        }
        None => None,
    };
    let mut path = parse_location_path(path, location.clone()).map_err(map_path_failure)?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    Ok(Some(Xslt10PathSubstring {
        path,
        start_bits: start.to_bits(),
        length_bits: length,
    }))
}

fn compile_xslt10_variable_substring(expression: &str) -> Option<Xslt10VariableSubstring> {
    let arguments = expression
        .trim()
        .strip_prefix("substring(")?
        .strip_suffix(')')?;
    let arguments = crate::xpath::static_string_experiment::split_arguments(arguments, 3)?;
    let [variable, start, remainder @ ..] = arguments.as_slice() else {
        return None;
    };
    if remainder.len() > 1 {
        return None;
    }
    let variable = variable.trim().strip_prefix('$')?;
    if !is_ascii_ncname(variable) {
        return None;
    }
    let start = crate::xpath::static_string_experiment::parse_finite_number(start)?;
    let length = match remainder.first() {
        Some(length) => {
            Some(crate::xpath::static_string_experiment::parse_finite_number(length)?.to_bits())
        }
        None => None,
    };
    Some(Xslt10VariableSubstring {
        variable: variable.to_owned(),
        start_bits: start.to_bits(),
        length_bits: length,
    })
}

fn compile_xslt10_path_translate(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<Xslt10PathTranslate>, CompileFailure> {
    let Some(arguments) = expression
        .trim()
        .strip_prefix("translate(")
        .and_then(|value| value.strip_suffix(')'))
    else {
        return Ok(None);
    };
    let Some(arguments) = crate::xpath::static_string_experiment::split_arguments(arguments, 3)
    else {
        return Ok(None);
    };
    let [path, search, replacement] = arguments.as_slice() else {
        return Ok(None);
    };
    let (Some(search), Some(replacement)) = (
        xpath_string_literal(search),
        xpath_string_literal(replacement),
    ) else {
        return Ok(None);
    };
    let mut path = parse_location_path(path, location.clone()).map_err(map_path_failure)?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    Ok(Some(Xslt10PathTranslate {
        path,
        search: search.to_owned(),
        replacement: replacement.to_owned(),
    }))
}

pub(super) fn compile_xslt10_normalized_variable_translate(
    expression: &str,
    admit: impl FnOnce(&str, &str, &str) -> bool,
) -> Option<Xslt10NormalizedVariableTranslate> {
    let arguments = expression
        .trim()
        .strip_prefix("translate(")?
        .strip_suffix(')')?;
    let arguments = crate::xpath::static_string_experiment::split_arguments(arguments, 3)?;
    let [value, search, replacement] = arguments.as_slice() else {
        return None;
    };
    let variable = value
        .trim()
        .strip_prefix("normalize-space($")?
        .strip_suffix(')')?;
    let search = xpath_string_literal(search)?;
    let replacement = xpath_string_literal(replacement)?;
    if !is_ascii_ncname(variable.trim()) || !admit(variable, search, replacement) {
        return None;
    }
    Some(Xslt10NormalizedVariableTranslate {
        variable: variable.trim().to_owned(),
        search: search.to_owned(),
        replacement: replacement.to_owned(),
    })
}

fn compile_xslt10_composed_path_translate(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<Xslt10ComposedPathTranslate>, CompileFailure> {
    let Some(arguments) = expression
        .trim()
        .strip_prefix("translate(")
        .and_then(|value| value.strip_suffix(')'))
    else {
        return Ok(None);
    };
    let Some(arguments) = crate::xpath::static_string_experiment::split_arguments(arguments, 3)
    else {
        return Ok(None);
    };
    let [path, search, replacement] = arguments.as_slice() else {
        return Ok(None);
    };
    let Some(search) = compile_xslt10_translate_operand(document, element, search, location)?
    else {
        return Ok(None);
    };
    let Some(replacement) =
        compile_xslt10_translate_operand(document, element, replacement, location)?
    else {
        return Ok(None);
    };
    if matches!(search, Xslt10TranslateOperand::Literal(_))
        && matches!(replacement, Xslt10TranslateOperand::Literal(_))
    {
        return Ok(None);
    }
    let mut path = parse_location_path(path, location.clone()).map_err(map_path_failure)?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    Ok(Some(Xslt10ComposedPathTranslate {
        path,
        search,
        replacement,
    }))
}

fn compile_xslt10_translate_operand(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<Xslt10TranslateOperand>, CompileFailure> {
    if let Some(literal) = xpath_string_literal(expression) {
        return Ok(Some(Xslt10TranslateOperand::Literal(literal.to_owned())));
    }
    compile_xslt10_concat(document, element, expression, location)
        .map(|concat| concat.map(Xslt10TranslateOperand::Concat))
}

pub(super) fn parse_xslt10_variable_position_selection(expression: &str) -> Option<(&str, &str)> {
    let (variable, predicate) = expression.trim().strip_prefix('$')?.split_once('[')?;
    let predicate = predicate.strip_suffix(']')?.trim();
    let position = predicate
        .strip_prefix("number(")
        .and_then(|value| value.strip_suffix(')'))
        .unwrap_or(predicate)
        .trim();
    let position_variable = position.strip_prefix('$')?;
    (is_ascii_ncname(variable) && is_ascii_ncname(position_variable))
        .then_some((variable, position_variable))
}

pub(super) fn parse_xslt10_variable_node_position(
    expression: &str,
) -> Option<(&str, Xslt10NodePosition)> {
    let (variable, predicate) = expression.trim().strip_prefix('$')?.split_once('[')?;
    let predicate = predicate.strip_suffix(']')?.trim();
    if !is_ascii_ncname(variable) {
        return None;
    }
    let position = parse_xslt10_node_position(predicate)?;
    Some((variable, position))
}

pub(super) fn parse_xslt10_node_position(predicate: &str) -> Option<Xslt10NodePosition> {
    let predicate = predicate.trim();
    if predicate == "last()" {
        return Some(Xslt10NodePosition::Last);
    }
    if let Some(offset) = predicate.strip_prefix("last()").map(str::trim)
        && let Some(offset) = offset.strip_prefix('-').map(str::trim)
    {
        let offset = offset.parse::<usize>().ok()?;
        return (offset > 0).then_some(Xslt10NodePosition::LastMinus(offset));
    }
    let index = predicate.parse::<usize>().ok()?;
    (index > 0).then_some(Xslt10NodePosition::Index(index))
}

fn parse_xslt10_variable_boolean_and(expression: &str) -> Option<(&str, &str)> {
    let (left, right) = expression.trim().split_once(" and ")?;
    let left = left.trim().strip_prefix('$')?;
    let right = right.trim().strip_prefix('$')?;
    (is_ascii_ncname(left) && is_ascii_ncname(right)).then_some((left, right))
}

pub(super) fn parse_xslt10_variable_boolean_comparison(
    expression: &str,
) -> Option<(&str, bool, bool)> {
    let mut expression = expression.trim();
    let mut invert = false;
    if let Some(inner) = expression
        .strip_prefix("not(")
        .and_then(|value| value.strip_suffix(')'))
    {
        expression = inner.trim();
        invert = true;
    }
    let (left, right, mut equal) = if let Some((left, right)) = expression.split_once("!=") {
        (left.trim(), right.trim(), false)
    } else {
        let (left, right) = expression.split_once('=')?;
        (left.trim(), right.trim(), true)
    };
    equal ^= invert;
    let parse_boolean = |candidate: &str| match candidate {
        "true()" => Some(true),
        "false()" => Some(false),
        _ => None,
    };
    parse_boolean_comparison_variable(left)
        .zip(parse_boolean(right))
        .or_else(|| parse_boolean_comparison_variable(right).zip(parse_boolean(left)))
        .map(|(variable, value)| (variable, value, equal))
}

fn parse_boolean_comparison_variable(candidate: &str) -> Option<&str> {
    candidate
        .strip_prefix('$')
        .filter(|variable| is_ascii_ncname(variable))
}

pub(super) fn parse_xslt10_variable_string_variables_comparison(
    expression: &str,
) -> Option<(&str, &str, bool)> {
    let (left, right, equal) = if let Some((left, right)) = expression.split_once("!=") {
        (left.trim(), right.trim(), false)
    } else {
        let (left, right) = expression.split_once('=')?;
        (left.trim(), right.trim(), true)
    };
    if left.contains(['=', '!']) || right.contains(['=', '!']) {
        return None;
    }
    Some((
        parse_boolean_comparison_variable(left)?,
        parse_boolean_comparison_variable(right)?,
        equal,
    ))
}

pub(super) fn compile_variable_contains(
    expression: &str,
    visible: impl Fn(&str) -> bool,
) -> Option<ValueExpression> {
    let arguments = expression
        .trim()
        .strip_prefix("contains(")?
        .strip_suffix(')')?;
    let (haystack, needle) = arguments.split_once(',')?;
    let haystack = parse_boolean_comparison_variable(haystack.trim())?;
    let needle = parse_boolean_comparison_variable(needle.trim())?;
    (visible(haystack) && visible(needle)).then(|| ValueExpression::Xslt10VariableContains {
        haystack: haystack.to_owned(),
        needle: needle.to_owned(),
    })
}

fn variable_atomic_parts(expression: &str) -> Option<(&str, &str, bool, bool)> {
    let mut expression = expression.trim();
    let mut negate = false;
    if let Some(inner) = expression
        .strip_prefix("not(")
        .and_then(|value| value.strip_suffix(')'))
    {
        expression = inner.trim();
        negate = true;
    }
    let (left, right, equal) = if let Some((left, right)) = expression.split_once("!=") {
        (left.trim(), right.trim(), false)
    } else {
        let (left, right) = expression.split_once('=')?;
        (left.trim(), right.trim(), true)
    };
    let (variable, atomic) = parse_boolean_comparison_variable(left)
        .map(|variable| (variable, right))
        .or_else(|| parse_boolean_comparison_variable(right).map(|variable| (variable, left)))?;
    Some((variable, atomic, equal, negate))
}

pub(super) fn selected_variable_atomic_comparison(
    expression: &str,
    bindings: &[String],
) -> Option<ValueExpression> {
    let (variable, atomic, equal, negate) = variable_atomic_parts(expression)?;
    if !bindings.iter().any(|name| name == variable) {
        return None;
    }
    lower_variable_atomic_comparison(variable, atomic, equal, negate, true)
}

fn parse_xslt10_variable_atomic_comparison(expression: &str) -> Option<ValueExpression> {
    let (variable, atomic, equal, negate) = variable_atomic_parts(expression)?;
    lower_variable_atomic_comparison(variable, atomic, equal, negate, false)
}

fn lower_variable_atomic_comparison(
    variable: &str,
    atomic: &str,
    equal: bool,
    negate: bool,
    bounded: bool,
) -> Option<ValueExpression> {
    if let Some(value) = xpath_string_literal(atomic) {
        if bounded && !value.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return None;
        }
        return Some(ValueExpression::Xslt10VariableStringComparison {
            variable: variable.to_owned(),
            value: value.to_owned(),
            equal,
            negate,
        });
    }
    if bounded && !atomic.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    atomic
        .parse::<i32>()
        .ok()
        .map(|value| ValueExpression::Xslt10VariableNumberComparison {
            variable: variable.to_owned(),
            value,
            equal,
            negate,
        })
}

fn compile_xslt10_number_path_comparison(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<ValueExpression>, CompileFailure> {
    let expression = strip_xslt10_parentheses(expression.trim());
    let (left, right, equal) = if let Some((left, right)) = expression.split_once("!=") {
        (left.trim(), right.trim(), false)
    } else {
        let Some((left, right)) = expression.split_once('=') else {
            return Ok(None);
        };
        (left.trim(), right.trim(), true)
    };
    for (path_operand, constant_operand) in [(left, right), (right, left)] {
        let path_operand = strip_xslt10_parentheses(path_operand);
        let Some(path) = compile_number_path(document, element, path_operand, location)? else {
            continue;
        };
        let constant_operand = strip_xslt10_parentheses(constant_operand);
        let Some(value) = crate::xpath::constant_numeric_experiment::fold_xslt10_finite_arithmetic(
            constant_operand,
        ) else {
            continue;
        };
        return Ok(Some(ValueExpression::Xslt10NumberPathComparison {
            path,
            value,
            equal,
        }));
    }
    Ok(None)
}

fn strip_xslt10_parentheses(mut expression: &str) -> &str {
    loop {
        let bytes = expression.as_bytes();
        if bytes.first() != Some(&b'(') || bytes.last() != Some(&b')') {
            return expression;
        }
        let mut depth = 0_usize;
        let mut encloses_all = true;
        for (index, byte) in bytes.iter().copied().enumerate() {
            match byte {
                b'(' => depth += 1,
                b')' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 && index + 1 != bytes.len() {
                        encloses_all = false;
                        break;
                    }
                }
                _ => {}
            }
        }
        if !encloses_all || depth != 0 {
            return expression;
        }
        expression = expression[1..expression.len() - 1].trim();
    }
}

fn compile_binary_numeric_path(
    expression: &str,
    location: &SourceLocation,
    static_context: ValueStaticContext,
) -> Option<ValueExpression> {
    compile_binary_numeric_path_with_variables(expression, location, static_context, true)
}

fn compile_binary_numeric_path_with_variables(
    expression: &str,
    location: &SourceLocation,
    static_context: ValueStaticContext,
    allow_variables: bool,
) -> Option<ValueExpression> {
    let xslt10_compatibility = static_context.compatibility == ValueCompatibilityMode::Xslt10;
    let root =
        compile_binary_numeric_node(expression, location, allow_variables, xslt10_compatibility)?;
    let admitted_root = matches!(
        root,
        BinaryNumericNode::Literal(_) | BinaryNumericNode::Operation { .. }
    ) || matches!(
        &root,
        BinaryNumericNode::Negate(operand)
            if matches!(operand.as_ref(), BinaryNumericNode::PathUnion(_))
    );
    if !admitted_root {
        return None;
    }
    let selection = match static_context.compatibility {
        ValueCompatibilityMode::Xslt10 => {
            crate::xpath::binary_numeric_experiment::NumericOperandSelection::FirstInDocumentOrder
        }
        ValueCompatibilityMode::Modern => {
            crate::xpath::binary_numeric_experiment::NumericOperandSelection::ZeroOrOne
        }
    };
    Some(ValueExpression::BinaryNumeric(Box::new(
        crate::xpath::binary_numeric_experiment::BinaryNumericExpression {
            root,
            selection,
            location: location.clone(),
        },
    )))
}

pub(super) fn compile_template_argument_binary_numeric(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Option<crate::xpath::binary_numeric_experiment::BinaryNumericExpression> {
    let static_context = ValueStaticContext::for_element(document, element);
    match compile_binary_numeric_path_with_variables(expression, location, static_context, true)? {
        ValueExpression::BinaryNumeric(expression) => Some(*expression),
        _ => None,
    }
}

pub(super) fn compile_xslt10_binary_numeric(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Option<crate::xpath::binary_numeric_experiment::BinaryNumericExpression> {
    compile_binary_numeric_with_compatibility(
        expression,
        location,
        ValueStaticContext::for_element(document, element).compatibility,
    )
}

pub(super) fn compile_binary_numeric_with_compatibility(
    expression: &str,
    location: &SourceLocation,
    compatibility: ValueCompatibilityMode,
) -> Option<crate::xpath::binary_numeric_experiment::BinaryNumericExpression> {
    if compatibility != ValueCompatibilityMode::Xslt10 {
        return None;
    }
    match compile_binary_numeric_path(expression, location, ValueStaticContext { compatibility })? {
        ValueExpression::BinaryNumeric(expression) => Some(*expression),
        _ => None,
    }
}

fn compile_binary_numeric_node(
    expression: &str,
    location: &SourceLocation,
    allow_xslt10_variables: bool,
    xslt10_compatibility: bool,
) -> Option<crate::xpath::binary_numeric_experiment::BinaryNumericNode> {
    use crate::xpath::binary_numeric_experiment::BinaryNumericNode;
    if let Some((left, operator, right)) =
        crate::xpath::binary_numeric_experiment::split_paths(expression)
    {
        return Some(BinaryNumericNode::Operation {
            left: Box::new(compile_binary_numeric_node(
                left,
                location,
                allow_xslt10_variables,
                xslt10_compatibility,
            )?),
            operator,
            right: Box::new(compile_binary_numeric_node(
                right,
                location,
                allow_xslt10_variables,
                xslt10_compatibility,
            )?),
        });
    }
    let (operand, negate) = crate::xpath::binary_numeric_experiment::signed_path(expression)?;
    if negate {
        return Some(BinaryNumericNode::Negate(Box::new(
            compile_binary_numeric_node(
                operand,
                location,
                allow_xslt10_variables,
                xslt10_compatibility,
            )?,
        )));
    }
    if let Some(value) = numeric_literal(operand, xslt10_compatibility) {
        return Some(BinaryNumericNode::Literal(value));
    }
    if operand == "position()" {
        return Some(BinaryNumericNode::ContextPosition);
    }
    if operand == "last()" {
        return Some(BinaryNumericNode::ContextSize);
    }
    if let Some(operand) = operand
        .strip_prefix("floor(")
        .and_then(|operand| operand.strip_suffix(')'))
    {
        return Some(BinaryNumericNode::Floor(Box::new(
            compile_binary_numeric_node(
                operand,
                location,
                allow_xslt10_variables,
                xslt10_compatibility,
            )?,
        )));
    }
    if let Some(operand) = operand
        .strip_prefix("round(")
        .and_then(|operand| operand.strip_suffix(')'))
    {
        return Some(BinaryNumericNode::Round(Box::new(
            compile_binary_numeric_node(
                operand,
                location,
                allow_xslt10_variables,
                xslt10_compatibility,
            )?,
        )));
    }
    if xslt10_compatibility && operand.starts_with("count(") {
        return compile_binary_numeric_count(operand, location);
    }
    if let Some(alternatives) = split_top_level_union(operand) {
        let alternatives = alternatives
            .into_iter()
            .map(str::trim)
            .map(|alternative| parse_location_path(alternative, location.clone()).ok())
            .collect::<Option<Vec<_>>>()?;
        return Some(BinaryNumericNode::PathUnion(alternatives));
    }
    let operand = if allow_xslt10_variables {
        operand
            .strip_prefix("number(")
            .and_then(|operand| operand.strip_suffix(')'))
            .map_or(operand, str::trim)
    } else {
        operand
    };
    if allow_xslt10_variables
        && let Some(variable) = operand.strip_prefix('$')
        && is_ascii_ncname(variable)
    {
        return Some(BinaryNumericNode::Variable(variable.to_owned()));
    }
    Some(BinaryNumericNode::Path {
        path: if xslt10_compatibility {
            parse_xslt10_location_path(operand, location.clone()).ok()?
        } else {
            parse_location_path(operand, location.clone()).ok()?
        },
        negate: false,
    })
}

fn compile_binary_numeric_count(
    operand: &str,
    location: &SourceLocation,
) -> Option<BinaryNumericNode> {
    let path = operand.strip_prefix("count(")?.strip_suffix(')')?;
    Some(BinaryNumericNode::CountPath(
        parse_xslt10_location_path(path.trim(), location.clone()).ok()?,
    ))
}

fn numeric_literal(
    operand: &str,
    xslt10_compatibility: bool,
) -> Option<crate::xpath::binary_numeric_experiment::ExactRational> {
    crate::xpath::binary_numeric_experiment::ExactRational::parse_decimal(operand).or_else(|| {
        xslt10_compatibility
            .then(|| xpath_string_literal(operand))
            .flatten()
            .and_then(|value| {
                crate::xpath::binary_numeric_experiment::ExactRational::parse_decimal(value.trim())
            })
    })
}

fn compile_location_path_or_missing_context(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
    static_context: ValueStaticContext,
) -> Result<ValueExpression, CompileFailure> {
    let path = match static_context.compatibility {
        ValueCompatibilityMode::Modern => parse_location_path(expression, location.clone()),
        ValueCompatibilityMode::Xslt10 => parse_xslt10_location_path(expression, location.clone()),
    }
    .or_else(|failure| {
        let is_simple_qualified_path = expression.contains(':')
            && !expression.contains('*')
            && !expression.contains("::")
            && !expression.contains(['(', ')', '[', ']']);
        if matches!(failure, PathFailure::Unsupported { .. }) && is_simple_qualified_path {
            parse_qualified_child_path(expression, location.clone(), |prefix| {
                namespace_for_prefix(document, element, prefix).map(str::to_owned)
            })
        } else {
            Err(failure)
        }
    });
    match path {
        Ok(path) => Ok(match static_context.compatibility {
            ValueCompatibilityMode::Modern => ValueExpression::LocationPath(path),
            ValueCompatibilityMode::Xslt10 => ValueExpression::Xslt10FirstNodeLocationPath(path),
        }),
        Err(failure @ PathFailure::Unsupported { .. }) => {
            if let Some(requirement) = classify_missing_context(expression, location.clone()) {
                Ok(ValueExpression::ContextRequiredOnly(requirement.location))
            } else {
                Err(map_path_failure(failure))
            }
        }
        Err(failure) => Err(map_path_failure(failure)),
    }
}

fn compile_xslt10_current_path(
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<LocationPath>, CompileFailure> {
    if let Some(relative) = expression.trim().strip_prefix("current()/") {
        return parse_xslt10_location_path(relative, location.clone())
            .map(Some)
            .map_err(map_path_failure);
    }
    let normalized = if expression.matches("[current()]").count() == 1
        && !expression.contains("[count(current())]")
    {
        expression.replace("[current()]", "")
    } else if expression.matches("[count(current())]").count() == 1 {
        expression.replace("[count(current())]", "[1]")
    } else {
        return Ok(None);
    };
    let normalized = normalized
        .strip_prefix('(')
        .and_then(|value| value.strip_suffix(")[1]"))
        .unwrap_or(&normalized);
    parse_location_path(normalized, location.clone())
        .map(Some)
        .map_err(map_path_failure)
}

pub(super) struct SameNameAttributePredicate<'a> {
    attribute: &'a str,
    value: &'a str,
}

impl SameNameAttributePredicate<'_> {
    pub(super) fn lower(&self) -> ValueExpression {
        ValueExpression::Xslt10FirstDescendantSameNameAttribute {
            attribute: self.attribute.to_owned(),
            value: self.value.to_owned(),
        }
    }
}

/// Returns borrowed operands, or a syntax error for a split function name in
/// this otherwise recognized predicate.
pub(super) fn parse_xslt10_same_name_attribute_descendants(
    expression: &str,
) -> Result<Option<SameNameAttributePredicate<'_>>, &'static str> {
    let Some(predicate) = expression
        .trim()
        .strip_prefix("//*[")
        .and_then(|s| s.strip_suffix(']'))
    else {
        return Ok(None);
    };
    let Some((left, right)) = boolean_expression_compiler::split_top_level_and(predicate) else {
        return Ok(None);
    };
    let (attribute_test, comparison) = if left.starts_with('@') {
        (left, right)
    } else {
        (right, left)
    };
    let Some((attribute, literal)) = attribute_test
        .strip_prefix('@')
        .and_then(|test| test.split_once('='))
    else {
        return Ok(None);
    };
    let attribute = attribute.trim();
    let literal = literal.trim();
    let Some(value) = xpath_string_literal(literal) else {
        return Ok(None);
    };
    if !is_ascii_ncname(attribute) || value.contains(&literal[..1]) {
        return Ok(None);
    }

    // Each punctuation mark delimits a token. Whitespace can surround a
    // function name, but cannot join separate name tokens into a function.
    let mut rest = comparison;
    let mut split_name = false;
    for token in ["name", "(", ")", "=", "name", "(", "current", "(", ")", ")"] {
        rest = rest.trim_start_matches([' ', '\t', '\r', '\n']);
        if let Some(tail) = rest.strip_prefix(token) {
            rest = tail;
        } else if token.len() > 1 {
            for letter in token.chars() {
                let Some(tail) = rest.strip_prefix(letter) else {
                    return Ok(None);
                };
                rest = tail.trim_start_matches([' ', '\t', '\r', '\n']);
            }
            split_name = true;
        } else {
            return Ok(None);
        }
    }
    if !rest.is_empty() {
        return Ok(None);
    }
    if split_name {
        Err("whitespace splits an XPath function name")
    } else {
        Ok(Some(SameNameAttributePredicate { attribute, value }))
    }
}

fn compile_empty_location_path(
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<ValueExpression>, CompileFailure> {
    let expression = expression.trim();
    let Some(argument) = ["empty(", "fn:empty("].iter().find_map(|prefix| {
        expression
            .strip_prefix(prefix)
            .and_then(|value| value.strip_suffix(')'))
    }) else {
        return Ok(None);
    };
    if !argument.trim_start().starts_with("()/") {
        return Ok(None);
    }
    let path = parse_location_path(argument.trim(), location.clone()).map_err(map_path_failure)?;
    Ok(Some(ValueExpression::EmptyLocationPath(path)))
}

fn compile_document_boolean_value(
    expression: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    let expression =
        parse_document_boolean(expression, location).map_err(|failure| match failure {
            EffectiveBooleanFailure::Path(failure) => map_path_failure(failure),
            EffectiveBooleanFailure::InvalidTypeOrCardinality => invalid(
                "FORG0006",
                "effective boolean value is undefined for the supplied sequence",
                location,
            ),
            EffectiveBooleanFailure::Control(_) => {
                unreachable!("compilation performs no work charges")
            }
            EffectiveBooleanFailure::Unsupported => unsupported(
                "FXXP1020",
                "document-aware boolean expression is outside the admitted production slice",
                location,
            ),
        })?;
    Ok(ValueExpression::DocumentBoolean(Box::new(expression)))
}

fn compile_source_free_scalar_value(
    expression: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    let expression = parse_source_free_scalar(expression).map_err(|failure| {
        let (code, category, detail) = match failure {
            BooleanParseFailure::InvalidArity => (
                "XPST0017",
                CompileCategory::Invalid,
                "boolean function has invalid arity",
            ),
            BooleanParseFailure::InvalidEffectiveBooleanValue => (
                "FORG0006",
                CompileCategory::Invalid,
                "effective boolean value is undefined for the supplied sequence",
            ),
            BooleanParseFailure::Unsupported => (
                "FXXP1019",
                CompileCategory::Unsupported,
                "source-free boolean expression is outside the admitted production slice",
            ),
        };
        CompileFailure {
            code,
            category,
            detail: detail.to_owned(),
            location: location.clone(),
        }
    })?;
    Ok(ValueExpression::SourceFreeScalar(Box::new(expression)))
}

fn compile_sequence_cardinality_value(
    expression: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    let expression = parse_sequence_cardinality(expression).map_err(|failure| {
        let (code, category, detail) = match failure {
            SequenceCardinalityParseFailure::InvalidArity => (
                "XPST0017",
                CompileCategory::Invalid,
                "sequence-cardinality function has invalid arity",
            ),
            SequenceCardinalityParseFailure::Unsupported => (
                "FXXP1018",
                CompileCategory::Unsupported,
                "sequence-cardinality expression is outside the admitted production slice",
            ),
        };
        CompileFailure {
            code,
            category,
            detail: detail.to_owned(),
            location: location.clone(),
        }
    })?;
    Ok(ValueExpression::SequenceCardinality(Box::new(expression)))
}

fn compile_duration_component_value(
    expression: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    let expression = parse_duration_component(expression).map_err(|failure| {
        let (code, category, detail) = match failure {
            DurationComponentParseFailure::InvalidArity => (
                "XPST0017",
                CompileCategory::Invalid,
                "duration-component function has invalid arity",
            ),
            DurationComponentParseFailure::Unsupported => (
                "FXXP1017",
                CompileCategory::Unsupported,
                "duration-component expression shape is outside the admitted production slice",
            ),
        };
        CompileFailure {
            code,
            category,
            detail: detail.to_owned(),
            location: location.clone(),
        }
    })?;
    Ok(ValueExpression::DurationComponent(Box::new(expression)))
}

fn compile_string_length_value(
    expression: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    let expression = parse_string_length(expression, location.clone()).map_err(|failure| {
        let (code, category, detail) = match failure {
            StringLengthParseFailure::InvalidArity => (
                "XPST0017",
                CompileCategory::Invalid,
                "fn:string-length has invalid arity",
            ),
            StringLengthParseFailure::InvalidArgumentType => (
                "XPTY0004",
                CompileCategory::Invalid,
                "fn:string-length has an invalid argument type",
            ),
            StringLengthParseFailure::MissingContext => (
                "XPDY0002",
                CompileCategory::Invalid,
                "fn:string-length requires an absent context item",
            ),
            StringLengthParseFailure::Unsupported => (
                "FXXP1016",
                CompileCategory::Unsupported,
                "string-length expression shape is outside the admitted production slice",
            ),
        };
        CompileFailure {
            code,
            category,
            detail: detail.to_owned(),
            location: location.clone(),
        }
    })?;
    Ok(ValueExpression::StringLength(Box::new(expression)))
}

fn compile_case_conversion_value(
    expression: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    let expression = parse_case_conversion(expression).map_err(|failure| {
        let (code, category, detail) = match failure {
            CaseConversionParseFailure::InvalidArity => (
                "XPST0017",
                CompileCategory::Invalid,
                "case-conversion function has invalid arity",
            ),
            CaseConversionParseFailure::InvalidArgumentType => (
                "XPTY0004",
                CompileCategory::Invalid,
                "case-conversion expression has an invalid argument type",
            ),
            CaseConversionParseFailure::MissingContext => (
                "XPDY0002",
                CompileCategory::Invalid,
                "case-conversion expression requires an absent context item",
            ),
            CaseConversionParseFailure::Unsupported => (
                "FXXP1015",
                CompileCategory::Unsupported,
                "case-conversion expression shape is outside the admitted production slice",
            ),
        };
        CompileFailure {
            code,
            category,
            detail: detail.to_owned(),
            location: location.clone(),
        }
    })?;
    Ok(ValueExpression::CaseConversion(Box::new(expression)))
}

fn compile_iri_to_uri_value(
    expression: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    let expression = parse_iri_to_uri(expression).map_err(|failure| {
        let (code, category, detail) = match failure {
            IriToUriParseFailure::InvalidArity => (
                "XPST0017",
                CompileCategory::Invalid,
                "fn:iri-to-uri requires one argument",
            ),
            IriToUriParseFailure::InvalidArgumentType => (
                "XPTY0004",
                CompileCategory::Invalid,
                "fn:iri-to-uri requires an optional string",
            ),
            IriToUriParseFailure::Unsupported => (
                "FXXP1014",
                CompileCategory::Unsupported,
                "iri-to-uri expression shape is outside the admitted production slice",
            ),
        };
        CompileFailure {
            code,
            category,
            detail: detail.to_owned(),
            location: location.clone(),
        }
    })?;
    Ok(ValueExpression::IriToUri(Box::new(expression)))
}

fn compile_encode_for_uri_value(
    expression: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    let expression = parse_encode_for_uri(expression).map_err(|failure| {
        let (code, category, detail) = match failure {
            EncodeForUriParseFailure::InvalidArity => (
                "XPST0017",
                CompileCategory::Invalid,
                "fn:encode-for-uri requires one argument",
            ),
            EncodeForUriParseFailure::InvalidArgumentType => (
                "XPTY0004",
                CompileCategory::Invalid,
                "fn:encode-for-uri requires an optional string",
            ),
            EncodeForUriParseFailure::Unsupported => (
                "FXXP1013",
                CompileCategory::Unsupported,
                "encode-for-uri expression shape is outside the admitted production slice",
            ),
        };
        CompileFailure {
            code,
            category,
            detail: detail.to_owned(),
            location: location.clone(),
        }
    })?;
    Ok(ValueExpression::EncodeForUri(Box::new(expression)))
}

fn compile_escape_html_uri_value(
    expression: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    let expression = parse_escape_html_uri(expression).map_err(|failure| {
        let (code, category, detail) = match failure {
            EscapeHtmlUriParseFailure::InvalidArity => (
                "XPST0017",
                CompileCategory::Invalid,
                "fn:escape-html-uri requires one argument",
            ),
            EscapeHtmlUriParseFailure::InvalidArgumentType => (
                "XPTY0004",
                CompileCategory::Invalid,
                "fn:escape-html-uri requires an optional string",
            ),
            EscapeHtmlUriParseFailure::Unsupported => (
                "FXXP1012",
                CompileCategory::Unsupported,
                "escape-html-uri expression shape is outside the admitted production slice",
            ),
        };
        CompileFailure {
            code,
            category,
            detail: detail.to_owned(),
            location: location.clone(),
        }
    })?;
    Ok(ValueExpression::EscapeHtmlUri(Box::new(expression)))
}

fn compile_default_collation_value(
    expression: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    let expression = parse_default_collation(expression).map_err(|failure| {
        let (code, category, detail) = match failure {
            DefaultCollationParseFailure::InvalidArity => (
                "XPST0017",
                CompileCategory::Invalid,
                "fn:default-collation requires zero arguments",
            ),
            DefaultCollationParseFailure::Unsupported => (
                "FXXP1011",
                CompileCategory::Unsupported,
                "default-collation expression shape is outside the admitted production slice",
            ),
        };
        CompileFailure {
            code,
            category,
            detail: detail.to_owned(),
            location: location.clone(),
        }
    })?;
    Ok(ValueExpression::DefaultCollation(Box::new(expression)))
}

fn compile_deep_equal_value(
    expression: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    let expression = parse_deep_equal(expression, location).map_err(|failure| {
        let (code, category) = match failure.kind {
            DeepEqualFailureKind::InvalidArity { standard_code }
            | DeepEqualFailureKind::InvalidCollation { standard_code }
            | DeepEqualFailureKind::InvalidCollationType { standard_code } => {
                (standard_code, CompileCategory::Invalid)
            }
            DeepEqualFailureKind::Unsupported => ("FXXP1010", CompileCategory::Unsupported),
        };
        CompileFailure {
            code,
            category,
            detail: failure.detail,
            location: failure.location,
        }
    })?;
    Ok(ValueExpression::DeepEqual(Box::new(expression)))
}

fn compile_count_value(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
    compatibility: ValueCompatibilityMode,
) -> Result<Option<ValueExpression>, CompileFailure> {
    let expression = expression.trim();
    let Some(argument) = ["count(", "fn:count("].iter().find_map(|prefix| {
        expression
            .strip_prefix(prefix)
            .and_then(|value| value.strip_suffix(')'))
    }) else {
        return Ok(None);
    };
    if argument.trim_start().starts_with("fn:") && argument.contains('(') {
        return Ok(None);
    }
    if compatibility == ValueCompatibilityMode::Xslt10 && argument.trim() == "current()" {
        return Ok(Some(ValueExpression::Xslt10CountCurrentNode));
    }
    if compatibility == ValueCompatibilityMode::Xslt10
        && let Some(
            crate::xslt::golden_semantics_experiment::ApplySelection::Xslt10SourceDocumentsDescendants {
                references,
                name,
            },
        ) = super::template_invocation_compiler::compile_source_documents_descendant_selection(
            document,
            element,
            argument.trim(),
        )?
    {
        return Ok(Some(
            ValueExpression::Xslt10CountSourceDocumentsDescendants { references, name },
        ));
    }
    if compatibility == ValueCompatibilityMode::Xslt10
        && let Some(variable) = argument
            .trim()
            .strip_prefix('$')
            .filter(|variable| is_ascii_ncname(variable))
    {
        return Ok(Some(ValueExpression::CountSourceNodeVariable(
            variable.to_owned(),
        )));
    }
    if compatibility == ValueCompatibilityMode::Xslt10
        && let Some(lookup) = compile_xslt10_id_lookup(argument.trim(), location)?
    {
        return Ok(Some(ValueExpression::Xslt10CountIdLookup(Box::new(lookup))));
    }
    if compatibility == ValueCompatibilityMode::Xslt10 && argument.trim_start().starts_with("key(")
    {
        let lookup = compile_xslt10_literal_key_lookup(document, element, argument, location)?;
        return Ok(Some(ValueExpression::Xslt10CountKeyLookup(Box::new(
            lookup,
        ))));
    }
    if compatibility == ValueCompatibilityMode::Xslt10
        && let Some(alternatives) = split_top_level_union(argument)
    {
        if alternatives.len() > 8 {
            return Err(unsupported(
                "FXXP1001",
                "the admitted count() path union is limited to eight alternatives",
                location,
            ));
        }
        let alternatives = alternatives
            .into_iter()
            .map(str::trim)
            .map(|path| {
                parse_xslt10_location_path(path, location.clone()).map_err(map_path_failure)
            })
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(Some(ValueExpression::Xslt10CountPathUnion(alternatives)));
    }
    let argument = argument.trim();
    let mut path = parse_location_path(argument, location.clone())
        .or_else(|failure| match failure {
            PathFailure::Unsupported { .. } if argument.contains(':') => {
                parse_qualified_child_path(argument, location.clone(), |prefix| {
                    namespace_for_prefix(document, element, prefix).map(str::to_owned)
                })
            }
            failure => Err(failure),
        })
        .map_err(map_path_failure)?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    Ok(Some(ValueExpression::CountLocationPath(path)))
}

fn compile_normalize_space_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
    compatibility: ValueCompatibilityMode,
) -> Option<ValueExpression> {
    let expression = expression.trim();
    let argument = ["normalize-space(", "fn:normalize-space("]
        .iter()
        .find_map(|prefix| {
            expression
                .strip_prefix(prefix)
                .and_then(|value| value.strip_suffix(')'))
        })?;
    if argument.trim().is_empty() || !has_balanced_parentheses(argument) {
        return None;
    }
    let Ok(mut path) = parse_location_path(argument.trim(), location.clone()) else {
        return None;
    };
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    Some(match compatibility {
        ValueCompatibilityMode::Modern => ValueExpression::NormalizedStringPath(path),
        ValueCompatibilityMode::Xslt10 => {
            ValueExpression::Xslt10FirstNodeNormalizedStringPath(path)
        }
    })
}

fn compile_integral_function_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
    compatibility: ValueCompatibilityMode,
) -> Result<Option<ValueExpression>, CompileFailure> {
    let Some((function, argument)) =
        crate::xpath::constant_numeric_experiment::integral_function_call(expression)
    else {
        return Ok(None);
    };
    let mut path = parse_location_path(argument, location.clone()).map_err(map_path_failure)?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    Ok(Some(ValueExpression::IntegralFunctionPath {
        xslt10: compatibility == ValueCompatibilityMode::Xslt10,
        function,
        path,
    }))
}

fn compile_number_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<LocationPath>, CompileFailure> {
    let Some(argument) =
        crate::xpath::constant_numeric_experiment::number_function_call(expression)
    else {
        return Ok(None);
    };
    let argument = if argument.is_empty() { "." } else { argument };
    let mut path = parse_location_path(argument, location.clone()).map_err(map_path_failure)?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    Ok(Some(path))
}

fn compile_xslt10_string_numeric_expression(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
    static_context: ValueStaticContext,
) -> Result<Option<ValueExpression>, CompileFailure> {
    let Some(numeric_expression) = expression
        .trim()
        .strip_prefix("string(")
        .and_then(|value| value.strip_suffix(')'))
        .map(str::trim)
    else {
        return Ok(None);
    };
    if let Some(argument) =
        crate::xpath::constant_numeric_experiment::number_function_call(numeric_expression)
    {
        if static_context.compatibility == ValueCompatibilityMode::Xslt10
            && let Some(variable) = argument.trim().strip_prefix('$')
        {
            let variable = normalize_variable_qname(document, element, variable)?;
            return Ok(Some(ValueExpression::Xslt10VariableNumber(variable)));
        }
        return compile_number_path(document, element, numeric_expression, location).map(|path| {
            path.map(|path| {
                if static_context.compatibility == ValueCompatibilityMode::Xslt10 {
                    ValueExpression::Xslt10FirstNodeNumberPath(path)
                } else {
                    ValueExpression::NumberPath(path)
                }
            })
        });
    }
    let admitted_product = crate::xpath::binary_numeric_experiment::split_paths(numeric_expression)
        .is_some_and(|(left, operator, right)| {
            operator == BinaryNumericOperator::Multiply
                && ((crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(left)
                    .is_some()
                    && crate::xpath::constant_numeric_experiment::number_function_call(right)
                        .is_some())
                    || (crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(
                        right,
                    )
                    .is_some()
                        && crate::xpath::constant_numeric_experiment::number_function_call(left)
                            .is_some()))
        });
    if !admitted_product {
        return Ok(None);
    }
    Ok(compile_binary_numeric_path(
        numeric_expression,
        location,
        static_context,
    ))
}

fn compile_string_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Option<LocationPath> {
    let expression = expression.trim();
    let argument = ["string(", "fn:string("]
        .iter()
        .find_map(|prefix| {
            expression
                .strip_prefix(prefix)
                .and_then(|value| value.strip_suffix(')'))
        })?
        .trim();
    compile_string_path_argument(document, element, argument, location)
}

fn compile_string_path_argument(
    document: &Document,
    element: NodeId,
    argument: &str,
    location: &SourceLocation,
) -> Option<LocationPath> {
    let argument = argument.trim();
    if argument.is_empty() || !has_balanced_parentheses(argument) {
        return None;
    }
    let mut path = parse_location_path(argument, location.clone()).ok()?;
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    Some(path)
}

fn compile_xslt10_name_union_last(
    expression: &str,
    location: &SourceLocation,
) -> Option<Vec<LocationPath>> {
    let union = expression
        .trim()
        .strip_prefix("name((")?
        .strip_suffix(")[last()])")?;
    split_top_level_union(union)?
        .into_iter()
        .map(|alternative| parse_location_path(alternative.trim(), location.clone()).ok())
        .collect()
}

fn compile_xslt10_first_node_path_union(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Result<Option<Vec<LocationPath>>, CompileFailure> {
    let Some(alternatives) = split_top_level_union(expression) else {
        return Ok(None);
    };
    let alternatives = alternatives
        .into_iter()
        .map(str::trim)
        .map(|alternative| {
            parse_xslt10_location_path(alternative, location.clone())
                .or_else(|failure| match failure {
                    PathFailure::Unsupported { .. }
                        if alternative.contains(':') && !alternative.contains("::") =>
                    {
                        parse_qualified_child_path(alternative, location.clone(), |prefix| {
                            namespace_for_prefix(document, element, prefix).map(str::to_owned)
                        })
                    }
                    failure => Err(failure),
                })
                .map_err(map_path_failure)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(alternatives))
}

fn compile_name_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
) -> Option<Result<LocationPath, CompileFailure>> {
    let expression = expression.trim();
    let argument = ["name(", "fn:name("]
        .iter()
        .find_map(|prefix| {
            expression
                .strip_prefix(prefix)
                .and_then(|value| value.strip_suffix(')'))
        })?
        .trim();
    if argument.is_empty() || !has_balanced_parentheses(argument) {
        return None;
    }
    let path = parse_location_path(argument, location.clone()).or_else(|failure| match failure {
        PathFailure::Unsupported { .. } if argument.contains(':') => {
            parse_qualified_child_path(argument, location.clone(), |prefix| {
                namespace_for_prefix(document, element, prefix).map(str::to_owned)
            })
        }
        failure => Err(failure),
    });
    let mut path = match path {
        Ok(path) => path,
        Err(
            failure @ PathFailure::Invalid {
                standard_code: "XPST0081",
                ..
            },
        ) => return Some(Err(map_path_failure(failure))),
        Err(_) => return None,
    };
    if let Some(namespace) = effective_xpath_default_namespace(document, element) {
        for step in &mut path.steps {
            if let PathStep::ChildNamed(local) = step {
                *step = PathStep::ChildExpandedName(ExpandedName {
                    namespace: Some(namespace.to_owned()),
                    local: local.clone(),
                });
            }
        }
    }
    Some(Ok(path))
}

fn compile_expanded_name_path(
    document: &Document,
    element: NodeId,
    expression: &str,
    function: &str,
    location: &SourceLocation,
) -> Option<Result<LocationPath, CompileFailure>> {
    let expression = expression.trim();
    let argument = [format!("{function}("), format!("fn:{function}(")]
        .iter()
        .find_map(|prefix| {
            expression
                .strip_prefix(prefix)
                .and_then(|value| value.strip_suffix(')'))
        })?
        .trim();
    if argument.is_empty() || !has_balanced_parentheses(argument) {
        return None;
    }
    let path = match parse_location_path(argument, location.clone()) {
        Ok(path) => Ok(path),
        Err(PathFailure::Unsupported { .. }) if argument.contains(':') => {
            parse_qualified_child_path(argument, location.clone(), |prefix| {
                namespace_for_prefix(document, element, prefix).map(str::to_owned)
            })
        }
        Err(failure) => Err(failure),
    };
    Some(
        path.map(|mut path| {
            if let Some(namespace) = effective_xpath_default_namespace(document, element) {
                for step in &mut path.steps {
                    if let PathStep::ChildNamed(local) = step {
                        *step = PathStep::ChildExpandedName(ExpandedName {
                            namespace: Some(namespace.to_owned()),
                            local: local.clone(),
                        });
                    }
                }
            }
            path
        })
        .map_err(map_path_failure),
    )
}

fn parse_literal_variable_concat(expression: &str) -> Option<(String, String)> {
    let arguments = expression
        .trim()
        .strip_prefix("concat(")?
        .strip_suffix(')')?;
    let (literal, variable) = arguments.rsplit_once(',')?;
    let literal = literal.trim();
    let literal = literal
        .strip_prefix('\'')
        .and_then(|value| value.strip_suffix('\''))
        .or_else(|| {
            literal
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
        })?;
    let variable = variable.trim().strip_prefix('$')?;
    is_ascii_ncname(variable).then(|| (literal.to_owned(), variable.to_owned()))
}

fn parse_variable_literal_concat(expression: &str) -> Option<(String, String)> {
    let arguments = expression
        .trim()
        .strip_prefix("concat(")?
        .strip_suffix(')')?;
    let (variable, literal) = arguments.split_once(',')?;
    let variable = variable.trim().strip_prefix('$')?;
    if !is_ascii_ncname(variable) {
        return None;
    }
    xpath_string_literal(literal.trim()).map(|literal| (variable.to_owned(), literal.to_owned()))
}

fn root_argument(expression: &str) -> Option<&str> {
    expression
        .trim()
        .strip_prefix("root(")?
        .strip_suffix(')')
        .map(str::trim)
}

fn compile_root_value(
    document: &Document,
    element: NodeId,
    expression: &str,
    location: &SourceLocation,
    compatibility: ValueCompatibilityMode,
) -> Result<Option<ValueExpression>, CompileFailure> {
    if let Some((reference, descendant_local)) = parse_generated_document_root(expression) {
        return Ok(Some(ValueExpression::GeneratedDocumentRootIdentity(
            crate::xslt::golden_semantics_experiment::DocumentRootReference {
                base: location.resource.clone(),
                reference: reference.to_owned(),
                descendant_name: descendant_local.map(|local| ExpandedName {
                    namespace: None,
                    local: local.to_owned(),
                }),
            },
        )));
    }
    if let Some((variable, descendant_local)) = parse_generated_temporary_root(expression) {
        return Ok(Some(ValueExpression::GeneratedTemporaryRootIdentity {
            variable: variable.to_owned(),
            descendant_local: descendant_local.map(str::to_owned),
        }));
    }
    if let Some(argument) = generated_root_argument(expression) {
        return parse_location_path(argument, location.clone())
            .map(ValueExpression::GeneratedRootIdentity)
            .map(Some)
            .map_err(map_path_failure);
    }
    if let Some(argument) = generated_node_argument(expression) {
        return parse_location_path(argument, location.clone())
            .map(|path| {
                if compatibility == ValueCompatibilityMode::Xslt10 {
                    ValueExpression::Xslt10FirstNodeIdentity(path)
                } else {
                    ValueExpression::GeneratedNodeIdentity(path)
                }
            })
            .map(Some)
            .map_err(map_path_failure);
    }
    root_argument(expression)
        .map(|argument| compile_root_expression(document, element, argument, location))
        .transpose()
}

fn generated_node_argument(expression: &str) -> Option<&str> {
    let argument = expression
        .trim()
        .strip_prefix("generate-id(")?
        .strip_suffix(')')?
        .trim();
    if argument.is_empty() {
        return Some(".");
    }
    has_balanced_parentheses(argument).then_some(argument)
}

fn has_balanced_parentheses(expression: &str) -> bool {
    let mut depth = 0_usize;
    let mut quote = None;
    for byte in expression.bytes() {
        if let Some(expected) = quote {
            if byte == expected {
                quote = None;
            }
            continue;
        }
        match byte {
            b'\'' | b'"' => quote = Some(byte),
            b'(' => depth += 1,
            b')' if depth == 0 => return false,
            b')' => depth -= 1,
            _ => {}
        }
    }
    depth == 0 && quote.is_none()
}

pub(super) fn is_zero_argument_function(expression: &str, name: &str) -> bool {
    expression
        .trim()
        .strip_prefix(name)
        .is_some_and(|remainder| remainder.trim_start_matches([' ', '\t', '\r', '\n']) == "()")
}

pub(super) fn generated_root_argument(expression: &str) -> Option<&str> {
    expression
        .trim()
        .strip_prefix("generate-id(root(")?
        .strip_suffix("))")
        .map(str::trim)
}

fn compile_root_expression(
    document: &Document,
    element: NodeId,
    argument: &str,
    location: &SourceLocation,
) -> Result<ValueExpression, CompileFailure> {
    if let Some(variable) = argument.strip_prefix('$') {
        if !is_ascii_ncname(variable) {
            return Err(invalid(
                "XPST0003",
                format!("invalid variable reference in root(): {argument}"),
                location,
            ));
        }
        return Ok(ValueExpression::RootVariable(variable.to_owned()));
    }
    let path = match parse_location_path(argument, location.clone()) {
        Ok(path) => Ok(path),
        Err(PathFailure::Unsupported { .. }) if argument.contains(':') => {
            parse_qualified_child_path(argument, location.clone(), |prefix| {
                namespace_for_prefix(document, element, prefix).map(str::to_owned)
            })
        }
        Err(failure) => Err(failure),
    };
    path.map(ValueExpression::RootPath)
        .map_err(map_path_failure)
}

#[cfg(test)]
mod tests {
    use super::{
        ValueCompatibilityMode, ValueExpression, ValueStaticContext, compile_binary_numeric_node,
        compile_binary_numeric_path, top_level_argument_count,
    };
    use crate::xdm::owned_tree_experiment::SourceLocation;

    #[test]
    fn compiles_mixed_path_literal_arithmetic_tree() {
        let location = SourceLocation {
            resource: "urn:fastxslt:test".to_owned(),
            span: 0..1,
        };
        for expression in [
            "n3+5",
            "(n3+5)*(3)",
            "(n2)+2",
            "((n2)+2)*(n1 - 6)",
            "(n4 - n2)",
            "-(4-6)",
            "((n3+5)*(3)+(((n2)+2)*(n1 - 6)))-(n4 - n2)",
            "((((((n3+5)*(3)+(((n2)+2)*(n1 - 6)))-(n4 - n2))+(-(4-6)))))",
        ] {
            assert!(
                compile_binary_numeric_node(expression, &location, false, false).is_some(),
                "failed to compile {expression}; split={:?}",
                crate::xpath::binary_numeric_experiment::split_paths(expression)
            );
        }

        assert!(compile_binary_numeric_node("n2+$offset", &location, true, true).is_some());
        assert!(compile_binary_numeric_node("n2+$offset", &location, false, true).is_none());
        assert!(matches!(
            compile_binary_numeric_path(
                "9876543210",
                &location,
                ValueStaticContext {
                    compatibility: ValueCompatibilityMode::Xslt10,
                }
            ),
            Some(ValueExpression::BinaryNumeric(_))
        ));
        for expression in [
            "100-n6 -4-n1 -1-11",
            "100-$anum -5-15-$anum",
            "$anum*5-4*n2+n6*n1 -n3*3",
            "count(//doc/*) - count(following::ref)",
        ] {
            assert!(
                compile_binary_numeric_node(expression, &location, true, true).is_some(),
                "failed to compile XSLT 1.0 arithmetic: {expression}"
            );
        }
        for expression in ["25-*", "54 div*", "' 6 '*div"] {
            assert!(
                compile_binary_numeric_node(expression, &location, true, true).is_some(),
                "failed to compile XPath 1.0 lexical-context arithmetic: {expression}"
            );
        }
        assert!(compile_binary_numeric_node("' 6 '*div", &location, true, false).is_none());
    }

    #[test]
    fn counts_key_arguments_without_splitting_nested_calls_or_literals() {
        assert_eq!(top_level_argument_count(""), Some(0));
        assert_eq!(top_level_argument_count("'name'"), Some(1));
        assert_eq!(top_level_argument_count("'name', path"), Some(2));
        assert_eq!(
            top_level_argument_count("'outer', key('inner', 'a,b')/value"),
            Some(2)
        );
        assert_eq!(top_level_argument_count("'name', 'value', 3"), Some(3));
        assert_eq!(top_level_argument_count("'name', broken("), None);
    }
}

#[cfg(test)]
mod name_path_diagnostic_tests {
    use super::*;
    use crate::compile::golden_stylesheet_experiment::document_element;
    use crate::xml::quick_xml_experiment::{ParseLimits, parse_document};

    #[test]
    fn b31_c03_name_path_preserves_invalid_prefix_and_unsupported_fallthrough() {
        let document = Document::from_parsed(
            parse_document(
                "urn:c03",
                b"<r xmlns:p='urn:one'/>",
                ParseLimits {
                    max_events: 100,
                    max_depth: 8,
                },
            )
            .unwrap(),
        )
        .unwrap();
        let root = document_element(&document).unwrap();
        let location = document.location(root);
        for expression in ["name(absent:n)", "fn:name(absent:n)"] {
            let error = compile_name_path(&document, root, expression, location)
                .unwrap()
                .unwrap_err();
            assert_eq!(error.category, CompileCategory::Invalid);
            assert_eq!(error.code, "XPST0081");
            assert_eq!(error.location, *location);
        }
        for expression in ["name(p:n)", "name(n)", "name(*)"] {
            assert!(
                compile_name_path(&document, root, expression, location)
                    .unwrap()
                    .is_ok()
            );
        }
        for expression in ["name(unsupported-function())", "other(n)"] {
            assert!(
                compile_name_path(&document, root, expression, location).is_none(),
                "{expression}"
            );
        }
    }
}
