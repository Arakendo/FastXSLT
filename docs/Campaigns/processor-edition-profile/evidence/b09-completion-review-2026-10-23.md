# B09 completion review

Status: **3/3 complete — maintainer approved continuation into B10**. [Live counter](../breadth-workflow.md).
R0 remains 9/9; C01 closed after approved repair. No fourth slice started.
Changes remain uncommitted.

| Slice | Unchanged witnesses / family | Selected exact |
| --- | --- | ---: |
| [S1](b09-s1-integer-comparison-values-2026-10-23.md) | Signed-i32 literal comparisons; boolean06/07/10/11/13/44–48/50–55/60/61 | 542 → 560 (+18) |
| [S2 resumed](b09-s2-resumed-string-values-2026-10-23.md) | Plain string equality/inequality; boolean66–69 | 560 → 564 (+4) |
| [S3](b09-s3-boolean-comparison-values-2026-10-23.md) | Boolean literal equality/inequality, optional not(); boolean29/30/63–65 | 564 → 569 (+5) |

Selected legacy/strict **542 → 569/3,173 (+27; 17.08% → 17.93%)** across B09;
this continuation accounts for +9. Ordinary declaration-driven/modern remains
**2,504/3,173 (78.92%)**, independently replayed after repair and each slice.
Profiles are not additive. Successful selected executions 575 → 602;
initialization failures 2,584 → 2,557. Mismatches 2, execution failures 11,
expected-error credits 118 and other dispositions unchanged. Final first-refusal
identity comparison removes exactly these 27 cases and adds none.

## Correctness stop and repair

The [early checkpoint](b09-review-2026-10-23.md) stopped at 1/3 after S2 exposed
`'0'='00'` returning true in shared ordinary compilation. S2 was withdrawn;
its four experimental gains were not retained. Maintainer approved the
[bounded repair](b09-c01-repair-2026-10-23.md), which preserves string equality
without changing legitimate numeric conversions. The original ignored manual
witness is now a normal passing regression. Repair alone changed neither corpus
total. Only after full repair verification did S2 resume. Its original scope
was retained, and failed-candidate reports were preserved separately.

No remaining provisional blocker or unexplained regression. The repair was
not counted as a breadth slice and did not reset the batch or change R0.

## Verification and boundaries

All repository gates pass: **2,344 workspace tests**, fmt, Clippy, docs/links,
unsafe/conformance checks, plus **230 policy probes**, **24 selected controls**
and official WASM build. Full reports and [source/toolchain identity](b09-s3-run-identity-2026-10-23.json)
are retained. The former failing witness is no longer ignored.

Shared scalar lowering/runtime remain authoritative. No new authority, public
API, ABI/wire format, defaults, profile claim, promotion or evaluator. Fixtures,
comparison rules, budgets and the 3,173 denominator are unchanged. Operator-bearing
string literals, wider grammar and mixed comparisons remain guarded by these
selected admission slices; the repair is not a claim of general expression support.

Cohesion check: matched integration is 1,881 lines. Eligibility remains local
to selected value integration with no runtime/host state; retain these small
helpers at this checkpoint. Shared comparison repair stays in its existing
folding owner. No new source files or directory-density increase.

## Recommended next action

Continue another bounded batch after review, re-ranking value/iteration guards.
Mixed literal comparison or iteration-body integration may be candidates, but
must start from unchanged witnesses and pin existing semantics before admission.
Do not broaden strings or arithmetic merely because these helpers are nearby.
