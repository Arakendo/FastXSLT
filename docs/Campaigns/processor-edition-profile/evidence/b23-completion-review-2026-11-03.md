# B23 completion review - 2026-11-03

Status: **10/10 complete; accepted for continuation2026-11-04** under the
[workflow](../breadth-workflow.md). B22 was accepted and committed as `5b73d4a1`.
B23 is uncommitted. No eleventh slice or B24 has started.
[Progress and declarations](b23-progress-2026-11-03.md).

## Corpus movement

Fixed selected legacy processor / strict-1.0 preprocessing: **935 to 953 exact
matches out of 3,173 (+18)**. Ordinary declaration-driven / modern baseline:
**2,504/3,173 (78.92%), unchanged**. These profiles are separately measured;
selected-profile movement does not replace the ordinary numerator or establish
conformance. R0 remains 9/9 closed.

| Slice | Bounded family and unchanged cases | Gain | Selected total |
| --- | --- | ---: | ---: |
| S1 | Relative child comment/PI dispatch; node09/10 exact; node02/namespace29 progress | +2 | 937 |
| S2 | Attribute-origin following comment/text/PI; axes108/110/112 | +3 | 940 |
| S3 | Relative named descendant dispatch; position72/73/74/78/79 and Microsoft TestOfPrecedingAxis advance to later guards | 0 | 940 |
| S4 | Named-child position comparison iteration; position60-64 | +5 | 945 |
| S5 | Named-child unsigned numeric predicate iteration; position66 | +1 | 946 |
| S6 | Literal attribute-filtered child iteration/dispatch; position68/77 exact; position69 advances | +2 | 948 |
| S7 | Child-to-child division; math71/72 | +2 | 950 |
| S8 | Attribute-to-attribute division; math73/74 | +2 | 952 |
| S9 | Count of per-parent indexed children; position52 | +1 | 953 |
| S10 | Finite decimal literal argument to number(); math110 advances to arithmetic-argument guard | 0 | 953 |

Initialized 979->997; successful 968->986; initialization failures 2191->2173.
Mismatches 2, execution failures 11, separate expected-error credits 118 and all
other terminal counters remain unchanged. S10 removes the named decimal-literal
blocker but earns no case: math110 now refuses `number(7 div 4)`, outside the
slice. All 13 retained B23 ordinary reports (including repair checkpoints) are
byte-identical to B22. No new refusal identity; remaining witness changes are
only the documented progress to later guards.

Every slice conserved 3,173 cases and replayed both profiles. No archival fixture,
comparison rule, hidden exclusion or per-case profile was changed. Unsupported
remains explicit. Final [selected report](b23-s10-selected-report-2026-11-03.txt),
[ordinary report](b23-s10-baseline-report-2026-11-03.txt) and
[source/toolchain identity](b23-s10-run-identity-2026-11-03.json).

## Approved repair and control boundaries

B23-C01 stopped S7 at 6/10, before widening shared arithmetic. The maintainer
approved its bounded repair; [closure evidence](b23-c01-repair-2026-11-03.md)
retains the original stop and byte-identical pre/post repair reports 948/2504.
The repair does not count as an extra semantic breadth slice.

Legacy expressions containing division now use a private binary64 payload in
the existing numeric evaluator, including sibling arithmetic within that
expression. A charged presence scan selects the mode. Modern ZeroOrOne exact
semantics and non-division exact values remain; legacy operation accounting
includes the scan. Source conversions, first-node selection, signed zero,
nonterminating quotients, infinities/NaN, composition, cancellation and budget
boundaries are pinned. Both operands remain evaluated and charged. No second
evaluator, ownership layer, authority, public type or default was introduced.

The repaired runtime is shared, so this batch is not described as admission-only.
Both ordinary and selected corpus reports are unchanged by the repair itself.
Subsequent admission gains belong separately to S7/S8. No open provisional
blocker; no unexplained corpus regression. Consecutive no-gain/no-risk-closure
streak 0 (S10 closed its named blocker despite zero exact gain). No promotion or supported-profile claim.

## Verification and cohesion

Each completed slice passed focused correctness/control tests, full repository
verification, both conserved corpus replays and the official WASM build.
Final: **204 focused passed/1 ignored; 2,523 workspace passed/105 ignored**
(engine 2479, native 22, WASM 4, worker 18). Formatting, Clippy warnings denied,
docs/links, unsafe-surface, conformance/provenance and inventory checks pass.
Known incremental-cache hardlink fallback warnings waived no gate.

S9's first test incorrectly expected an arithmetic-operation charge from a count
path. The corrected test pins its actual node-visit/result-node domains at exact
and one-less limits, cancellation and reuse; engine accounting was not changed.
S10's first lexical admission was broader than its declaration and reached the
shared converter for omitted integer digits. A digits-on-both-sides guard now
rejects those out-of-scope expressions as Unsupported; the converter is unchanged.
Full verification followed both corrections.

ADR-0004 cohesion inspection: value_admission/mod.rs is now 1,003 lines. It remains
one private syntax-eligibility owner, with no evaluation, resource acquisition
or runtime state; retain it for this bounded batch rather than split at a numeric
threshold. The 11-file value-test directory remains grouped by named expression
families; division has a private test child under source arithmetic. No additional
folder improves this small grouping yet. Source arithmetic is 549 lines; new
count controls reuse the measured-domain test helper. No public module boundary
or dependency direction changed.

## Next action

Review B23, then authorize a fresh bounded batch if desired. Re-rank the latest
unchanged refusals; do not continue division into modulo, general arithmetic,
new source conversions or ownership work merely because the code is warm.
The ten-slice authorization is exhausted; no B24 scope is approved here.

Maintainer accepted B23 on2026-11-04 and authorized B24 with a30-slice interval.
The original review and ten-slice denominator above remain historical.
