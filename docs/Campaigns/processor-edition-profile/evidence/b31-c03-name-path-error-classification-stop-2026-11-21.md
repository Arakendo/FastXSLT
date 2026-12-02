# B31 C03: name-path diagnostic classification

Status: closed after maintainer-authorized repair and resumed S18 verification.
Authority: [live register](../breadth-workflow.md), ADR-0026 campaign early-stop rule.

## Observation

S18 targeted unchanged namespace07/node04, namespace10 and node05 refusals with
one-child name/local-name/namespace-uri values. Its control test rejects
`name(absent:n)` under declared version 1.0, but receives Unsupported/FXXP1001
at principal stylesheet span 173..212 instead of Invalid for an undeclared prefix.
The [focused failure](b31-c03-focused-failure-2026-11-21.txt) records the exact diagnostic.

Shared `compile_name_path` returns Option and applies `.ok()?` to path parsing
and qualified-name resolution. That discards the underlying failure and permits
later unsupported-expression classification. The neighboring
`compile_expanded_name_path` preserves a Result. This is a shared diagnostic
propagation defect, not evidence for a new evaluator or broader grammar.

## Disposition and proposed repair

Preserve the [candidate patch](b31-s18-withdrawn-candidate-2026-11-21.patch),
withdraw S18, and request maintainer disposition before further breadth.
Recommend a bounded shared error-propagation repair, preserving recognition,
unsupported grammar, edition-sensitive error timing and original provenance.
Pin undeclared-prefix errors, valid qualified names, unsupported shapes and
controls; independently replay both profiles before restoring S18.
No architecture, authority, public surface or default change is proposed.

## Retained checkpoint

All 495 source/script/catalog hashes match the verified S17 resumed capture.
S17 passes 444 focused tests (1 ignored), 2772 workspace tests (105 ignored),
repository gates, both 3173-case replays and WASM. Selected exact1324,
ordinary exact2504; selected expected-error credits127, separately accounted.
C02 is closed. S18 gains no credited cases and does not count as a completed slice.
No failed candidate remains in admitted source. No full S18 replay was attempted.

## Resolution

The final repair propagates XPST0081 only; other recognizer fallthrough remains unchanged.
Initial repair-only replay had no report movement. Direct regression and S18 tests
pass; [resumed selected report](b31-s18-resumed-selected-report-2026-11-21.txt),
[ordinary report](b31-s18-resumed-baseline-report-2026-11-21.txt) and
[identity](b31-s18-resumed-run-identity-2026-11-21.json) record all gates and WASM.
Selected1332 (+8 S18); ordinary2504 unchanged. C03 adds no independent exact credit.
