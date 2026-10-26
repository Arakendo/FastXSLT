# B13 completion review — ten bounded slices

Status: **10/10 complete; stopped for maintainer review**. R0 remains 9/9 closed.
C01 and C02 are repaired, verified and closed. No unresolved provisional blocker.
No new architecture, authority, public/default/profile claim or promotion change.

## Corpus movement

Fixed selected legacy processor / strict preprocessing: **641 → 684/3,173 (+43)**.
Ordinary declaration-driven / modern preprocessing: **2,504 → 2,504/3,173**.
These are distinct profiles, not additive coverage or a conformance claim.
Every slice replayed both complete conserved denominators.

| Slice | Bounded semantic objective | Exact gain | Selected total |
| --- | --- | ---: | ---: |
| S1 | Source/literal substring-before and substring-after | 4 | 645 |
| S2 | Source translate with literal maps | 4 | 649 |
| S3 | Source substring with finite literal positions | 3 | 652 |
| S4 | Explicit source string conversion | 2 | 654 |
| S5 | Terminal named-attribute operands for six admitted string functions | 17 | 671 |
| S6 | Explicit string conversion of static atoms | 4 | 675 |
| S7 | Flat named-child/literal concatenation | 2 | 677 |
| S8 | Static atomic concat operands | 3 | 680 |
| S9 | Context-default string length and normalization | 4 | 684 |
| S10 | Terminal text-node normalization | 0 | 684 |

Selected successful executions **674 → 717**, initialized **685 → 728**,
initialization failures **2,485 → 2,442**; other counters unchanged.
No unexplained regressions. S10 left all counters unchanged: position11 moved
from normalize-space(text()) at original stylesheet bytes 493..541 to the
later xsl:if not(position()=last()) at 545..583. That is a removed named blocker,
not an exact-output credit. No-gain/no-blocker-closure streak remains 0.
The next conditional was not admitted.

Per-slice scopes, exclusions, case identities and reports are preserved in
[progress](b13-progress-2026-10-24.md). Final
[selected report](b13-s10-selected-report-2026-10-25.txt),
[ordinary report](b13-s10-baseline-report-2026-10-25.txt), and
[source/toolchain identity](b13-s10-run-identity-2026-10-25.json).
Expectations, fixtures, comparison rules and profile selection are unchanged.

## Correctness repairs

- [C01](b13-c01-repair-2026-10-24.md): static string/concat folding now uses
  qualified numeric conversion, preserving modern integer versus legacy double
  meaning and reusing the existing formatter. The manual witness is now a
  passing ordinary regression. Repair-only dual reports were unchanged.
- [C02](b13-c02-repair-2026-10-25.md): the separate typed legacy concat compiler
  normalizes admitted i64 numeric literal parts through that shared formatter.
  Lexical/range admission remains unchanged; focused controls and repair-only
  unchanged dual replays passed. The original witness also now runs normally.

Both repairs received maintainer approval and count as **zero** breadth slices.
Their original failing evidence remains historical. No known defect was bypassed
by switching to another case or relabeling it unsupported.

## Verification and structure

Final fmt, Clippy, **2,390 workspace tests**, documentation/Markdown links,
conformance inventories, unsafe-surface checks and official WASM build passed.
Separately **230 processor-edition probes** and **24 selected-policy controls**
passed. Every slice also ran the required gates and full dual replay.

Admission uses existing shared compiler/runtime semantics. Private tests are
grouped by source-string, numeric-string and context-string responsibility under
the selected-value owner. Clippy's test-function length trigger was resolved by
splitting principal-focus from iteration/whitespace tests, without suppression.
Existing negative tests for newly admitted forms were replaced with still-guarded
forms and backed by positive semantics/control tests.

## Recommended next action

Accept B13 and authorize another bounded batch if desired. Re-rank fresh refusals;
the final triage has 339 value-of and 128 for-each first refusals among uniquely
mapped source spans (triage counts, not a conformance denominator). Investigate
context Boolean guards exposed by position11 alongside the remaining value and
iteration blockers. Do not continue string families merely because they are warm,
or infer broader numeric/path/construction support from these guarded admissions.

No further slice has started. Work remains uncommitted; no push was requested
or performed in this continuation.
