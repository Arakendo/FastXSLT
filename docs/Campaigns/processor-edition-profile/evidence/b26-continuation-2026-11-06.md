# B26 continuation after approved C01 repair

Date: 2026-11-06. Checkpoint64349c38 committed all prior B26 work.
C01 repaired under maintainer approval; [closure](b26-c01-repair-2026-11-06.md).
R0 stays9/9; the approved thirty-slice batch remains in progress.

## S18: descendant string-comparison iteration

Unchanged predicate21/22 refused iteration over named children whose descendant
string values compare to a literal. This slice reuses existing lexical admission,
selected legacy location-path parsing and the controlled shared comparator.
It adds no evaluator or new expression grammar. Equality/inequality and operand
reversal are admitted; numeric/variable operands, named descendant tests,
Boolean composition, wildcard outer children and suffix paths remain unsupported.

Focused tests pin self exclusion, empty descendants, existential inequality,
nested text, comments/PIs, whitespace views, all three declared versions,
position/last and outer-focus restoration, limits, cancellation and reuse.

Selected1068->1070: predicate21/22 exact. Initial failures2053->2051;
initialized1117->1119; successful execution1106->1108. No other trace changes,
regressions or mismatches. Ordinary2504 report remains byte-identical.
Focused291 passed/1 ignored; workspace2616 passed/105 ignored; complete verification
and official WASM build pass. S18 complete18/30.

- [Selected](b26-s18-selected-report-2026-11-06.txt)
- [Ordinary](b26-s18-baseline-report-2026-11-06.txt)
- [Identity](b26-s18-run-identity-2026-11-06.json)

S19 is separately scoped in the live register; it does not broaden S18.


## S19: count over attribute-equality selection

Fresh ranking retained unchanged predicate58 at count(a[@ex='']). The admitted
scope is count around the already admitted named-child/named-attribute literal
equality selection, <=4096 bytes. Shared XPath owns comparisons and counting;
no result/string-value construction is added. Tests distinguish missing from
empty attributes, namespaces and nested children, exact/one-less work limits,
zero string-value budget, first/later traversal cancellation and safe reuse.
Inequality, negation, string-length predicates and broader paths remained excluded
at this checkpoint.

Selected1070 and ordinary2504 unchanged. Only predicate58 first refusal moved to
count(a[string-length(@ex)=0]); no other trace/counter changes or regressions.
That named guard was closed, without claiming the whole case. Focused292 passed/
1 ignored; workspace2617 passed/105 ignored; full verification and WASM passed.
S19 complete19/30.

- [Selected](b26-s19-selected-report-2026-11-06.txt)
- [Ordinary](b26-s19-baseline-report-2026-11-06.txt)
- [Identity](b26-s19-run-identity-2026-11-06.json)

## S20: count over attribute-string-length equality

Unchanged predicate58 now refused count(a[string-length(@ex)=0]). The slice admits
only named-child/named-attribute string-length equality with decimal integers0..1024
in either order, bounded to4096 expression bytes. The existing shared predicate
and count lowering own evaluation. Inequalities, negation, variables, wildcard
and namespace tests, path suffixes and construction remain excluded.

Focused controls pin missing/empty attributes, Unicode scalar counts, exact and
one-less traversal/operation/result budgets, cancellation and reuse. Zero
string-value budget succeeds because existing attribute payloads are inspected
without constructing element string values.

Selected1070 and ordinary2504 unchanged; only predicate58 first refusal advances
to count(a[@ex!='']). No regression or other trace/disposition movement. Full
verification, both conserved replays and WASM pass; focused293/1 ignored and
workspace2618/105 ignored. S20 complete20/30.

- [Selected](b26-s20-selected-report-2026-11-06.txt)
- [Ordinary](b26-s20-baseline-report-2026-11-06.txt)
- [Identity](b26-s20-run-identity-2026-11-06.json)

## S21-S23: finish the named predicate58 count frontier

Each slice began from the immediately preceding unchanged full replay:

| Slice | Declared objective | Result |
| --- | --- | --- |
| S21 | Named-attribute literal inequality inside count | predicate58 advances to length >0; exact1070 unchanged |
| S22 | Existing attribute length count gains forward > integer0..1024 | predicate58 advances to not(@ex); exact1070 unchanged |
| S23 | One not layer over presence, literal equality or length equality | predicate58 exact; selected1070->1071 |

S23 reuses the existing lexical recognizers through a bounded positive-form string
for eligibility only. The original unmodified expression goes through shared
compilation and Not evaluation. It admits no nested negation, Boolean composition,
negated inequality/relation or other functions. Focused checks distinguish
missing/empty attributes and negated equality from inequality; Unicode, budgets,
cancellation and reuse remain exercised.

Ordinary2504 reports are byte-identical at each slice. S21/S22 change only the
named first refusal; S23 adds one initialized/successful/exact case and removes
that refusal. No mismatch, expected-error credit or other disposition changes.
Full repository verification, both conserved3173 replays and WASM pass for each.

| Slice | Focused passed/ignored | Workspace passed/ignored | Reports and identity |
| --- | --- | --- | --- |
| S21 | 294/1 | 2619/105 | [selected](b26-s21-selected-report-2026-11-06.txt), [ordinary](b26-s21-baseline-report-2026-11-06.txt), [identity](b26-s21-run-identity-2026-11-06.json) |
| S22 | 295/1 | 2620/105 | [selected](b26-s22-selected-report-2026-11-06.txt), [ordinary](b26-s22-baseline-report-2026-11-06.txt), [identity](b26-s22-run-identity-2026-11-06.json) |
| S23 | 296/1 | 2621/105 | [selected](b26-s23-selected-report-2026-11-06.txt), [ordinary](b26-s23-baseline-report-2026-11-06.txt), [identity](b26-s23-run-identity-2026-11-06.json) |

## S24: named child plus bounded integer

Fresh S23 replay identifies unchanged select21 at div +3. Admit one unqualified
named child plus a signed32-bit integer literal in either order, <=4096 bytes.
Unary plus, fractional literals, compound/wildcard/attribute/namespaced paths,
other operators and chains remain guarded. Existing numeric compilation/runtime
own first-node conversion, invalid/missing values and addition.

Focused execution covers all three local declared versions, keyword-looking
names, multiple children, nested text, XML versus non-XML numeric whitespace,
NaN, signed values, exact/one-less limits, string traversal cancellation and reuse.
The first full run exposed an obsolete Unsupported witness12 + item. Replace only
that deliberately admitted witness with excluded12 + item/@value; retain the
forward-error-deferral assertions. This was an explained test expectation update,
not a semantic/corpus regression. The complete gate set was rerun successfully.

Selected1071->1072: select21 exact. Initialized1120->1121; successful1110;
initial failures2049. No other trace changes. Ordinary2504 report byte-identical.
Focused297 passed/1 ignored; workspace2622 passed/105 ignored. Formatting, Clippy,
tests, docs, links, corpus checks, both full replays and official WASM all pass.

- [Selected](b26-s24-selected-report-2026-11-06.txt)
- [Ordinary](b26-s24-baseline-report-2026-11-06.txt)
- [Identity](b26-s24-run-identity-2026-11-06.json)

## Historical S24 handoff

B26 complete24/30; selected1072 (+33 from1039), ordinary2504 unchanged.
S21-S24 gained2 exact; no unresolved blocker, regression or review trigger.
C01 remains closed. No architectural, authority, public/default or promotion change.
S25 not declared or started. Re-rank S24 before choosing another bounded slice;
select22 at * +3 is a concrete candidate, explicitly excluded by S24.
No processes remain active. Checkpoint64349c38 is committed; repair/S18-S24 remain
uncommitted. Carry24/30 across handoffs and stop at30 or an earlier trigger.


Current status: [B26 complete30/30](b26-completion-review-2026-11-06.md), awaiting maintainer review.
