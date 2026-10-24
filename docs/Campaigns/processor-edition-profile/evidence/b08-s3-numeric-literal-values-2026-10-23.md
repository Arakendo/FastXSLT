# B08-S3: finite numeric literal values

Recorded unchanged first refusals: math105 and string132–135. Admit finite
XPath 1.0 numeric lexicals only when the existing shared numeric-literal
formatter accepts them. Normal selected value lowering remains authoritative.
No arithmetic, function, exponent/plus extension or nonfinite admission.
Length is bounded at 4,096 bytes; parser and formatter both validate eligibility.

Focused tests pin declared versions 1/2/3, leading-dot decimals, signed zero,
large integer binary-double rounding, exclusions, cancellation, result ceilings
and reuse. An initial test wrongly expected trailing-dot `1.` to be supported;
inspection confirmed the existing formatter excludes it. It remains explicitly
unsupported, not broadened to satisfy the test. An older negative test for `.5`
and `12` was updated to still-excluded exponent/arithmetic shapes. Neither was an
unexplained semantic regression. A test-only usize/u64 compile mismatch was
corrected before rerunning all gates. Single-instruction constant results use
cancellation at their first charge; multi-charge tests retain later cancellation.

Selected **537 → 542/3,173 (+5)**; executions 570 → 575; initialization failures
2,589 → 2,584. Mismatches 2, execution failures 11 and error credits 118 unchanged.
Ordinary **2,504/3,173** independently replayed. All repository gates (2,339
workspace tests), 230 policy probes, 24 selected replay/control tests and WASM
pass. No blocker. B08 is now 3/3; return for maintainer review.
[Selected](b08-s3-selected-report-2026-10-23.txt),
[ordinary](b08-s3-baseline-report-2026-10-23.txt),
[identity](b08-s3-run-identity-2026-10-23.json).
