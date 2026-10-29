//! Runtime numeric payload only; the parent owns traversal and charging.
use super::{
    BinaryNumericEvaluationFailure as Failure, BinaryNumericOperator, ExactRational,
    NumericOperandSelection, apply_operator,
};

#[derive(Clone, Copy, Debug)]
pub(super) enum EvaluatedNumber {
    Exact(ExactRational),
    NaN,
}

impl EvaluatedNumber {
    pub(super) fn source_lexical(
        value: &str,
        selection: NumericOperandSelection,
    ) -> Result<Self, Failure> {
        if selection == NumericOperandSelection::FirstInDocumentOrder
            && crate::xpath::constant_boolean_experiment::parse_xpath10_numeric_string(value)
                .is_none()
        {
            return Ok(Self::NaN);
        }
        ExactRational::parse_decimal(value)
            .map(Self::Exact)
            .ok_or(Failure::UnsupportedLexical)
    }

    pub(super) fn apply(
        self,
        operator: BinaryNumericOperator,
        right: Self,
    ) -> Result<Self, Failure> {
        match (self, right) {
            (Self::Exact(left), Self::Exact(right)) => {
                apply_operator(left, operator, right).map(Self::Exact)
            }
            _ => Ok(Self::NaN),
        }
    }

    pub(super) fn floor(self) -> Self {
        match self {
            Self::Exact(value) => Self::Exact(value.floor()),
            Self::NaN => Self::NaN,
        }
    }

    pub(super) fn checked_round(self) -> Result<Self, Failure> {
        match self {
            Self::Exact(value) => value.checked_round().map(Self::Exact),
            Self::NaN => Ok(Self::NaN),
        }
    }

    pub(super) fn checked_negate(self) -> Result<Self, Failure> {
        match self {
            Self::Exact(value) => value.checked_negate().map(Self::Exact),
            Self::NaN => Ok(Self::NaN),
        }
    }

    pub(super) fn format_decimal(self) -> Result<String, Failure> {
        match self {
            Self::Exact(value) => value.format_decimal(),
            Self::NaN => Ok("NaN".to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_source_conversion_is_separate_from_modern_exact_decimal() {
        for lexical in ["+2", "\u{a0}2\u{a0}", "\u{2003}2\u{2003}"] {
            assert_eq!(
                EvaluatedNumber::source_lexical(
                    lexical,
                    NumericOperandSelection::FirstInDocumentOrder
                )
                .unwrap()
                .format_decimal()
                .unwrap(),
                "NaN"
            );
            assert_eq!(
                EvaluatedNumber::source_lexical(lexical, NumericOperandSelection::ZeroOrOne)
                    .unwrap()
                    .format_decimal()
                    .unwrap(),
                "2"
            );
        }
        for lexical in ["word", "", "1e2", "Infinity", "NaN"] {
            assert_eq!(
                EvaluatedNumber::source_lexical(
                    lexical,
                    NumericOperandSelection::FirstInDocumentOrder
                )
                .unwrap()
                .format_decimal()
                .unwrap(),
                "NaN"
            );
            assert!(matches!(
                EvaluatedNumber::source_lexical(lexical, NumericOperandSelection::ZeroOrOne),
                Err(Failure::UnsupportedLexical)
            ));
        }
        let nan = EvaluatedNumber::NaN;
        let two = EvaluatedNumber::Exact(ExactRational::integer(2));
        for operator in [
            BinaryNumericOperator::Add,
            BinaryNumericOperator::Subtract,
            BinaryNumericOperator::Multiply,
            BinaryNumericOperator::Divide,
            BinaryNumericOperator::Modulo,
        ] {
            assert_eq!(
                nan.apply(operator, two).unwrap().format_decimal().unwrap(),
                "NaN"
            );
            assert_eq!(
                two.apply(operator, nan).unwrap().format_decimal().unwrap(),
                "NaN"
            );
        }
        assert_eq!(nan.floor().format_decimal().unwrap(), "NaN");
        assert_eq!(
            nan.checked_round().unwrap().format_decimal().unwrap(),
            "NaN"
        );
        assert_eq!(
            nan.checked_negate().unwrap().format_decimal().unwrap(),
            "NaN"
        );
    }
}
