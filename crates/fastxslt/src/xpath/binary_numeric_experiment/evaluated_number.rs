//! Runtime numeric payload only; the parent owns traversal and charging.
use super::{
    BinaryNumericEvaluationFailure as Failure, BinaryNumericOperator, ExactRational,
    NumericOperandSelection, apply_operator,
};

#[derive(Clone, Copy, Debug)]
pub(super) enum EvaluatedNumber {
    Exact(ExactRational),
    NaN,
    LegacyDouble(f64),
}

#[derive(Clone, Copy)]
pub(super) enum EvaluationMode {
    Exact(NumericOperandSelection),
    LegacyBinary64,
}

impl EvaluationMode {
    pub(super) fn selection(self) -> NumericOperandSelection {
        match self {
            Self::Exact(selection) => selection,
            Self::LegacyBinary64 => NumericOperandSelection::FirstInDocumentOrder,
        }
    }

    pub(super) fn for_selection(selection: NumericOperandSelection) -> Self {
        match selection {
            NumericOperandSelection::FirstInDocumentOrder => Self::LegacyBinary64,
            NumericOperandSelection::ZeroOrOne => Self::Exact(selection),
        }
    }

    pub(super) fn convert(self, value: EvaluatedNumber) -> Result<EvaluatedNumber, Failure> {
        match self {
            Self::LegacyBinary64 => value.as_double().map(EvaluatedNumber::LegacyDouble),
            Self::Exact(_) => Ok(value),
        }
    }

    pub(super) fn variable(self, value: &str) -> Result<EvaluatedNumber, Failure> {
        // Retain existing variable lexical admission, but do not erase -0 when
        // a legacy arithmetic operand needs the binary64 representation.
        let exact = ExactRational::parse_decimal(value).ok_or(Failure::UnsupportedLexical)?;
        match self {
            Self::Exact(_) => Ok(EvaluatedNumber::Exact(exact)),
            Self::LegacyBinary64 => value
                .trim()
                .parse()
                .map(EvaluatedNumber::LegacyDouble)
                .map_err(|_| Failure::UnsupportedLexical),
        }
    }

    pub(super) fn source(self, value: &str) -> Result<EvaluatedNumber, Failure> {
        match self {
            Self::LegacyBinary64 => Ok(EvaluatedNumber::LegacyDouble(
                crate::xpath::constant_boolean_experiment::parse_xpath10_numeric_string(value)
                    .unwrap_or(f64::NAN),
            )),
            Self::Exact(selection) => EvaluatedNumber::source_lexical(value, selection),
        }
    }
}

impl EvaluatedNumber {
    fn as_double(self) -> Result<f64, Failure> {
        match self {
            Self::LegacyDouble(value) => Ok(value),
            Self::NaN => Ok(f64::NAN),
            Self::Exact(value) => value
                .format_decimal()?
                .parse()
                .map_err(|_| Failure::UnsupportedLexical),
        }
    }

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
        if matches!(self, Self::LegacyDouble(_)) || matches!(right, Self::LegacyDouble(_)) {
            let left = self.as_double()?;
            let right = right.as_double()?;
            return Ok(Self::LegacyDouble(match operator {
                BinaryNumericOperator::Add => left + right,
                BinaryNumericOperator::Subtract => left - right,
                BinaryNumericOperator::Multiply => left * right,
                BinaryNumericOperator::Divide => left / right,
                BinaryNumericOperator::Modulo => left % right,
            }));
        }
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
            Self::LegacyDouble(value) => Self::LegacyDouble(value.floor()),
        }
    }

    pub(super) fn checked_round(self) -> Result<Self, Failure> {
        match self {
            Self::Exact(value) => value.checked_round().map(Self::Exact),
            Self::LegacyDouble(value) => Ok(Self::LegacyDouble(
                crate::xpath::constant_numeric_experiment::evaluate_xslt10_integral(
                    crate::xpath::constant_numeric_experiment::IntegralFunction::Round,
                    value,
                ),
            )),
            Self::NaN => Ok(Self::NaN),
        }
    }

    pub(super) fn checked_negate(self) -> Result<Self, Failure> {
        match self {
            Self::Exact(value) => value.checked_negate().map(Self::Exact),
            Self::LegacyDouble(value) => Ok(Self::LegacyDouble(-value)),
            Self::NaN => Ok(Self::NaN),
        }
    }

    pub(super) fn format_decimal(self) -> Result<String, Failure> {
        match self {
            Self::Exact(value) => value.format_decimal(),
            Self::LegacyDouble(value) => {
                Ok(crate::xpath::constant_numeric_experiment::xslt10_double_lexical(value))
            }
            Self::NaN => Ok("NaN".to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_domain_keeps_variable_bounds_and_unary_zero_sign() {
        let legacy = EvaluationMode::for_selection(NumericOperandSelection::FirstInDocumentOrder);
        let modern = EvaluationMode::for_selection(NumericOperandSelection::ZeroOrOne);
        assert_eq!(
            legacy
                .variable("9007199254740993")
                .unwrap()
                .format_decimal()
                .unwrap(),
            "9007199254740992"
        );
        assert_eq!(
            modern
                .variable("9007199254740993")
                .unwrap()
                .format_decimal()
                .unwrap(),
            "9007199254740993"
        );
        for invalid in ["Infinity".to_owned(), "9".repeat(400)] {
            assert!(matches!(
                legacy.variable(&invalid),
                Err(Failure::UnsupportedLexical)
            ));
            assert!(matches!(
                modern.variable(&invalid),
                Err(Failure::UnsupportedLexical)
            ));
        }
        let negative_zero = legacy
            .variable("-0")
            .unwrap()
            .apply(BinaryNumericOperator::Multiply, legacy.source("2").unwrap())
            .unwrap();
        assert_eq!(
            negative_zero.as_double().unwrap().to_bits(),
            (-0.0_f64).to_bits()
        );
        assert_eq!(
            negative_zero.floor().as_double().unwrap().to_bits(),
            (-0.0_f64).to_bits()
        );
        assert_eq!(
            negative_zero
                .checked_negate()
                .unwrap()
                .as_double()
                .unwrap()
                .to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(
            legacy
                .source("-0.5")
                .unwrap()
                .checked_round()
                .unwrap()
                .as_double()
                .unwrap()
                .to_bits(),
            (-0.0_f64).to_bits()
        );
    }

    #[test]
    fn modulo_mode_preserves_modern_exact_domain_and_negative_zero() {
        let legacy = EvaluationMode::for_selection(NumericOperandSelection::FirstInDocumentOrder);
        let modern = EvaluationMode::for_selection(NumericOperandSelection::ZeroOrOne);
        let remainder = |mode: EvaluationMode, left: &str, right: &str| {
            mode.source(left)
                .unwrap()
                .apply(BinaryNumericOperator::Modulo, mode.source(right).unwrap())
        };
        for (left, right, expected) in [
            ("5.5", "2", "1.5"),
            ("7", "0", "NaN"),
            ("0", "0", "NaN"),
            ("9007199254740993", "2", "0"),
        ] {
            assert_eq!(
                remainder(legacy, left, right)
                    .unwrap()
                    .format_decimal()
                    .unwrap(),
                expected
            );
        }
        assert_eq!(
            remainder(modern, "9007199254740993", "2")
                .unwrap()
                .format_decimal()
                .unwrap(),
            "1"
        );
        assert!(matches!(
            remainder(modern, "5.5", "2"),
            Err(Failure::NonIntegral)
        ));
        assert!(matches!(
            remainder(modern, "1", "0"),
            Err(Failure::ZeroDivisor)
        ));
        let negative_zero = remainder(legacy, "-2", "2").unwrap().as_double().unwrap();
        assert_eq!(negative_zero.to_bits(), (-0.0_f64).to_bits());
        assert!(negative_zero.is_sign_negative());
        let overflow = "9".repeat(400);
        assert_eq!(
            remainder(legacy, &overflow, "2")
                .unwrap()
                .format_decimal()
                .unwrap(),
            "NaN"
        );
        assert_eq!(
            remainder(legacy, "7", &overflow)
                .unwrap()
                .format_decimal()
                .unwrap(),
            "7"
        );
        let underflow = format!("-0.{}1", "0".repeat(400));
        assert!(
            remainder(legacy, &underflow, "2")
                .unwrap()
                .as_double()
                .unwrap()
                .is_sign_negative()
        );
    }

    #[test]
    fn division_mode_preserves_modern_exact_limits_and_legacy_zero_signs() {
        let legacy = EvaluationMode::for_selection(NumericOperandSelection::FirstInDocumentOrder);
        let modern = EvaluationMode::for_selection(NumericOperandSelection::ZeroOrOne);
        for (left, right, expected) in [
            ("7", "3", "2.3333333333333335"),
            ("1", "-0", "-Infinity"),
            ("-1", "-0", "Infinity"),
            ("0", "0", "NaN"),
            ("1", "0", "Infinity"),
        ] {
            assert_eq!(
                legacy
                    .source(left)
                    .unwrap()
                    .apply(BinaryNumericOperator::Divide, legacy.source(right).unwrap())
                    .unwrap()
                    .format_decimal()
                    .unwrap(),
                expected
            );
        }
        assert!(matches!(
            modern
                .source("1")
                .unwrap()
                .apply(BinaryNumericOperator::Divide, modern.source("0").unwrap()),
            Err(Failure::ZeroDivisor)
        ));
        assert!(matches!(
            modern
                .source("7")
                .unwrap()
                .apply(BinaryNumericOperator::Divide, modern.source("3").unwrap())
                .unwrap()
                .format_decimal(),
            Err(Failure::NonIntegral)
        ));
        assert!(matches!(
            modern.source("+2").unwrap(),
            EvaluatedNumber::Exact(_)
        ));
        assert!(matches!(
            EvaluationMode::for_selection(NumericOperandSelection::FirstInDocumentOrder),
            EvaluationMode::LegacyBinary64
        ));
    }

    #[test]
    fn division_double_unary_and_source_extremes() {
        let legacy = EvaluationMode::for_selection(NumericOperandSelection::FirstInDocumentOrder);
        let modern = EvaluationMode::Exact(NumericOperandSelection::ZeroOrOne);
        assert_eq!(
            legacy
                .source("1")
                .unwrap()
                .apply(
                    BinaryNumericOperator::Divide,
                    legacy.variable("-0").unwrap()
                )
                .unwrap()
                .format_decimal()
                .unwrap(),
            "-Infinity"
        );
        assert!(matches!(
            legacy.variable("Infinity"),
            Err(Failure::UnsupportedLexical)
        ));
        let quotient = legacy
            .source("7")
            .unwrap()
            .apply(BinaryNumericOperator::Divide, legacy.source("2").unwrap())
            .unwrap();
        assert_eq!(quotient.floor().format_decimal().unwrap(), "3");
        assert_eq!(
            quotient.checked_round().unwrap().format_decimal().unwrap(),
            "4"
        );
        assert_eq!(
            quotient.checked_negate().unwrap().format_decimal().unwrap(),
            "-3.5"
        );
        let negative_half = legacy
            .source("-1")
            .unwrap()
            .apply(BinaryNumericOperator::Divide, legacy.source("2").unwrap())
            .unwrap();
        assert_eq!(
            legacy
                .source("1")
                .unwrap()
                .apply(
                    BinaryNumericOperator::Divide,
                    negative_half.checked_round().unwrap()
                )
                .unwrap()
                .format_decimal()
                .unwrap(),
            "-Infinity"
        );
        let overflow = "9".repeat(400);
        let underflow = format!("-0.{}1", "0".repeat(400));
        assert_eq!(
            legacy.source(&overflow).unwrap().format_decimal().unwrap(),
            "Infinity"
        );
        assert_eq!(
            legacy
                .source("1")
                .unwrap()
                .apply(
                    BinaryNumericOperator::Divide,
                    legacy.source(&underflow).unwrap()
                )
                .unwrap()
                .format_decimal()
                .unwrap(),
            "-Infinity"
        );
        assert!(matches!(
            modern.source(&overflow),
            Err(Failure::UnsupportedLexical)
        ));
    }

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
