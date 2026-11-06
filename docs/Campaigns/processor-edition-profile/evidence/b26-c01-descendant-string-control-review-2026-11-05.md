# B26-C01: descendant string-value control bypass

Date: 2026-11-05. **Historical review; approved and repaired2026-11-06.**
See [closure evidence](b26-c01-repair-2026-11-06.md). The original finding follows.
B26 remains17/30, selected1068/3173 and ordinary2504/3173. No S18 was started.
No new architecture decision or public/default change is proposed.

## Finding

Fresh S17 frontier ranking identifies predicate21/22 as candidates for descendant
string-comparison iteration. Before admitting them, inspection of the existing
shared `descendant_element_comparison` owner found `document.string_value` inside
its descendant loop. That accessor creates an unbounded InvocationControl before
calling string_value_controlled. The outer descendant traversal is charged, but
the inner text traversal/allocation does not use the caller's string-node budget
or cancellation token.

This path is already admitted for selected value expressions; it is not a defect
introduced by an iteration expansion. Prior selected tests checked XPathNodeVisit
and ResultNode limits, but not XdmStringValueNode for this comparator. Successful
value-of matches can obscure attribution by charging the later result atomization.
B25-C03 repaired the separate sibling/descendant equality owner and explicitly
left other consumers outside its scope; it did not close this path.

## Executable witness

A temporary focused test compiles the existing selected expression
`a[descendant::*='absent']` under an `r` focus. Source:
`<r><a><b>payload<c>nested</c></b></a></r>`.
The invocation supplies a zero XdmStringValueNode limit. The comparison must read
descendant string values, but no element matches, so there is no later selected
result string to confuse the observation.

Observed: `result=Ok(""); string_nodes=0; xpath_nodes=6`.
The assertion requiring a control failure failed. This is a reproducer failure,
not a passing regression test or a corpus credit.

- [Exact temporary probe](b26-c01-probe-source-2026-11-05.txt)
- [Captured command output](b26-c01-probe-output-2026-11-05.txt)
- [Last validated source identity](b26-s17-run-identity-2026-11-05.json)

Reproduce by temporarily appending the probe to
`crates/fastxslt/src/runtime/resource_compiler/selected_value_breadth_tests/source_string_tests/predicate_tests.rs`,
then running `cargo test -p fastxslt --all-features selected_b26_c01_descendant_string_budget_probe -- --nocapture`.
Restore that module afterward. This investigation restored its exact original
bytes; all477 source/script/catalog hashes match the S17 identity. No failing test
or candidate admission change remains in the working source. The checked-in
probe/output are first-party investigation evidence, not upstream fixture changes.

## Proposed bounded repair for approval

Use the existing `string_value_controlled(descendant, control)?` accessor in
`descendant_element_comparison`. Preserve the existing traversal and existential
comparison semantics, including equality versus inequality, empty sets, self
exclusion, namespace wildcard and operand reversal. Do not change admission,
parser grammar, other string consumers, ownership, authority or profile selection.

Add focused shared tests for nested text, comments/PIs, whitespace views, matching
and nonmatching values, both operators/operand orders, exact/one-less/zero string
budgets, first/late charged cancellation, no partial result and safe reuse.
Retain traversal/result control coverage. Run all repository gates, both conserved
3173-case replays and WASM; report intended budget behavior separately from corpus
movement. Only after C01 closure, re-rank and declare the next breadth slice.

This repair uses already accepted control ownership; no new AR/ADR is requested.
It still requires disposition under the campaign's explicit resource-control
stop rule. C01 stays outside the semantic-slice denominator. Do not count it as
S18 or proceed through it merely because prior full-suite checks passed.

## Current verification state

S17 full gates/replays/WASM remain the latest validated unchanged source state.
The new negative probe fails as expected for the defect. No full gate rerun is
claimed for a repaired implementation; no repair has been made. Documentation
links and formatting are checked after recording this review. No corpus movement
is claimed for the investigation.
