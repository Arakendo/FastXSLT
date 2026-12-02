# B31 C02: Empty template names reported as unsupported

Date: 2026-11-21. **Closed after authorized repair and independent verification.**
Authority: [live workflow](../breadth-workflow.md#live-b31-register-2026-11-18)
and [ADR-0026](../../../ADR/ADR-0026-evidence-gated-profile-promotion-and-frontier-progress.md).
C02 is outside the slice denominator. The stop/withdrawal below is historical; S17 has resumed and completed.

## Observation

S17 admitted standalone qualified element patterns through shared QName matching.
The full replay gained three exact outputs (namespace26/27 and node06), but also
exposed two incorrect diagnostic classifications:

| Unchanged case | Input | Observed disposition | Declaration span |
| --- | --- | --- | --- |
| Microsoft/NamedTemplates__84040#1 | template and call names contain one space | Unsupported/FXST1013 |246..276|
| Microsoft/NamedTemplates__84041#1 | template and call names are empty | Unsupported/FXST1013 |246..275|

Both fixtures declare version1.0. [XSLT1.0 section6](https://www.w3.org/TR/xslt-10/#named-templates)
requires template names to be QNames; an empty or whitespace-only name does not
satisfy that requirement. The shared normalize_named_template_name function in
crates/fastxslt/src/compile/golden_stylesheet_experiment.rs trims the string,
then returns unsupported(FXST1013) when it has neither an ASCII NCName nor a
colon. These cases are invalid names, not valid facilities awaiting implementation.

A targeted full replay with TraceFrontier=FXST1013 confirms both exact cases and
spans. [Trace](b31-c02-named-template-trace-2026-11-21.txt). The pre-existing
84027 unsupported-name case is not newly exposed and is not included in this
bounded finding. The third non-FXAR0031 transition is source XML rejection in
Namespace_XPath_DefaultNamespace; its source binds ws to the reserved XML
namespace. It is separate from C02. No new expected-error credits were awarded.

## Candidate and containment

Candidate selected1324/3173, ordinary2504/3173 byte-identical. Focused442/1,
workspace2770/105, all gates, both full replays and WASM passed. Passing tests
and a positive numerator do not waive the classification defect.

- [Candidate selected report](b31-s17-selected-report-2026-11-21.txt)
- [Candidate ordinary report](b31-s17-baseline-report-2026-11-21.txt)
- [Candidate identity](b31-s17-run-identity-2026-11-21.json)
- [Withdrawn patch](b31-s17-withdrawn-candidate-2026-11-21.patch)

S17 source/test additions were withdrawn. All495 source/script/catalog hashes
match S16. Restored verification and WASM pass: focused441/1 and workspace2769/105. Both
restored reports are byte-identical to S16; all495 captured source hashes match.
[Restored selected report](b31-s17-restored-selected-report-2026-11-21.txt),
[ordinary report](b31-s17-restored-baseline-report-2026-11-21.txt),
[identity](b31-s17-restored-run-identity-2026-11-21.json).
The admitted state is **16/30, selected1321/3173 (+31 this batch), ordinary2504/3173**.
No fixture, expected output, comparison rule, profile default or public API changed.

## Recommended disposition

Authorize a bounded diagnostic repair for empty/whitespace-only named-template
names, with declaration/call and selected-edition error-timing probes. Preserve
valid but unimplemented names as Unsupported; do not use this finding to expand
QName grammar, Unicode name support, named-template execution or public policy.
Verify the repair independently, then restore S17 and replay before admitting it.
No new AR or ADR is proposed; this appears to be a diagnostic correctness defect
within existing ownership, subject to the campaign's maintainer review rule.

## Resolution — 2026-11-21

Maintainer authorized repair. Shared normalization rejects empty-after-trim names
as Invalid/FXST1013 before normal name handling. Focused tests pin declarations,
calls (including a false branch), versions1/2/3, dependency provenance and recovery.
Already-supported Unicode names remain executable; no QName support was removed.
Independent repair passes443 focused and2771 workspace tests, all gates and WASM.
Selected1321 report unchanged; ordinary2504 and all counters unchanged, with only
the blank-name diagnostic example wording updated.

Resumed S17 passes444 focused and2772 workspace tests, all gates and WASM.
[Repaired trace](b31-c02-repaired-name-trace-2026-11-21.txt) confirms84040/84041 now
Invalid at the original spans. Selected1324 exact and127 expected-error credits
are reported separately. Ordinary2504 remains unchanged.
[Repair report](b31-c02-repair-selected-report-2026-11-21.txt),
[resumed selected](b31-s17-resumed-selected-report-2026-11-21.txt),
[ordinary](b31-s17-resumed-baseline-report-2026-11-21.txt),
[identity](b31-s17-resumed-run-identity-2026-11-21.json).
C02 is closed; B31 active17/30. Historical candidate/withdrawal evidence retained.
