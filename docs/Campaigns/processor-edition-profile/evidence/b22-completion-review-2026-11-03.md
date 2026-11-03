# B22 completion review - 2026-11-03

Status: **10/10 complete; stopped for maintainer review** under the
[workflow](../breadth-workflow.md) and ADR-0026. B21 was accepted for continuation;
B20/B21 were committed as `b8cf2952`. No eleventh slice or B23 has started.
[Detailed progress and raw evidence](b22-progress-2026-11-03.md).

## Corpus movement

Fixed selected legacy processor / strict-1.0 preprocessing: **915 to 935 exact
matches out of 3,173 (+20)**. Ordinary declaration-driven / modern baseline:
**2,504/3,173 (78.92%), unchanged**. Profiles remain separately measured; these
numbers do not establish conformance or replace the ordinary baseline.

| Slice | Bounded semantic family and unchanged cases | Gain | Selected total |
| --- | --- | ---: | ---: |
| S1 | Filtered node-set equality/inequality; boolean70-76 | +7 | 922 |
| S2 | Child attribute/language conjunction; expression01/03/05 | +3 | 925 |
| S3 | Two-child language predicate; expression04 | +1 | 926 |
| S4 | Attribute-origin following/preceding; axes88/89 | +2 | 928 |
| S5 | Two sibling wildcard union operands; axes90 | +1 | 929 |
| S6 | Rooted ancestor wildcard with effective visibility; axes83 | +1 | 930 |
| S7 | Attribute ancestor-or-self element wildcard; axes100 | +1 | 931 |
| S8 | Three-to-eight indexed sibling steps; axes73/78 | +2 | 933 |
| S9 | Indexed following/parent/child; axes79 | +1 | 934 |
| S10 | Indexed preceding/parent/following; axes80 | +1 | 935 |

Initialized cases **959 to 979**; successful executions **948 to 968**;
initialization failures **2,211 to 2,191**. Mismatches remain **2**, execution
failures **11**, separate expected-error credits **118**. Other terminal counters
unchanged; denominator conserved. Every slice removes only its named first
refusals, with no new refusal identity or changed remaining witness. No hidden
exclusion, archival expectation edit, comparison relaxation or per-case profile.

All ten ordinary reports have SHA-256
`BC92D11943D8E713DAA761F3E90AE9BB99DA1DD9DDFA71EDD1DC501029FE00DD`,
identical to B21. Final [selected report](b22-s10-selected-report-2026-11-03.txt),
[ordinary report](b22-s10-baseline-report-2026-11-03.txt), and
[source/toolchain identity](b22-s10-run-identity-2026-11-03.json).

## Semantics and control conservation

All slices admit narrowly declared syntax through existing shared compilation
and execution. Tests pin existential node-set equality/inequality (which are
not complements), empty sets, language inheritance/override, namespace matching,
first-result string conversion, axis proximity versus document order, unions
and deduplication, source focus restoration and attribute principal node kind.
The rooted ancestor probe verifies that hidden stripped whitespace does not
manufacture visible ancestry. Existing limits/cancellation/reuse remain charged
and tested across selected declared versions 1/2/3.

No new evaluator, authority, ownership, resource access, public API, ABI/wire
contract, default or supported-profile claim. No runtime quota is selected by
the private three-to-eight-step admission scope. Adjacent grammar stays guarded.
No provisional architectural/correctness/security blocker. Consecutive no-gain/
no-risk-closure streak **0**; R0 remains **9/9 closed**.

## Cohesion and verification

ADR-0004 maintenance kept eligibility in its private owner and tests grouped by
semantic family. Language tests moved to a 216-line private child, reducing the
source-string parent to 696 lines. Longer indexed navigation tests use another
private test child. When Clippy caught dispatch compiler growth, selector
eligibility and its existing helpers moved into a 167-line private module;
the parent is now 239 lines. No runtime or cross-layer dependency was added.
The ten-file value-test folder was reviewed and remains coherently grouped.

S1 initially exceeded the value-admission function size gate; comparison checks
were grouped without changing eligibility. S6 initially missed its admission
edit and correctly refused the new test; that edit was completed before replay.
S10 needed the eligibility extraction and a documentation backtick correction.
All failures were corrected and full verification rerun; no suppressions or
semantic/corpus regressions were hidden.

Each slice completed focused tests, full repository verification, both complete
corpus profiles and the official WASM build. Final results:

- Focused selected-entry suite: **193 passed, 1 ignored**.
- Workspace/all-features: **2,510 passed, 105 ignored**.
- Formatting, Clippy with warnings denied, docs and local Markdown links: pass.
- Unsafe boundary, corpus inventory/provenance and conformance checks: pass.
- `fastxslt-wasm-workbench`, `wasm32-unknown-unknown`: pass.

## Recommended next action

Accept B22 and authorize another bounded batch after a fresh full-fixture
ranking. Current first refusals: template 217, value-of 199, variable 168,
apply-templates 148, output 118, for-each 113. These counts are estimates of
frontier size, not promised case gains. Reassess value/iteration and template
admissions rather than extending axis chains because their code is familiar.
Construction/ownership, standards-policy and control/security seams still
require early review; unsupported remains valid.

All B22 changes remain uncommitted. No push was requested or performed.
