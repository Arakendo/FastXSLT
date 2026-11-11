# B27 final breadth slices — 2026-11-09

[Live register](../breadth-workflow.md) owns declared scopes and the persistent count.
S27-S30 are complete; B27 is30/30 and awaiting maintainer review. No public/default/profile promotion.

| Slice | Bounded objective | Newly exact unchanged cases | Selected exact |
| --- | --- | --- | --- |
| S27 | Grouped attribute-string equality iteration | predicate49/50/52/53/54 |1127→1132|
| S28 | Attribute-existence Boolean iteration | predicate14/15/16 |1132→1135|
| S29 | Wildcard-child lexical-name prefix iteration | predicate18 |1135→1136|
| S30 | Descendant-element lexical-name length iteration | predicate19 |1136→1137|

Every completed slice replays all3173 cases under selected legacy processor plus
strict preprocessing and separately replays the ordinary baseline. Ordinary2504
remains byte-identical. Original expectations/comparison rules are unchanged.
Each newly exact case was previously unsupported at initialization; successful
execution and initialization counts rise accordingly. No other disposition/trace
changes or unexplained regressions. Expected-error credits remain122.

## Semantics and scope

S27 reuses existing compiler operator/group splitting for bounded eligibility;
shared XPath still owns the parsed expression, precedence and execution. Eight
leaves, eight parenthesis pairs, recursion16, expression4096 and literal128 remain
explicit bounds. S28 permits only attribute-existence leaves, not mixed existence
and equality. Numeric/function/variable operands, prefixed/wildcard attribute names,
other instruction roles and subsequent path steps remain guarded.

Focused tests pin grouping versus precedence, unique document-order selection,
missing versus empty attributes, namespace exclusion, selected position/size,
restored outer focus, effective whitespace views, local versions1/2/3, exact and
one-less budgets, active cancellation and reuse. S28 pins empty, zero and false
attribute strings as existing nodes rather than Boolean false.

The attribute-Boolean tests were moved to a private child of the iteration test
owner without dropping existing assertions. Its first preflight needed an explicit
module path because the parent already uses a path override. That compile-only
failure was corrected before the successful full run. No runtime repair was needed.

## Verified artifacts

S27 focused331/1 ignored; workspace2658/105 ignored. S28 focused332/1 ignored;
workspace2659/105 ignored. S29 focused333/1 ignored; workspace2660/105 ignored.
S30 focused334/1 ignored; workspace2661/105 ignored.
Every completed slice passed formatting, Clippy, workspace tests, docs, links,
conformance inventory/provenance gates, both corpus replays and official WASM build.

| Slice | Selected | Ordinary | Source/toolchain identity |
| --- | --- | --- | --- |
| S27 | [report](b27-s27-selected-report-2026-11-09.txt) | [report](b27-s27-baseline-report-2026-11-09.txt) | [identity](b27-s27-run-identity-2026-11-09.json) |
| S28 | [report](b27-s28-selected-report-2026-11-09.txt) | [report](b27-s28-baseline-report-2026-11-09.txt) | [identity](b27-s28-run-identity-2026-11-09.json) |
| S29 | [report](b27-s29-selected-report-2026-11-09.txt) | [report](b27-s29-baseline-report-2026-11-09.txt) | [identity](b27-s29-run-identity-2026-11-09.json) |
| S30 | [report](b27-s30-selected-report-2026-11-09.txt) | [report](b27-s30-baseline-report-2026-11-09.txt) | [identity](b27-s30-run-identity-2026-11-09.json) |


S29 pins case sensitivity, Unicode prefixes, lexical namespace prefixes, empty
prefix and child-only selection. S30 pins Unicode character counts rather than
UTF-8 byte length, includes namespace prefixes in lexical name length, and visits
only descendant elements. Both retain focused XPathOperation, XPathNodeVisit and
ResultNode control tests with cancellation/reuse. No runtime changes were needed.

Across these four slices initialized1179→1189, successful1165→1175 and
initialization failures1991→1981. Selected exact1127→1137 (+10); no other
counter/frontier changes. All484 final source identities match. All processes
finished; changes uncommitted. No provisional blocker. Stop for the required
[batch review](b27-completion-review-2026-11-09.md).
