# B26 final breadth slices

Date: 2026-11-06. Continuation under the approved thirty-slice interval.
The selected legacy processor/strict preprocessing profile remains incomplete
and crate-private. The ordinary profile is measured separately. No defaults,
public selectors, authority, ABI or promotion changes are selected here.

## S25-S28

| Slice | Concrete unchanged blocker and admitted scope | Selected exact | Movement |
| --- | --- | --- | --- |
| S25 | select22: wildcard child plus signed32-bit integer | 1072->1073 | select22 exact |
| S26 | select23/24: named attribute minus signed32-bit integer | 1073->1075 | both exact |
| S27 | select26: wildcard attribute minus signed32-bit integer | 1075->1076 | select26 exact |
| S28 | select33/34: signed32-bit integer minus named/wildcard child | 1076->1078 | both exact |

Each slice retains the4096-byte expression ceiling and uses the shared arithmetic
splitter/conversion/runtime. Attribute/child axes are not interchanged. Namespace
wildcards preserve existing selection meaning, and attribute ordering is not
promoted to a new standards guarantee. Tests cover first-node conversion,
non-element exclusion, invalid/missing values, signed literals, exact/one-less
budgets, cancellation and reuse. Exclusions remain explicit per the live register.

S28's initial negative witness16-div-2 was a test-author error: it denotes integer
subtraction from the named child div-2. The shared parser was correct. The final
test pins that positive behavior and excludes the true chain16-div -2 instead.
No production semantics were changed to satisfy that mistaken expectation.

Ordinary2504 reports are byte-identical after every slice. Each newly exact case
moves from initialization refusal to initialized/successful/exact, with no other
trace or disposition changes. Full gates, both3173-case replays and WASM passed.

| Slice | Focused passed/ignored | Workspace passed/ignored | Artifacts |
| --- | --- | --- | --- |
| S25 | 298/1 | 2623/105 | [selected](b26-s25-selected-report-2026-11-06.txt), [ordinary](b26-s25-baseline-report-2026-11-06.txt), [identity](b26-s25-run-identity-2026-11-06.json) |
| S26 | 299/1 | 2624/105 | [selected](b26-s26-selected-report-2026-11-06.txt), [ordinary](b26-s26-baseline-report-2026-11-06.txt), [identity](b26-s26-run-identity-2026-11-06.json) |
| S27 | 300/1 | 2625/105 | [selected](b26-s27-selected-report-2026-11-06.txt), [ordinary](b26-s27-baseline-report-2026-11-06.txt), [identity](b26-s27-run-identity-2026-11-06.json) |
| S28 | 301/1 | 2626/105 | [selected](b26-s28-selected-report-2026-11-06.txt), [ordinary](b26-s28-baseline-report-2026-11-06.txt), [identity](b26-s28-run-identity-2026-11-06.json) |

## ADR-0004 cohesion review

After S27 the arithmetic test file reached1004 lines. S28 extracted the four
recent node/literal-operand tests into a private subject module. The parent is674
lines and the child416 at that checkpoint. Existing helper ownership is retained;
only sibling source-fixture qualification changes. No production dependency or
second evaluator is introduced. The full gate/replay results include extraction.

The production value-admission unit remains a private lexical eligibility owner,
not a compiler or evaluator. Changes here reuse shared numeric parsing and typed
runtime semantics; the bounded lexical checks do not settle semantic behavior.

## S29-S30

S29 admitted signed32-bit integer division by a named/wildcard child from unchanged
select35. Tests pin first-node conversion, finite fractions, Infinity, negative
Infinity, NaN, invalid/missing values and controls. Selected1078->1079, select35
exact. No other disposition change; ordinary2504 byte-identical.

S30 admitted exactly A*(B-N) from unchanged select29, with unqualified named
children A/B and a signed32-bit literal N. It reuses shared arithmetic and adds
no evaluator. Wildcards, attributes, extra grouping, other inner operators,
reversed products and chains remain excluded. The first guard incorrectly
expected shared split_paths to preserve operand parentheses; that new guard was
corrected to inspect raw grouping before shared inner splitting. Shared semantics
were unchanged. Tests pin precedence, NaN/missing inputs, no zero-times-NaN
shortcut, budget limits, cancellation and reuse.

S30 selected1079->1080, select29 exact. No other disposition changes; ordinary2504
byte-identical. Both slices passed all gates and conserved dual replay/WASM.

| Slice | Focused passed/ignored | Workspace passed/ignored | Artifacts |
| --- | --- | --- | --- |
| S29 | 302/1 | 2627/105 | [selected](b26-s29-selected-report-2026-11-06.txt), [ordinary](b26-s29-baseline-report-2026-11-06.txt), [identity](b26-s29-run-identity-2026-11-06.json) |
| S30 | 303/1 | 2628/105 | [selected](b26-s30-selected-report-2026-11-06.txt), [ordinary](b26-s30-baseline-report-2026-11-06.txt), [identity](b26-s30-run-identity-2026-11-06.json) |

B26 complete30/30. This continuation gained8 exact cases (1072->1080).
No open provisional blocker. Stop for the [completion review](b26-completion-review-2026-11-06.md).

