//! Isolate transient CDATA allocations after both input and destination exist.

use super::super::super::{BudgetedString, NormalizationForm, serialize_cdata};
use crate::execution_control_experiment::InvocationControl;
use allocation_counter::measure;

#[test]
fn bounded_cdata_failure_allocation() {
    let limit = 64;
    for pattern in ["x", "]]>x"] {
        for input_bytes in [16 * 1024, 1024 * 1024] {
            let value = pattern.repeat(input_bytes / pattern.len());
            for complete_buffer_reference in [true, false] {
                let mut control = InvocationControl::unbounded();
                let mut output = BudgetedString::new(limit, "cdata-allocation", &mut control);
                output.value.reserve_exact(limit);
                let capacity = output.value.capacity();
                let allocation = measure(|| {
                    let outcome = if complete_buffer_reference {
                        // Preserve the pre-repair no-normalization and delimiter-copy path.
                        output.push_str("<![CDATA[").unwrap();
                        let normalized = value.clone();
                        output.push_str(&normalized.replace("]]>", "]]]]><![CDATA[>"))
                    } else {
                        serialize_cdata(&value, NormalizationForm::None, &mut output)
                    };
                    assert_eq!(outcome.unwrap_err().code, "FXSR0002");
                });
                assert_eq!(output.value.capacity(), capacity);
                assert_eq!(allocation.bytes_current, 0);
                println!(
                    "cdata-allocation pattern={pattern:?} input={input_bytes} reference={complete_buffer_reference} limit={limit} destination_capacity={capacity} prefix={} peak={} total={} allocations={}",
                    output.value.len(),
                    allocation.bytes_max,
                    allocation.bytes_total,
                    allocation.count_total,
                );
                if complete_buffer_reference {
                    assert!(allocation.bytes_max >= input_bytes as u64);
                } else {
                    assert!(allocation.bytes_max < input_bytes as u64);
                }
            }
        }
    }
}
