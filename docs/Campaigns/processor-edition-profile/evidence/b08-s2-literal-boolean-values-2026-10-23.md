# B08-S2: literal Boolean conversions

Unchanged boolean05, boolean31–36 and boolean90 first refused literal conversions.
Before admission, the shared scalar reference pinned empty/nonempty string and
zero/nonzero integer truth plus invalid arity. Selected malformed calls remain
Unsupported under declared versions 1/2/3: this slice does not change error timing.

Only complete unprefixed boolean()/not() calls over a string or signed i32
literal are admitted to the existing shared value compiler/runtime. Arithmetic,
typed constructors, source conversions, variables, sequences and wider function
composition remain excluded. Focused tests include negative zero, string "0",
integer boundaries, exclusions, cancellation, result limits and reuse.

Selected **529 → 537/3,173 (+8)**; executions 562 → 570; initialization failures
2,597 → 2,589. Mismatches 2, execution failures 11 and error credits 118 unchanged.
Ordinary **2,504/3,173** independently replayed. All repository gates (2,338
workspace tests) and WASM pass. No blocker.
[Selected](b08-s2-selected-report-2026-10-23.txt),
[ordinary](b08-s2-baseline-report-2026-10-23.txt),
[identity](b08-s2-run-identity-2026-10-23.json).
