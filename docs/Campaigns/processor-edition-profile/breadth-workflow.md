# Post-promotion bounded breadth workflow

Authority: maintainer direction, 2026-10-23, under
[ADR-0026](../../ADR/ADR-0026-evidence-gated-profile-promotion-and-frontier-progress.md).
Applies only to ordinary post-promotion breadth in this campaign. It does not
amend an ADR or establish a project-wide rollout.

## Boundary and autonomy

Historical control stop: maintainer approved the bounded B03-C01 shared UTF-16
repair, which completed before the separately scoped B03-S2 admission. Its
[closure](evidence/b03-utf16-ceiling-repair-2026-10-23.md) did not reset the batch
counter or change R0. Use the live register below for the current batch.

R0 is complete: the [promotion ledger](promotion-ledger.md) remains **9/9 closed**,
and its scope, obligations and 358/3,173 promotion baseline remain historical
truth. Ordinary breadth is not another promotion prerequisite or permission to
rewrite R0. ADR-0026 sections 4 and 6 distinguish case-driven breadth from
promotion and require bounded review intervals. This maintainer-approved
operating boundary applies those principles after promotion; no ADR conflict or
amendment is identified.

On 2026-10-24 the maintainer approved B11 and changed this campaign's ordinary
breadth review interval to **ten semantic slices**, starting with B12. Reason:
allow longer autonomous runs of routine bounded work without a confirmation
after every three slices. ADR-0026 section 6 expressly permits a different
finite interval with maintainer approval and a recorded reason; the ADR is
unchanged. All early-stop, per-slice verification and promotion rules remain.

Proceed autonomously with a routine slice only when all conditions hold:

- It stays within accepted ADRs and existing semantic ownership.
- It introduces no architecture, authority, resource-access model, public API,
  ABI/wire contract, default behavior, supported-profile claim or promotion decision.
- It begins with a concrete unchanged corpus failure or a previously recorded
  selected-profile blocker, not a percentage target or speculative completeness.
- Before implementation, its narrow objective, admitted scope, explicit
  exclusions and stopping condition are recorded in the register below, with
  a linked evidence record where needed.
- It reuses shared compiler/runtime semantics, not a second evaluator,
  fixture-specific route or per-case profile selection.
- Focused correctness/control tests, required verification and the full conserved
  **3,173-case selected legacy / strict-preprocessing replay** follow the change.
- No stop condition below has been triggered.

**Do not ask for approval merely because another eligible bounded slice has
been identified.** Record it and proceed within the current batch. Maintainers
approve architectural direction and campaign boundaries, not each routine
implementation choice. This authorization changes no engine contract and grants
no automatic commit, push, release or default-change authority.

## Per-slice procedure

1. Record the unchanged case identity or named blocker and reproducible failure.
2. Declare the admitted semantic scope, exclusions and objective completion/stop
   criterion **before** implementation. Link the relevant accepted owners.
3. Implement only that scope. If adjacent features become convenient, leave them
   guarded; completing one slice does not extend it.
4. Run focused correctness/control regressions and required repository gates.
   Rust changes retain fmt, Clippy, workspace tests, docs/links, applicable
   conformance checks and the official WASM build requirements.
5. Replay all 3,173 cases under the fixed selected legacy / strict profile.
   Preserve prior reports and source/toolchain identity. Unsupported is valid.
6. Record exact movement, all disposition changes and regressions separately
   from ordinary declaration-driven / modern baseline movement. Replay that
   baseline for shared compiler/runtime changes; otherwise report its latest
   measured identity and mark any unmeasured movement unknown, never assumed zero.
7. Close the slice when its objective, verification and replay are complete.
   Increment the completed semantic-slice count once. Reassess the next failure
   within the same batch, unless a review trigger applies.

Do not weaken diagnostics, budgets, cancellation, authority, accounting,
artifact qualification, processor/preprocessing semantics, comparison rules or
corpus conservation. Never relabel wrong supported behavior as unsupported to
avoid a blocker. An exclusion or unknown result earns no exact-output credit.

## Batch persistence and early stops

Work in batches of **at most ten completed semantic breadth slices**. A slice
is one semantic objective with its verification and replay—not a chat turn,
commit, test, process invocation or agent session. The register below is the
single authoritative post-promotion counter. Read it on resume; update it before
handoff or stopping. Context compaction, commits and resumed sessions never reset
it. Handoffs must link this file and carry the batch ID, completed count, active
slice and stop state. Do not relabel an unfinished objective to evade review.

Stop and return to the maintainer immediately if:

- a new architectural decision, ownership seam, standards-policy ambiguity or
  modification to an accepted ADR is needed;
- a correctness, security, authority or resource-control blocker appears;
- an unexplained corpus regression appears;
- work needs to expand beyond the declared slice, or would materially expand
  the selected profile beyond ordinary breadth;
- public/default/supported-profile/promotion behavior would change;
- two consecutive slices gain no corpus cases and close no named risk or blocker;
  carry this streak across batches and handoffs rather than resetting it silently;
- ten semantic slices have completed in the current batch.

An interrupted or blocked slice remains visible and does not count as completed.
Record provisional blockers with witnesses, affected owner and why work must
stop; do not silently change R0's obligation denominator. If evidence invalidates
an existing closure, follow ADR-0026's reopening rule. A known defect cannot be
worked around by quietly choosing a new case.

## Review report

At the ten-slice boundary (or earlier trigger), stop before starting another
slice and request maintainer review. Report:

- selected-profile exact movement from batch start to end, per-slice and net;
- ordinary production-baseline movement separately, with replay identities;
- cases and semantic families changed in each slice;
- regressions and disposition changes, including exclusions and unsupported cases;
- provisional architectural/correctness blockers, or explicitly none;
- focused/repository verification and WASM status, including failed or unrun gates;
- recommended next action and its scope/rationale.

Record the maintainer's disposition before beginning another batch. Continue,
defer or abandon may govern further breadth; a promotion or public change still
requires its separate accepted gates and explicit decision. Routine breadth does
not itself create a new promotion decision.

## Live batch register


- **B22: 10/10 complete; stopped for maintainer review**, authorized by maintainer continuation
  on 2026-11-03. B21 accepted; B20/B21 committed as `b8cf2952`. Start selected
  **915/3,173**, current **935 (+20)**; ordinary **2,504/3,173** unchanged. No provisional blocker; streak 0.
  Ten-slice limit and all early stops persist. Review due now; no B23 or eleventh slice is authorized.
  [Completion review](evidence/b22-completion-review-2026-11-03.md); [progress](evidence/b22-progress-2026-11-03.md).

B22-S10 preimplementation scope (2026-11-03): fresh S9 replay retains axes80
at `preceding::*[2]/../following::*`. Admit only that composition with unsigned
u32 first-step position through shared path navigation/dispatch. Exclude named
or kind tests, other axes, changed parent syntax, extra steps/predicates and
construction/ownership changes. Pin reverse proximity and ancestor exclusion,
following result order including original focus where selected, namespace
wildcards, root/attribute focus, zero/out-of-range indices and controls/reuse
for versions 1/2/3. Stop after both conserved replays and focused/full/WASM
gates; this completes ten slices and requires maintainer review before B23.

B22-S9 preimplementation scope (2026-11-03): fresh S8 replay retains axes79
at `following::*[4]/../*[2]`. Admit only `following::*[N]/../*[M]` with unsigned
u32 positions, through shared path navigation. Exclude other axes, parent
spellings, unindexed/named/kind tests, extra steps and arithmetic predicates.
Pin following versus child proximity, zero/out-of-range indices, namespace
wildcards, document-parent emptiness, modes/focus restoration and exact/one-less
controls/cancellation/reuse across versions 1/2/3. Stop after focused/full/WASM
verification and both conserved replays or any early trigger.

B22-S8 preimplementation scope (2026-11-03): fresh S7 replay retains axes73/78
at five-step indexed sibling chains. Admit three through eight steps, each an
existing following/preceding-sibling element wildcard with one unsigned u32
position. Preserve the existing one/two-step admissions; this private grammar
ceiling is not a new runtime resource policy. Exclude other axes, unindexed
steps, nine-step chains, named tests, arithmetic/repeated predicates and unions.
Pin direction changes/repeated directions, zero/out-of-range positions, namespace
wildcards, focus restoration, budgets/cancellation/reuse and versions 1/2/3.
Use shared path execution; put longer indexed-path tests in a private child.
Stop after both replays and focused/full/WASM gates or an early trigger.

B22-S7 preimplementation scope (2026-11-03): fresh S6 replay retains axes100
at exact `@*/ancestor-or-self::*`. Admit this string only through shared axis
selection, retaining the element principal-kind filter on self attributes.
Extend the existing parent/ancestor test matrix: namespaced/multiple attributes,
dedup/order, self-attribute exclusion, root/attribute/namespace-only empty cases,
mode/focus, limits/cancellation/reuse for versions 1/2/3. Exclude node() variants,
predicates, added steps and ownership/construction changes. Stop after focused/
full/WASM gates and both conserved replays or an early trigger.

B22-S6 preimplementation scope (2026-11-03): fresh S5 replay retains axes83
at exact `//ancestor::*`. Admit only that rooted abbreviation/ancestor selector
through shared navigation and dispatch. Exclude predicates, appended steps,
other axes/kind tests and any general descendant grammar. Pin root selection
from nested/attribute focus, document order/deduplication, element versus text/
comment child ownership, empty elements and strip-space visibility, modes and
caller restoration, controls/cancellation/reuse across versions 1/2/3. Stop after
focused/full/WASM gates and both conserved replays or any correctness/ownership
or control issue; no view representation change is authorized.

B22-S5 preimplementation scope (2026-11-03): fresh S4 frontier retains
axes90 at `preceding-sibling::*|following-sibling::*`. Admit exactly two
unpredicated sibling-element wildcard axes joined by union (either direction,
including repeated operands), using shared union compilation and execution.
Exclude other axes, named/kind tests, predicates, grouping, third alternatives
and appended steps. Pin document order independent of operand order, duplicate
removal, namespaces/non-elements, empty/root/attribute focus, modes/restoration,
limits/cancellation/reuse for versions 1/2/3. Stop after focused/full gates,
WASM and both conserved replays or any early trigger.

B22-S4 preimplementation scope (2026-11-03): fresh S3 replay retains axes88/89
at exact `@*/following::*` and `@*/preceding::*`. Admit only those forms through
shared source attribute/document-order navigation and dispatch. Exclude named
or kind tests, predicates, extra steps, construction/ownership changes and
other axes. Pin following inclusion of owner descendants, preceding exclusion
of ancestors, document order and dedup across multiple/namespaced attributes,
empty/root/attribute focus, modes/caller restoration and exact/one-less controls,
cancellation/reuse for versions 1/2/3. Stop after focused/full/WASM gates and
both conserved replays or any shared correctness/security/ownership defect.

B22-S3 preimplementation scope (2026-11-03): fresh S2 replay retains
expression04 at `div/para[lang('en')]`. Admit exactly two relative ASCII named
child steps, with one literal lang predicate on the second, within 4,096 bytes.
Reuse shared path selection and first-node string conversion. Exclude one or
three steps, descendants, qualified/wildcard names, other predicates, variables
and iteration admission. Pin inherited/overridden language, first result across
multiple parents, namespace exclusion, empty selection, caller focus, controls
and versions 1/2/3. Move existing language tests into their private child module
under ADR-0004 before adding more source-string test volume. Stop after focused/
full/WASM gates and both conserved replays or an early trigger.

B22-S2 preimplementation scope (2026-11-03): fresh S1 replay retains
expression01/03/05 on `child[@attribute='literal' and lang('literal')]` value
selection. Existing shared path parsing/evaluation already handles this exact
conjunct shape. Admit one ASCII child and attribute name and two ordinary XPath
string literals within 4,096 bytes. Exclude reversed/OR predicates, other steps,
standalone language-filter paths, variable/scalar operands and construction.
Pin language inheritance/override, case/subtag matching, empty/no-language,
attribute/name namespaces, first selected string value and caller restoration,
work budgets/cancellation/reuse for versions 1/2/3. Stop after both conserved
replays and focused/full/WASM gates or an early trigger.

B22-S1 preimplementation scope (2026-11-03): unchanged boolean70-76 refuse
value-of comparisons between `name[@attribute='literal']` operands. Admit only
`=` and `!=` between two such relative ASCII named-child paths, each with one
ASCII named-attribute string-literal equality filter, bounded to 4,096 bytes.
Reuse shared source-path comparison parsing/evaluation. Exclude variables,
relational operators, scalar conversions, other predicates/path steps, new
functions and construction/ownership changes. Pin existential equality and
inequality (not complements), empty sets, repeated nodes, Unicode/namespace
filters, versions 1/2/3, work limits/cancellation/reuse and adjacent refusals.
Stop after focused/full gates, WASM and both conserved corpus replays or any
shared correctness/control/ownership issue. No broader comparison admission.

## Preserved B21 register

- **B21: 10/10 complete; stopped for maintainer review**, authorized by maintainer continuation on 2026-10-29. B20 accepted for continuation; its work remains uncommitted. Start selected **887/3,173**, current **915 (+28)**; ordinary **2,504/3,173** unchanged. No open blocker; streak 0. Ten-slice limit and all early stops persist. [Completion review](evidence/b21-completion-review-2026-11-03.md); [progress](evidence/b21-progress-2026-10-29.md). No eleventh slice or B22 is authorized.

B21-S10 preimplementation scope (2026-11-03): fresh S9 replay retains
axes94/95/101/102 at `@*/child::*`, `@*/descendant::node()`,
`@*/preceding-sibling::node()` and `@*/following-sibling::*`. Admit only these
four exact attribute-origin empty-axis shapes through shared path execution,
not compile-time empty substitution. Exclude general composition, predicates,
other kind tests, document-order following/preceding and ownership/construction
changes. Pin empty results despite owner children/text/siblings, namespaced
attributes, namespace-only elements, root/attribute focus, modes/restoration,
charged traversal and cancellation/reuse for versions 1/2/3. Stop after full
selected/ordinary replays and focused/repository/WASM gates. This closes the
ten-slice batch; maintainer review is mandatory before another slice.

B21-S9 preimplementation scope (2026-11-03): fresh S8 replay retains
axes87/96/97 at exact `@*/ancestor::*` or `@*/parent::*`. Admit only those two
selectors through existing attribute navigation and shared path dispatch.
Exclude attribute construction, ownership changes, predicates, added steps,
other axes/kind tests and new grammar. Pin duplicate elimination from multiple
attributes, ancestor document order, namespaced attributes versus namespace
bindings, no-attribute/root/attribute focus, modes/context restoration and
controls/cancellation/reuse in versions 1/2/3. Stop after both conserved replays
and focused/full/WASM gates or any early trigger.

B21-S8 preimplementation scope (2026-11-03): fresh S7 replay retains axes72/77
at opposite sibling steps each carrying one unsigned u32 numeric predicate.
Extend only that two-step shape through the same shared path evaluator. Both
steps must be indexed; second-only predicates, longer chains, named tests,
other axes, arithmetic/repeated predicates stay excluded. Pin reverse/forward
proximity separately at both steps, zero/out-of-range indices, namespace and
non-element handling, controls/reuse and focus restoration across versions
1/2/3. Stop after both conserved replays and focused/full/WASM verification or
an early review trigger; no automatic extension to axes73/78 longer chains.

B21-S7 preimplementation scope (2026-11-03): fresh S6 replay still refuses
axes71/76, opposite sibling composition with a numeric predicate on the first
step only. Admit `preceding-sibling::*[N]/following-sibling::*` and the reverse
pair for unsigned u32 N via existing indexed-axis and shared path semantics.
Exclude predicates on the second step, longer chains, other axes, named tests,
arithmetic and repeated predicates. Pin reverse-axis proximity before document
ordering, N=0/1/2/out-of-range, namespace/non-element behavior, caller focus,
controls/cancellation/reuse and declared versions 1/2/3. Stop after focused/full
gates/WASM and both corpus replays or any early trigger.

B21-S6 preimplementation scope (2026-11-03): fresh S5 replay retains
Lotus/axes_axes47#1 at `apply-templates select="..//foo"`. Admit parent followed
by descendant abbreviation and one ASCII NCName only, through shared dispatch.
Exclude wildcards, qualified names, predicates, added steps, new iteration
selectors and document/resource functions. Pin parent-relative (not document-
rooted) navigation from element and attribute focus, empty document-parent,
namespace distinctions, nested matches/order, mode/focus restoration and
exact/one-less budgets/cancellation/reuse in versions 1/2/3. Stop after both
full conserved replays and focused/repository/WASM gates or an early trigger.

B21-S5 preimplementation scope (2026-11-03): unchanged Lotus/axes_axes82#1
refuses `apply-templates select="//*"` from nested `//center` focus. Admit only
the exact rooted descendant-element wildcard through shared path dispatch.
Exclude predicates, appended steps, unions, other new selectors and iteration
admission. Pin document-root selection from root/nested/attribute focus,
document order, namespace wildcards, non-element exclusion, position/size,
mode/caller restoration, exact/one-less work limits and cancellation/reuse for
versions 1/2/3. Stop after focused/full gates, WASM and both conserved replays;
return immediately for any shared correctness/control/ownership defect.

B21-S4 preimplementation scope: unchanged axes70/75 refuse exact
`preceding-sibling::*/following-sibling::*` and its opposite-direction pair.
Admit only those two strings through shared path dispatch. Exclude predicates,
extra steps, other axis combinations and named/kind tests. Pin overlapping
results/deduplication, document order, wildcard namespaces, empty/attribute
focus, mode and context restoration, limits/cancellation/reuse across versions
1/2/3. Stop after focused/full gates/WASM and both conserved replays, or any
shared semantic/control/ownership defect.

B21-S3 preimplementation scope: unchanged position03/32/33/34 refuse exact
`*[@name and position()=N]`. Admit this one combined predicate with one ASCII
attribute and unsigned u32 position via shared path Boolean evaluation.
Exclude reversed/composed conditions, other operators, added steps/predicates,
qualified names and variable/arithmetic positions. Pin original wildcard-child
position context versus S2 post-filter positions, empty attributes, namespaces,
empty/out-of-range results, controls/reuse and versions 1/2/3. Stop after focused
and full repository/WASM/dual replay gates, or any shared defect.

B21-S2 preimplementation scope: unchanged position04/35/36/38/39/40 refuse
`*[@name][position()=N]/child` or `*[@name][N]/child`. Admit only one ASCII
attribute existence filter, one unsigned u32 position (including zero) and
one ASCII terminal child via shared paths/value conversion. Exclude combined
predicates, comparisons, qualified names, extra steps, last()/variables and
other grammars. Pin post-filter positional context, empty attributes,
namespaces, missing/out-of-range results, first-node conversion, shared
controls/reuse and versions 1/2/3. Extract existing positional tests to a
private source-string child module before adding this test (recorded ADR-0004
review). Close after focused/full gates/WASM and dual conserved replays, or
stop immediately on a shared semantic/control/ownership defect.

B21-S1 preimplementation scope: unchanged axes63/64 refuse `self::*[name]`
and `self::*[@name]`. Admit one ASCII named child/attribute existence predicate
on exact self-element wildcard dispatch through shared path predicates.
Exclude comparisons, Boolean composition, other axes/kinds, qualified names,
multiple predicates and appended steps. Pin empty attribute existence,
namespaces, false/true cases, effective focus, modes, position/size/restoration,
controls/reuse and versions 1/2/3. Close after focused/full gates/WASM and both
conserved corpus replays, or stop on a shared defect. Fresh ranking: value-of
219, template 217, dispatch 177; complete fixtures inspected before selection.

- **B20: 10/10 complete; stopped for maintainer review**, authorized by maintainer “commit, continue onto the next batch” on 2026-10-29. B19 accepted; committed with B17/B18 as `0fe1f0eb`. Start selected **854/3,173**, current **887 (+33)**; ordinary **2,504/3,173** unchanged. Streak 0; no open blocker. [Completion review](evidence/b20-completion-review-2026-10-29.md), [progress](evidence/b20-progress-2026-10-29.md). Final gates/WASM pass (2,491 passed, 105 ignored); no S11.

B20-S10 preimplementation scope: unchanged axes65/66/67 refuse exact
`self::text()`, `self::comment()`, `self::processing-instruction()`. Admit only
these three selectors through shared path dispatch. Pin actual positive kind
matches and exclusion of elements, attributes and document nodes, modes,
position/size and restored focus, budgets, cancellation/reuse, versions 1/2/3.
Exclude self::node(), named PI targets, predicates and appended steps. Close
after full focused/repository/WASM/dual-replay gates; then stop at 10/10 for
maintainer review, with no S11. Any shared defect remains an earlier stop.

B20-S9 preimplementation scope: unchanged axes51/52/53/54/55 refuse one
relative named child followed by `//child::*`, `//descendant::*`,
`/descendant::*`, `/child::*` or `//*`. Admit only those suffixes after one
ASCII NCName, using shared paths. Exclude qualified/multi-step prefixes,
predicates, named terminal tests and further steps. Pin relative origin,
namespaces, duplicates/document order under overlapping descendant selection,
filtered focus/restoration, empty results and shared controls/reuse in versions
1/2/3. Stop after focused/full gates/WASM and full dual replays, or any defect.

B20-S8 preimplementation scope: unchanged axes48/49/50 refuse respectively
`child::*/child::*`, `child::*/descendant::*`, `descendant::*/child::*`.
Admit only those exact dispatch selectors through shared paths; exclude
additional steps, other axis combinations, named tests and predicates. Pin
document order, depth distinctions, namespaces, focus position/size/restoration,
empty results and shared limits/cancellation/reuse across versions 1/2/3.
Close after focused/full gates/WASM and both full corpus replays; stop on
shared semantic, ownership or control defects.

B20-S7 preimplementation scope: unchanged `Lotus/axes_axes46#1` refuses
`../@width`. Admit exactly abbreviated parent plus one ASCII named attribute
for selected dispatch via shared navigation. Exclude qualified/wildcard
attributes, more parent steps, predicates, new matching, construction or
ownership. Pin element/attribute focus, missing attributes, namespace exclusion,
mode behavior, restored focus, controls/reuse and versions 1/2/3. Stop after
focused/full repository/WASM/dual-corpus verification, or earlier on a shared
defect. New composition tests belong in a private axis-dispatch child module
rather than growing the existing 800-line test unit (ADR-0004 size review).

B20-S6 preimplementation scope: unchanged axes16/17/21/23/25/28/30/32/34/37/41
refuse explicit wildcard-axis dispatch with one integer predicate. Admit one
ASCII unsigned u32 position (including zero) after `axis::*`, only on existing
child/descendant/descendant-or-self/self/parent/following-sibling/preceding-sibling/
ancestor/ancestor-or-self/following/preceding axes. Shared path evaluator owns
axis proximity, filtering and order. Exclude named or non-element tests,
parenthesized forms, multiple predicates, arithmetic, variable positions and
appended steps. Pin forward/reverse axes, zero/out-of-range, namespaces,
position/size after filtering, controls/reuse and versions 1/2/3. Stop after
full focused/repository/WASM/dual-replay gates or immediately on shared defects.

B20-S5 preimplementation scope: unchanged `axes39` and `axes43` refuse
exact `..` and `.` apply-templates selectors. Admit only these two abbreviated
selections through shared dispatch. Exclude appended paths/predicates, longer
parent chains and new matching/construction/ownership. Pin element, attribute
and document-parent focus, modes, restored caller focus, budgets, cancellation,
reuse and versions 1/2/3. Close after all gates/WASM and full dual replays;
stop immediately on shared correctness or authority/ownership defect.

B20-S4 preimplementation scope: unchanged `Lotus/axes_axes56#1` refuses
`//xx/descendant::*`. Admit only `//` + one ASCII NCName + `/descendant::*`
for selected iteration using shared path evaluation. Exclude relative forms,
other node tests, qualified names, predicates and appended steps. Test nested
overlapping matches, deduplication/document order, namespace-aware child
matching, global origin from nested focus, empty results, position/size,
caller focus restoration, controls/reuse and versions 1/2/3. Stop after focused
controls, all gates/WASM and both full replays or any shared correctness seam.

B20-S3 preimplementation scope: unchanged `Lotus/position_position55#1` and
`position07#1` refuse wildcard last-child value selections. Admit only exact
`*[last()]`, `*[last()=position()]`, `*[position()=last()]` (outer whitespace
permitted), through shared path selection/value conversion. Exclude named/text
steps, appended paths, other predicates, arithmetic and iteration expansion.
Pin mixed nodes, namespaces, empty/single/multiple elements, restored focus,
versions 1/2/3, exact/one-less budgets, cancellation/reuse. Close after focused
controls, full repository/WASM gates and both conserved corpus replays; stop
earlier on shared correctness or ownership defects.

B20-S2 preimplementation scope: unchanged Xalan `axes123#1/#2` refuses
`apply-templates select="../.."` from an attribute selected by the now-admitted
`//center/@center-attr-1`. Admit exactly two abbreviated parent steps for
selected dispatch through existing shared path/navigation and template owners.
Exclude longer/mixed parent chains, predicates, new axis tests, ownership,
construction and new modes/parameters. Pin attribute versus element parents,
root exhaustion, caller focus restoration, versions 1/2/3, exact/one-less
node-visit budgets and cancellation/reuse. Stop after focused tests, all gates,
WASM and both conserved full replays, or immediately on a shared defect.

B20-S1 preimplementation scope: unchanged Xalan `axes121` now refuses
`xsl:when test="name(.)='center'"` after B19-S10 admitted its selector.
Fresh ranking retains value-of 221, template 217, apply-templates 205,
for-each 114; complete fixture inspection identifies this small remaining guard.
Admit equality between exact `name()`/`name(.)` and an XPath string literal
(either operand order) in selected conditional leaves, through shared Boolean
compilation/runtime under ADR-0025. Exclude inequality, other name functions,
path/variable arguments, new value-expression admissions and construction.
Pin qualified names, both operand orders, versions 1/2/3, false branches,
budgets, cancellation/reuse and adjacent refusals. Stop on shared correctness
defect; otherwise close after focused tests, repository/WASM gates and both
full conserved corpus replays. No baseline or default change intended.

- **B19: 10/10 complete; stopped for maintainer review**. Selected **854/3,173 (+14)**; ordinary **2,504/3,173**, all reports unchanged. C01/C02 closed; no open blocker. Final gates/WASM pass (2,482 passed, 105 ignored). [Completion review](evidence/b19-completion-review-2026-10-29.md), [progress](evidence/b19-progress-2026-10-29.md). Streak 0. No S11.

- **B18: 10/10 complete; accepted for continuation 2026-10-29**. Selected **840/3,173 (+26)**; ordinary **2,504/3,173** unchanged. No open blocker; all repository/WASM gates pass. [Completion review](evidence/b18-completion-review-2026-10-27.md). No-gain streak 0. No S11.

- **B17: 10/10 complete; accepted 2026-10-27**. Selected **814/3,173 (+34)**; ordinary **2,504/3,173** unchanged. C01-C03 closed; no open blocker. All repository/WASM gates pass. [Completion review](evidence/b17-completion-review-2026-10-27.md). No-gain streak 0. No S11.

- **B16: 10/10 complete; stopped for maintainer review**. Start724; final **780/3,173 (+56)**, ordinary **2,504/3,173 unchanged**. C01-C06 closed; no unresolved blockers. Streak0. [Completion review](evidence/b16-completion-review-2026-10-26.md). No S11.
- **B15: 10/10 complete; stopped for maintainer review**, authorized 2026-10-26. Start selected **695/3,173**; current **724 (+29)**, ordinary **2,504/3,173**. No unresolved blocker; streak0. [Completion review](evidence/b15-completion-review-2026-10-26.md). No S11.
- **B14: 10/10 complete; stopped for maintainer review**, authorized by maintainer acceptance of B13 on 2026-10-25. Start selected **684/3,173**; current **695 (+11)**, ordinary **2,504/3,173 unchanged**. [B14-C01 closed](evidence/b14-c01-repair-2026-10-25.md) with unchanged dual replays; no unresolved blockers. No-gain/no-risk-closure streak 0. See [B14 completion review](evidence/b14-completion-review-2026-10-25.md). No S11.

## Preserved B13 register

- **B13: 10/10 completed; stopped for maintainer batch review**, authorized after maintainer acceptance of B12.
  Current selected **684 (+43)**, ordinary **2,504 unchanged**.
  [Completion review](evidence/b13-completion-review-2026-10-25.md). S10 removed
  position11's text-normalization blocker but gained no exact case; its next
  conditional remains unsupported. No eleventh slice before disposition.
  [B13-C01](evidence/b13-c01-numeric-string-fold-2026-10-24.md) confirms shared
  numeric string-folding defects are closed by the [approved repair](evidence/b13-c01-repair-2026-10-24.md)
  and unchanged dual replays. S6 then earned four cases.
  [C02 review](evidence/b13-c02-source-concat-review-2026-10-24.md) confirms a separate
  numeric literal shortcut in the typed source-dependent concat compiler. No
  unresolved defect remains: [approved repair](evidence/b13-c02-repair-2026-10-25.md)
  passed unchanged dual replay and all gates. Repair is not a slice.
  Start selected **641/3,173**, ordinary **2,504/3,173**, R0 9/9 closed,
  no unresolved provisional blockers, no-gain streak 0. Ten-slice interval and all early
  stops persist. Fresh frontier ranking precedes every slice; scopes/results
  live in [B13 progress](evidence/b13-progress-2026-10-24.md). Return at 10/10
  or an earlier trigger. No public/default/promotion authority is added.

## Preserved B12 register

- **B12: 10/10 completed; stopped for maintainer review**, authorized 2026-10-24 after B11 approval.
  Current selected **641**, ordinary **2,504 unchanged**; gains +8/+9/+3/+1/+6/+1/+9/+6/+1/+4;
  completed-slice gates/WASM pass. **B12-C01 closed** after the maintainer-approved
  [repair and unchanged dual replays](evidence/b12-c01-repair-2026-10-24.md).
  S7 completed. **B12-C02 closed** by [approved repair](evidence/b12-c02-repair-2026-10-24.md)
  and unchanged dual replays. Repair does not count as a slice. S8 completed;
  **B12-C03 closed** by [approved repair](evidence/b12-c03-repair-2026-10-24.md)
  and unchanged dual replays. S9 and S10 completed. All gates, dual replays,
  WASM, 230 policy probes and 24 controls pass. No eleventh slice.
  The repair does not count as a slice.
  [Completion review](evidence/b12-completion-review-2026-10-24.md) records all
  ten slices, closed repairs and final verification. No remaining blockers.
  [Per-slice scopes and results](evidence/b12-progress-2026-10-24.md).
  Start selected **593/3,173**, ordinary **2,504/3,173**. R0 9/9 closed,
  no provisional blockers, no-gain streak 0. Fresh frontier ranking and
  preimplementation declarations precede each slice. Stop at 10/10 or an
  existing early trigger. Counts survive commits, resumptions and handoffs.

## Preserved B11 register

- Batch **B11**, maintainer approved B10 and continuation on 2026-10-24;
  completed **3/3**. Start selected **578/3,173**, ordinary **2,504/3,173**.
  **STOP: batch review due**, [completion review](evidence/b11-completion-review-2026-10-24.md).
  Final selected **593 (+15 batch)**; ordinary **2,504 unchanged**. No fourth
  slice or next batch before disposition.
  S1 [closed](evidence/b11-s1-literal-boolean-pairs-2026-10-24.md): selected
  **581 (+3)**, ordinary unchanged; gates/WASM pass. S2 preflight may start.
  **B11-C01 closed** after [approved repair and unchanged replays](evidence/b11-c01-repair-2026-10-24.md).
  **B11-C02 closed** after the [approved qualified repair](evidence/b11-c02-repair-2026-10-24.md).
  All counters unchanged in both profiles; focused/policy/control tests,
  repository gates and WASM pass. Resume the recorded S2 literal-only number
  scope. S2 [closed](evidence/b11-s2-literal-number-2026-10-24.md): **585 (+4)**,
  ordinary 2,504 unchanged; focused controls, both replays, gates/WASM pass.
  [Evidence](evidence/b11-c02-number-double-blocker-2026-10-24.md).
  [Current review](evidence/b11-c02-review-2026-10-24.md) records verified C01
  closure and the historical failing C02 witness. The witness now passes as a
  normal test; repair evidence is recorded separately. No public promotion.
  S3 [closed](evidence/b11-s3-literal-starts-with-2026-10-24.md): **593 (+8)**,
  ordinary unchanged; both replays, focused tests and gates/WASM pass.
  Repair is not a breadth slice. No-gain streak 0;
  R0 remains closed 9/9. See [blocker](evidence/b11-c01-number-conversion-blocker-2026-10-24.md).
  [Early review](evidence/b11-review-2026-10-24.md) records final verified totals
  and the historical failing manual witness. The repair disposition is approved.
- Fresh full replay (`.workbench/b11-before.log`) retains 446 mapped value-of
  refusals versus 128 for-each refusals. Counts are triage, not promised gains.
- **B11-S1 preimplementation scope:** unchanged boolean20 (`'foo' and 'fop'`),
  boolean23 (`'1' and '0'`) and boolean27 (`0 or ''`) motivate one binary `and`
  or `or` with plain strings/signed-i32 operands. Reuse shared scalar lowering
  and charged short-circuit evaluation. Exclude compound/nested expressions,
  functions, variables, paths, decimal operands, and string content containing
  operators/parentheses or Boolean separator tokens. Pin truth versus numeric
  conversion, short-circuit work, selected versions, exclusions, budgets,
  cancellation/reuse; stop after full dual replay, repository gates and WASM.

B11-S2 preimplementation declaration (start only after S1 verification closes):
fresh S1 replay still refuses math12 `number(2)`, math13 `number('3')`, math14
`number('')` and math15 `number('abc')`. Investigate/admit one unprefixed
`number(...)` with a signed-i32 or quoted-string literal through shared value
lowering. Exclude source/context arguments, nested functions, arithmetic,
Boolean arguments, comparisons and numeric operands outside signed-i32. Before
admission, pin edition-sensitive lexical conversion (including leading plus),
whitespace, NaN and double formatting through ordinary and selected paths.
Stop on a shared defect rather than choosing only flattering literal values;
otherwise finish focused controls, both full replays and gates/WASM.

B11-S3 preimplementation declaration: fresh S2 full replay ranks 439 mapped
value-of refusals versus 128 for-each. Unchanged string06 and string44–50 first
refuse literal `starts-with` values. Admit only unprefixed `starts-with(...)`
with exactly two quoted strings through the shared constant string folder and
ordinary Boolean result path. Retain the existing 4,096-byte admission ceiling.
Exclude source/variable/context arguments, nested calls, conversion, collation
arguments, prefixed calls, contains/substring families and Boolean composition.
Pin empty needle/haystack, case sensitivity, Unicode and non-normalization,
commas/parentheses inside literals, arity/scope exclusions, controls and recovery.
Stop after focused tests, both full replays and repository/WASM gates, then
return at B11 3/3; no adjacent fourth slice.

## Preserved B10 register


- Batch **B10**, maintainer approved continuation after B09; completed **3/3**.
  [Completion review](evidence/b10-completion-review-2026-10-23.md) due now;
  no fourth slice before disposition. Selected **578 (+9)**, ordinary **2,504
  unchanged**, gates/WASM pass, no open blocker or unexplained regression.
- S3 [closed](evidence/b10-s3-string-ordering-2026-10-23.md): +1 selected exact.
- S2 [closed](evidence/b10-s2-numeric-string-equality-2026-10-23.md): selected
  **577 (+2)**, ordinary unchanged, gates/WASM pass. No open blocker.
- **B10-C01 closed**, [repair and unchanged dual replays](evidence/b10-c01-repair-2026-10-23.md).
  Maintainer-approved repair passes all gates/WASM. S2 resumes its original
  declared scope; repair was not a semantic slice or a counter reset.
- S1 [closed](evidence/b10-s1-mixed-boolean-equality-2026-10-23.md): selected
  **575 (+6)**, ordinary **2,504 unchanged**, gates/WASM pass, no blocker.
- Start selected **569/3,173**, ordinary **2,504/3,173**; no active blockers,
  no-gain streak 0 at batch start. B09 remains 3/3 in the historical register below.
- Fresh full selected frontier replay (`.workbench/b10-before.log`) ranks value
  expressions ahead of iteration. B10-S1 targets unchanged `boolean15` through
  `boolean18`, `boolean82` and `boolean83`: equality between a Boolean literal
  and a string/integer literal.
- **B10-S1 preimplementation scope:** admit `=`/`!=` with exactly one `true()`
  or `false()` operand and one plain string or signed-i32 literal, either order,
  using existing shared XPath 1.0 mixed equality. Exclude outer `not`, ordered
  comparisons, decimals, numeric/string comparisons, variables, source-dependent
  operands, compound expressions and operator/parenthesis-bearing strings.
  Pin Boolean conversion precedence, symmetry, versions 1/2/3, exclusions,
  work/result limits, cancellation and reuse. Stop after focused tests,
  repository/WASM gates and both full 3,173-case replays. Any shared semantic
  defect triggers review rather than an opportunistic repair.

B10-S2 preimplementation declaration: fresh
S1 replay still refuses `boolean14` (`1 = '001'`) and `boolean81` (`'001' = 1`).
Candidate scope is equality/inequality between one signed-i32 and one plain
string literal, either order, through shared XPath 1.0 numeric conversion.
Exclude arithmetic, decimal numeric operands, source-dependent values, functions,
ordered comparisons and compound expressions. Before admission, pin valid XML
whitespace versus non-XML whitespace, invalid lexical values/NaN, empty strings,
symmetry and Boolean precedence. Stop for a shared correctness defect; otherwise
complete focused/control tests, full selected/ordinary replays and gates/WASM.
No S2 admission is authorized by merely recording this candidate.

B10-S3 preimplementation declaration: fresh S2 full replay and span ranking
retain `Lotus/boolean_boolean49#1`, `<xsl:value-of select="'2'>'1'"/>`.
Admit `<`, `<=`, `>`, `>=` between two plain string literals through existing
XPath 1.0 numeric-conversion ordering. Exclude string/integer ordering, Boolean
ordering, decimal numeric operands, functions, source values, composition,
chaining and operator/parenthesis-bearing string contents. Pin numeric rather
than lexical order, NaN/empty strings, XML versus non-XML whitespace, all four
operators, declared versions, exclusions, controls/cancellation/reuse. Stop at
focused and repository/WASM verification plus both full replays, then B10 review.

## Preserved B09 register


- Batch **B09**, maintainer approved after B08; completed **3/3**. Stopped for
  [completion review](evidence/b09-completion-review-2026-10-23.md).
- Current selected **569/3,173 (+27)**; ordinary **2,504 unchanged**. All gates
  and WASM pass. C01 closed, no provisional blockers. No fourth slice before
  disposition; carry B09 3/3 across commits, resumes and handoffs.
- Start selected **542/3,173**, ordinary **2,504/3,173**; no blockers, no-gain streak 0.
- **Historical stop: B09-C01 (now closed).** S2 admission
  withdrawn; no S3. `'0'='00'` returned true instead of false through shared
  lowering. S2's experimental 564 numerator is not retained progress. S1's
  checkpoint is 560 selected / 2,504 ordinary, confirmed by post-withdrawal
  replays. [Blocker](evidence/b09-c01-string-equality-blocker-2026-10-23.md).
  Maintainer approved bounded C01 repair and continuation. [Repair closed](evidence/b09-c01-repair-2026-10-23.md):
  all gates/WASM and unchanged dual replays pass. Resume original S2; B09 remains
  1/3, R0 unchanged. Original stop retained here as history, not an active blocker.
- Fresh full replay confirms 542; span triage: 482 value-of, 128 for-each.
- B09-S1 preimplementation scope: unchanged boolean06/07/10/11/13/44–48/50–55/
  60/61 expose numeric literal comparisons. Admit one comparison of two signed
  i32 literals using =, !=, <, <=, >, >= through the existing shared value
  compiler/scalar runtime. Exclude decimals, large integers, mixed types,
  arithmetic, sources, variables and composition. Pin all six operators, zero,
  boundaries, malformed refusals, normal/future declarations and controls.
  Stop after focused tests, both full replays and repository/WASM gates.

S1 closed: selected 542 → 560 (+18), ordinary 2,504 unchanged. All gates
(2,340 workspace tests), WASM and both replays pass; no blocker.

B09-S2 preimplementation scope: unchanged boolean66–68 first refuse string
literal inequality. Admit = and != between two complete string literals whose
contents contain no comparison operators or parentheses, through shared scalar
lowering. This preserves the existing parser's bounded lexical capability;
operator-bearing strings and grouping are explicitly excluded, as are mixed
types, ordering, functions, variables and composition. Pin empty strings,
whitespace significance, Unicode, quote styles and controls. Stop after focused
tests, full selected/ordinary replays and all gates, without widening the parser.

S2 resumed and closed after C01: selected 560 → 564 (+4); ordinary 2,504
unchanged. All gates (2,343 workspace tests), WASM and dual replays pass.
Failed pre-repair candidate reports remain separately preserved.

B09-S3 preimplementation scope: fresh S2 replay still refuses boolean29/30 and
63/64/65 at value-of. Admit one =/!= comparison of true()/false() literals,
optionally enclosed in a single not() call. Reuse shared scalar compiler/runtime.
Exclude mixed types, ordering, arbitrary nesting/composition, source values,
variables and other functions. Pin Boolean truth, versions, exclusions,
cancellation/result limits/reuse. Stop after all gates and dual corpus replay,
then return at B09 3/3; C01 repair did not count as a breadth slice.

S3 closed: selected 564 → 569 (+5), ordinary unchanged. All gates (2,344 workspace
tests), 230 policy probes, 24 selected controls and WASM pass. Review due now.

## Preserved B08 register

- Batch **B08**, approved after B07; completed **3/3**, stopped for [review](evidence/b08-review-2026-10-23.md).
- Start selected **527/3,173**, ordinary **2,504/3,173**. No blockers.
- Current selected **542/3,173 (+15)**; ordinary unchanged. All gates/WASM pass.
- No provisional blockers; no-gain/no-risk-closure streak 0. No fourth slice
  before disposition. Carry B08 3/3 across commits, resumes and handoffs.
- Fresh `-TraceFrontier FXAR0031` replay: unique-file/valid-span hints are
  497 value-of, 128 for-each, with Boolean conversion witnesses prominent.

B08-S1 scope before implementation: unchanged `boolean40`/`boolean41` first
refuse `boolean(doc)`/`boolean(foo)`. Admit only boolean() around unprefixed named
relative child paths. Before admission pin shared NodeExists behavior: node-set
truth depends on membership, not text; missing paths are false, not errors.
Pin malformed/extra arguments, qualified names, variable reads and arbitrary
functions as still unsupported in normal/forward declared versions. No generic
catch/defer, no new error timing. Use shared charged selection and Boolean text
result; pin budgets/cancellation/reuse. Stop after both full replays/all gates.

S1 closed: selected 527 → 529; ordinary 2,504 unchanged. Full repository gates
(2,336 tests), WASM and both conserved replays pass. No blocker.
[Evidence](evidence/b08-s1-boolean-child-values-2026-10-23.md).

B08-S2 scope before implementation: unchanged `boolean05`, `boolean31`–`36`
and `boolean90` first refuse literal conversions. Admit only complete unprefixed
`boolean()` / `not()` calls with one string literal or signed i32 literal,
through the existing shared scalar compiler/runtime. First pin that shared
reference's truth and invalid arity; selected unsupported forms remain guarded
under normal/future declarations. Exclude arithmetic, typed constructors,
variables, source conversions, sequences and general function composition.
Stop after focused/control tests, full selected/ordinary replays and gates.

S2 closed: selected 529 → 537; ordinary 2,504 unchanged. All gates (2,338
workspace tests), WASM and both replays pass. No blocker.
[Evidence](evidence/b08-s2-literal-boolean-values-2026-10-23.md).

B08-S3 scope before implementation: recorded `math105` and `string132`–`135`
first refuse standalone numeric literals. Admit only finite XPath 1.0 numeric
lexicals already accepted by the shared XSLT 1.0 numeric-literal formatter;
reuse normal value lowering. Pin binary-double rounding, signed zero and
decimal forms. Exclude exponent/plus lexical extensions, arithmetic, functions,
nonfinite values, variables and other value grammar. Preserve unsupported
fallback for lexicals the shared formatter cannot handle. Stop after focused
controls, both conserved replays and all gates; then return at 3/3 for review.

S3 closed: selected 537 → 542; ordinary 2,504 unchanged. All gates (2,339
workspace tests), 230 policy probes, 24 selected controls, WASM and both replays
pass. [Evidence](evidence/b08-s3-numeric-literal-values-2026-10-23.md).
Batch review is now due; no fourth slice starts automatically.

## Preserved B07 register

- Batch **B07**, approved after B06; completed **3/3**. Stopped for [review](evidence/b07-review-2026-10-23.md).
- Start selected **513/3,173**, ordinary **2,504/3,173**. No blockers.
- Current selected **527/3,173 (+14)**, ordinary unchanged; all gates/WASM pass.
- No provisional blockers; no-gain/no-risk-closure streak 0. Review due now.
  No fourth slice before disposition. Carry B07 3/3 across resumes/handoffs.
  Final [identity](evidence/b07-s3-run-identity-2026-10-23.json).
- Fresh trace: `.workbench/b07-before.log`; unique-basename/span triage places
  value-of (512) ahead of for-each (128) and copy-of (32). Ambiguous paths and
  unusable spans excluded; counts are navigation hints, not gain estimates.

B07-S1 declared scope: `boolean01`, `boolean02`, `boolean04`, `boolean09` first
refuse value-of with true/false constants and Boolean composition. Admit bounded
trees of true()/false(), and/or, not()/boolean() and grouping only, through the
existing selected Boolean parser and shared IR/text result. Exclude source,
variable, comparison, numeric/string truth conversion and arbitrary calls.
Preserve parser bounds, controls and qualification. Stop after focused tests,
both full replays and repository/WASM gates.

B07-S2 scope before implementation: fresh first refusals `node01` (`./text()`)
and `AVTs__77531` (`./title`). Admit explicit `./` before already admitted
unprefixed child-name/text() value paths, selected legacy only. Exclude parent,
root, descendant, attribute, wildcard and predicate expansion. Shared lowering
retains legacy first-node conversion and effective navigation. Pin nested focus,
first-node selection, empty paths, views and controls. Stop after both full
replays and repository/WASM gates.

B07-S3 scope before implementation: fresh `select01` first refusal at 409..448
selects `/doc/a/b/@attr` inside iteration. Admit a final unprefixed named attribute
after nonempty unprefixed named child paths, optionally rooted or explicitly
relative. This is read-only path selection, not attribute construction or a new
owner. Reuse shared first-node string conversion, document order and effective
navigation. Exclude namespaces, wildcards, predicates, descendants and unions.
Pin nested focus/root distinction, first match, missing attributes, namespace
exclusion, escaping and controls. Stop after full replays/all gates, then review.

## Preserved B06 register


- Batch: **B06**, maintainer approved after B05 on 2026-10-23.
- Completed slices: **3/3**. Stopped for [B06 review](evidence/b06-review-2026-10-23.md).
- Starting selected **509/3,173**; ordinary **2,504/3,173**.
- No provisional blockers; no-gain/no-risk-closure streak 0.
- Current selected **513/3,173 (+4)**, ordinary unchanged; all gates/WASM passed.
- Review due now. No fourth slice before maintainer disposition; carry B06 3/3
  across resumes/handoffs. Final [identity](evidence/post-r0-numeric-copy-run-identity-2026-10-23.json).

B06-S3 scope before implementation: recorded unchanged `copy06` at 361..387
copies the numeric constant `32`. Reuse the already admitted selected argument
integer domain (signed i32, ASCII decimal digits, no leading plus) for constant
copying via shared static-atomic text construction. Pin zero/negative-zero,
leading zeroes, signed bounds, declared versions, text ownership and controls.
Exclude out-of-domain integers, decimal/exponent notation, arithmetic, variables
and general numeric functions. Stop after both full replays and all gates;
B06 then requires maintainer review, with no fourth slice.

B06-S2 scope before implementation: unchanged `copy29` has a second direct copy
selector `current()` after its now-admitted `.` selector. Admit only the complete
zero-argument call through shared `CopyOfCurrent`; exclude predicates, composed
paths, arguments and other uses of `current()`. Pin nested iteration entry focus,
root/current contrast, views and control/reuse behavior across declared versions.
Stop after focused tests, full selected/ordinary replays and repository/WASM gates.

B06-S1 scope before implementation: unchanged recorded `Lotus/copy_copy10#1`
refuses `docs//d` at 504..535. Admit exactly one interior `//` between nonempty
unprefixed named child paths, optionally rooted, using shared copy navigation.
Exclude additional descendant separators, wildcards, predicates, functions,
attributes and namespaces. Pin nested overlap/deduplication, document order,
root/relative focus, empty selection, views and controls. Stop after focused
tests, full selected/ordinary replays and repository/WASM verification.

## Preserved B05 register

- Batch: **B05**, approved after B04 on 2026-10-23.
- Completed semantic slices: **3/3**. State: **stopped for [B05 review](evidence/b05-review-2026-10-23.md)**.
- Starting selected **501/3,173**; ordinary **2,504/3,173**.
- Current selected **509/3,173 (+8)**; ordinary unchanged. All gates/WASM passed.
- No provisional blockers; no-gain/no-risk-closure streak 0. Review after three
  slices or an earlier trigger. Review is due now; no fourth slice before
  maintainer disposition. Carry B05 3/3 across resumes and handoffs.
  Final [source identity](evidence/post-r0-child-comment-copy-run-identity-2026-10-23.json).

B05-S1 preimplementation scope: unchanged recorded first refusals
`Lotus/conditional_conditional19#1` at 384..416 (`.//title`) and
`Lotus/position_position37#1` at 410..438 (`.//a`). Admit exactly `.//` followed
by one unprefixed name in selected iteration, through shared selection and body
lowering. Exclude descendant chains, wildcard/predicate forms, sorting and other
axes. Pin context-relative versus root behavior, ancestor exclusion, order,
position/size, empty selection, views and controls. Stop after focused checks,
full selected/ordinary replays and repository/WASM gates.

B05-S2 preimplementation scope: recorded unchanged `copy55` (709..734) and
`copy43` refuse direct `.` and `/` copy selectors. Admit these two complete node
selectors through shared copy instructions, preserving selected legacy recovery.
Exclude `current()`, extended self/parent paths, variables, namespace/attribute
selection and general expressions. Pin current versus root from nested focus,
document child copying, namespaces, whitespace views and control/reuse boundaries.
Stop after focused tests, both conserved replays and repository/WASM gates.

B05-S3 preimplementation scope: recorded `Lotus/copy_copy41#1` refusal at
435..472 selects `doc/comment()`. Admit child `comment()` alone or after named
child steps, optionally rooted, through shared copy location paths. Exclude
descendant comment tests, predicates, PI/text/node tests, mixed unions, variables
and general functions. Pin direct-only comment selection, root/relative focus,
source order, empty paths, strip/preserve views and exact/one-less controls with
cancellation/reuse. Stop after both conserved replays and repository/WASM gates;
B05 then requires review. Do not implement before S2 validation completes.

## Preserved B04 register

- Batch: **B04**, authorized by maintainer approval of B03 on 2026-10-23.
- Completed semantic slices: **3/3**. State: **stopped for [B04 review](evidence/b04-review-2026-10-23.md)**.
- Starting selected: **492/3,173**; current **501/3,173 (+9)**; ordinary: **2,504/3,173 unchanged**.
- [S1 evidence](evidence/b04-s1-final-wildcard-copy-2026-10-23.md) and
  [run identity](evidence/post-r0-final-wildcard-copy-run-identity-2026-10-23.json).
- [B03 review](evidence/b03-review-2026-10-23.md) approved; C01 remains closed.
- No provisional blockers. Consecutive no-gain/no-risk-closure slices: **0**.
- Review due **now**. No fourth slice before maintainer disposition.
- Final [run identity](evidence/post-r0-descendant-copy-run-identity-2026-10-23.json).
  S2 +7 and S3 +1; all gates/WASM passed, no new blockers. Carry B04 3/3 on resume.

B04-S1 scope before implementation: recorded unchanged first refusals
`Lotus/namespace_namespace138#1` (641..670, `doc/*`) and
`Microsoft/Output__84374#1` (164..202, `/xslTutorial/*`). Admit a final child-element
wildcard after one or more unprefixed named child steps, optionally rooted,
using shared copy selection and legacy recovery. Exclude intermediate wildcards,
bare `/*`, descendants, predicates, attributes, namespaces, variables and unions.
Pin focus/root distinction, order, empty selection, namespaces, effective whitespace,
controls and guarded neighbors. Stop after focused tests and conserved full
selected/ordinary replays plus repository/WASM verification.

S1 closed: `namespace138` exact; `Output__84374` executes but has an unusable
archival reference and earns no credit. No regression/blocker. All gates/WASM
passed. On resume carry **B04 1/3**, not a new batch. Reassess the recorded
named-path/final-wildcard iteration frontier (e.g. `Output__84616`) before
declaring S2; this note is not permission to broaden S1 or skip its scope record.

B04-S2 preimplementation scope: recorded `Microsoft/Output__84616#1` refusal
at 232..281, `for-each select="SALAD/SALAD_INGREDIENTS/*"`. Admit a final child
wildcard after named child steps, optionally rooted, through shared iteration.
Exclude intermediate wildcards, bare `/*`, predicates, sorting and other axes.
Pin element-only order, focus position/size/restoration, namespaced children,
effective whitespace, empty paths and controls. Stop after focused checks,
both full conserved replays and repository/WASM gates. Starting selected 493.

B04-S3 preimplementation scope: recorded unchanged `Microsoft/Whitespaces__91453`
through `91456` first refuse `copy-of select="//span"`; their stylesheets also use
`//div/p`. Admit leading `//` plus nonempty unprefixed named child steps through
shared copy location-path compilation. Exclude relative/internal descendant
abbreviations, wildcards, predicates, namespaces, attributes, variables and unions.
Pin rooted selection from nested focus, order/duplicates, empty selection,
namespace exclusion, whitespace views, budgets and cancellation/reuse. Stop after
both conserved replays and repository/WASM verification, then request B04 review.

## Preserved B03 register

- Batch: **B03**, authorized by maintainer approval of B02 on 2026-10-23.
- Completed semantic slices: **3/3**.
- State: **stopped for [B03 review](evidence/b03-review-2026-10-23.md); no fourth slice**.
- [B02 review](evidence/b02-review-2026-10-23.md): approved; continue under the same boundaries.
- [Prior batch review](evidence/b01-review-2026-10-23.md): approved; continue under the same boundaries.
- Current measured selected exact: **492/3,173 (+5)**; ordinary **2,504/3,173 (unchanged)**.
- Starting selected baseline: **487/3,173 exact**, selected legacy / strict,
  [B02 final report](evidence/post-r0-root-iteration-selected-report-2026-10-23.txt).
- Starting ordinary baseline: **2,504/3,173 exact**, declaration-driven / modern,
  [independent report](evidence/post-r0-copy-baseline-report-2026-10-23.txt).
- Source/toolchain identity: [latest run manifest](evidence/post-r0-boolean-copy-run-identity-2026-10-23.json).
- Consecutive completed no-gain/no-risk-closure slices: **0**.
- Provisional candidate blocker: **B03-C01**, UTF-16 result ceiling checked after
  intermediate construction/encoding; [evidence](evidence/b03-utf16-ceiling-blocker-2026-10-23.md).
  Maintainer authorized repair; [closed with unchanged replays](evidence/b03-utf16-ceiling-repair-2026-10-23.md).
  R0's closed denominator is unchanged.
- Review due: **now, three completed semantic slices**.

B03-S3 preimplementation declaration: fresh full frontier replay reproduces
`Lotus/copy_copy12#1` refusing `<xsl:copy-of select="true()"/>` at 373..403.
Admit exact zero-argument `true()` and `false()` calls (outer whitespace allowed)
through the shared static atomic-copy compiler/runtime. Exclude other calls,
argument expressions, numeric copying, variables, dynamic boolean expressions,
new function introspection and any new evaluation path. Pin selected versions
1/2/3, output/control bounds, cancellation/reuse and adjacent refusals. Stop
after focused verification and both conserved replays; then B03 requires review.

B03-S2 preimplementation declaration: `Lotus/output_output80#1`, declaration
span 307..338, refuses exact `UTF-16`. Admit only that case-insensitive encoding
label through existing shared byte output. Exclude aliases, other encodings,
string-returning API changes, output-version/standalone expansion and defaults.
Pin selected versions 1/2/3, shared exact/one-less limits and cancellation/reuse;
replay all 3,173 selected cases and ordinary baseline. Stop at verified label
admission and classify downstream failures without widening scope.

B03-S1 preimplementation declaration: fresh frontier and byte-span mapping show
`Lotus/copy_copy19#1`, `copy22` and `numberformat06` refusing their ISO-8859-1
output declaration. Admit only the case-insensitive exact `ISO-8859-1` label in
selected output validation, retaining shared output compilation and byte
serialization. No other encoding, alias, default or string-return API change.
Pin actual Latin-1 bytes, XML character references, unrepresentable literal/text
failure, versions 1/2/3, unsupported encodings, exact/one-less output ceiling,
cancellation/reuse. Stop after focused tests, full selected/baseline replay and
repository/WASM gates. Start **487 / 2,504**. Subsequently
[closed](evidence/b03-s1-latin1-output-2026-10-23.md): 491 selected (+4),
ordinary unchanged; all gates/WASM pass, no blocker.

## Preserved B02 register

| Slice / state | Named blocker | Preimplementation scope and exclusions | Movement / verification |
| --- | --- | --- | --- |
| B02-S1 — complete | Initial `copy07` attribution corrected: its span is an attribute template. Preimplementation replay actually identifies wildcard iteration in `node07` (604..629) and `Elements__89065` (188..214); [evidence and correction](evidence/b02-s1-wildcard-iteration-2026-10-23.md) | Admit standalone child-element wildcard iteration through shared selection and selected body lowering. Pin order, namespaces, non-element exclusion, focus restoration, empty selection, views and controls. Exclude wildcard path steps, predicates, sorting, attributes/namespace axes and adjacent instructions. Stop after focused tests, full selected/baseline replay and repository/WASM gates. | 482 → 483 (+1); ordinary 2,504 unchanged; gates/WASM pass; no blocker |

### B02-S2 and S3 declarations and closure

B02-S2 closed: [quoted string copying](evidence/b02-s2-string-copy-2026-10-23.md),
483 → 486 exact (+3), ordinary unchanged, all gates/WASM passed, no blocker.

**B02-S3 preimplementation scope:** unchanged `Microsoft/AVTs__77574#1` refuses
`for-each select="/bookstore"` at 197..231 in `XSLT17007.xsl` (direct source check).
Admit one leading slash plus nonempty ASCII named child steps for selected
iteration through shared path selection and selected body lowering. Exclude `/`
alone, wildcard/predicate/qualified steps, mixed descendant paths, sorting,
resource functions and new body expressions. Pin absolute versus relative
selection from non-root focus, order, empty results, focus restoration, views
and controls. Stop after focused tests, full replays, repository/WASM gates;
then B02 review is mandatory. Start **486 / 2,504**. Subsequently
[closed](evidence/b02-s3-rooted-iteration-2026-10-23.md): selected 487 (+1),
ordinary unchanged; all gates/WASM pass; no blocker.

Preserved B02-S2 declaration (recorded before code): unchanged
`Lotus/copy_copy05#1`, `copy-of select="'test'"`. Admit only complete XPath 1.0
quoted string literals (no embedded matching delimiter), using shared static
copy lowering and runtime. Exclude numeric/boolean/arithmetic/variable values,
modern doubled-quote syntax, malformed expressions and other copy selectors.
Pin both quote styles, empty/Unicode/escaped text, declared versions, controls,
provenance and excluded syntax. Stop after full selected/baseline replay and
repository/WASM gates. Start **483 / 2,504**; subsequently closed as linked above.

## Preserved B01 register

The comment (+35) and named copy-path (+56) slices were completed before this
workflow direction and had individual maintainer approvals. They remain in
their original evidence records; they are not retroactively charged to B01.
This explicit initial transition is not permission to reset later batches.

Before coding, add a row with ID `B01-S1` (then S2/S3 as work proceeds):

| Slice / state | Named case or blocker and evidence | Admitted scope / exclusions / stop criterion | Selected delta / ordinary delta | Dispositions, regressions, controls and gates |
| --- | --- | --- | --- | --- |
| B01-S1 — complete | Unchanged `Lotus/message_message12#1`, selected `FXAR0031` at PI constructor; [closure evidence](evidence/b01-s1-selected-processing-instructions-2026-10-23.md) | Admit `xsl:processing-instruction` with a static ASCII NCName target other than case-insensitive `xml`, `name` attribute only, selected-policy body and shared legacy runtime (ADR-0025/0023). Exclude dynamic/invalid/qualified targets, new expression grammar, extra attributes and adjacent constructors. Stop after focused controls, full selected/baseline replay and repository/WASM gates. | 449 → 466 (+17) / 2,504 unchanged | +18 successful executions, +1 layout exclusion, +2 separate expected-error credits; no new mismatch/execution failure; focused, repository, policy/replay and WASM gates pass; no blocker |

| B01-S2 — complete | Unchanged `Lotus/copy_copy04#1`, unsupported `FXAR0031` at `copy-of select="*"`; [closure](evidence/b01-s2-selected-wildcard-copy-2026-10-23.md) | Admit only the standalone child-element wildcard for selected `xsl:copy-of`, including surrounding whitespace, through shared `CopyOfChildElements`. Exclude wildcard path steps, attributes, namespace nodes, predicates, descendant/context/parent selectors and other instructions. Stop after focus/order/subtree/view/control tests, full selected/baseline replay and repository/WASM gates. | 466 → 469 (+3) / 2,504 unchanged | +3 successes; other disposition counts unchanged; all gates/WASM pass; no blocker |

| B01-S3 — complete | Unchanged `Lotus/dflt_dflt04#1`, `FXAR0031` at `for-each select="//center"` (425..457); [closure](evidence/b01-s3-selected-descendant-iteration-2026-10-23.md) | Admit exactly `//` followed by one ASCII NCName for selected `for-each`, through shared selection parsing/evaluation and selected body lowering. Pin document-root selection from non-root focus, order, position/size restoration, whitespace views, controls and reuse. Exclude relative descendants, extra path steps, wildcard/qualified names, predicates, sorting, variables, resource access and broader expressions. Stop after full selected/baseline replay and repository/WASM gates, then request B01 review. | 469 → 482 (+13) / 2,504 unchanged | +13 successes, +1 explained expected runtime error; mismatch/exclusion counts unchanged; all gates/WASM pass; witness reaches separate expression guard; no blocker |

Keep declarations and completed results in the same row or linked evidence;
do not erase the preimplementation scope. Detailed experiments belong in
`evidence/`, not an expanding second promotion ledger. Archive completed batch
rows here or in a linked record when a reviewed next batch is opened.

## Workflow history

- 2026-10-23 — Maintainer approved B01 review and continuation. B01 remains
  3/3 complete (+33 exact); B02 starts at 0/3, selected 482 / ordinary 2,504.

- 2026-10-23 — Maintainer authorized autonomous ordinary breadth within accepted
  ownership, bounded predeclared slices, full selected replay and at most three
  semantic slices per review. B01 starts at 0/3 from 449 selected / 2,504 ordinary.
  R0 and prior slice evidence preserved; ADR-0026 unchanged.
