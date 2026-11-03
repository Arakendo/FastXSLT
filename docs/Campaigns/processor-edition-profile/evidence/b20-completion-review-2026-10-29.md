# B20 completion review - 2026-10-29

**10/10 complete; stop for maintainer review.**
Authority and preimplementation scopes: [workflow](../breadth-workflow.md).
Detailed observations and per-slice reports: [progress](b20-progress-2026-10-29.md).
No eleventh slice, promotion, default change or public API is authorized.

## Measured movement

Fixed selected XSLT 1.0 processor / strict preprocessing: **854 to 887 exact
matches out of 3,173 (+33)**. Ordinary declaration-driven / modern preprocessing:
**2,504/3,173 (78.92%), unchanged**. These remain separate profiles, not summed
conformance evidence. Original fixtures and comparator rules are unchanged.

| Slice | Bounded semantic family and named cases | Exact gain | Selected total |
| --- | --- | ---: | ---: |
| S1 | Context-name equality conditions; axes121 | +1 | 855 |
| S2 | Two-parent dispatch from attribute focus; axes123 #1/#2 | +2 | 857 |
| S3 | Last-child wildcard values; position07/55 | +2 | 859 |
| S4 | Root-selected named descendants; axes56 | +1 | 860 |
| S5 | Abbreviated self/parent dispatch; axes39/43, select05, Microsoft nested imports with mode | +4 | 864 |
| S6 | One integer position on existing wildcard axes; axes16/17/21/23/25/28/30/32/34/37/41 | +11 | 875 |
| S7 | Parent named-attribute dispatch; axes46 | +1 | 876 |
| S8 | Three two-step child/descendant wildcard forms; axes48/49/50 | +3 | 879 |
| S9 | Five named-child wildcard compositions; axes51/52/53/54/55 | +5 | 884 |
| S10 | Self-axis text/comment/PI tests; axes65/66/67 | +3 | 887 |

Initialized cases: 898 to 931. Successful executions: 887 to 920.
Initialization failures: 2,272 to 2,239. Mismatches remain **2**, execution
failures **11**, and separate expected-error credits **118**. No unexplained
regression or new terminal failure. Unsupported remains explicit outside the
bounded admissions. The full denominator remains conserved at 3,173.

All ten ordinary reports have SHA-256
`BC92D11943D8E713DAA761F3E90AE9BB99DA1DD9DDFA71EDD1DC501029FE00DD`,
identical to B19-S10. Final [selected report](b20-s10-selected-report-2026-10-29.txt),
[ordinary report](b20-s10-baseline-report-2026-10-29.txt), and
[source/toolchain identity](b20-s10-run-identity-2026-10-29.json).

## Correctness, controls and architecture

All admissions use existing shared compiler/runtime semantics. No new evaluator,
resource authority, ownership model, public selector, default or profile claim.
Tests cover positive behavior as well as refusals: namespace distinctions,
attribute versus element parents, document-parent mode dispatch, reverse-axis
proximity, document order/deduplication, filtered position/size, effective focus
restoration, exact/one-less budgets, cancellation and reuse.

Old negative controls whose forms became explicitly admitted were moved to
still-excluded adjacent forms, paired with new positive assertions. No expected
corpus output, comparison rule or control was relaxed. These were explained
admission-test updates, not suppressed semantic regressions.

No provisional architectural/correctness/security blocker. Consecutive
no-gain/no-risk-closure streak: **0**. R0 remains **9/9 closed**.

ADR-0004 review kept new composed-axis tests in a private child module under
`selected_axis_dispatch_tests/`, with no production coupling or public type.
The source-string test unit is approximately 1,000 lines; its cohesive positional
test group should be reviewed/extracted before more tests are added there.
This maintenance observation is not a new semantic promotion obligation.

## Verification

Every slice ran focused tests, full repository verification, both full conserved
corpus profiles and the official WASM build. Final results:

- Formatting and Clippy with warnings denied: pass.
- Workspace/all-features tests: **2,491 passed, 105 ignored**.
- Focused selected-entry suite: **174 passed, 1 ignored**.
- Documentation, Markdown links, unsafe boundary, corpus inventory/provenance
  and conformance checks: pass.
- `fastxslt-wasm-workbench` for `wasm32-unknown-unknown`: pass.

## Recommended next action

Accept B20 and authorize another bounded batch after re-ranking. Current first
refusals: value-of 219, template 217, apply-templates 177, variable 168, output
118, for-each 113. Do not continue axis admission solely because that code is
warm. Inspect complete fixtures and existing shared semantics before choosing
between value/iteration and dispatch frontiers; ownership/construction or
standards-policy seams still require early review.

All B20 changes are currently uncommitted. No further breadth work is started.
