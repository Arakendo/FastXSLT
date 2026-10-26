//! Bounded source-free nonfinite numeric admission through shared lowering.
use super::*;

#[test]
fn selected_b16_nonfinite_division() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("1 div 0", "Infinity"),
            ("-1 div 0", "-Infinity"),
            ("1 div -0", "-Infinity"),
            ("-1 div -0", "Infinity"),
            ("0 div 0", "NaN"),
            ("-0 div -0", "NaN"),
            ("boolean(1 div 0)", "true"),
            ("boolean(-1 div 0)", "true"),
            ("boolean(0 div 0)", "false"),
            ("boolean(-0 div -0)", "false"),
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "nonfinite",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "+1 div 0",
            "1.5 div 0",
            "2147483648 div 0",
            "r div 0",
            "boolean(boolean(1 div 0))",
            "1 div 0 = 1.5",
            "false() and 1 div 0",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
    for expression in ["1 div 0", "boolean(0 div 0)"] {
        let compiled = program("2.0", expression).unwrap();
        assert!(
            execute(
                &compiled,
                &source(),
                "cancel",
                &mut InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XsltInstruction, 0)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
        let mut limits = WorkLimits::unbounded();
        limits.result_nodes = 0;
        assert!(
            execute(
                &compiled,
                &source(),
                "limit",
                &mut InvocationControl::new(CancellationToken::new(), limits)
            )
            .unwrap_err()
            .contains("FXCT0002")
        );
        assert!(
            execute(
                &compiled,
                &source(),
                "reuse",
                &mut InvocationControl::unbounded()
            )
            .is_ok()
        );
    }
}

#[test]
fn selected_b16_nonfinite_constant_comparisons() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("1 div -0 = 2 div -0", "true"),
            ("1 div -0 = 1 div 0", "false"),
            ("0 div 0 >= 0", "false"),
            ("0 div 0 &lt; 0", "false"),
            ("0 div 0 = 0", "false"),
            ("0 div 0 != 0", "true"),
            ("0 div 0 &lt;= 0", "false"),
            ("0 div 0 > 0", "false"),
            ("0 = 0 div 0", "false"),
            ("0 != 0 div 0", "true"),
            ("1 div 0 > 2147483647", "true"),
            ("-1 div 0 &lt;= -2147483648", "true"),
            ("0 &lt; 1 div 0", "true"),
            ("-1 div -0 = 1 div 0", "true"),
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "nonfinite-comparison",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "1 div 0 = 1.5",
            "1.5 div 0 = 1",
            "r div 0 = 1",
            "1 div 0 = '1'",
            "boolean(1 div 0) = 1",
            "(1 div 0) = 1",
            "1 div 0 = 2147483648",
            "1 div 2 = 1",
            "1 div 0 = 1 div 0 = 1",
            "1 div 0 != 1 or true()",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
    controls("0 div 0 != 0");
}
