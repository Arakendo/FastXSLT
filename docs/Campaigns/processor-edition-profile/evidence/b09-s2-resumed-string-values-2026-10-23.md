# B09-S2: resumed bounded string comparisons

After the separately approved [C01 repair](b09-c01-repair-2026-10-23.md) passed
all gates and conserved replays, S2 resumed with its original semantic scope:
plain string-literal =/!= only, excluding operators/parentheses inside strings,
mixed types, ordering, functions, variables and composition. Shared scalar
lowering remains authoritative. No parser expansion or new semantic owner.

Tests pin numeric-looking strings (the former bug), Unicode without implicit
normalization, quote styles, whitespace and empty strings, versions 1/2/3,
guarded syntax, exact/one-less result ceiling, cancellation and reuse.

Selected **560 → 564/3,173 (+4)**: boolean66/67/68/69. Successful executions
593 → 597, initialization failures 2,566 → 2,562. Mismatches 2, execution failures
11 and error credits 118 unchanged; ordinary **2,504/3,173** unchanged. All
repository gates (2,343 workspace tests) and WASM pass. B09 now 2/3, no blocker.

[Selected](b09-s2-resumed-selected-report-2026-10-23.txt),
[ordinary](b09-s2-resumed-baseline-report-2026-10-23.txt),
[identity](b09-s2-resumed-run-identity-2026-10-23.json).
The earlier `b09-s2-*` candidate reports are historical failed-candidate evidence,
not these resumed results; none were overwritten.
