# B31 C04: variable predicate loses the value type

Status: closed after authorized repair and S29 verification on 2026-11-21.
Original stop: S29 withdrawn; B31 stopped at 28/30.
Authority: [live register](../breadth-workflow.md), [ADR-0026](../../../ADR/ADR-0026-evidence-gated-profile-promotion-and-frontier-progress.md).

## Concrete witness

Unchanged Lotus variable07 first refuses `item[$n]`. A bounded candidate admitted
one named child step and one visible unqualified variable, using existing binding
validation and shared lowering. A hand-authored control used
`<doc><item>A</item><item>B</item></doc>` and a local variable with
`select="'2'"`. Under selected-legacy / strict preprocessing, declared version1.0,
`value-of select="item[$n]"` returned **B**, but must return **A**.
The preceding temporary-tree variable containing text2 returned A correctly.

[XPath 1.0 section2.4](https://www.w3.org/TR/1999/REC-xpath-19991116/#predicates)
distinguishes numeric predicates from other value types: only numbers are tested
against proximity position; other types undergo Boolean conversion. A nonempty
string therefore retains both items, and value-of takes the first item.
No archival expectation was changed to establish this result.

The [focused failure](b31-c04-variable-predicate-failure-2026-11-21.txt) records
actual B versus expected A. The [withdrawn candidate](b31-s29-withdrawn-candidate-2026-11-21.patch)
preserves the admission and test for reproduction. Initial numeric-local probes
were refused by existing initializer admission; that is not runtime evidence,
and initializer breadth was not expanded. The string initializer is already admitted.
Only the declared-version1.0 string failure is proven by this failing run;
later test variants were not reached.

## Owner and proposed repair

Shared `append_variable_position_path` in
[xslt10_compatibility.rs](../../../../crates/fastxslt/src/runtime/value_evaluator/xslt10_compatibility.rs)
special-cases temporary trees, then obtains the variable string value and parses
it as a numeric position. This loses the distinction between a number and a
numeric-looking string. The candidate changed admission only; it introduced no
runtime evaluator.

Recommend a bounded shared runtime repair that preserves variable value kinds:
numeric proximity matching for numbers; effective Boolean evaluation for bare
non-numeric predicates. Preserve provenance, work charges, cancellation, cleanup,
qualified owners and existing frame boundaries. Audit the related explicit-position
comparison and sort-key consumers for reuse of the same assumption before choosing
the exact repair surface; no additional defect in those consumers is claimed here.
Do not add a second selected-only evaluator or restrict by fixture identity.
Do not widen initializer grammar to evade the type distinction.

This requires maintainer disposition under the campaign correctness-stop rule.
No AR/ADR, public API, authority change or promotion is proposed by this stop.

## Retained checkpoint

S29 is withdrawn and does not count. S30 was not started. All495
source/script/catalog hashes match [verified S28](b31-s28-run-identity-2026-11-21.json).
S28 has455 focused tests passed/1 ignored and2784 workspace tests passed/105 ignored;
formatting, Clippy, documentation, links, corpus gates, both full3173-case replays
and WASM passed. Source restoration was verified by hash rather than claiming a
new replay of the failed candidate.

Selected exact1345/3173 (+55 from B31 start1290; +21 since the prior1324 checkpoint).
Ordinary exact2504/3173 remains unchanged. Selected expected-error credits127 are
separate from exact coverage. The latest [selected report](b31-s28-selected-report-2026-11-21.txt)
and [ordinary report](b31-s28-baseline-report-2026-11-21.txt) are retained unchanged.
C02/C03 are closed. C04 is provisional outside the approved denominator.

## Authorized repair

The maintainer authorized this repair. Bare child/axis predicates and their sort-key
consumer now reuse the existing grouped-predicate value-kind resolver rather than
parsing a display string as a position. The equivalent `.//child[$n]` value path
uses that same resolver. Boolean predicates retain the first document-order node;
numeric predicates retain proximity-position selection, including reverse axes.
Explicit `position() = $n` comparisons retain their existing separate path.
No initializer grammar, public surface, profile defaults, authority or ownership
model changed. Existing grouped evaluation remains the semantic owner.

The selected witness covers temporary-tree, string, empty string and attribute
node-set values across declared versions with exact/one-less work limits,
cancellation and reuse. An ordinary-path matrix covers numeric, string, Boolean,
nonempty/empty node-set and zero predicates in values, descendant values and sort
keys, with local/global bindings and both whitespace representations. Unsupported
probe initializers were replaced with already-supported spellings; no grammar was
widened for test convenience.

Audit boundary: variable-rooted `$nodes[$p]` and `$nodes[number($p)]` share a separate
compiled representation. This repair does not relabel or widen that representation;
any future admission must independently pin conversion intent. No new selected
support for those forms is inferred from this child-predicate fix.

Full verification identified an existing first-party expectation encoding C04:
`xslt10_numeric_variables_select_path_positions` expected string `'2.5'` to
select no node. Corrected that bare-string expectation to the first node and
added explicit `position() = $fraction` as the no-node numeric-comparison control.
This is a documented correction to a hand-authored regression oracle, not an
edit to any imported corpus expectation. The failing output before correction
was `A|C|C|A|A` versus the obsolete `A|C|C||A`.

## Closure

The resumed S29 run passed 456 focused tests (1 ignored), 2786 workspace tests
(105 ignored), formatting, Clippy, documentation, links, corpus gates and WASM.
Both full 3173-case replays completed: selected exact 1345 -> 1346 (variable07),
ordinary exact 2504 unchanged with a byte-identical report. Expected-error credits
remain 127. No unexplained regression. The repair closes C04 without changing
ADR ownership, defaults, public surfaces or imported expectations.

Evidence: [selected replay](b31-s29-resumed-selected-report-2026-11-21.txt),
[ordinary replay](b31-s29-resumed-baseline-report-2026-11-21.txt),
[source identity](b31-s29-resumed-run-identity-2026-11-21.json).
