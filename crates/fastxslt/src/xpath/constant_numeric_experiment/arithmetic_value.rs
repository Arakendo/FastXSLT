//! Numeric domains for the shared bounded constant parser.
use super::{ConstantNumericFailure, IntegralFunction, Rational, evaluate_xslt10_integral};

#[derive(Clone, Copy)]
pub(super) struct ArithmeticValue {
    pub(super) exact: Rational,
    pub(super) double: Option<f64>,
}

impl ArithmeticValue {
    pub(super) fn literal(lexical: &str, exact: Rational) -> Self {
        Self {
            exact,
            double: lexical.parse().ok(),
        }
    }
    pub(super) fn string(lexical: &str, exact: Rational) -> Self {
        Self {
            exact,
            double: super::super::constant_boolean_experiment::parse_xpath10_numeric_string(
                lexical,
            ),
        }
    }
    pub(super) fn negate(self) -> Result<Self, ConstantNumericFailure> {
        Ok(Self {
            exact: Rational {
                numerator: self
                    .exact
                    .numerator
                    .checked_neg()
                    .ok_or(ConstantNumericFailure::Invalid)?,
                denominator: self.exact.denominator,
            },
            double: self.double.map(|value| -value),
        })
    }
    pub(super) fn add(self, right: Self) -> Result<Self, ConstantNumericFailure> {
        Ok(Self {
            exact: self.exact.add(right.exact)?,
            double: self
                .double
                .zip(right.double)
                .map(|(left, right)| left + right),
        })
    }
    pub(super) fn subtract(self, right: Self) -> Result<Self, ConstantNumericFailure> {
        Ok(Self {
            exact: self.exact.subtract(right.exact)?,
            double: self
                .double
                .zip(right.double)
                .map(|(left, right)| left - right),
        })
    }
    pub(super) fn multiply(self, right: Self) -> Result<Self, ConstantNumericFailure> {
        Ok(Self {
            exact: self.exact.multiply(right.exact)?,
            double: self
                .double
                .zip(right.double)
                .map(|(left, right)| left * right),
        })
    }
    pub(super) fn divide(self, right: Self) -> Result<Self, ConstantNumericFailure> {
        Ok(Self {
            exact: self.exact.divide(right.exact)?,
            double: self
                .double
                .zip(right.double)
                .map(|(left, right)| left / right),
        })
    }
    pub(super) fn modulo(self, right: Self) -> Result<Self, ConstantNumericFailure> {
        Ok(Self {
            exact: self.exact.modulo(right.exact)?,
            double: self
                .double
                .zip(right.double)
                .map(|(left, right)| left % right),
        })
    }
    pub(super) fn floor(self) -> Self {
        Self {
            exact: self.exact.floor(),
            double: self
                .double
                .map(|value| evaluate_xslt10_integral(IntegralFunction::Floor, value)),
        }
    }
    pub(super) fn ceiling(self) -> Result<Self, ConstantNumericFailure> {
        Ok(Self {
            exact: self.exact.ceiling()?,
            double: self
                .double
                .map(|value| evaluate_xslt10_integral(IntegralFunction::Ceiling, value)),
        })
    }
    pub(super) fn round(self) -> Result<Self, ConstantNumericFailure> {
        Ok(Self {
            exact: self.exact.round()?,
            double: self
                .double
                .map(|value| evaluate_xslt10_integral(IntegralFunction::Round, value)),
        })
    }
}
