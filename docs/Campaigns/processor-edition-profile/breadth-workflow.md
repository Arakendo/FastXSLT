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

On 2026-11-04 the maintainer accepted B23 and authorized **thirty semantic
slices per batch**, starting with B24, to allow longer autonomous ordinary
breadth work. ADR-0026 section6 permits this explicit finite interval; no ADR
change is needed. All per-slice gates and earlier review triggers remain.
Historical ten-slice batches retain their original denominators.

Effective during B33 on 2026-12-05, the maintainer grants standing authority to
continue ordinary breadth across clean thirty-slice reviews. The agent records
the evidence and disposition at each boundary. This removes the routine approval
pause while preserving a finite review interval and exception reporting.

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
   baseline after each slice as well. Retain both full report identities.
7. Close the slice when its objective, verification and replay are complete.
   Increment the completed semantic-slice count once. Reassess the next failure
   within the same batch, unless a review trigger applies.

Do not weaken diagnostics, budgets, cancellation, authority, accounting,
artifact qualification, processor/preprocessing semantics, comparison rules or
corpus conservation. Never relabel wrong supported behavior as unsupported to
avoid a blocker. An exclusion or unknown result earns no exact-output credit.

## Batch persistence and early stops

Work in batches of **at most thirty completed semantic breadth slices**. A slice
is one semantic objective with its verification and replay—not a chat turn,
commit, test, process invocation or agent session. The register below is the
single authoritative post-promotion counter. Read it on resume; update it before
handoff or stopping. Context compaction, commits and resumed sessions never reset
it. Handoffs must link this file and carry the batch ID, completed count, active
slice and stop state. Do not relabel an unfinished objective to evade review.

**Standing repair authority, effective B33 (2026-12-05).** Pause dependent breadth, record the witness and scope, then automatically repair and continue for:

- Violations of an existing resource-control contract.
- Incorrect shared-engine behavior whose semantics are established.
- Unnecessary allocations removable within the existing architecture.
- Regressions with independently verified expectations.

Verify the focused failure, both full profiles, repository gates and WASM before resuming breadth. Count repairs separately from semantic slices. Carry open findings across handoffs. C03 is the first repair covered by this direction.

Interrupt the maintainer for a repair decision only when:

- An accepted architectural decision needs revision.
- The resource-accounting contract itself needs to change.
- Multiple materially different semantic or implementation choices exist.
- A regression or verification failure cannot be resolved within the approved scope.

Keep the existing campaign boundary. Public APIs, changes of authority, defaults and promotion require their own decision. Re-rank at the declared stopping point rather than widening a slice into adjacent work. Review after two consecutive slices with neither a case gain nor a named risk or blocker closed; carry that streak across batches and handoffs. Use the four triggers above to decide whether a repair needs maintainer input.

An interrupted or blocked slice remains visible and does not count as completed.
Record provisional blockers with witnesses, affected owner and why work must
stop; do not silently change R0's obligation denominator. If evidence invalidates
an existing closure, follow ADR-0026's reopening rule. A known defect cannot be
worked around by quietly choosing a new case.

## Review report

At 30/30, complete the batch review before opening the next register. Escalate an earlier
exception when it needs a maintainer decision under the rules above. Include the following in either report:

- selected-profile exact movement from batch start to end, per-slice and net;
- ordinary production-baseline movement separately, with replay identities;
- cases and semantic families changed in each slice;
- regressions and disposition changes, including exclusions and unsupported cases;
- provisional architectural/correctness blockers, or explicitly none;
- focused/repository verification and WASM status, including failed or unrun gates;
- recommended next action and its scope/rationale.

**Clean review.** Record **Continue under standing maintainer authorization**
when every slice has its required verification and both conserved replays, all
gates pass, disposition changes are explained, and every earlier exception has
a recorded resolution. Re-rank the current failures and name the next bounded
objective. Open the next batch at 0/30 with links to the review and closing
replays. Carry forward the zero-gain streak and set the next review at 30/30 or
the first earlier trigger. Proceed without waiting for a reply.

**Exception review.** Record the witness and remaining uncertainty. Correct and reverify routine implementation failures and bounded defects under standing authority. When one of the four escalation triggers applies, pause and state the specific decision or unresolved failure. Changes to campaign scope, ledger obligations, promotion or release remain maintainer decisions.

## Live B24 register

Maintainer approved B23 and the30-slice interval on2026-11-04. B23 remains
uncommitted; last commit5b73d4a1. Completed **30/30**; C01/C02/C03 closed; awaiting batch review.
Start selected **953/3173**; current **986/3173**, ordinary **2504/3173**. C01/C02/C03 closed; no open blocker.
B23's final no-gain slice closed a named blocker; no unproductive-slice streak.
[Progress](evidence/b24-progress-2026-11-04.md).

B24-S1 scope before implementation: latest full replay refuses axes15 at
for-each descendant-or-self::*, position73 at ancestor-or-self::* and position74
at following::*. Admit exactly these three element-wildcard axis selectors for
iteration through shared selection/body execution. Pin document order versus
axis proximity, self/descendant/ancestor exclusions, namespaced elements, focus
restoration, whitespace views, limits/cancellation/reuse and declared versions.
Exclude predicates, named tests, compound paths, attributes/namespaces, sorting
and other instructions. Stop after focused and repository/WASM gates and both
conserved3173 replays; reassess the next unchanged frontier.

B24-S1 complete: no exact/counter movement; axes15 advances to variable ename,
position73/74 to count(./*)=0 condition. Named axis blockers closed; no new
refusal identities. Ordinary byte-identical. Focused205, full gates/WASM pass.

B24-S2 preimplementation scope: latest namespace29 refuses namespace-uri(),
and its unchanged body also needs local-name(). Admit exactly those zero-argument
context functions through shared value semantics. Pin document/element/text/
comment/PI/attribute results, namespace versus local name, declared versions,
focus restoration, budgets/cancellation/reuse. Exclude new path arguments,
namespace-node selectors, context ownership changes and other value grammar.
Stop after focused, repository/WASM and both3173 replays. Start953/2504.

B24-S2 complete: namespace29 exact (+1); selected954, ordinary2504 byte-identical.
Focused206, full gates/WASM pass. No new/changed remaining refusal witnesses.

Preimplementation capability check: S2 replay retains four direct modulo
refusals math79-82. Before any admission, probe ordinary legacy source modulo
with integral signs/first-node controls, fractional operands, zero divisor and
binary64 rounding at2^53. Compare dynamic source behavior with the already
supported constant remainder reference. This is diagnosis only: no admission,
runtime change, artifact policy change or grammar expansion. Preserve a red
manual probe if the reference fails; return for maintainer review on a shared
correctness/capability boundary. It does not count as a completed breadth slice.

B24-C01 confirmed: ordinary legacy source modulo returns1 instead of0 for
9007199254740993 modulo2; the constant lane returns0. Fractional/zero-divisor
modulo remains Unsupported. No admission/runtime change. Manual red oracle
preserved. [Review](evidence/b24-c01-modulo-review-2026-11-04.md).
Stop at2/30 under correctness trigger;30-slice interval and R0 remain unchanged.
Final checkpoint: normal2525 tests/106ignored and gates/WASM pass; both reports
unchanged from S2. Manual oracle remains deliberately red; see linked review.

Maintainer approved the bounded B24-C01 repair on2026-11-04. Repair scope:
select the existing private binary64 payload for legacy expressions containing
division or modulo, preserving one charged traversal and whole-expression mode.
Retain modern exact behavior, variable admission, existing ownership and all
controls. Convert the red oracle to a passing regression; add attribute,
extreme-value, composition and modern tests. No selected modulo admission in
this repair. Close only after all gates/WASM and both full conserved replays.
Counter remains2/30; ordinary breadth resumes after verified closure.

B24-C01 repair closed:2528 tests/105ignored, all gates/WASM, both reports
byte-identical954/2504. [Closure](evidence/b24-c01-repair-2026-11-04.md).
No slice count reset; ordinary breadth resumes.

B24-S3 preimplementation scope: unchanged math79/80 refuse n1 mod n2 / div mod
mod. Admit exactly two ASCII named-child operands with mod through repaired
shared arithmetic. Pin first-node numeric conversion, signs, fractional/zero/
NaN and large rounding, versions1/2/3, limits/cancel/reuse. Exclude attribute,
mixed, literal, variable, qualified operands, parentheses, unary and chained
arithmetic. Stop after focused/full gates/WASM and both3173 replays. Start954/2504.

B24-S3 complete: math79/80 exact (+2), selected956; ordinary2504 byte-identical.
Focused209, all gates/WASM pass; no new/changed remaining refusal witnesses.

B24-S4 preimplementation scope: S3 retains math81/82 at child/@attribute mod
child/@attribute. Admit exactly those two unqualified ASCII child/attribute
operands using shared selection and repaired arithmetic. Pin first existing
attribute, qualified-name isolation, signs, decimals, zero/NaN, large rounding,
versions1/2/3, budget/cancel/reuse. Exclude mixed operands, wildcards, qualified
names, variables, literals, parentheses and chained operators. Stop after full
focused/repository/WASM and both3173 replays. Start956/2504.

B24-S4 complete: math81/82 exact (+2), selected958; ordinary2504 byte-identical.
Focused210, all gates/WASM pass; no new/changed remaining refusal witnesses.

Preimplementation preservation audit: C01 deliberately retained exact arithmetic
for legacy expressions without division/modulo. Inspect already-admitted child
addition/subtraction/multiplication at2^53 and decimal rounding against the
existing constant lane, through ordinary and selected entries. This tests a
concrete numerical-domain risk, not new grammar or a new breadth slice. Keep
all admission/runtime code unchanged; preserve a manual red oracle and stop
if successful wrong results occur. Counter remains4/30, no S5 implementation.

B24-C02 confirmed: four precision witnesses fail through ordinary and selected
entries (eight wrong successful results). Existing legacy constant controls pass.
No +,-,* admission or runtime changes made; source exact branch retained by C01
needs one coherent legacy numeric-domain repair. [Review](evidence/b24-c02-legacy-arithmetic-review-2026-11-04.md).
Stop at4/30; no S5, no counter reset, no new AR/ADR or promotion.
Final normal2530 tests/106ignored, full gates/WASM and both conserved reports
pass unchanged958/2504. Explicit C02 oracle remains red; normal gates do not
resolve it. No active verification; maintainer disposition required.

Maintainer approved C02 on2026-11-04. Before implementation: use one legacy
binary64 mode throughout the already-admitted shared numeric AST; modern exact
mode remains. Remove the now-unnecessary operator-presence scan, preserving
charges for actual traversal/operand/operation work. Keep variable lexical
bounds, grammar, admission, authority and ownership unchanged. Turn the red
precision oracle into normal regressions, add attribute/extreme/composition/
modern/control coverage; run all gates/WASM and both full replays. Counter4/30;
no ordinary breadth until verified closure, no separate repair-slice credit.

C02 repair closed:2534 tests/105ignored, full gates/WASM and both reports
byte-identical958/2504. [Closure](evidence/b24-c02-repair-2026-11-04.md).

B24-S5 preimplementation scope: fresh repair replay retains position73/74 at
when test=count(./*)=0. Admit an equality leaf count(./*)=unsigned u32 through
existing conditional Boolean compilation, with existing combinators unchanged.
Pin zero/nonzero child-element counts, non-element exclusion, namespaces,
if/choose, short-circuit/untaken branches, declared versions, controls/reuse.
Exclude other count paths, reversed/relational/negative/fractional comparisons,
variables, new combinators or body grammar. Stop after focused, repository/WASM
and both3173 replays. Start958/2504; no new arithmetic scope.

B24-S5 complete:958->961 (+3), position37/73/74 exact. No other counter
movement beyond +3 initialization/success and -3 initialization failures.
Ordinary byte-identical; no new/changed remaining refusal. All gates/WASM pass.

B24-S6 preimplementation scope: unchanged position80 and position83#1/#2
refuse //section/title. Admit exactly root-descendant ASCII named element
followed by one named child for for-each, using shared selector execution.
Pin root-relative behavior from nested focus, direct children versus deeper
nodes, namespaces, document order, focus size/restoration, empty selection,
whitespace views, versions and controls/reuse. Exclude extra steps, predicates,
qualified names, wildcard composition, other axes and body widening. Stop at
focused/full gates/WASM and both3173 replays. Later fixture union/ancestor
expressions stay guarded; no exact gain presumed. Start961/2504.

S6 complete:961->962 (+1), Microsoft ConflictResolution77784 exact.
Four newly initialized/executed cases: one exact, Import84615 existing baseline
whitespace mismatch, ConflictResolution77782/77783 existing host-parser-policy
exclusions. Include77513 advances to semantic invalid unknown instruction and
adds one expected-error credit, separately from exact. position80/83 and
Import84614 advance to later guarded bodies. No lost exact cases/new refusal
identities. Import84615 comparison trace is identical to ordinary, not a path
regression; original expectations unchanged. All gates/WASM pass; ordinary
report byte-identical2504. Focused214, one manual probe ignored.

B24-S7 preimplementation scope: unchanged position75 refuses a/*[last()].
Its six value selectors form one terminal-last family: ASCII named child plus
*, child::*, descendant::*, child::node(), child::text(), or child::comment(),
with exactly [last()]. Admit only these forms through shared XPath. Pin per-parent
predicate context versus whole sequence, first-node conversion, descendant versus
child, mixed nodes, namespace isolation, whitespace visibility, empty selection,
versions, focus restoration and controls/reuse. Exclude named terminal tests,
PI/attribute/namespace axes, other predicates, extra steps and instruction
admissions. Stop after focused/full gates/WASM and both3173 replays. Start962/2504.

B24-S7 complete:962->963 (+1), position75 exact; initialized/success +1,
initialization failure -1, all other counters unchanged. No new/changed remaining
refusals; ordinary byte-identical. Focused215, full gates/WASM pass.

B24-S8 preimplementation scope: S7 still refuses position81 at
count(/doc/alpha[last()]/h). Admit count over exactly three absolute ASCII named
child steps with [last()] on the middle step. Shared path/count owns evaluation.
Pin filtered last among namespaced siblings, root-relative nested focus, direct
final children, empty paths, whitespace views, versions, limits/cancel/reuse.
Exclude other step counts, relative paths, other predicates, qualified/wildcard
names and variable/other expression admission. Stop after focused/full gates,
WASM and both3173 replays. Start963/2504.

B24-S8 complete:963->964 (+1), position81 exact. Initialized/success +1,
initialization failure -1, no other counter/refusal changes. Ordinary byte-identical.
Focused216, all gates/WASM pass.

B24-S9 preimplementation scope: S8 retains axes125/126/128 at
//inner/preceding::node() and axes127 at //inner/following::node(). Admit only
root-descendant ASCII named element followed by either mixed-node axis for
for-each. Shared selector retains ordering/dedup and effective relationships.
Pin overlapping selections, document order/context size, ancestor/descendant
exclusions, attribute/namespace exclusion, text/comment/PI/element values,
root-relative nested focus, empty selection, whitespace views, versions and
controls/reuse. Exclude predicates, named/wildcard final tests, other axes,
qualified initial names, extra steps and body expansion. Stop after focused/
repository/WASM gates and both3173 replays. Start964/2504.

B24-S9 complete:964->968 (+4), axes125/126/127/128 exact. Initialized/
success +4, initialization failure -4, all other counters unchanged. No new or
changed remaining refusals. Ordinary byte-identical2504. Focused217/1ignored,
workspace2539/105ignored, all repository/WASM gates pass. C01/C02 closed.

Checkpoint at9/30, not a maintainer review boundary. No active slice or process;
continuation remains authorized to30/30 or an earlier trigger. Fresh frontier
includes copy52 //processing-instruction('b-pi') and expression06
//para[lang('en')]; rank and declare the next narrow scope before editing.
Do not extend construction, namespace ownership, keys or variables merely
because other axis cases now expose them. No new architecture/default/public
behavior or profile claim. B23/B24 remain uncommitted.

B24-S10 preimplementation scope: unchanged copy52 refuses iteration over
//processing-instruction('b-pi'). Admit exactly root-descendant PI tests with
one quoted ASCII NCName target (either quote style) for for-each. Shared XPath
owns selection. Pin document-level/nested PIs, case sensitivity, order/focus size,
root-relative nested focus, empty result, views, versions and controls/reuse.
Exclude other instructions, composed paths, predicates, variables and expanded
name grammar. Stop after focused/full gates/WASM and both3173 replays. Start968/2504.

B24-S10 complete: no counter movement; copy52 advances past named PI
iteration to guarded copy. No new refusal identities; ordinary byte-identical.
Focused218 and repository/WASM pass. Named blocker closed, no unproductive streak.

B24-S11 preimplementation scope: S10 retains copy24 and copy53 at
./processing-instruction('a-pi') and //processing-instruction('b-pi') copy-of.
Admit exactly named PI copy for these relative-child/root-descendant origins,
with quoted ASCII NCName target. Reuse shared copying/result ownership and
selected legacy recovery. Pin origin/order, target case, nested PIs, empty
selection, quote styles, views, versions, node/text budgets, cancellation/reuse.
Exclude untargeted PI, composed paths, predicates, other node kinds and any
ownership/construction changes. Stop after full gates/WASM and both3173 replays.
Start968/2504; copy24's later untargeted PI stays guarded.

B24-S11 complete:968->969 (+1), copy53 exact; copy24 advances to untargeted
child PI copy. Initialized/success +1, initialization failures -1; no other
counter changes/new refusals. Ordinary byte-identical. Focused219, all gates/WASM pass.

B24-S12 preimplementation scope: S11 advances unchanged copy24 to
./processing-instruction() copy-of. Admit exactly this direct-child all-target
PI selector via shared copy semantics. Extend the existing controlled PI-copy
matrix with differently cased targets, no nested/document-level leakage, views,
versions and exact/one-less traversal/result-node/copied-byte budgets and reuse.
Exclude root-descendant untargeted PI, predicates, composed paths, bare syntax,
other node kinds and ownership changes. Stop after full gates/WASM and both
3173 replays. Start969/2504.

B24-S12 complete:969->970 (+1), copy24 exact. Initialized/success +1,
initialization failure -1; no other counter/refusal changes. Ordinary byte-identical.
Focused219, all gates/WASM pass.

B24-S13 preimplementation scope: latest expression06 refuses for-each
//para[lang('en')]. Admit root-descendant ASCII named element with exactly one
existing literal lang() predicate via shared selection. Pin inherited language,
case/subtag matching, overrides/empty reset, namespaced element exclusion,
root-relative nested focus, selected positions/size, empty results, views,
versions and controls/reuse. Exclude variable/dynamic lang arguments, combined
predicates, qualified/wildcard names, extra steps and body/value expansion.
Stop after full gates/WASM and both3173 replays. Start970/2504; later fixture
ancestor-language value and comparison remain independently guarded.

B24-S13 complete: no counter movement; expression06 advances from language
iteration to ancestor-language value. No new refusal identities; ordinary
byte-identical. Focused220, all gates/WASM pass. Named blocker closed.

B24-S14 preimplementation scope: S13 advances expression06 to
ancestor-or-self::*[@xml:lang]/@xml:lang value-of. Admit this canonical XML
language-metadata path through shared XPath/legacy first-node conversion.
Pin document-order first ancestor versus nearest/self, empty declaration versus
absence, namespace identity, focus restoration, views, versions and traversal/
string-value budgets, cancellation/reuse. Exclude general attribute predicates,
other names/axes, nearest-node predicates, construction and owner changes.
Stop after full gates/WASM and both3173 replays. Start970/2504; later conditional
remains guarded. Existing shared XPath test pins both ancestor attribute nodes.


S14 inspection correction: the fixture's position()!=last() condition is already
admitted by focus_equality. Earlier scope notes overstated its guarded status;
no conditional change is needed or authorized in S14. This does not widen S14.

B24-S14 complete:970->971 (+1), expression06 exact. Initialized/success +1,
initialization failure -1; no other counter changes or new/changed remaining
refusals. Ordinary byte-identical2504. Focused221/1ignored, workspace2543/
105ignored; all repository/WASM gates pass.

Checkpoint14/30, no active slice/process or open blocker. This is not a review
boundary: continuation remains authorized to30/30 or an earlier trigger.
S10-S14 moved selected968->971 (+3), closing named PI iteration/copy and
language-filter integration blockers. Current fresh frontier includes copy52
at shallow copy and copy54 at composed PI iteration. Re-rank before S15; do not
infer permission for construction/ownership changes from the copying family.
Matched integration1959 lines warrants decomposition review before substantial
further growth under ADR-0004; no runtime ownership moved in these slices.
R0/default/public behavior unchanged. B23/B24 remain uncommitted.

B24-S15 preimplementation scope: fresh S14 ranking retains math87 at
n0 div n1 div n2 div n3, with unchanged later chains of five/six operands.
Admit 3-16 ASCII named-child operands joined only by div under shared legacy
binary64 arithmetic. Pin left associativity, first-node conversion, operator-like
names, rounding, zero/sign/NaN, versions and exact/one-less controls/reuse.
Exclude literals, attributes, unary/parentheses, mixed operators and >16 operands.
No runtime/domain change. Stop after focused/full gates/WASM and both3173
replays. Start971/2504. C01/C02 repairs remain closed.

B24-S15 complete:971->973 (+2), math87 and Microsoft RepeatedUseOfDivOperator
exact. Initialized/success +2, initialization failure -2; no other counters or
remaining refusals changed. Ordinary byte-identical. Focused222, all gates/WASM pass.

B24-S16 preimplementation scope: S15 retains math88 at a parenthesized
six-child product followed by four child divisions. Admit one parenthesized
product of >=3 ASCII child names followed by >=1 div child, <=16 total operands
and4096 expression bytes. Shared parser/evaluator preserves grouping, associativity,
binary64 conversion and controls. Pin signs/zero/NaN/rounding, operator-like
names, maximal count, versions and budgets/cancel/reuse. Exclude other nesting,
operators, unary, literals, attributes and variable operands. No evaluator/domain
change. Stop after focused/full gates/WASM and both3173 replays. Start973/2504.

B24-S16 complete:973->974 (+1), math88 exact. Initialized/success +1,
initialization failure -1; no other counter/refusal changes. Ordinary byte-identical.
Focused223, all gates/WASM pass.

B24-S17 preimplementation scope: S16 retains both axes116 records at
name(/descendant-or-self::north). The unchanged body covers the same bounded
family: name() over1-3 explicit forward steps (self, child, descendant,
descendant-or-self), ASCII NCName or node() tests, relative or single-rooted.
Admit only that family using shared path/name semantics. Pin root/context origins,
self inclusion, composed/convergent paths, mixed-node first result in document
order, effective whitespace, empty/name-namespace exclusion, versions and
controls/reuse. Exclude // abbreviation, predicates, reverse axes, attributes,
namespace nodes, wildcards/qualified names, >3 steps and other name functions.
Stop after full gates/WASM and both3173 replays. Start974/2504.

B24-S17 complete: both axes116 records now execute, with zero exact gain.
Selected974/3173; initialized/success +2, initialization failure -2, mismatches
3->5. Both traces prove all46 selector rows agree; the only element-content
difference is the initial comment-separated whitespace removed by strict-1.0
preprocessing (ADR-0023). Ordinary element content matches the archive and the
full ordinary report remains byte-identical2504. No comparator/expectation change
or credit for diagnostic normalization. Named admission blocker closed, no new
unexplained regression or provisional blocker. Focused225/1ignored, workspace
2547/105ignored, all repository/WASM gates pass.

Checkpoint17/30, no active slice/process. Continuation remains authorized to30/30
or an earlier trigger; this is not a maintainer review boundary. S15-S17 moved
selected971->974 (+3), ordinary2504 unchanged. Re-rank before S18; axes122's
axis/attribute count is a possible bounded read-only candidate, not declared
scope. Do not open its neighboring predicate/union grammar by implication.
R0/default/public behavior unchanged. B23/B24 remain uncommitted.

B24-S18 preimplementation scope: fresh S17 ranking retains axes14 at
ancestor-or-self::*[@att1][1]/@att1; the unchanged second value groups the axis
before the same predicates. Admit exactly these two forms with matching ASCII
NCName attribute filter/result: ancestor-or-self::*[@name][1]/@name and
(ancestor-or-self::*)[@name][1]/@name. Shared XPath owns proximity versus
document-order filtering. Pin self/nearest/outermost, absent/empty attributes,
namespace exclusion, focus preservation, whitespace views, versions and controls.
Exclude other axes, indices, attribute names differing between filter/result,
qualified names, unions, extra steps and ownership/construction changes.
Stop after focused/full gates/WASM and both3173 replays. Start974/2504.

B24-S18 complete:974->975 (+1), axes14 exact. Initialized/success +1,
initialization failure -1; other counters/refusals unchanged. Ordinary byte-identical.
Focused226 and all gates/WASM pass.

B24-S19 preimplementation scope: S18 still refuses axes122 at
count(descendant-or-self::*/@att1); its unchanged body also uses ancestor-or-self.
Admit count over exactly either wildcard element axis then one unqualified ASCII
named attribute. Shared count/path execution owns cardinality and navigation.
Pin document/element contexts, self inclusion, ancestors versus descendants,
missing attributes, qualified-attribute exclusion, views, versions and controls.
Exclude predicates, grouping/unions, other axes, qualified/wildcard attributes,
additional steps and other value expressions. Stop after full gates/WASM and
both3173 replays. Start975/2504; later positional paths remain guarded.

B24-S19 complete: no counter movement; axes122 advances from axis count
to attribute-step last predicate. No new refusals; ordinary byte-identical.
Focused227, all gates/WASM pass. Named count blocker closed.

B24-S20 preimplementation scope: S19 advances axes122 to
descendant-or-self::*/@att1[last()]. Admit named ASCII attribute values with
[last()] on the attribute step, the element axis, or the whole grouped path;
also permit grouping just the axis before the attribute-step predicate. Axes
are only descendant-or-self::* and ancestor-or-self::*. Shared path semantics
retain reverse proximity and document-order first-node conversion. Pin missing
attribute on last element versus last existing attribute, ancestor direction,
self, namespace isolation, views, versions and controls/reuse. Exclude unions,
other indices/axes, qualified/wildcard attributes and extra steps. Stop after
full gates/WASM and both3173 replays. Start975/2504; union forms stay guarded.

B24-S20 complete: no counters change; axes122 advances to two-branch union.
No new refusals; ordinary byte-identical. Focused228, all gates/WASM pass.
Named positional blocker closed; no unproductive-slice streak.

B24-S21 preimplementation scope: S20 advances axes122 to
(ancestor::*|self::*)/@att1[last()], followed by the whole-path grouped form.
Admit exactly that two-branch element union with ASCII named attribute and
[last()] either on the attribute step or the whole grouped sequence. Shared
union/path/value execution retains identity/order, charging and ownership.
Pin ancestor/self union, first versus last existing attribute, absent/self-missing
attributes, namespace exclusion, views, versions and controls/reuse. Exclude
arbitrary/reordered/extra branches, other axes/tests, indices, qualified names,
extra steps and ownership changes. Ordinary axes122 trace executes these forms;
its archived whitespace discrepancy is not permission to change expectations.
Stop after full gates/WASM and both3173 replays. Start975/2504.

<a id="live-b23-register"></a>

## Preserved B23 register

Accepted for continuation2026-11-04; original10/10 review follows.


Maintainer authorized B23 on 2026-11-03 after B22 review and requested commit.
B22 is committed as `5b73d4a1`; its 10/10 history remains below.
Completed: **10/10**. Active: **none; stopped for maintainer review**. Current selected **953/3,173 (+18)**;
starting selected **935/3,173**;
ordinary **2,504/3,173**. No-gain streak 0; C01/C02/C03 closed; no open blocker.

B23-S1 preimplementation scope: unchanged `Lotus/node_node02#1`, `node09`,
`node10` and `namespace29` refuse `./comment()` or
`./processing-instruction()` in apply-templates. Admit precisely those two
relative child selectors using shared XPath/dispatch. Exclude predicates,
targeted PI tests, descendant paths, other composed selectors and new matching
semantics. Pin child-only scope, order, mode/focus restoration, empty root and
attribute contexts, versions 1/2/3, cancellation, exact/one-less node budget,
reuse and adjacent refusals. Stop after focused tests, repository/WASM gates,
and both conserved replays. Fresh ranking: template217, value-of199,
variable168, apply-templates148, output118, for-each113.

B23-S1 complete: +2 exact (node09/node10); node02/namespace29 advance to
later guards. Both full replays and all repository/WASM gates pass; baseline
byte-identical. No unexplained regression. [Progress](evidence/b23-progress-2026-11-03.md).

B23-S2 preimplementation scope: current axes108/110/112 refuse
`@*/following::comment()`, `@*/following::processing-instruction()` and
`@*/following::text()`. Admit exactly those selectors through shared XPath and
dispatch. Pin owner children included for attribute-origin following, ordering,
dedup across multiple attributes, namespace declarations not attributes,
empty/root/attribute focus, versions 1/2/3, exact/one-less visits, cancellation
and reuse. Exclude preceding node kinds, targeted PI tests, predicates, node()
and further path steps. Stop after all gates/WASM and both conserved replays.

B23-S2 complete: axes108/110/112 exact, +3; selected940, ordinary2504
byte-identical. No new/changed refusal witnesses; all gates/WASM pass.

B23-S3 preimplementation scope: fresh replay retains position72/73/74/78/79
and Microsoft Miscellaneous_TestOfPrecedingAxis at `.//f` / `.//center`.
Admit `.//` followed by one ASCII NCName in apply-templates. Shared XPath owns
relative descendant selection. Pin exclusion of the context element, locality
versus rooted selection, namespaces, order/position/size, modes, empty attribute
focus, controls/reuse and versions1/2/3. Exclude wildcards, qualified tests,
predicates, additional steps and other instruction guards. Stop after full
verification/WASM and both conserved replays; classify later guards separately.

B23-S3 complete: zero exact movement; six named cases advance to independent
value/variable/iteration guards. Counters unchanged at940 selected/2504 ordinary.
Shared selector blocker closed, all gates/WASM pass. No adjacent widening.

B23-S4 preimplementation scope: unchanged position60-64 refuse named child
iteration with a single position() comparison against an unsigned u32 literal.
Admit ASCII-child[position() OP unsigned-u32], OP =, !=, <, <=, >, >=, with
predicate whitespace, through shared parse/evaluation. Exclude reversed operands,
last(), arithmetic, negative/fractional/overflow constants, wildcard/qualified
names, multiple predicates and other instructions. Pin filtered focus size/order,
outer-focus restoration, namespace exclusion, empty results, versions1/2/3,
visit limits, cancellation/reuse. Stop after gates/WASM and both full replays.

B23-S4 complete: position60-64 exact, +5; selected945, ordinary2504
byte-identical. All gates/WASM pass, no new/changed remaining refusal witnesses.

B23-S5 preimplementation scope: fresh replay retains position66 at `a[0]`.
Admit ASCII named-child iteration with one unsigned u32 numeric predicate using
existing child_position eligibility and shared XPath. Keep existing position()
equality admission; exclude wildcard/text/qualified names, arithmetic,
negative/fractional/overflow values, last(), second predicates and path tails.
Pin 0/first/middle/last/out-of-range positions, namespace filtering, filtered
position/size, outer focus, control budgets, cancellation/reuse, versions1/2/3.
Stop after all gates/WASM and both full replays.

B23-S5 complete: position66 exact, +1; selected946, ordinary2504
byte-identical. All gates/WASM pass; no new/changed remaining refusal witnesses.
Checkpoint at5/10, not a maintainer-review boundary. No open blocker, no-gain
streak0, no unfinished slice. Existing authorization permits S6-S10 after fresh
scope declarations; no approval request is needed. Latest frontier counts:
template217, value-of201, variable171, apply-templates135, output118,
for-each109. Re-rank concrete reusable guards; do not infer capability from counts.

B23-S6 preimplementation scope: latest unchanged position68/69 iteration and
position77 dispatch refuse `keyword[@tag='ticker']`. Admit one ASCII named
child filtered by equality of one ASCII unqualified attribute and one complete
XPath1 quoted literal in for-each/apply-templates. Reuse shared XPath and body
lowering. Exclude inequality, qualified/wildcard tests, compound predicates,
variables, extra steps, targeted matching changes and constructors. Pin missing
versus empty attributes, namespaces, both quote styles/Unicode, filtered
position/size, dispatch modes, focus restoration, versions1/2/3, exact/one-less
visits, cancellation/reuse and adjacent guards. Stop after focused/full gates,
WASM and both conserved3173 replays. Start946/2504.

B23-S6 complete: position68/77 exact (+2); position69 reaches a later guard.
Selected948, ordinary2504 byte-identical; all gates/WASM pass, no new failures.

B23-S7 preimplementation scope: unchanged math71/72 refuse `n1 div n2` and
`div div mod`. Admit division between exactly two ASCII named child operands,
using shared binary path parsing and legacy numeric evaluation. Exclude modulo,
attribute/mixed operands, variables, constants, unary syntax, parentheses and
compound arithmetic. Pin first-node conversion, keyword names, missing/invalid
values, XML whitespace versus NBSP, division by zero, signs and negative zero,
versions1/2/3, both operation/visit budgets, cancellation/reuse. Replace the old
child-division refusal test with these positive controls; retain adjacent guards.
Stop after focused/full gates, WASM and both conserved replays. Start948/2504.

B23-S7 stopped before completion: shared binary arithmetic explicitly rejects
zero divisors (FXRT1022); selected admission withdrawn and prior refusal restored.
B23-C01 requires review before shared numeric runtime expansion. Six completed
slices remain at948/2504; S7 does not count. No S8 started. R0 remains9/9.
An ignored ordinary-legacy preflight retains the review witness; it is not a
passing conformance test. See [B23-C01](evidence/b23-c01-division-review-2026-11-03.md).

B23-C01 final checkpoint: S7 withdrawal independently replayed; both reports
byte-identical to S6 (948/2504), no changed terminal or frontier dispositions.
Repository gates pass (2516 tests,106 ignored), focused199/2ignored and official
WASM pass. The explicit ignored review witness fails on four capability gaps;
it receives no success credit. Changes uncommitted; no running work. Maintainer
disposition required before further campaign work; six completed slices persist.

Maintainer approved B23-C01 repair on 2026-11-03. Preimplementation repair
scope: retain the shared binary-numeric traversal/charges; division under legacy
FirstInDocumentOrder uses existing XPath1 binary64 source conversion/formatting
inside the current private evaluated-value owner. Preserve modern ZeroOrOne
exact arithmetic. Pin zero signs, infinities/NaN, nonterminating quotients,
first-node/source conversion, compositions and modern exclusions. No selected
division admission until repair gates and both replays pass. Private runtime
payload changes do not change compiled/public representations or ownership.
Repair does not count as a slice; six completed slices persist.

B23-C01 repair closed: final selected/ordinary reports byte-identical to the
pre-repair checkpoint (948/2504), no frontier/counter changes. All gates pass:
2519 tests,105 ignored; focused200/1ignored; official WASM pass. Original ignored
witness is now a passing regression. [Repair](evidence/b23-c01-repair-2026-11-03.md).
S7 resumes under its original two-child-div declaration; repair is not a slice.

B23-S7 complete: math71/72 exact (+2), selected950, ordinary2504 byte-identical;
all gates/WASM pass. Parenthesized forms remain excluded by explicit admission
check after the shared splitter normalized them in an initial negative test.

B23-S8 preimplementation scope: latest math73/74 retain `n1/@attrib div n2/@attrib`
and keyword-named equivalents. Admit division between exactly two ASCII
child/@attribute operands with shared parsing/evaluation. Exclude mixed operands,
qualified/wildcard paths, parentheses, compound expressions, unary syntax,
variables and modulo. Pin first existing attribute (not first element), missing/
empty/nonnumeric values, namespaces, signed zero/nonterminating output, versions
1/2/3, operation/visit ceilings, cancellation/reuse and guarded neighbors. Stop
after full gates/WASM and both conserved replays. Start950/2504.


B23-S8 complete: math73/74 exact (+2), selected952; ordinary byte-identical2504.
All focused, repository, corpus and WASM gates pass; no regressions.

B23-S9 preimplementation scope: unchanged position52 refuses `count(*/z[2])`
in the S8 replay. Admit count over exactly wildcard-child / ASCII named-child
with one unsigned u32 positional predicate. Reuse shared count/path evaluation;
pin per-parent position (not global), zero/out-of-range, namespaces, controls
and reuse. Exclude last/arithmetic/compound predicates, attributes, qualified
names, additional steps and other count grammars. Stop after focused tests,
full repository/WASM gates and both3173 replays. Start952/2504.
B23-S9 complete: position52 exact (+1), selected953; ordinary byte-identical.
Focused203 pass, repository/WASM gates pass. Count control test uses the
shared path's node-visit and result-node charges, not an arithmetic-operation
charge that this path does not consume. No runtime accounting change.

B23-S10 preimplementation scope: S9 still refuses math110 at `number(1.75)`.
Admit a finite decimal numeric literal argument to number(), with digits on
both sides of the decimal point and optional leading minus, through existing
shared constant numeric conversion. Preserve integer i32 admission boundary.
Exclude exponent/plus syntax, omitted integer/fraction digits, source arguments,
nested/arithmetic calls, overflow and broader string-number conversion. Pin
legacy rounding, negative zero, versions1/2/3, exclusions and controls. Stop
after full gates/WASM and both conserved replays, then mandatory10/10 review.
Start953/2504.

B23-S10 complete: no exact gain; math110 advances to number(7 div 4), outside
scope. Selected953, ordinary2504 byte-identical; focused204, full gates/WASM
pass. B23 is10/10 complete (+18); no open blocker. [Completion review](evidence/b23-completion-review-2026-11-03.md).
No eleventh slice or B24 is authorized before maintainer review.

## Preserved B22 register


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


B24-S21 complete: selected975->976 (+1), axes122 exact under the unchanged
comparator. Initialized1024->1025, success1013->1014, initializationfailure
2146->2145; no other disposition changes or new refusals. Ordinary report
byte-identical2504. Earlier visual whitespace concern did not establish a
mismatch; the conserved replay settles it as exact. Focused229/1ignored,
all repository gates, both3173 replays and WASM pass. Completed21/30.
Fresh ranking still identifies arithmetic/conversion value guards and ID/key
composition; select and declare one bounded unchanged-case objective before
S22. No active process or unresolved blocker; continuation remains authorized.


B24-S22 preimplementation scope: unchanged math111 first refuses string(number(.)).
Admit string(number(.)) and its implicit-context equivalent string(number())
through existing shared numeric conversion/string serialization. Pin XML numeric
lexical conversion, NaN, signed zero, binary64 rounding, document/element focus,
views, declared versions, budgets, cancellation and reuse. Exclude source paths
inside this composition, multiplication/arithmetic, variables, extra nesting and
new conversion grammar. Stop after focused/full gates, both3173 replays and
WASM. Start976/2504; math111's later negative multiplication stays guarded.


B24-S22 complete: no counter movement (976/2504); ordinary byte-identical.
Only math111 refusal advanced to string(-1 * number(.)). Focused230/1ignored,
all repository gates, both3173 replays and WASM pass. Named context conversion
blocker closed; no unexplained regression.

B24-S23 preimplementation scope: unchanged math111 now refuses
string(-1 * number(.)). Admit string of one finite XPath numeric literal times
number(.) or number(), in either operand order, through shared binary numeric
lowering. Pin negative/positive/zero factors, binary64 precision, invalid lexical
NaN, tiny values, views/focus, versions, exact/one-less budgets, cancellation
and reuse. Exclude other operators, multiple products, source paths, variables,
qualified functions, nested arithmetic and new ownership. Stop after focused/full
gates, both3173 replays and WASM. Start976/2504.

S23 scope narrowed after focused preflight: the shared numeric product parser
explicitly rejects zero-argument number() operands (FXXP1001). Keep those
products guarded; admit only number(.) products. No evaluator expansion.


B24-S23 complete: selected976->977 (+1), math111 exact; initialized/success
+1, initializationfailure-1, no other disposition/refusal changes. Ordinary
byte-identical2504. Focused231/1ignored; all repository/dual replay/WASM gates pass.

B24-S24 preimplementation scope: unchanged math110 refuses number(7 div 4),
and later number(0.109375 * 16). Admit number() around exactly one product or
quotient of finite XPath numeric literals where existing shared finite-arithmetic
folding succeeds. Pin binary64 rounding, signs/zero, small values, declared
versions, static folding and result controls. Exclude other operators, nested
arithmetic, comparisons, variables, source operands and nonfinite/unfoldable
results. No new evaluator. Stop after focused/full gates, both3173 replays and
WASM; later comparison guards remain explicit. Start977/2504.


B24-S24 complete: selected977/3173 and ordinary2504/3173 unchanged; ordinary
report byte-identical. Only math110 refusal advanced, to
(number(1.75) = (7 div 4)). No new refusals or disposition changes. Focused
232/1ignored; workspace2554/105ignored; all repository, dual replay and WASM
gates pass. Existing folding refuses leading-dot .5 product spelling, retained
as an explicit negative test; no parser/evaluator extension.

Checkpoint24/30, C01/C02 closed, no active slice/process or unresolved blocker.
S22-S24 moved selected976->977 (+1: math111), ordinary2504 unchanged. S22
closed context-number/string admission and S24 closed math110 literal arithmetic
conversion; neither is credited as an exact case by itself. Next: re-rank and
declare a bounded objective before S25. The current math110 comparison guard
is a candidate, not permission to widen comparison/source arithmetic generally.
Continuation remains authorized to30/30 or an earlier trigger. B23/B24 remain
uncommitted. No default, public selector, promotion or conformance change.


B24-S25 preimplementation scope: unchanged S24 math110 refuses
(number(1.75) = (7 div 4)), followed by the same constant product comparison.
Admit parenthesized equality with number(finite numeric literal) on the left
and one parenthesized finite literal product/quotient on the right, only when
the shared finite-comparison folder succeeds. Pin true/false, signs/zero,
binary64 rounding and selected declared versions, result budgets/cancellation
and reuse. Exclude source operands, other comparisons/operators, reversed or
extra nesting, variables and wider Boolean grammar. Stop after focused/full
gates, dual3173 replays and WASM. Start977/2504.


B24-S25 complete: counters unchanged977/2504; ordinary byte-identical. Only
math110 refusal advances to (number(k) = (4 div 10000)). Focused233/1ignored,
all repository/dual replay/WASM gates pass; named constant-comparison guard closed.

B24-S26 preimplementation scope: admit the same parenthesized equality with
number(single ASCII named child) versus one literal product/quotient. Reuse
shared first-node numeric conversion and comparison. Pin repeated-child first
selection, empty/malformed/NaN lexical values, binary64 precision, true/false,
selected versions, whitespace views, exact/one-less charges, cancellation/reuse.
Exclude child paths, attributes, qualified names, predicates, variables, other
operators/comparisons and ownership changes. Stop after focused/full gates,
both3173 replays and WASM. Start977/2504.
Cohesion inspection: source_number_tests remains one source-number semantic
family with conversion/control helpers; the added equality tests reuse those
owners. No new production layer or test directory is introduced.


B24-S26 complete: selected977->978 (+1), math110 exact. Initialized1026->1027,
success1015->1016, initializationfailure2144->2143; no other disposition changes
or new/changed refusals. Ordinary report byte-identical2504. Focused234/1ignored;
all repository gates, full conserved dual replay and WASM pass.

Checkpoint26/30; no active slice/process or unresolved provisional blocker.
S25-S26 gained one exact case through shared static then source numeric
comparison admission. Re-rank before declaring S27; do not expand arithmetic
just because that code is warm. Four slices remain in the approved interval,
with all earlier review triggers intact. No approval needed at this checkpoint.
Changes remain uncommitted; defaults, APIs, R0 promotion and conformance claims
unchanged.


B24-S27 preimplementation scope: fresh S26 ranking identifies idkey61/62/63
at count(id(literal)). Admit count of id() with one XPath string literal, using
shared typed-ID lookup. Pin literal tokenization/dedup, missing IDs, untyped
attributes versus typed metadata, document isolation, document/element focus,
views, versions, exact/one-less controls, cancellation and reuse. Exclude dynamic
arguments, post-lookup navigation, key(), variables, new DTD support or authority.
Existing bounded internal-subset test preparation supplies metadata; production
DTD denial remains unchanged. Stop after focused/full gates, both3173 replays
and WASM. Start978/2504.


B24-S27 complete: selected978->981 (+3), idkey61/62/63 exact. Initialized
1027->1030, success1016->1019, initializationfailure2143->2140; direct-DTD-frontier
executed cases100->103 through unchanged bounded preparation. Other counters
and refusals unchanged; ordinary byte-identical2504. Focused235/1ignored, all
repository/dual replay/WASM gates pass. No DTD authority/default expansion.

B24-S28 preimplementation scope: current idkey04/09/23 refuse literal id()
followed by /@id. Admit one literal ID lookup then one ASCII named attribute
value through existing lookup/navigation and first-node string conversion. Pin
multiple/duplicate/reversed ID tokens, document order, missing IDs/attributes,
untyped IDs, document isolation, versions/views, budgets/cancellation/reuse.
Exclude dynamic ID arguments, wildcard/qualified attributes, predicates, further
steps, unions, key() and ownership/construction changes. Stop after focused/full
gates, dual3173 replay and WASM. Start981/2504.


B24-S28 complete: selected981->984 (+3), idkey04/09/23 exact. Initialized
1030->1033, success1019->1022, initializationfailure2140->2137; direct-DTD
executed cases103->104. Other dispositions/refusals unchanged; ordinary
byte-identical2504. Focused236/1ignored; repository/dual replay/WASM gates pass.
Empty attribute results need no result text allocation; exact budget checks
remain on nonempty results and cancellation/reuse on empty results.

B24-S29 preimplementation scope: unchanged idkey06 refuses
generate-id(a)=generate-id(a). Admit equality of two generate-id(single ASCII
named child) calls through shared identity comparison. Pin same/different
nodes, empty selections, repeated children/first node, namespaces, views,
selected versions, budgets/cancellation/reuse. Exclude other comparisons,
paths/predicates, current/empty arguments, variables, temporary/cross-document
selection and identity representation changes. Stop after focused/full gates,
both3173 replays and WASM. Start984/2504.


B24-S29 stopped before completion: focused repeated-child identity comparison
raises XPTY0004 under selected legacy. Ordinary version1.0 reproduces; modern
zero-or-one behavior is correct. C03 provisional correctness blocker recorded;
S29 admission withdrawn, selected Unsupported regression pinned, failing manual
witness retained separately. No corpus credit and S30 not started.
See [C03](evidence/b24-c03-generate-id-cardinality-2026-11-04.md).
Return for maintainer review under the correctness early-stop rule; recommend
bounded shared compatibility repair, preserving modern cardinality semantics.


Post-withdrawal verification complete: C03 replay has no selected counters or
refusals changed from S28 (984/3173); ordinary byte-identical2504/3173.
Focused237/2ignored, workspace2559/106ignored; repository gates, both conserved
replays, WASM and documentation checks pass. The explicit manual C03 witness
still fails and is not represented by these green gates. C03 remains open.


Maintainer approved bounded C03 repair. Preserve modern zero-or-one behavior;
compile legacy first-node policy explicitly for ordinary source generate-id
values and equality in value/Boolean consumers. Reuse charged path evaluation
and existing identity ownership. Test empty/same/different/multiple nodes,
views, diagnostics, controls and both profiles; no new grammar or authority.
C03 remains open until executable closure; S29 remains withdrawn meanwhile.


C03 repair complete after maintainer approval: compiled ordinary-source identity
values and value/Boolean equality now carry explicit legacy first-node variants;
modern variants retain zero-or-one cardinality. Shared charged path evaluation
and identity ownership remain unchanged. Modern cardinality failures now retain
path provenance. Legacy concat already had correct first-node behavior.
The former ignored witness is a normal passing test; direct/equality/Boolean,
empty/different/multiple nodes, views, modern controls, budgets/cancellation and
reuse pass. Workspace2562/105ignored; all gates and WASM pass. Repair-only full
replays unchanged984/2504, ordinary byte-identical. C03 closed; no open blocker.
S29 resumes its original bounded named-child identity equality scope; no count
credit for the repair itself.


B24-S29 complete: selected984->985 (+1), idkey06 exact. Initialized1033->1034,
success1022->1023, initializationfailure2137->2136; no other disposition/refusal
changes. Ordinary byte-identical2504. Focused240/1ignored; full gates/WASM pass.
Clippy's100-line admission limit triggered a cohesive extraction of the existing
six numeric admission predicates, preserving order and eligibility; no suppression.

B24-S30 preimplementation scope: unchanged math83 refuses the four signed
integer-modulo equalities joined by and. Admit2..16 parenthesized clauses of
the form (i32 mod nonzero-i32 = i32), with and only, length<=4096. All integers
are exactly representable in binary64; use the shared constant Boolean/parser
execution path, not a new evaluator. Pin signed operands, true/false composition,
limits, declared versions, cancellation/result budgets/reuse. Exclude decimals,
zero divisors, other arithmetic/comparisons/Boolean operators, source operands,
variables, extra nesting and larger trees. Stop after focused/full gates, both
3173 replays and WASM, then return the30/30 batch for review. Start985/2504.


B24-S30 complete: selected985->986 (+1), math83 exact. Initialized1034->1035,
success1023->1024, initializationfailure2136->2135; other dispositions/refusals
unchanged. Ordinary byte-identical2504. Focused241/1ignored, workspace2563/105
ignored; all repository/dual replay/WASM gates pass. B24 complete30/30,
selected953->986 (+33), ordinary2504 unchanged. C01/C02/C03 closed; no open
blocker. Stop for maintainer batch review; no next batch or active process.

[Completion review](evidence/b24-completion-review-2026-11-04.md).

## Live B25 register

Maintainer continuation on 2026-11-04 accepts B24 and authorizes B25 under the
existing thirty-slice interval and all early-stop rules. Start selected986/3173,
ordinary2504/3173. Completed0/30. R0 remains9/9; no promotion/default change.

B25-S1 preimplementation scope: unchanged idkey24 and idkey55 refuse literal
id('d b c') for-each selection. Admit only id(XPath string literal), length<=4096,
through existing shared ID selection and iteration. Pin typed-ID document order,
deduplication, missing IDs, position/last, focus, views, cancellation, budgets
and reuse. Exclude dynamic arguments, predicates/suffixes, sorting, new DTD
semantics or authority. Stop after focused/full gates, both3173 replays and WASM.

B25-S1 stopped before completion: provisional C01 found selected iteration lowering
uses local compatibility for ID selection. Candidate withdrawn;0/30 complete.
No new replay; last verified986/2504 unchanged. See
[C01 review](evidence/b25-c01-selection-policy-2026-11-04.md).
Maintainer review required before policy repair or resumed breadth.

Maintainer approved B25-C01 repair on 2026-11-04. Audit and repair only the
ID-selection compatibility input, preserving ordinary declaration-driven behavior
and other selection branches. Resume original S1 after focused policy/control proof;
full gates/dual replay/WASM before counting completion. No broader selection scope.

B25-C01 closed after approved repair: shared selection compiler accepts an explicit
ID-lookup compatibility input; ordinary callers retain their declaration-derived
wrapper. Selected legacy iteration supplies legacy policy; other selection families
are unchanged. Focused selected1/2/3, ordinary controls, exclusions, focus restoration,
views, budgets/cancellation/reuse pass. No second evaluator or new authority.

B25-S1 complete1/30: selected986->988 (+2), idkey24/idkey55 exact. Initialized1035->1037,
success1024->1026, initfail2135->2133, directDTDfrontier104->106; no other movement.
Ordinary report byte-identical2504. Focused243/1ignored; repository gates and WASM pass.
Reports and source identity: b25-s1 artifacts in evidence. Repair and admission were
verified together, not reported as separate repair-only corpus measurements.

B25-S2 scope before implementation: unchanged copy54 refuses
//center//processing-instruction('b-pi'). Admit //ASCII-name//processing-instruction
with one ASCII-name string literal target, length<=4096. Existing path evaluator,
document order/dedup and iteration; no copy-policy change. Pin nested matching
ancestors (duplicate elimination), wrong target/case, empty result, views, focus,
position/last and controls. Exclude predicates, wildcard/qualified names, dynamic
PI targets and broader paths. Stop after full gates, dual3173 replay and WASM.

B25-S2 complete2/30: no counter movement, selected988/ordinary2504; ordinary
byte-identical. copy54 advances from PI iteration refusal to xsl:copy refusal.
Named selection blocker closed; no construction admission. Focused244/1ignored,
all repository/dual replay/WASM gates pass.

B25-S3 preimplementation: unchanged idkey26/idkey57 refuse id(main/b) and
id(main/@list). Admit id(A/B) and id(A/@B), ASCII unqualified names, exactly
two relative steps, length<=4096; existing shared typed path-argument lookup.
Pin union of all argument node string-values, document-order/dedup, whitespace
tokens, missing/untyped IDs, views, declared1/2/3 and resource controls. Exclude
variables, one/three steps, rooted/descendant/predicate paths, qualified/wildcard
names and result suffixes. No DTD/acquisition or construction change. Stop at
focused/full gates, both3173 replays and WASM. Start988/2504.

B25-S3 complete3/30: selected988->990 (+2), idkey26/idkey57 exact. Initialized1037->1039,
success1026->1028, initfail2133->2131, directDTDfrontier106->108; other dispositions
unchanged. Ordinary byte-identical2504. Focused245/1ignored; all gates/WASM pass.

ADR-0004 review: source_arithmetic_tests reached1057 lines, with a distinct typed-ID
group. Extract that group to private source_id_tests; arithmetic remains its owner.
The only sibling dependency is the existing measured_controls test helper, now
pub(super); no production/runtime boundary change. Directory becomes13 files,
still grouped by named value families; no further folder improves this small
cohesive set presently. Rerun gates and conserved reports after extraction;
not a semantic slice and does not reset3/30. Next work requires fresh ranking.

Extraction verified: focused245/1ignored; workspace2567 passed/105ignored;
fmt/Clippy/tests/docs/links/conformance/unsafe gates and WASM pass. Selected
report and all refusal identities unchanged990; ordinary byte-identical2504.
Evidence prefix b25-s3-extraction. Arithmetic file672 lines; ID owner389 lines.
B25 checkpoint3/30, cumulative+4 selected, baseline unchanged. C01 closed;
no active process or pending scope. Existing authorization remains for27 slices,
subject to early stops; this checkpoint is not a maintainer-review boundary.
Next: re-rank current first refusals, scope the next reusable family before editing.
Do not widen copy construction simply because copy54 moved there. Changes remain
uncommitted together with the earlier B23/B24 work; no commit/push requested.

B25-S4 preimplementation: unchanged idkey20/idkey28 refuse literal key lookup
followed by a named child. Admit only key(ASCII-name string literal, string
literal)/ASCII-child, <=4096 bytes, selected legacy value-of. Shared key index,
lookup and legacy first-node string conversion; no new evaluator. Pin empty and
multiple matches, first document order, views, declared versions1/2/3, repeated
lookup/control behavior and exclusions. Exclude dynamic arguments, qualified names,
predicates, other tails, key declaration breadth, construction and resource access.
Stop after full gates, both3173 replays and WASM. Start990/2504, count3/30.

B25-S4 complete4/30: selected990->991 (+1), idkey28 exact; idkey20 advances to
imported xsl:key use=title guard. Initialized1039->1040, success1028->1029,
initfail2131->2130; other counters unchanged. Ordinary byte-identical2504.
Focused246/1ignored; all gates/dual replay/WASM pass. Key lookup charges node
visits and result nodes for this literal workload, not XPathOperation; focused
exact/one-less controls use those actual domains. Runtime accounting unchanged.
Key test owner adds the14th file to the value-family directory; named family
organization remains coherent. No ownership/construction/declaration expansion.

B25-S5 preimplementation: unchanged position45/46/47 refuse literal key()[N]/child.
Admit one decimal integer predicate N in1..1024, before the already admitted
unqualified child tail, same two literal key arguments, <=4096 bytes. Shared
predicate/filter executor; pin first/middle/final/out-of-range, duplicate matching
keys, document order, child-after-filter semantics, views, selected1/2/3, controls.
Exclude zero/negative/decimal/variable indices, last()/position() expressions,
multiple predicates and all other S4 exclusions. Stop after focused/full gates,
both3173 replays and WASM. Start991/2504;4/30 complete.

B25-S5 complete5/30: selected991->994 (+3), position45/46/47 exact. Initialized1040->1043,
success1029->1032, initfail2130->2127; no other disposition changes. Ordinary
byte-identical2504. Focused247/1ignored; all gates/dual replay/WASM pass.

B25-S6 preimplementation: unchanged position57 refuses key('k','true')[last()].
Admit only literal key arguments + exact [last()] with no tail, <=4096, selected
legacy value-of. Existing shared last predicate and value conversion. Pin empty,
single/multiple matches, document order, views, declared1/2/3 and controls.
Exclude positional arithmetic/equality, variables, multiple predicates and tails;
no broader key declarations or general functions. Stop after focused/full gates,
dual3173 replay and WASM. Start994/2504,5/30 complete.

B25-S6 complete6/30: selected994->995 (+1), position57 exact. Initialized1043->1044,
success1032->1033, initfail2127->2126; other counters unchanged. Ordinary
byte-identical2504. Focused248/1ignored; all gates/dual replay/WASM pass.

B25-S7 preimplementation: unchanged position42/43/44 refuse literal key lookup
with [position()=N]/child. Admit this exact predicate spelling, N1..1024, under
S5's remaining literal arguments/named child/4096-byte bounds. Existing shared
Position predicate, no new evaluator. Pin parity with [N], multiple keys/children,
empty/out-of-range, declared1/2/3, views and controls. Exclude reversed equality,
other comparisons/operators, dynamic positions, last(), and extra predicates.
Stop after focused/full gates, both3173 replays and WASM. Start995/2504;6/30.

B25-S7 complete7/30: selected995->998 (+3), position42/43/44 exact. Initialized1044->1047,
success1033->1036, initfail2126->2123; no other disposition movement. Ordinary
byte-identical2504. Focused249/1ignored; workspace2571 passed/105ignored; all
fmt/Clippy/test/doc/link/conformance/unsafe gates and WASM pass.

## B25 checkpoint after S7

This autonomous run completed S4-S7: selected990->998 (+8), with every ordinary
report byte-identical2504. B25 cumulative986->998 (+12),7/30 completed. C01 remains
closed; no new provisional blocker. S4 made idkey28 exact and moved idkey20 to
its imported child-use key declaration; S5 made position45/46/47 exact; S6 made
position57 exact; S7 made position42/43/44 exact. Original expectations remain
unchanged. Source/report hashes and conserved reports use b25-s4 through b25-s7.

The key admission helper owns only the declared bounded forms; shared compile,
index, predicate and runtime ownership are unchanged. Test controls use measured
node-visit/result charges, preserving existing accounting rather than requiring
an inapplicable XPathOperation charge. Source-key tests are a private named owner;
14 sibling value-family files remain a coherent organization after folder review.

Next: fresh refusal ranking is in .workbench/b25-s7-ranking.txt. Consider a bounded
remaining key consumer only from an unchanged witness, or re-rank formatting and
iteration families; no S8 scope is declared yet. Keep imported child-use key
semantics and copy54 construction guarded pending separately bounded work. No
new permission is needed for ordinary eligible slices;23 slices remain under
existing approval and early stops. No active process. Changes uncommitted; no
commit or push was requested. R0/default/public/conformance boundaries unchanged.

B25-S8 preimplementation: fresh unchanged position56 refuses literal key lookup
with exact [last()=position()]. Admit only this spelling as the shared Last
predicate, under S6 literal arguments/no-tail/4096-byte bounds. Pin empty/single/
multiple matches, ordering, views, selected1/2/3, budgets/cancellation/reuse and
exclusions. No reversed comparison, arithmetic, extra predicates or tails.
Stop after focused/full gates, both3173 replays and WASM. Start998/2504;7/30.

B25-S8 complete8/30: selected998->999 (+1), position56 exact. Initialized1047->1048,
success1036->1037, initfail2123->2122; no other changes. Ordinary byte-identical2504.
Focused250/1ignored; all gates/dual replay/WASM pass.

B25-S9 preimplementation: fresh ranking has19 title-use key refusals including
idkey20's imported declaration. Admit only one unqualified ASCII child name for
xsl:key/@use, preserving current simple key name and match restrictions. Shared
LocationPath key definition/index owner. Pin all child values, duplicates, mixed
text string values, empty versus absent, effective whitespace views, selected
versions1/2/3, independent sources, index/reference parity and controls. Exclude
multi-step/rooted/wildcard/qualified paths, unions, literals, functions, variables,
key calls and any new match/namespace/resource authority. Stop after focused/full
gates, both3173 replays and WASM. Start999/2504;8/30 complete.

B25-S9 complete9/30: selected999->1008 (+9). Exact: idkey02/10/11/12/20/27/54,
position05 and Microsoft ValueOf_KeyReferenceInSelect. Initialized1048->1057,
success1037->1046, initfail2122->2113; other counters unchanged. Thirteen first
refusals advance to later explicit guards; none added. Ordinary byte-identical2504.
Focused251/1ignored; all gates/dual replay/WASM pass.

B25-S10 preimplementation: unchanged idkey15 now refuses count(key('mykey',
'Introduction')). Admit exact count of a two-literal key call under existing
simple key-name/4096-byte bounds. Shared key count consumer, no new index owner.
Pin zero/one/multiple, duplicate key values, nested matched elements, source/view
isolation, cached/reference parity, selected1/2/3 and controls. Exclude key tails,
predicates, dynamic arguments (outside preexisting admitted forms), nested calls,
other wrappers and new declarations. Stop after focused/full gates, both3173
replays and WASM. Start1008/2504;9/30 complete.

B25-S10 complete10/30: selected1008->1009 (+1), idkey15 exact. Initialized1057->1058,
success1046->1047, initfail2113->2112; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused252/1ignored; workspace2574 passed/105ignored; all
fmt/Clippy/test/doc/link/conformance/unsafe gates, dual replay and WASM pass.

## B25 checkpoint after S10

This run completed S8-S10, selected998->1009 (+11), ordinary2504 unchanged and
byte-identical in every replay. Batch cumulative986->1009 (+23),10/30 complete.
C01 remains closed; no new provisional blocker. No defaults, public API, profile
promotion, authority, comparator or expected-output changes. All source/report
identities captured under b25-s8/s9/s10 evidence prefixes. New child-valued key
admission reuses shared LocationPath key definitions and cache/reference behavior.

Fresh ranking is .workbench/b25-s10-ranking.txt. The next scope is not declared:
idkey16 requires child-path uses plus broader matching and tails; position80 also
has later iteration/attribute-construction guards. Neither gets automatic expansion.
Re-rank other named value/iteration failures against their complete unchanged
fixtures before choosing S11. Twenty slices remain authorized with all early-stop
rules; this is a checkpoint, not a batch-review request. No active processes.
All changes remain uncommitted together with earlier work; no commit/push requested.

B25-S11 preimplementation: unchanged predicate39 refuses child1[child::child2].
Admit only A[child::B], unqualified ASCII names, <=4096 bytes, selected value-of.
Reuse shared ChildExists path predicate and legacy first-node conversion. Pin
empty child existence, descendant-only exclusion, qualified-name nonmatches,
multiple matches/order, views, selected1/2/3, budget/cancellation/reuse. Exclude
wildcards, other axes, predicates/comparisons, tails and wider paths. Stop after
focused/full gates, both3173 replays and WASM. Start1009/2504;10/30 complete.

B25-S11 complete11/30: selected1009->1010 (+1), predicate39 exact. Initialized1058->1059,
success1047->1048, initfail2112->2111; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused253/1ignored; full gates/dual replay/WASM pass.

B25-S12 preimplementation: unchanged predicate40/41 refuse //A[ancestor::B] and
//A[ancestor-or-self::B]. Admit only those root-descendant/named-axis existence
forms, unqualified ASCII names, <=4096. Shared axis predicate and legacy first
node conversion. Pin self-versus-proper-ancestor, nearest/farther ancestors,
qualified nonmatches, empty/multiple results, views, selected1/2/3 and controls.
Exclude other axes, wildcards, additional predicates/tails, comparisons and
qualified names. Stop after focused/full gates, both3173 replays and WASM.
Start1010/2504;11/30 complete.

B25-S12 complete12/30: selected1010->1012 (+2), predicate40/41 exact. Initialized1059->1061,
success1048->1050, initfail2111->2109; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused254/1ignored; all gates/dual replay/WASM pass.

B25-S13 preimplementation: unchanged predicate42 refuses //child2[attribute::attr1].
Admit only //A[attribute::B], unqualified ASCII names, <=4096. Shared attribute
existence predicate; no attribute construction. Pin empty/absent/qualified attrs,
first-node ordering, views, selected1/2/3 and resource controls. Exclude wildcards,
comparisons, other axes, extra predicates/tails and qualified names. Stop after
focused/full gates, both3173 replays and WASM. Start1012/2504;12/30 complete.

B25-S13 complete13/30: selected1012->1013 (+1), predicate42 exact. Initialized1061->1062,
success1050->1051, initfail2109->2108; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused255/1ignored; workspace2577 passed/105ignored; all
fmt/Clippy/test/doc/link/conformance/unsafe gates, dual replay and WASM pass.

## B25 checkpoint after S13

This run completed S11-S13, selected1009->1013 (+4), ordinary2504 byte-identical
in every replay. Batch cumulative986->1013 (+27),13/30 complete. Exact cases:
predicate39 (direct child existence), predicate40/41 (ancestor/self existence),
predicate42 (attribute existence). No regressions, new mismatch dispositions or
provisional blockers. C01 remains closed. Existing shared XPath predicate
semantics and resource accounting are unchanged; only bounded selected admission
and focused evidence were added. Source/report identities: b25-s11 through s13.

Next ranking: .workbench/b25-s13-ranking.txt. Predicate43/44 now provide concrete
possible descendant-or-self/parent existence slices; inspect complete fixtures
and declare scope before implementing, rather than admitting all remaining axes.
Position tests are934 lines: review the distinct predicate-test responsibility
before further size growth under ADR-0004. No S14 scope declared and no process
active. Seventeen slices remain authorized with all early-stop rules. This is
not a maintainer-review boundary. Changes remain uncommitted with earlier work;
no commit/push requested. R0, production defaults, public surfaces and conformance
claims remain unchanged.

B25-S14 preimplementation: unchanged predicate43 refuses A[descendant-or-self::B].
Admit only unqualified ASCII A/B, <=4096 bytes; shared axis predicate and legacy
first-node value conversion. Pin self, deep descendant, unrelated subtree,
qualified nonmatches, ordering, views, selected1/2/3 and controls. Exclude other
axes/wildcards, tails, comparisons and compound predicates. Stop after full
focused/repository gates, both3173 replays and WASM. Start1013/2504;13/30.

ADR-0004 review: position_tests reached934 lines and now contains three cohesive
existence-predicate tests unrelated to positional indexing. Extract them unchanged
to private predicate_tests alongside positions/languages before adding S14. Same
lexical test helpers, no production coupling or semantic count for extraction.
Verify the extracted and added tests together and retain both full corpus reports.

B25-S14 complete14/30: selected1013->1014 (+1), predicate43 exact. Initialized1062->1063,
success1051->1052, initfail2108->2107; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused256/1ignored; all gates/dual replay/WASM pass. Private
predicate-test extraction preserved prior tests and adds no semantic slice.

B25-S15 preimplementation: fresh predicate44 refuses //A[parent::B]. Admit only
that unqualified named parent-existence form <=4096 through shared predicate
execution. Pin immediate parent versus farther ancestor and self, qualified
nonmatches, empty/multiple/order, views, selected1/2/3, controls. Exclude other
axes/wildcards, comparisons, extra predicates and tails. Stop after focused/full
gates, both3173 replays and WASM. Start1014/2504;14/30 complete.

B25-S15 complete15/30: selected1014->1015 (+1), predicate44 exact. Initialized1063->1064,
success1052->1053, initfail2107->2106; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused257/1ignored; all gates/dual replay/WASM pass.

B25-S16 preimplementation: unchanged position67 refuses a[number('3')]. Admit
only A[number(quoted decimal digits)], unqualified A, integer1..1024, <=4096.
Shared constant number conversion and positional path predicate; no new numeric
semantics. Pin first/middle/out-of-range, both quote styles, namespaced nonmatches,
views, selected1/2/3, controls and exclusions. Exclude signs/decimals/zero/NaN,
variables/source operands, other functions, compound predicates and tails. Stop
after focused/full gates, both3173 replays and WASM. Start1015/2504;15/30 complete.

B25-S16 complete16/30: selected1015->1016 (+1), position67 exact. Initialized1064->1065,
success1053->1054, initfail2106->2105; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused258/1ignored; all gates/dual replay/WASM pass.

B25-S17 preimplementation: fresh predicate01/02 refuse A[true()=4] and
A[true()='stringwithchars']. Admit A[mixed_boolean_equality_value], reusing the
existing bounded selected literal operand guard (= or !=, true/false on one side,
existing integer/plain-string literal subset on the other), <=4096 and unqualified
A. Shared XPath predicate conversion, no separate evaluation. Pin both operand
orders, truth conversion (zero/empty/nonempty), equality/inequality, first-node
value behavior, views, selected1/2/3 and controls. Exclude source/node/variable
operands, other operators, compound expressions, tails and wider paths. Stop after
focused/full gates, both3173 replays and WASM. Start1016/2504;16/30 complete.

B25-S17 complete17/30: selected1016->1018 (+2), predicate01/02 exact. Initialized1065->1067,
success1054->1056, initfail2105->2103; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused259/1ignored; workspace2581 passed/105ignored; all
fmt/Clippy/test/doc/link/conformance/unsafe gates, dual replay and WASM pass.

## B25 checkpoint after S17

This run completed S14-S17: selected1013->1018 (+5), ordinary2504 byte-identical
in every replay. Batch cumulative986->1018 (+32),17/30 complete. Exact cases:
predicate43 (descendant-or-self existence), predicate44 (parent existence),
position67 (literal number positional conversion), predicate01/02 (bounded mixed
Boolean/literal equality). No regressions or new mismatches/disposition concerns;
C01 remains closed and no new provisional blocker. No changes to runtime predicate
semantics, accounting, ownership, resources, public APIs/defaults or conformance
claims. Private test extraction separates predicate and positional responsibilities.
Source/report identities captured with b25-s14 through b25-s17 artifacts.

Fresh ranking: .workbench/b25-s17-ranking.txt. Next possible unchanged witnesses
include predicate04 (numeric/string literal equality) and position72 (nearest
ancestor-or-self text selection); inspect existing shared lowering and declare
scope before proceeding. No S18 scope declared and no active processes. Thirteen
slices remain authorized with all early-stop rules; no review is required merely
for this checkpoint. Changes remain uncommitted with prior work; no commit/push
requested. R0 remains9/9, selected profile remains incomplete and crate-private.

## B25 continuation 2026-11-05

Prior checkpoint committed as 58d695ba; clean start,17/30 complete.
B25-S18 preimplementation: unchanged position72 refuses
ancestor-or-self::*[N]/text() for N1..7. Admit only that exact axis/test/tail
shape with decimal integer N1..1024 and expression length<=4096, through shared
legacy path lowering. Pin reverse-axis position, self/ancestor/missing, first
text rather than full element value, whitespace views, declared1/2/3, cancellation
and exact/one-less work controls. Exclude grouped axes, other axes/tests/tails,
variables, zero/negative/fractional positions and compound predicates. Stop after
focused/full gates, both3173 replays and WASM. Start1018/2504;17/30 complete.

B25-S18 complete18/30: selected1018->1019 (+1), position72 exact. Initialized1067->1068,
success1056->1057, initfail2103->2102; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused260/1ignored; full gates, dual replay and WASM pass.

B25-S19 preimplementation: unchanged predicate04 refuses a[3.0='3.0']. Admit
only A[number-literal = or != plain-string-literal], either operand order,
unqualified ASCII A, finite XPath numeric literal, <=4096 bytes. Shared legacy
mixed-equality predicate lowering remains authoritative. Pin numeric conversion,
non-numeric/empty strings, signed zero, fractions, both orders, first-node value,
selected1/2/3, views and controls. Exclude source/variable operands, relational
operators, compounds, path tails and wider node tests. Stop after focused/full
gates, both3173 replays and WASM. Start1019/2504;18/30 complete.

B25-S19 complete19/30: selected1019->1020 (+1), predicate04 exact. Initialized1068->1069,
success1057->1058, initfail2102->2101; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused261/1ignored; full gates, dual replay and WASM pass.

B25-S20 preimplementation: unchanged position58/59 refuse
*[not(@A)][last()=position()] and *[not(@A)][last()]. Admit only these two
spellings with unqualified ASCII attribute A and <=4096 bytes. Existing shared
missing-attribute filter followed by last-position selection owns semantics.
Pin filtering before position, empty and namespaced attribute cases, wildcard
element selection, views, selected1/2/3, controls and reuse. Exclude other
position expressions, attribute values/wildcards, named element tests, additional
predicates or tails. Stop after focused/full gates, both3173 replays and WASM.
Start1020/2504;19/30 complete.

B25-S20 complete20/30: selected1020->1022 (+2), position58/59 exact. Initialized1069->1071,
success1058->1060, initfail2101->2099; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused262/1ignored; workspace2584 passed/105ignored; full
fmt/Clippy/test/doc/link/conformance/unsafe gates, both replays and WASM pass.

## B25 checkpoint after S20 (2026-11-05)

S18-S20 complete: selected1018->1022 (+4), ordinary2504 byte-identical in all
three conserved3173 replays. Batch cumulative986->1022 (+36),20/30 complete.
No regressions, new mismatch dispositions or provisional blockers; C01 closed.
Only selected admission widened; shared XPath semantics/accounting unchanged.
Next fresh ranking: .workbench/b25-s20-ranking.txt. Position109's
name(preceding::*[last()]) is a concrete candidate to inspect; source-dependent
predicate03 requires a separate complete scope/control review. No S21 scope
is declared. Ten slices remain authorized; this is a continuation checkpoint,
not a maintainer approval boundary. Changes since58d695ba remain uncommitted.
No running processes. R0, defaults, public surfaces and conformance claims unchanged.

B25-S21 preimplementation (2026-11-05): unchanged position109 refuses
name(preceding::*[last()]). Admit only this exact function/axis/test/position
shape through shared name/path lowering. Pin reverse-axis last (earliest
preceding element), ancestor exclusion, empty selection, qualified name,
selected1/2/3, whitespace views and exact/one-less controls with cancellation
and reuse. Exclude other axes, tests, positions, grouping, functions and tails.
Stop after focused/full gates, both3173 replays and WASM. Start1022/2504;20/30.

B25-S21 complete21/30: selected1022->1023 (+1), position109 exact. Initialized1071->1072,
success1060->1061, initfail2099->2098; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused263/1ignored; all gates, dual replay and WASM pass.

B25-S22 preimplementation: unchanged string18/19/20/21 refuse literal substring
with NaN/infinite argument from integer div zero. Admit only literal-string
substring with2/3 arguments, numeric arguments finite XPath literals or signed
i32 div 0/-0, length<=4096. Reuse shared legacy constant folding; no arithmetic
evaluator or source-path expansion. Pin NaN, positive/negative infinity, signed
zero, Unicode and independent start/length, selected1/2/3, result-budget exact/
one-less, cancellation/reuse. Exclude dynamic/source input, nonzero divisors,
compound arithmetic, other functions/arity and raw NaN/Infinity identifiers.
Stop after focused/full gates, both3173 replays and WASM. Start1023/2504;21/30.

ADR-0004 review: value_admission remains one private eligibility-only owner
(~1450 lines), without lowering/evaluation. Retain for this narrow addition.
Position tests965 lines; no further position-test growth in S22. Source-string
tests699 lines remain cohesive for the added substring behavior.

S22 focused compatibility bookkeeping: B12 expected literal1 div0 to remain
unsupported. Moved that exact assertion into its success table (empty output),
consistent with declared S22 scope; adjacent source/expression guards retained.
New controlled S22 tests already passed. No runtime defect or scope expansion.

B25-S22 complete22/30: selected1023->1028 (+5), string18/19/20/21/113 exact.
Initialized1072->1077, success1061->1066, initfail2098->2093; other counters/refusals
unchanged. Ordinary byte-identical2504. Focused264/1ignored; full gates, dual
replay and WASM pass. No new blocker.

B25-S23 preimplementation: unchanged select27/28 refuse attribute :: div and
attribute :: *. Admit only explicit attribute axis with unqualified ASCII name
or wildcard, optional XML S around separator, <=4096 bytes. Shared path parser
normalizes syntax and owns selection. Pin keyword-like names, whitespace, absent
attributes, qualified-name nonmatch, wildcard attribute values, selected1/2/3,
views, controls/reuse. Exclude qualified tests, predicates, tails, other axes,
functions and whitespace inside ::. Stop after focused/full gates, both3173
replays and WASM. Start1028/2504;22/30 complete.

B25-S23 complete23/30: selected1028->1030 (+2), select27/28 exact. Initialized1077->1079,
success1066->1068, initfail2093->2091; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused265/1ignored; full gates, dual replay and WASM pass.

B25-S24 preimplementation: unchanged predicate47 refuses element1[floor(2)].
Admit only A[floor(N)], unqualified ASCII A, decimal integer N1..1024, <=4096
bytes. Existing constant-integer positional parser owns evaluation. Pin first/
middle/out-of-range, namespaced nonmatches, views, selected1/2/3, controls/reuse.
Exclude fractional/signed/zero operands, other numeric functions, arithmetic,
variables/source operands, extra predicates/tails and wildcard node tests. Stop
after focused/full gates, both3173 replays and WASM. Start1030/2504;23/30 complete.
ADR-0004: position tests may cross1000 lines with this addition; reviewed as
cohesive positional selection/first-node conversion tests, same private helpers,
no mixed ownership. Retain this unit for this slice; review before further growth.

B25-S24 complete24/30: selected1030->1031 (+1), predicate47 exact. Initialized1079->1080,
success1068->1069, initfail2091->2090; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused266/1ignored; workspace2588 passed/105ignored; full
fmt/Clippy/test/doc/link/conformance/unsafe gates, both replays and WASM pass.

## B25 checkpoint after S24 (2026-11-05)

This continuation completed S21-S24: selected1022->1031 (+9), ordinary2504
byte-identical after every slice. B25 cumulative986->1031 (+45),24/30 complete.
No regressions or new mismatch dispositions; C01 stays closed; no open blocker.
Shared evaluation, authority, accounting, defaults, public surfaces and R0 unchanged.
The B12 literal1 div0 exclusion was moved to a success assertion under S22's
explicit scope; source-dependent and compound arithmetic exclusions remain.
Two admission helpers were renamed to reflect their bounded scopes; no ownership
change. Source/report identities captured independently for each slice.

Fresh ranking: .workbench/b25-s24-ranking.txt. Remaining candidates include
predicate03 (Boolean/node-set predicate), predicate45/46 (constant arithmetic
positions), predicate57/58 (count selections). Inspect full unchanged fixtures,
shared semantics/control evidence and declare a narrow scope before choosing S25.
Position tests now just over1000 lines; retain recorded cohesion review and
revisit before further growth. Six slices remain authorized, all early-stop
rules retained. No S25 scope or active process. Changes remain uncommitted since
58d695ba, including the prior S18-S20 run. No maintainer approval is required
merely to resume this incomplete batch.

B25-S25 preimplementation: unchanged predicate03 refuses
A[true()=following-sibling::*]. Admit only unqualified ASCII A and the existing
shared positive-existence spellings: true()=axis, axis=true(), false()!=axis,
axis!=false(), axis exactly following-sibling::*, <=4096 bytes. No new XPath
normalization/evaluation. Pin node-set Boolean conversion independent of string
value, element-only sibling existence, scoped parent, first-node conversion,
views, selected1/2/3, cancellation/exact-one-less budgets/reuse. Exclude negative
existence variants, other axes/tests, source comparisons, compounds and tails.
Stop after focused/full gates, both3173 replays and WASM. Start1031/2504;24/30.

B25-S25 complete25/30: selected1031->1032 (+1), predicate03 exact. Initialized1080->1081,
success1069->1070, initfail2090->2089; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused267/1ignored; full gates, both replays and WASM pass.

B25-S26 preimplementation: unchanged string103 refuses concat(a,34). Extend
existing selected concat source-path/string branch with signed i32 literals
(no leading plus), maintaining2..64 arguments and <=4096 bytes. Shared typed
concat owns first-node conversion, numeric spelling and controls. Pin both
argument orders, negative/zero/limits, missing/multiple source nodes, Unicode,
selected1/2/3, views and exact/one-less work controls/cancellation/reuse. Exclude
Boolean/nested calls, decimals/exponents, attributes, wildcard/rooted paths,
variables and wider integers. Stop after focused/full gates, both3173 replays
and WASM. Start1032/2504;25/30 complete. Move B13 concat(r,1) old exclusion
into named success evidence consistent with this scope, retaining adjacent guards.

S26 focused audit found the same old concat(r,1) exclusion in numeric-string
tests; retired that duplicate expectation, retaining all adjacent guards.
New controlled source/integer cases cover the admitted behavior; no scope expansion.

B25-S26 complete26/30: selected1032->1033 (+1), string103 exact. Initialized1081->1082,
success1070->1071, initfail2089->2088; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused268/1ignored; full gates, both replays and WASM pass.

B25-S27 preimplementation: unchanged predicate45/46 refuse constant arithmetic
positions, optionally using floor. Admit A[constant integer expression] only
with ASCII A, total expression<=256 bytes, at most6 integer tokens each0..100,
parenthesis depth<=8, operators +,-,*,div,mod and floor, and existing checked
constant-integer parser success yielding position1..1024. Its div must be exact;
mod retains the parser's nonnegative-domain restriction. At most6 small operands
keep intermediates below binary64's exact-integer boundary; no float/integer
semantic substitution outside that domain. Shared XPath still lowers/evaluates.
Pin precedence, grouping, floor, exact division/modulo, finite domain, empty
selection, selected1/2/3, views and controls. Exclude decimal/exponent/source/
variable arithmetic, nonintegral/zero division, excess depth/tokens, large
literals/results, wider node tests and tails. Stop after focused/full gates,
both3173 replays and WASM. Start1033/2504;26/30 complete.
ADR-0004: extract existing S16 number and S24 floor constant-position tests
unchanged from positions into private constant_position_tests before adding
this third related test. Same lexical depth/helpers; no production coupling.
This behavior-preserving extraction is not an additional semantic slice.

S27 old a[1+1] and a[floor(1+1)] exclusions moved to success tables under
this declared scope; adjacent out-of-scope controls remain. Focused new test
passed before full verification. Shared integer evaluator itself unchanged.

B25-S27 complete27/30: selected1033->1035 (+2), predicate45/46 exact. Initialized1082->1084,
success1071->1073, initfail2088->2086; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused269/1ignored; workspace2591 passed/105ignored; full
fmt/Clippy/test/doc/link/conformance/unsafe gates, both replays and WASM pass.
S27 verification first stopped on Clippy's doc-markdown rule in the extracted
test module, then newline formatting after its repair; corrected and reran all
gates. No semantic failure or scope expansion.

## B25 checkpoint after S27 (2026-11-05)

This continuation completed S25-S27: selected1031->1035 (+4), ordinary2504
byte-identical after each slice. Batch cumulative986->1035 (+49),27/30 complete.
No regressions or new mismatch dispositions; C01 closed; no provisional blocker.
Existing evaluation and resource accounting are unchanged. New admission only;
old exclusions were changed solely where the recorded slice explicitly admits
that behavior. Constant-position tests moved privately at the same lexical depth;
main position tests904 lines and constant-position tests200 lines.

Fresh ranking: .workbench/b25-s27-ranking.txt. idkey13's first refusal is count(div),
but its whole fixture also requires literal-key iteration. Predicate57 needs
counted descendant selection plus filtered iteration; predicate58 has several
attribute-comparison forms. Do not assume these are one-guard exact gains.
Inspect the strongest bounded witness and shared lowering before declaring S28.
Three slices remain authorized; no S28 scope or active process. All early-stop
rules remain; this checkpoint is not a maintainer-review boundary. Changes since
58d695ba remain uncommitted, including S18-S24. Public/default/profile-promotion
behavior and R0 remain unchanged.

B25-S28 preimplementation: unchanged predicate06/20 refuse named child predicates
comparing descendant::* to a string literal. Admit A[descendant::* =/!= plain
string] in either operand order, unqualified ASCII A, <=4096 bytes. Shared
XPath existential string comparison owns evaluation. Pin later-descendant
matches, self exclusion, empty sets, equality/inequality both possible, qualified
wildcard descendants, views, selected1/2/3, budgets/cancellation/reuse. Exclude
other axes/tests, variables/numeric operands, relational/compound predicates
and tails. Stop after focused/full gates, both3173 replays and WASM.
Start1035/2504;27/30 complete.

B25-S28 complete28/30: selected1035->1037 (+2), predicate06/20 exact. Initialized1084->1086,
success1073->1075, initfail2086->2084; other counters/refusals unchanged. Ordinary
byte-identical2504. Focused270/1ignored; full gates, both replays and WASM pass.

B25-S29 preimplementation: unchanged predicate05 refuses A[3=following-sibling::*].
Admit A[signed i32 =/!= following-sibling::*], either operand order, unqualified
ASCII A, <=4096 bytes. Shared numeric node-set existential comparison owns
conversion/evaluation. Pin later sibling matches, NaN-producing strings, signed
zero, empty sets, namespace wildcard, selected1/2/3, views and controls/reuse.
Exclude other axes/tests, decimal/exponent/plus/wide integers, variables,
relational/compound comparisons and tails. Stop after focused/full gates, both
3173 replays and WASM. Start1037/2504;28/30 complete.

## B25 early stop: C02 (2026-11-05)

S28 complete28/30: selected1035->1037 (+2), predicate06/20 exact; ordinary2504
byte-identical. Focused270/1ignored; workspace2592 passed/105ignored; full gates,
both corpus replays and WASM pass. Batch cumulative986->1037 (+51).

S29 blocked/incomplete: controlled numeric following-sibling inequality treats
invalid numeric text as false instead of comparing NaN. Candidate and failing
test withdrawn; patch/witness preserved. All473 source/script hashes match S28,
and restored focused270/1ignored passes. No new full replay or WASM claim for
S29. S30 not started. Provisional C02 requires maintainer disposition before
any further breadth; C01 remains closed and R0 stays9/9.
[C02 review and proposed bounded repair](evidence/b25-c02-numeric-predicate-review-2026-11-05.md).
No active process. Changes since58d695ba remain uncommitted.

## B25 C02 approved repair and S29 resumption (2026-11-05)

Maintainer approved the bounded repair. Three existing numeric predicate
consumers now use XPath numeric-string whitespace rules; invalid sibling/attribute
strings reach IEEE comparison as NaN. Missing nodes remain empty sets. These
consumers use caller-controlled string-value access. Focused NaN/whitespace,
operand-order, budget/cancellation/reuse tests pass. Full repository gates,
both conserved replays and WASM pass: selected1037 and ordinary2504 unchanged;
ordinary report byte-identical. C02 closed. Resume S29 exactly as declared above;
28/30 complete until its own replay. No new semantic scope or promotion.

S29 complete29/30: selected1038 (+1, predicate05); ordinary2504 byte-identical.
All repository gates, both conserved replays and WASM pass. Next unchanged
frontier predicate11 requires sibling/descendant node-set string equality.
Before declaring/admitting S30, run a shared-helper control-only witness: zero
string-value budget and cancellation at its first string-value charge. No
selected admission or broader string semantics are authorized by this probe.
Stop for review if the consumer bypasses invocation string-work control.

## B25 early stop: C03 (2026-11-05)

Completed29/30; selected1038 (+52 from986), ordinary2504 byte-identical. C02
approved repair closed; S29 complete with predicate05 exact. Focused271/1ignored,
workspace2595/105ignored, full repository/dual-corpus/WASM gates pass.
Next candidate predicate11's shared string equality returns a node with zero
string-value budget and never reaches cancellation armed at that string charge.
Control-only witness withdrawn; all474 source/script/catalog hashes match S29.
S30 not started/admitted. Provisional C03 triggers early maintainer review.
[C03 bounded repair proposal](evidence/b25-c03-string-predicate-control-review-2026-11-05.md);
[S29 and C02 closure](evidence/b25-s29-progress-2026-11-05.md).
R0 remains9/9; no promotion/default/public/architecture change.
Changes since58d695ba remain uncommitted.

C03 restoration verification: selected271 passed/1ignored, formatting and patch
context check pass; local Markdown links pass2207 files. No active process.

## B25 C03 approved repair (2026-11-05)

Maintainer approved the bounded control-only repair. Route both string-value
reads in sibling_descendant_string_equals through the caller's control. Keep
parser/admission, existential string semantics, traversal/operation charges,
ownership and public/default behavior unchanged. Pin both operand orders,
nested text, later pairs, empty strings/sets, namespace wildcard, numeric-looking
unequal strings, budgets and cancellation throughout traversal, then run both
conserved replays and full repository/WASM gates before separate S30 admission.
B25 remains29/30 until S30 completes.

## B25 S30 preimplementation scope (2026-11-05)

Approved C03 control repair passed focused tests, full repository gates, both
3173-case replays and WASM. Selected1038/ordinary2504 unchanged; ordinary report
byte-identical. Shared runtime diagnostic integration will also be pinned below.

Unchanged Lotus predicate11 first refuses a[following-sibling::*=descendant::*].
Admit only A[following-sibling::* = descendant::*] and reversed operands, ASCII
unqualified A, expression length<=4096, through existing shared predicate lowering.
Pin existential later-pair string equality, empty sets/strings, nested text,
namespace wildcard, numeric-looking unequal strings, selected declared1/2/3,
preserve/strip views, controlled traversal/string work/operations/result creation,
provenance, cancellation and reuse. Exclude inequality/relational/compound
comparisons, other axes/tests, variables, wildcard/qualified outer names and tails.
Stop after focused tests, full verification, both conserved replays and WASM;
then return at30/30 for batch review. Start1038/2504,29/30 complete. No promotion,
default/API/authority/ownership change or adjacent string-family expansion.

## B25 completion: 30/30 (2026-11-05)

C03 approved control repair closed: both shared string-value reads use invocation
control; independent full gates/dual replay/WASM pass with no corpus movement.
S30 completes the declared sibling/descendant equality admission: predicate11
exact, selected1038->1039. B25 total986->1039 (+53), ordinary2504 byte-identical.
Focused272 passed/1ignored; workspace2597 passed/105ignored; all verification,
both conserved replays and WASM pass. C01/C02/C03 closed; no provisional blocker.
Control diagnostics retain existing request/domain identity and location=None;
S30 checks exact parity with an existing numeric-predicate control reference.

**Stop at30/30 for maintainer review; next batch not started.**
[Completion review](evidence/b25-completion-review-2026-11-05.md),
[C03/S30 evidence](evidence/b25-s30-progress-2026-11-05.md). R0 remains9/9; no
promotion/default/public/authority change. Changes remain uncommitted since58d695ba.
No active test process.

## Live B26 register (2026-11-05)

Maintainer accepted B25 and authorized continuation under the30-slice interval.
B25 committed as a3668428. Start selected1039/3173, ordinary2504/3173.
Completed0/30; R0 remains9/9. All early-stop and per-slice gates remain.
Fresh B25-final ranking prioritizes existing value/iteration consumers, not
continued predicate expansion. No next promotion/default/public change.

B26-S1 preimplementation: unchanged idkey13 first refuses count(div). Admit only
count(A), A an unqualified ASCII child name, <=4096 bytes, through existing shared
count/path semantics. Pin zero/multiple children, namespace exclusion, context
changes, declared1/2/3, views, traversal/result limits, cancellation and reuse.
Exclude multi-step/rooted/descendant/qualified/attribute paths, predicates,
variables, conversions and arithmetic. Existing separately admitted forms remain
unchanged. Stop after focused/full verification, both3173 replays and WASM.
The fixture later uses key iteration: next-refusal movement is an acceptable
closure of this named blocker; do not silently include that iteration in S1.

B26-S1 complete1/30: selected1039/ordinary2504 unchanged, ordinary byte-identical.
No counter movement or regression. idkey13 advances from count(div) to literal
key for-each selection; the named count blocker is closed. Focused273/1ignored,
workspace2598/105ignored; full gates, both conserved replays and WASM pass.

B26-S2 preimplementation: unchanged idkey13 now refuses key('mykey','Expressions')
for-each; copy40 independently has the same literal-key iteration frontier. Admit
only key(literal unqualified ASCII name, literal string value), <=4096 bytes,
in the existing for-each body path. Shared XSLT1 key lookup/indexing and selected
body compilation remain owners. Pin ordered multiple hits, duplicate key values,
empty/missing values, context position/size, focus/document confinement, declared
1/2/3, views, source reuse, budgets and cancellation. Exclude dynamic/qualified
key names, dynamic/node-set values, suffixes/predicates/unions, sort, new key
declarations or copy/construction breadth. Stop after focused/full gates, both
3173 replays and WASM; do not follow copy40 into construction. Start1039/2504.

B26-S2 complete2/30: selected1039->1041 (+2), idkey13 and Microsoft
Keys_PositionLastTest1 exact. copy40 advances to xsl:copy; construction stays
guarded. Initialized1088->1090, success1077->1079, initfail2082->2080; no other
counter movement/regression. Ordinary2504 byte-identical. Focused274/1ignored,
workspace2599/105ignored; full gates, both conserved replays and WASM pass.
Literal iteration uses the existing shared literal-key compiler directly from
the selected key owner, as existing selected key value lookup already does; the
general parser's local-version key gate and explicit ID policy input are unchanged.
The old ID test's now-admitted literal-key exclusion was replaced with dynamic
key-value exclusion, covered positively by S2's new test.

B26-S3 preimplementation: unchanged variable57/58/59 refuse count(a/text()),
count(a-set/a/text()) and count(a/comment()). Admit count of a relative path of
unqualified ASCII child names ending text() or comment(), <=4096 bytes, using
existing shared path count. Pin multiple parents, actual node cardinality, empty
sets, namespace exclusion, text/comment/PI distinctions, preserve/strip views,
declared1/2/3, controls and reuse. Exclude rooted/descendant/wildcard/qualified
paths, predicates, attributes, variables, PI/node() terminal tests and arithmetic.
Do not follow these fixtures into later parameter/variable guards. Stop after
focused/full gates, both3173 replays and WASM. Start1041/2504,2/30 complete.

B26-S3 complete3/30: selected1041/ordinary2504 unchanged; ordinary byte-identical.
variable57/58/59 advance beyond their text/comment counts to later guards. No
other frontier/counter movement, no regression. Focused275/1ignored, workspace
2600/105ignored; full gates, both3173 replays and WASM pass. Three named count
blockers closed; no parameter/variable breadth included.

B26-S4 preimplementation: unchanged predicate57 refuses count(//tr), Microsoft
Miscellaneous__84424 refuses count(//*). Admit only count(//A) or count(//*),
ASCII unqualified A, <=4096 bytes, through shared rooted-descendant path count.
Pin document-root scope from nested context, self/root inclusion according to
// selection, namespace wildcard versus unqualified name, empty sets, views,
declared1/2/3, no string atomization, budget/cancellation/reuse. Exclude predicates,
qualified names, extra steps, variables, relative descendants and explicit axes.
Do not follow these fixtures into their later current()/count predicates. Stop
after focused/full verification, both3173 replays and WASM. Start1041/2504.

B26-S4 complete4/30: selected1041/ordinary2504 unchanged, ordinary byte-identical.
predicate57 and Microsoft Miscellaneous__84424 advance past descendant counts
to their later explicit predicate guards; no other movement/regression. Focused
276/1ignored, workspace2601/105ignored; full gates, both replays and WASM pass.
Earlier exclusion examples now admitted were replaced with still-excluded
predicates/extra steps, preserving no-baseline-fallback tests.

B26 session checkpoint: **4/30 complete**, cumulative1039->1041 (+2), ordinary2504.
No active slice/process, no provisional blocker, no review needed yet. No
unproductive zero-gain streak: S3/S4 each closed named count blockers. Next S5
requires fresh frontier selection and recorded scope, not automatic continuation
into construction/parameter/complex-predicate families.
[Progress and all four source/report identities](evidence/b26-progress-2026-11-05.md).
B25 committeda3668428; B26 changes uncommitted. Continue within existing authority.

B26-S5 preimplementation (2026-11-05): fresh S4 ranking identifies unchanged
predicate26/27/28 for-each selections comparing following-sibling::* with a
signed i32 using = or !=. Admit exactly the existing value-selection eligibility
family in for-each, both operand orders, unqualified ASCII outer child name and
<=4096 bytes. Reuse the existing shared numeric predicate/C02 control repair.
Pin document order, filtered position/last, focus restoration, NaN/empty sets,
namespace wildcard, signed zero/negative values, declared1/2/3, views, budgets,
cancellation and reuse. Exclude relational/compound operators, other axes/tests,
non-i32 numbers, variables, suffixes and sorting. Stop after focused/full gates,
both conserved replays and WASM. Start1041/2504,4/30 complete.

B26-S5 complete5/30: selected1041->1044 (+3), predicate26/27/28 exact.
Initialized1090->1093, success1079->1082, initfail2080->2077; no other counter
or frontier movement/regression. Ordinary2504 byte-identical. Focused277/1ignored;
workspace2602/105ignored; full gates, both conserved replays and WASM pass.

B26-S6 preimplementation: unchanged predicate09 and29-35 require relational
following-sibling::* / signed-i32 comparisons in for-each. Admit <, <=, >, >=
in either operand order, same ASCII named-child/4096-byte envelope. Keep value
selection's existing equality-only envelope unchanged. Shared numeric parser,
comparison and C02 control owner remain authoritative. Pin reversal, existential
matching, NaN/empty sets, signed zero/negative values, filtered order/position/last,
focus restoration, selected1/2/3, views and controls. Exclude non-i32 operands,
other axes/tests, compounds, variables and tails. Stop after focused/full gates,
both3173 replays and WASM. Start1044/2504,5/30 complete.

B26-S6 complete6/30: selected1044->1052 (+8), predicate09 and29-35 exact.
Initialized1093->1101, success1082->1090, initfail2077->2069; no other movement
or regression. Ordinary2504 byte-identical. Focused278/1ignored; workspace
2603/105ignored; full gates, both conserved replays and WASM pass.

B26-S7 preimplementation: unchanged predicate23/24/25 refuse Boolean
following-sibling existence predicates in for-each. Admit exactly the four
existing value-selection forms (true()=following-sibling::*, its reverse,
false()!=following-sibling::*, its reverse), within named ASCII child selection
and4096 bytes. Reuse shared selection/evaluation; no new Boolean evaluator.
Pin empty/nonempty element sets independent of string value, namespace wildcard,
non-element siblings, filtered position/last, focus restoration, declared1/2/3,
views, budgets/cancellation/reuse. Exclude complementary Boolean forms, named
sibling tests, other axes, compounds, variables and suffixes. Stop after focused/
full gates, both3173 replays and WASM. Start1052/2504,6/30 complete.

B26-S7 complete7/30: selected1052->1055 (+3), predicate23/24/25 exact.
Initialized1101->1104, success1090->1093, initfail2069->2066; no other movement
or regression. Ordinary2504 byte-identical. Focused279/1ignored, workspace
2604/105ignored; full gates, both conserved replays and WASM pass.
The initial generic-parser wiring failed declared2/3 because it still uses local
version for this normalization. The final narrowly admitted Boolean family calls
the existing shared XSLT1.0 path parser directly under selected graph policy;
ordinary parser behavior and the explicit ID-only compatibility input are unchanged.

B26 checkpoint: **7/30 complete**, cumulative1039->1055 (+16), ordinary2504.
No active slice/process or provisional blocker; no maintainer review needed.
Re-rank the latest selected trace before S8; do not automatically expand Boolean
forms, descendant predicates, constructors or node-valued parameter ownership.
B26 changes remain uncommitted after a3668428. Carry7/30 across sessions.
[Progress and reproducible identities](evidence/b26-progress-2026-11-05.md).

B26-S8 preimplementation: fresh S7 ranking identifies unchanged select15/16
at explicit child::sub / child :: sub iteration. Admit one explicit child axis
and one ASCII unqualified name, XML whitespace around the separator/name,
<=4096 bytes, through the existing shared selected-legacy path parser. Exclude
wildcards, node tests, qualified names, predicates, other axes and multi-step
paths. Pin namespace exclusion, document order, position/last, empty selection,
focus restoration, declared1/2/3, views, budgets/cancellation/reuse. Stop after
focused/full gates, both3173 replays and WASM. Start1055/2504,7/30 complete.

B26-S8 complete8/30: selected1055->1057 (+2), select15/16 exact.
Initialized1104->1106, success1093->1095, initfail2066->2064; no other movement
or regression. Ordinary2504 byte-identical. Focused280/1ignored, workspace
2605/105ignored; full gates, both replays and WASM pass.

B26-S9 preimplementation: unchanged position65 refuses a[3-2] iteration.
Reuse exactly bounded_constant_position's existing value eligibility in iteration:
ASCII named child, <=256 bytes, <=8 nesting, <=6 numeric literals each<=100,
existing permitted arithmetic/floor tokens, final integer position1..1024.
Use shared selected-legacy path parser, not a second constant evaluator.
Pin selected position and filtered position/last, namespace exclusion, empty
sets/out-of-range positions, declared1/2/3, views, budgets/cancellation/reuse.
Exclude variables, source-dependent expressions, general functions, broader
numeric grammar, suffixes, wildcard/qualified names. Stop after focused/full
gates, both3173 replays and WASM. Start1057/2504,8/30 complete.

B26-S9 complete9/30: selected1057->1058 (+1), position65 exact.
Initialized1106->1107, success1095->1096, initfail2064->2063; no other movement
or regression. Ordinary2504 byte-identical. Focused281/1ignored, workspace
2606/105ignored; full gates, both replays and WASM pass. Fractional intermediate
division remains excluded; an obsolete a[3-2] rejection witness now uses101-99.

B26-S10 preimplementation: unchanged select73 refuses child::node() iteration.
Admit explicit child axis with canonical node(), text(), comment() or
processing-instruction() tests, XML whitespace around separator/test, <=4096
bytes. Reuse shared selected-legacy path parser and existing mixed-node iteration.
Pin node-kind discrimination, document order, string values, filtered position/
last, restored focus, preserve/strip visibility, declared1/2/3 and controls.
Exclude named PI tests, predicates, multi-step paths, other axes and copying.
Stop after focused/full gates, both3173 replays and WASM. Start1058/2504,9/30.

B26-S10 complete10/30: selected1058->1059 (+1), select73 exact.
Initialized1107->1108, success1096->1097, initfail2063->2062; direct-DTD-frontier
case count108->109 as select73 reaches the existing harness DTD path. No DTD
mechanism/authority changed. No other movement/regression; ordinary2504
byte-identical. Focused282/1ignored, workspace2607/105ignored; full repository
gates, both conserved replays and WASM pass.

B26 checkpoint: **10/30 complete**, cumulative1039->1059 (+20), ordinary2504.
This session S8-S10 gained4 exact cases. No active slice/process or provisional
blocker. This is a continuation checkpoint, not a review/reset of batch count.
Re-rank S10 trace before S11; preserve the30-slice ceiling and early-stop rules.
No copying, sorting, broader predicate, ownership or public/default changes.
B26 remains uncommitted after a3668428. Continue without routine approval.

B26-S11 preimplementation: fresh S10 ranking identifies unchanged select12 at
doc//Q iteration. Admit exactly A//B with two ASCII unqualified names and <=4096
bytes, using the shared selected-legacy path parser. Pin subtree confinement,
descendant self exclusion, document order/deduplication, namespace exclusion,
filtered position/last and restored focus, selected1/2/3, views and controls.
Exclude predicates, wildcards, qualified names, variables, extra steps and rooted
paths. Stop after focused/full gates, both3173 replays and WASM. Start1059/2504,
10/30 complete. No construction or ownership expansion.

B26-S11 complete11/30: selected1059->1060 (+1), select12 exact.
Initialized1108->1109, success1097->1098, initfail2062->2061; no other movement
or regression. Ordinary2504 byte-identical. Focused283/1ignored, workspace
2608/105ignored; all gates, both replays and WASM pass. Prior a//b rejection
witness replaced with a//b/c; positive admitted semantics are independently tested.

B26-S12 preimplementation: unchanged select61/63 refuse rooted named-descendant
unions in iteration. Admit2..8 alternatives of //ASCII-name, <=4096 bytes,
XML whitespace around alternatives only. Reuse shared PathUnion compiler/runtime,
single effective source only. Pin document order independent of branch order,
deduplication, root inclusion, empty results, namespace exclusion, filtered
position/last, restored focus, declared1/2/3, views, budgets/cancellation/reuse.
Exclude variables, relative/mixed axes, predicates, wildcards, qualified names,
suffixes and cross-document values. Do not follow select61 into dispatch guards.
Stop after focused/full gates, both3173 replays and WASM. Start1060/2504,11/30.

B26-S12 complete12/30: selected1060->1061 (+1), select63 exact.
Initialized1109->1110, success1098->1099, initfail2061->2060. select61 advances
to self-axis dispatch union; Microsoft Number__84684 advances to later attribute
guard. No other movement/regression; ordinary2504 byte-identical. Focused284/
1ignored, workspace2609/105ignored; all gates, both replays and WASM pass.
Old //a|//b rejection witness replaced with //a|//b[1].

B26-S13 preimplementation: unchanged predicate07/08 refuse a[0<true()] and
a['3.5'<4] iteration. Admit named ASCII child with one bounded literal ordered
comparison recognized by existing fold_xpath10_ordered_literal_comparison,
<=256 bytes. Reuse shared selected-legacy path normalization/evaluator; eligibility
only calls the existing fold to identify its unchanged supported grammar.
Pin true/false conversions, numeric string versus lexical order, NaN, both operand
orders, empty sets, filtered position/last, declared1/2/3, views and controls.
Exclude chained comparisons, source/variable operands, compounds, suffixes,
wildcards and broader functions. Stop after focused/full gates, both3173 replays
and WASM. Start1061/2504,12/30 complete.

B26-S13 complete13/30: selected1061->1063 (+2), predicate07/08 exact.
Initialized1110->1112, success1099->1101, initfail2060->2058; no other movement
or regression. Ordinary2504 byte-identical. Focused285/1ignored, workspace
2610/105ignored; all repository gates, both conserved replays and WASM pass.

B26 checkpoint: **13/30 complete**, cumulative1039->1063 (+24), ordinary2504.
S11-S13 gained4 exact cases, with two later-guard advances in S12. No active
slice/process, provisional blocker or new approval requirement. Re-rank S13
trace before declaring S14; chained comparisons and subsequent dispatch/number
attributes remain unadmitted by this work. Carry13/30 across sessions. B26
remains uncommitted after a3668428; all early-stop rules remain in force.

B26-S14 preimplementation: fresh S13 ranking retains predicate10/36 at
three-literal ordered comparison chains in named child iteration. Admit exactly
the existing fold_xpath10_chained_ordered_literal_comparison family, <=256 bytes,
ASCII child name; shared selected-legacy path parser remains semantic owner.
Pin left association with Boolean-to-number conversion (not pairwise chain
conjunction), true/false results, string/Boolean literal conversion, NaN, filtered
position/last, namespace exclusion, empty sets, declared1/2/3, views and controls.
Exclude four-operand chains, variables/source operands, compounds and suffixes.
Stop after focused/full gates, both3173 replays and WASM. Start1063/2504,13/30.

B26-S14 complete14/30: selected1063->1066 (+3), predicate10/36 and Microsoft
Miscellaneous_Bug74174 exact. Initialized1112->1115, success1101->1104,
initfail2058->2055; no other movement/regression. Ordinary2504 byte-identical.
Focused286/1ignored, workspace2611/105ignored; all gates, both replays/WASM pass.

B26-S15 preimplementation: select61 now refuses self::child1|self::child2 dispatch.
Admit2..8 named self-axis alternatives, <=4096 bytes, ASCII unqualified names,
XML whitespace around alternatives. Reuse shared PathUnion and template dispatch;
no new ownership or ordering semantics. Pin current-node selection, duplicate
removal, empty results, namespace exclusion, named-mode dispatch, caller focus,
position/last, selected1/2/3, views, budgets/cancellation/reuse. Exclude mixed axes,
variables, wildcards, predicates, qualified names and tails. Stop after focused/
full gates, both3173 replays and WASM. Start1066/2504,14/30 complete.

B26-S15 complete15/30: selected1066->1067 (+1), select61 exact.
Initialized1115->1116, success1104->1105, initfail2055->2054; no other movement
or regression. Ordinary2504 byte-identical. Focused287/1ignored, workspace
2612/105ignored; all repository gates, both conserved replays and WASM pass.

B26 checkpoint: **15/30 complete**, cumulative1039->1067 (+28), ordinary2504.
S14-S15 gained4 exact cases. No active slice/process or provisional blocker.
This checkpoint does not reset the counter or require routine approval. Re-rank
S15 trace before S16. Attribute iteration's select69 also needs sorting; it was
inspected but not admitted. No sorting/construction/ownership breadth was added.
B26 remains uncommitted after a3668428; carry15/30 and all early-stop rules.

B26-S16 preimplementation: fresh S15 ranking retains predicate17 at a[not(@*)]
iteration. Admit ASCII named child with exact not(@*) predicate, <=4096 bytes,
using the shared path evaluator. Pin absence versus empty-valued/namespaced
attributes, namespace declarations not being attributes, filtered order/position/
last, restored focus, empty selection, selected1/2/3, views, budgets/cancellation/
reuse. Exclude named-attribute not predicates, compounds, wildcards, suffixes and
construction. Stop after focused/full gates, both3173 replays and WASM.
Start1067/2504,15/30 complete.

B26-S16 complete16/30: selected1067->1068 (+1), predicate17 exact.
Initialized1116->1117, success1105->1106, initfail2054->2053; no other movement
or regression. Ordinary2504 byte-identical. Focused288/1ignored, workspace
2613/105ignored; full repository gates, both3173 replays and WASM pass.

B26-S17 preimplementation: unchanged predicate58 refuses count(a[@ex]). Admit
only count(A[@B]) with ASCII unqualified child/attribute names, <=4096 bytes,
optional XML whitespace immediately inside count parentheses. Reuse shared
count/path evaluator. Pin presence despite empty/zero values, missing attributes,
namespace exclusion, immediate-child scope, empty count, views, selected1/2/3,
budgets/cancellation/reuse and zero string-atomization work. Exclude equality,
string-length, not, compounds, qualified names, wildcards, extra steps and
arithmetic wrappers. Do not follow predicate58 into its next predicate. Stop
after focused/full gates, both3173 replays and WASM. Start1068/2504,16/30.

B26-S17 complete17/30: selected1068/ordinary2504 unchanged; ordinary report
byte-identical. predicate58 advances from count(a[@ex]) to count(a[@ex='']);
no other frontier/counter change or regression. Named presence-count blocker
closed; no claim of exact-case gain. Focused289/1ignored, workspace2614/105ignored;
all gates, both conserved replays and WASM pass.

B26 checkpoint: **17/30 complete**, cumulative1039->1068 (+29), ordinary2504.
S16-S17 gained1 exact case and closed the named filtered-count blocker. No active
slice/process or provisional blocker; no unproductive zero-gain streak. Re-rank
S17 trace before S18; equality/length/negation count predicates remain guarded.
Carry17/30 and all early-stop rules; no routine approval needed. B26 remains
uncommitted after a3668428. This is a checkpoint, not a batch review/reset.

B26-C01 provisional blocker (2026-11-05): fresh S17 ranking prompted inspection
of descendant string predicates before any S18 admission. Existing shared
comparator uses unbounded string_value; a nonmatching selected value expression
succeeds with zero XdmStringValueNode budget (consumed0, XPathNodeVisit6).
Temporary expected-failure witness reproduced it; source restored byte-for-byte,
all477 S17 hashes match. No production repair or new breadth was made.
**B26 held17/30 for maintainer review**, selected1068/ordinary2504 unchanged.
C01 is outside the slice denominator. Proposed repair: route only this comparator
through existing string_value_controlled, add exact/one-less/zero and cancellation/
recovery tests, then full dual-profile/WASM gates. No new architecture/AR/ADR.
[Evidence and concrete repair scope](evidence/b26-c01-descendant-string-control-review-2026-11-05.md).
The resource-control early-stop rule overrides routine autonomy until disposition.


2026-11-06 maintainer disposition: B26-C01 bounded repair approved. Implement only
the recorded controlled-accessor repair and regressions, then run full gates,
both conserved profiles and WASM before closing C01 and resuming S18. Count17/30.


2026-11-06 C01 closed: [repair evidence](evidence/b26-c01-repair-2026-11-06.md).
All gates, both conserved replays and WASM pass; counters/refusals unchanged.
B26 remains17/30; no open provisional blocker.

S18 declared before implementation: fresh post-repair ranking retains unchanged
predicate21/22 at named-child descendant-string comparison iteration. Admit only
existing <=4096-byte named child predicates comparing descendant::* with a plain
string literal using = or != in either order. Reuse the existing admission helper,
selected legacy path parser and repaired shared evaluator. Exclude named descendant
tests, numeric/variable operands, Boolean composition, chained paths, construction,
new ownership and broader dispatch/copy support. Stop on focused controls and full
dual replay/WASM evidence, or any early trigger. No adjacent expansion.


S18 complete18/30 (2026-11-06): selected1068->1070, predicate21/22 exact.
Initialization failures2053->2051; successes1106->1108. No regression or other
first-refusal changes; ordinary report byte-identical2504. Focused291/1 ignored,
full verification, both replays and WASM passed. C01 closed.
[Selected report](evidence/b26-s18-selected-report-2026-11-06.txt),
[ordinary report](evidence/b26-s18-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s18-run-identity-2026-11-06.json).

S19 declared before implementation: fresh unchanged predicate58 first refuses
count(a[@ex='']). Admit only count around the existing child_attribute_equality
selection: unqualified named child and attribute, quoted literal equality,
<=4096 bytes and optional XML space around the inner selection. Reuse shared
count lowering and attribute predicate semantics. Exclude inequality, negation,
string-length predicates, wildcard/namespaced names, composition, other functions
and construction. Stop after focused controls, full dual replay and WASM; later
predicate58 guards remain explicit and are not included merely to finish the case.


S19 complete19/30: selected1070/ordinary2504 unchanged, ordinary byte-identical.
Only predicate58 refusal advances from attribute-equality count to attribute
string-length count. Named blocker closed; no regression. Focused292/1 ignored,
full verification, both conserved replays and WASM pass.
[Selected](evidence/b26-s19-selected-report-2026-11-06.txt),
[ordinary](evidence/b26-s19-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s19-run-identity-2026-11-06.json).

S20 declared: unchanged predicate58 now first refuses count(a[string-length(@ex)=0]).
Admit count of an unqualified named child filtered by string-length of an
unqualified named attribute equal to a decimal integer0..1024, either operand
order, <=4096 bytes. Reuse shared attribute-string-length predicate and count.
Exclude inequalities, other functions, negative/fractional lengths, namespaces,
wildcards, Boolean/negated predicates, suffix paths and construction. Missing
attributes convert to empty strings for this function, unlike direct equality.
Pin Unicode scalar counting, missing/empty distinction, controls and reuse.
Stop after focused gates and full dual replay/WASM; no automatic expansion.


S20 complete20/30 (2026-11-06): selected1070/ordinary2504 unchanged; ordinary
byte-identical. Only predicate58 advances to count(a[@ex!='']); the declared
string-length equality guard is closed. No regressions or other disposition
changes. Focused293 passed/1 ignored; workspace2618 passed/105 ignored; full
verification, both conserved replays and WASM pass. C01 stays closed.
[Selected](evidence/b26-s20-selected-report-2026-11-06.txt),
[ordinary](evidence/b26-s20-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s20-run-identity-2026-11-06.json).

Current checkpoint: B26 complete20/30, selected1039->1070 (+31), ordinary2504.
S18 gained2; S19/S20 each closed a named first-refusal guard without exact gain.
No unresolved provisional blocker; no review trigger. S21 not declared or started.
Next: re-rank S20 value/iteration refusals; count attribute inequality is a named
candidate, not permission to widen all predicate58 expressions together.
Carry20/30 across sessions; review at30 or an earlier trigger. R0 remains9/9.
[Continuation evidence](evidence/b26-continuation-2026-11-06.md).


S21 declared2026-11-06: fresh S20 ranking confirms unchanged predicate58 first
refuses count(a[@ex!='']). Admit only count over an unqualified named child
filtered by an unqualified named attribute != a quoted string literal, <=4096
bytes. Reuse shared attribute_not_equal and count lowering. Exclude reversed
operands, negation, relational comparisons, compound predicates, namespaces,
wildcards, other functions and path suffixes. Pin absent versus empty attributes,
Unicode payloads, exact/one-less limits, cancellation, reuse and zero element
string-value work. Stop after full dual replay/WASM; no automatic widening.


S21 complete21/30: selected1070/ordinary2504 unchanged; ordinary byte-identical.
Only predicate58 moves to count(a[string-length(@ex)>0]); attribute inequality
count guard closed. Focused294/1 ignored; workspace2619/105 ignored; all gates,
both conserved replays and WASM pass. No regression or open blocker.
[Selected](evidence/b26-s21-selected-report-2026-11-06.txt),
[ordinary](evidence/b26-s21-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s21-run-identity-2026-11-06.json).

S22 declared: fresh S21 ranking confirms predicate58's length-greater-than count.
Extend only the existing count(A[string-length(@B)=N]) admission to the forward
operator > with the same unqualified names, decimal N0..1024 and4096-byte bound.
Shared attribute-string-length comparator/count remain authoritative. Exclude
reversed relational operands, >=/<, negative/fractional lengths, negation,
variables, broader paths and construction. Pin empty/missing values, Unicode
scalar length and exact/one-less traversal/operation/result controls. Stop after
full dual replay/WASM and classify the next refusal independently.


S22 complete22/30: selected1070/ordinary2504 unchanged; ordinary byte-identical.
Only predicate58 advances to count(a[not(@ex)]). Length-relation guard closed;
no regression. Focused295/1 ignored; workspace2620/105 ignored; full verification,
both conserved replays and WASM pass.
[Selected](evidence/b26-s22-selected-report-2026-11-06.txt),
[ordinary](evidence/b26-s22-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s22-run-identity-2026-11-06.json).

S23 declared: unchanged predicate58 now refuses count(a[not(@ex)]); the same
unchanged fixture also uses single negation of named-attribute literal equality
and attribute-string-length equality. Admit one not layer over only those three
already-admitted count predicate families. Preserve4096-byte expression limit,
unqualified names and length0..1024. A bounded lexical positive-form reconstruction
may reuse the existing admission recognizers; actual unmodified XPath is lowered
and evaluated through shared Not semantics. No evaluator or expression rewriting.
Exclude nested not, and/or, inequality/relation negation, wildcard/namespace names,
other functions and suffix paths. Pin missing versus empty behavior and that
not(@x='') differs from @x!=''; controls/cancellation/reuse and full dual replay/
WASM are required. Stop when this declared single-negation objective is complete.


S23 complete23/30: selected1070->1071, predicate58 exact. Initialized1119->1120,
execution successes1108->1109, initial failures2051->2050; no other trace changes.
Ordinary2504 byte-identical. Focused296/1 ignored; workspace2621/105 ignored;
full verification, both conserved replays and WASM pass. No open blocker.
[Selected](evidence/b26-s23-selected-report-2026-11-06.txt),
[ordinary](evidence/b26-s23-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s23-run-identity-2026-11-06.json).

S24 declared: fresh S23 ranking confirms unchanged select21 at div +3. Admit only
one unqualified named child plus one signed32-bit integer literal, either order,
<=4096 bytes, no unary plus on the literal. Shared selected numeric compiler and
runtime own first-node conversion, NaN and addition. Exclude wildcard/attribute/
namespaced/compound paths, fractional literals, other operators, chains and
variables. Pin keyword-looking names, multiple nodes, invalid/missing source,
nested text and namespace exclusion, budgets/cancellation/reuse across declared
versions. Stop on full dual replay/WASM or an early trigger.

S24 verification note: full suite exposed an obsolete unsupported-expression
witness12 + item in the forward-deferral guard test. This is within the declared
addition scope, not a changed error-timing rule. Replace that witness with still-
excluded12 + item/@value; preserve all assertions and re-run all gates. Focused
execution already pins admitted addition under declared1/2/3 versions.


S24 complete24/30: selected1071->1072, select21 exact. Initialized1120->1121,
successes1109->1110, initial failures2050->2049. No other trace/counter changes;
ordinary2504 report byte-identical. Focused297/1 ignored; workspace2622/105 ignored;
all repository gates, both conserved replays and WASM pass. No open blocker.
[Selected](evidence/b26-s24-selected-report-2026-11-06.txt),
[ordinary](evidence/b26-s24-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s24-run-identity-2026-11-06.json).

Current checkpoint24/30: B26 selected1039->1072 (+33), ordinary2504 unchanged.
This continuation S21-S24 gained2 exact (predicate58, select21); S21/S22 closed
named intermediate guards. No unexplained regressions or early review trigger.
No process active. S25 not declared/started; fresh S24 ranking records select22
at * +3 as one possible next bounded candidate. Re-rank before choosing; wildcard
addition is not silently covered by S24. Carry24/30, review at30 or early trigger.
R0 stays9/9, C01 closed, no public/default/profile claim change. Work uncommitted.


S25 declared2026-11-06: fresh S24 replay confirms unchanged select22 at * +3.
Extend only child/integer addition to wildcard child * on either side of one
signed32-bit literal. Preserve4096-byte bound and no unary plus. Reuse shared
numeric path selection/conversion/addition. Exclude attributes, namespace tests,
compound paths, fractional literals, multiplication and chains. Pin first-child
order, namespace wildcard coverage, non-element exclusion, empty/invalid source,
limits/cancellation and reuse. Stop on full dual replay/WASM or early trigger.


S25 complete25/30: selected1072->1073, select22 exact; initialized1122,
successes1111, initial failures2048. No other trace/counter change; ordinary2504
byte-identical. Focused298/1 ignored; workspace2623/105 ignored; all gates,
both replays and WASM pass. No blocker.
[Selected](evidence/b26-s25-selected-report-2026-11-06.txt),
[ordinary](evidence/b26-s25-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s25-run-identity-2026-11-06.json).

S26 declared: fresh S25 replay confirms select23/24 at @div - 5 / @div -5.
Admit one unqualified named attribute minus one signed32-bit integer, <=4096
bytes, no unary plus/parentheses. Existing shared arithmetic splitter decides
operator boundaries; preserve hyphenated attribute names. Exclude reversed
operands, wildcard/namespaced attributes, compound paths, fractional literals,
other operators/chains/variables. Shared conversion/arithmetic and controls remain
unchanged. Pin keyword-looking and hyphenated names, missing/invalid values,
limits/cancellation/reuse; stop after full dual replay/WASM or early trigger.


S26 complete26/30: selected1073->1075, select23/24 exact; initialized1124,
successes1113, initial failures2046. No other trace/counter change; ordinary2504
byte-identical. Focused299/1 ignored; workspace2624/105 ignored; full verification,
both replays and WASM pass. No blocker.
[Selected](evidence/b26-s26-selected-report-2026-11-06.txt),
[ordinary](evidence/b26-s26-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s26-run-identity-2026-11-06.json).

S27 declared: fresh S26 confirms select26 at @*-5. Extend only the attribute-left
integer subtraction family to wildcard @*, with unchanged signed32-bit/4096-byte
bounds and shared lexical splitting. Namespace bindings are not attributes;
preserve the shared attribute-order choice without promising normative ordering.
Exclude reverse subtraction, namespace-specific wildcard tests, paths, other
operators, fractions and chains. Pin empty/invalid attributes, namespace matching,
budgets/cancellation/reuse. Stop after full dual replay/WASM or early trigger.


S27 complete27/30: selected1075->1076, select26 exact; initialized1125,
successes1114, initial failures2045. No other trace/counter change; ordinary2504
byte-identical. Focused300/1 ignored; workspace2625/105 ignored; full verification,
both replays and WASM pass. No blocker.
[Selected](evidence/b26-s27-selected-report-2026-11-06.txt),
[ordinary](evidence/b26-s27-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s27-run-identity-2026-11-06.json).

S28 declared: fresh S27 ranking confirms select33/34 at16-div and25-*.
Admit one signed32-bit integer minus one unqualified named/wildcard child,
<=4096 bytes, no unary plus or parentheses. Shared splitting/conversion/arithmetic
remain authoritative. Exclude attribute/namespace/compound paths, fractional
literals, other operators and chains. Pin keyword names, first-child conversion,
missing/invalid sources, limits/cancellation/reuse; stop after dual replay/WASM.

ADR-0004 cohesion review: arithmetic tests reached1004 lines after S27. Extract
the four recent B26 literal/node-operand tests into a private literal_operand_tests
module under source_arithmetic_tests/. Retain helpers in the parent; only sibling
source_numbers references gain one qualification level. No production boundary or
new corpus scope; full gates after extraction. value_admission remains a cohesive
private lexical admission owner below2000 lines, with no runtime evaluator.

S28 focused-test correction:16-div-2 is correctly16 minus child named div-2,
not a two-operation chain. Pin it as positive with a div-2 source child and use
16-div -2 as the excluded chain. Shared parser behavior stays unchanged.


S28 complete28/30: selected1076->1078, select33/34 exact; initialized1127,
successes1116, initial failures2043. No other trace/counter changes; ordinary2504
byte-identical. Focused301/1 ignored; workspace2626/105 ignored; full verification,
both replays and WASM pass. Test extraction leaves parent674/private module416
lines, same helpers and no new production dependency. No blocker.
[Selected](evidence/b26-s28-selected-report-2026-11-06.txt),
[ordinary](evidence/b26-s28-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s28-run-identity-2026-11-06.json).

S29 declared: fresh S28 confirms select35 at54 div*. Admit one signed32-bit
integer divided by one named/wildcard child, <=4096 bytes, no unary plus or
parentheses. Existing arithmetic splitter and selected shared numeric evaluator
own conversion and division, including zero/NaN outcomes. Exclude reversed
operands, attribute/namespace/compound paths, fractions, modulo and chains.
Pin first-node conversion, finite/nonfinite division, empty/invalid source,
controls/cancellation/reuse. Stop on parity defect or full dual replay/WASM.


S29 complete29/30: selected1078->1079, select35 exact; initialized1128,
successes1117, initial failures2042. No other trace/counter changes; ordinary2504
byte-identical. Focused302/1 ignored; workspace2627/105 ignored; full verification,
both replays and WASM pass. No blocker.
[Selected](evidence/b26-s29-selected-report-2026-11-06.txt),
[ordinary](evidence/b26-s29-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s29-run-identity-2026-11-06.json).

S30 declared: fresh S29 ranking confirms select29 at attribute*(div - 4).
Admit exactly A*(B-N): unqualified named child A/B, signed32-bit literal N,
4096-byte ceiling, one parenthesized subtraction on the right of multiplication.
Shared arithmetic splitting/lowering/evaluation owns the two operations; no
constant shortcut or second evaluator. Exclude wildcard/attribute/namespaced/
compound paths, reversed products, other inner operators, extra parentheses,
fractions, variables and chains. Pin precedence, keyword names, first-node
conversion, NaN/missing operands, budgets/cancellation/reuse. Stop at full dual
replay/WASM and return for maintainer review at30/30; do not start B27.

S30 guard correction: shared split_paths removes grouping parentheses from its
returned operands. Check raw product grouping before invoking the shared inner
splitter; otherwise the declared positive shape is incorrectly refused. This
changes only the new lexical guard, not shared parsing/evaluation or slice scope.


S30 complete30/30 (2026-11-06): selected1079->1080, select29 exact; initialized1129,
successes1118, initial failures2041. No other trace/counter change; ordinary2504
byte-identical. Focused303/1 ignored; workspace2628/105 ignored; full verification,
both conserved replays and WASM pass. All478 source identities match final capture.
[Selected](evidence/b26-s30-selected-report-2026-11-06.txt),
[ordinary](evidence/b26-s30-baseline-report-2026-11-06.txt),
[identity](evidence/b26-s30-run-identity-2026-11-06.json).

## B26 completion30/30: maintainer review required

Selected1039->1080 (+41); ordinary2504 unchanged across30 byte-identical reports.
C01 closed after explicit approval and repaired accounting. No unresolved
provisional blocker, unexplained regression or new architecture decision.
R0 remains9/9; no promotion, public/default/authority change. Stop at this approved
review boundary. B27 is not declared or authorized by this batch.
[Completion review](evidence/b26-completion-review-2026-11-06.md) records scopes,
cases, disposition changes, gates and recommended continuation. Checkpoint64349c38
is committed; repair/S18-S30 remain uncommitted. No processes remain active.


## Live B27 register (2026-11-06)

Maintainer accepted B26 and authorized commit/continuation under the existing
thirty-slice interval. B27 starts selected1080/3173, ordinary2504/3173; R0 stays9/9.
No open blocker; all earlier stop triggers persist. Carry count across sessions.

S1 declared before implementation: fresh final-B26 ranking confirms unchanged
select30 at (* - 4)**. Admit exactly (* - N) * * with signed32-bit literal N,
4096-byte bound and one grouping pair. Reuse shared numeric parser/runtime.
Exclude named/attribute/namespace paths, different operators, extra grouping,
fractional/unary-plus literals and chains. Pin first child, namespace wildcard,
empty/invalid inputs, signed literal, budgets/cancellation/reuse. Stop on focused
and full dual replay/WASM or an early trigger; no automatic nested-grammar expansion.


B27-S1 complete1/30: selected1080->1081, select30 exact; initialized1130,
successes1119, initial failures2040. No other trace/counter changes; ordinary2504
byte-identical. Focused304/1 ignored; workspace2629/105 ignored; full verification,
both replays and WASM pass. No blocker.
[Selected](evidence/b27-s1-selected-report-2026-11-06.txt),
[ordinary](evidence/b27-s1-baseline-report-2026-11-06.txt),
[identity](evidence/b27-s1-run-identity-2026-11-06.json).

S2 declared: fresh S1 replay confirms select31 at a[div=9]. Admit a named child
selected by existential numeric equality between one named child and a signed32-bit
literal, either operand order; <=4096 bytes, no unary plus. Value selection only.
Reuse shared child_integer_equals, including controlled string conversion. Exclude
wildcard tests, iteration, inequality, namespace/attribute paths, nested predicates,
compound expressions and trailing paths. Pin later-child matches, NaN/missing,
nested text, numeric lexical semantics, budgets/cancellation/reuse; full dual
replay/WASM closes the slice or an early trigger stops it.

S2 focused-test corrections: replace the old excluded3=b witness with still-
excluded3=b/c because named-child equality is deliberately admitted. Add a literal
result prefix to the control fixture: an empty value selection legitimately has
zero result-node work, so it cannot exercise a positive ResultNode budget alone.
No engine semantics or quota rules changed for either test correction.

S2 complete2/30: selected1081->1082, select31 exact; initialized1131,
successes1120, initial failures2039. No other trace/counter change; ordinary2504
byte-identical. Focused305/1 ignored; workspace2630/105 ignored; full verification,
both replays and WASM pass. No blocker.

S3 declared: unchanged select32 refuses iteration a[*=9]. Admit named outer-child
iteration with existential inner named/wildcard child equality to signed32-bit
integer, either operand order, <=4096 bytes and no unary plus. Reuse the controlled
shared evaluator and graph-selected legacy parser. Keep wildcard value selection,
namespace/attribute paths, inequality, compound predicates and trailing steps
excluded. Pin existential later-child matches, namespace wildcard distinction,
NaN/empty, order/size/restored focus and budgets/cancellation/reuse. Stop after
focused/full dual replay/WASM; no adjacent predicate expansion.

S3 complete3/30: selected1082->1083, select32 exact; initialized1132,
successes1121, initial failures2038. No other trace/counter change; ordinary2504
byte-identical. Focused306/1 ignored; workspace2631/105 ignored; full verification,
both replays and WASM pass. No blocker.

S4 declared: fresh S3 replay still refuses select36 at (* - 4) div 2. Admit exactly
(* - N) div M with signed32-bit literals, one grouping pair and <=4096 bytes;
no unary plus. Reuse shared numeric lowering/runtime and the approved B23-C01
legacy division repair. Exclude named/attribute paths, extra grouping, chains,
fractional literals and other operators. Pin first-child conversion, empty/NaN,
zero divisors, nonterminating quotient, controls/cancellation/reuse. Full dual
replay and WASM close this bounded slice. No new arithmetic representation.

S4 complete4/30: selected1083->1084, select36 exact; initialized1133,
successes1122, initial failures2037. No other trace/counter change; ordinary2504
byte-identical. Focused307/1 ignored; workspace2632/105 ignored; full verification,
both replays and WASM pass. All478 final source identities match; no blocker.
[Progress and continuation](evidence/b27-progress-2026-11-06.md).
B27 remains active4/30, not at a review boundary. Fresh ranking identifies
select37/38/39 as candidates only; no next slice is declared. Inspect shared
literal numeric conversion before choosing; do not generalize the arithmetic
recognizer without a bounded unchanged-case scope.

S5 declared before implementation: unchanged select37 refuses ' 6 ' div 2.
Admit quoted signed32-bit integer numerator (XML whitespace only) divided by
unquoted signed32-bit integer. <=4096 bytes, no unary plus, no grouping/chains,
no fractional/malformed strings or source operands. Reuse shared numeric lowering
and approved legacy division semantics; pin sign, zero, repeating quotient,
version independence, cancellation/budgets and reuse. Full dual replay/WASM
required. ADR-0004: extract existing literal-operand arithmetic lexical guards
into a private child module; no evaluator/static-context/runtime ownership moves.

S5 extraction review: value_admission/mod.rs1856 lines; literal_arithmetic.rs146.
Moved seven existing guards unchanged into the private literal-operand eligibility
module; the new string/integer division guard shares its lexical responsibility.
Only borrowed string predicates and existing lexical helpers cross the boundary;
no runtime state, constructors, artifact identity, or evaluation moved. Parent
still selects families. Existing focused307 tests remain green plus the new test
(308/1 ignored); full verification/replays pending.

S5 complete5/30: selected1084->1085, select37 exact; initialized1134,
successes1123, initial failures2036. No other trace/counter changes; ordinary2504
byte-identical. Focused308/1 ignored; workspace2633/105 ignored; full verification,
both replays and WASM pass. No blocker.

S6 declared: fresh S5 refusal still identifies select38 at ' 6 '*div. Admit quoted
signed32-bit integer (XML whitespace only) times one named unqualified child,
literal on the left, <=4096 bytes. Reuse numeric first-node selection and controlled
string conversion. Exclude wildcard/attribute/namespace paths, reversed operands,
other operators, invalid/fractional literals and chains. Pin keyword child name,
first-of-many, missing/NaN, numeric lexical rules, budgets/cancellation/reuse and
local versions. Stop at focused/full dual replay/WASM; no general string arithmetic.

S6 complete6/30: selected1085->1086, select38 exact; initialized1135,
successes1124, initial failures2035. No other trace/counter changes; ordinary2504
byte-identical. Focused309/1 ignored; workspace2634/105 ignored; full verification,
both replays and WASM pass. No blocker.

S7 declared: fresh S6 ranking identifies select39 at 5.*. Admit signed32-bit
integer literal written with trailing decimal point, multiplied by bare context
node '.', literal on left. <=4096 bytes; exclude fractional literals, unary plus,
child/attribute operands, reversal, grouping and chains. Reuse shared numeric
lowering and controlled context string conversion. Pin nested text, ignored
comments/PIs/attributes, XML numeric whitespace, invalid/empty text, signs,
budgets/cancellation/reuse and selected graph behavior across local versions.
Stop after focused/full dual replay/WASM; no broader decimal arithmetic.

S7 complete7/30: selected1086->1087, select39 exact; initialized1136,
successes1125, initial failures2034. No other trace/counter change; ordinary2504
byte-identical. Focused310/1 ignored; workspace2635/105 ignored; full verification,
both replays and WASM pass. All479 final source identities match. No blocker.
B27 remains active7/30 with23 slots left. Fresh S7 ranking identifies select40
at 5.+* and several independently guarded apply-template unions. These are
candidates only; declare the next bounded scope before editing and retain all
review/early-stop rules. No next slice declared; no approval needed to resume.

S8 declared before implementation: unchanged select40 still refuses 5.+*.
Admit signed32-bit integer spelled with trailing decimal point plus wildcard
child selection, literal on left, <=4096 bytes. Reuse shared first-node numeric
selection, conversion and charging. Exclude fractional/unary-plus literals,
named/attribute operands, reversal, grouping and chains. Pin first-of-many,
namespace wildcard, empty/invalid text, ignored attributes, signed literal,
budgets/cancellation/reuse and local versions. Full dual replay/WASM closes
this slice; no general decimal expression admission.

S8 complete8/30: selected1087->1088, select40 exact; initialized1137,
successes1126, initial failures2033. No other trace/counter changes; ordinary2504
byte-identical. Focused311/1 ignored; workspace2636/105 ignored; full verification,
both replays and WASM pass. Literal operand tests1008 lines remain cohesive
around bounded literal arithmetic controls; no production owner moved.

S9 declared: fresh S8 refusal select41 has absolute named-child path union.
Admit apply-templates unions of2..8 absolute paths, each1..8 unqualified named
child steps and total<=4096 bytes. Shared selector owns document order/dedup;
shared dispatch owns template/mode/focus. Exclude relative paths, explicit axes,
wildcards, attributes, predicates, empty branches and general union expressions.
Pin reverse term order, overlapping branches, nested call-site focus, namespace
exclusion, empty result, positions/sizes, budget/cancel/reuse and versions/views.
Full dual replay/WASM closes slice. Composition-test owner grows above1000;
retain cohesive shared navigation/dispatch controls, no production dependency.

S9 complete9/30: selected1088->1089, select41 exact; initialized1138,
successes1127, initial failures2032. No other trace/counter changes; ordinary2504
byte-identical. Focused312/1 ignored; workspace2637/105 ignored; full verification,
both replays and WASM pass. No blocker.

S10 declared: S9 preserves the select42 refusal on mixed relative/absolute child
path union. Admit relative named-child branches within the same2..8-branch,
1..8-step,4096-byte union guard. Shared evaluator retains context/root meanings,
order and identity dedup. Exclude parent/self/explicit axes, wildcard/attribute/
namespace/predicate branches, empty branches and broader expressions. Pin mixed
and all-relative unions, overlap via two spellings, ordering, nested focus,
empty selections and budget/cancel/reuse. Replace S9's newly admitted relative
negative witness with an excluded parent-path witness. Full dual replay/WASM;
no source-owner or template-dispatch policy changes.

S10 edit correction: an exact-text patch missed rustfmt's layout, leaving the
S9 guard unchanged while the new positive test was added. Focused run correctly
refused the new relative case. Applied the intended guard and replaced the old
negative witness; no evaluator or semantic scope change. Restart all gates.

S10 complete10/30: selected1089->1094 (+5): select42/56/57/58/60 exact.
Initialized1143, successes1132, initial failures2027. No other trace/counter
changes; ordinary2504 byte-identical. Focused313/1 ignored; workspace2638/105
ignored; full verification, both replays and WASM pass. All479 final source
identities match. No unresolved blocker or unexplained regression.
B27 active10/30 (not the historical ten-slice review boundary):20 slots remain.
Fresh S10 ranking identifies select43 ancestor union, select44 ancestor-or-self
union and select47 explicit child union. Inspect shared axis order/normalization
and declare the next bounded scope; no permission to generalize union predicates.
Composition tests1135 lines retain navigation/dispatch/control cohesion; lexical
selection admission203 lines, literal arithmetic tests1008 lines remain private
and cohesive. No next slice declared; continuation needs no routine approval.

S11 declared: unchanged select43/44 refuse unions of ancestor and ancestor-or-self
named tests. Admit apply-templates unions of2..8 unqualified named tests from
those two ancestral axes, total<=4096 bytes; mixed axes allowed. Shared XPath
owns traversal, node identity/order/dedup; shared dispatch owns focus and mode.
Exclude wildcard/namespaces, predicates, trailing paths, other axes and empty
branches. Pin document-order output despite reverse axes, repeated names at
different depths, overlap including self, namespace exclusion, empty results,
restored focus, versions/views, budgets/cancellation/reuse. Full dual replay/WASM
required. No general union grammar or runtime ownership change.

S11 complete11/30: selected1094->1096 (+2), select43/44 exact. Initialized1145,
successes1134, initial failures2025. No other trace/counter changes; ordinary2504
byte-identical. Focused314/1 ignored; workspace2639/105 ignored; full verification,
both replays and WASM pass. No blocker.

S12 declared: fresh S11 replay preserves select47/49/50 at explicit forward-axis
unions. Admit2..8 named child/descendant/descendant-or-self branches, including
mixed axes, total<=4096 bytes. Shared selection owns order/identity/dedup. Exclude
wildcards, namespace tests, predicates, trailing paths, reverse axes and empty
branches. Pin child-vs-descendant, self inclusion, overlap, namespace exclusion,
order/size/restored focus, views/versions and budget/cancel/reuse. Full dual
replay/WASM required. ADR-0004: move existing union-dispatch tests into a private
child of composition tests, inheriting its helpers; no production owner moves.

S12 complete12/30: selected1096->1099 (+3), select47/49/50 exact. Initialized1148,
successes1137, initial failures2022. No other trace/counter changes; ordinary2504
byte-identical. Focused315/1 ignored; workspace2640/105 ignored; full verification,
both replays and WASM pass. No blocker. ADR-0004 extraction leaves composition
parent1002 lines and private union child272, sharing only test helpers and fixture
imports; no production coupling or changed assertions.

S13 declared: fresh S12 refusal select53 uses named preceding/following-sibling
union. Admit2..8 unqualified named tests across those sibling axes, <=4096 bytes.
Preserve existing wildcard-only sibling union admission unchanged; do not admit
mixed named/wildcard branches. Shared selection/dispatch retain order, identity,
focus and controls. Exclude namespaces, predicates, trailing paths, other axes
and empty branches. Pin preceding/following boundaries, document order despite
reverse axis, duplicate branches, namespace exclusion, empty selection, versions/
views and budget/cancel/reuse. Full dual replay/WASM required; no general union.

S13 complete13/30: selected1099->1100, select53 exact. Initialized1149,
successes1138, initial failures2021. No other trace/counter changes; ordinary2504
byte-identical. Focused316/1 ignored; workspace2641/105 ignored; full verification,
both replays and WASM pass. All480 final source identities match. No blocker.
B27 remains active13/30 with17 slots remaining. Fresh S13 ranking identifies
select52 at //noChild1|//noChild2; inspect root-descendant union semantics before
recording the next scope. Predicated union select51 and key union select54 are
separate guarded families, not automatic extensions. No next slice declared.

S14 declared: unchanged select52 refuses root-descendant union //noChild1|//noChild2.
Admit apply-templates unions of2..8 //NCName branches, total<=4096 bytes. Reuse
shared document-rooted descendant selection and union normalization; no resolver
or source owner changes. Exclude mixed relative/absolute/axis branches, wildcard,
namespaces, predicates, trailing paths and empty branches. Pin selection outside
nested caller focus, document element inclusion, duplicate branches, empty union,
namespace exclusion, document order/size, restored focus, views/versions and
budget/cancel/reuse. Full dual replay/WASM closes the slice.

S14 complete14/30: selected1100->1102 (+2), select52/62 exact. Initialized1151,
successes1140, initial failures2019. No other trace/counter changes; ordinary2504
byte-identical. Focused317/1 ignored; workspace2642/105 ignored; full verification,
both replays and WASM pass. No blocker.

S15 declared: fresh S14 replay preserves string13 at format-number(1,'#,##0').
Admit exactly two arguments: signed32-bit unquoted integer and nonempty literal
picture of1..128 ASCII characters drawn from0#,. (total<=4096 bytes). Default
format only. Exclude named/custom formats, third argument, variables/source,
fractional numbers, scaling/prefix/suffix/subpictures and unary plus. Shared
compiler default-format finalization and existing formatter retain semantics;
no formatter implementation or policy changes. Pin grouping, zero-padding,
sign, fraction padding, invalid-picture runtime error and skipped-branch timing,
versions, budgets/cancel/reuse. Full dual replay/WASM closes slice; broader
format-number grammar remains guarded. New test owner groups formatting evidence.

S15 complete15/30: selected1102->1107 (+5): numberformat35, string13/106/108/109
exact. Initialized1158, successes1145, initial failures2012. Errors_err036/037
move from unsupported/uncredited to semantic execution errors (XTDE1310 invalid
pictures '#.#0' and '0#.#'); expected-error credits119->121 remain separate from
exact matches, execution failures11->13. No other trace/counter changes;
ordinary2504 byte-identical. Focused318/1 ignored; workspace2643/105 ignored;
full verification, both replays and WASM pass.

B27-C01 provisional correctness stop (outside slice count): inspection for a
possible quoted-argument follow-up found format_number_experiment's generic
trim/parse conversion. Ordinary legacy preflight confirms '+1', NBSP-padded1,
'1e2' and 'Infinity' wrongly produce1,1,100,Infinity instead ofNaN; ' 1 ' and
'foo' controls pass. S15 admits only integer syntax, so this defect is not newly
exposed by S15. Retain ignored failing witness, do not admit quoted arguments or
repair runtime under breadth authority. Stop at15/30 for maintainer disposition;
no S16. Run final gates/replays with witness retained and preserve raw failure.

C01 checkpoint verified: focused318/2 ignored; workspace2643/106 ignored;
formatting, Clippy, docs/links, conformance and WASM pass. Explicitly run ignored
C01 witness fails four conversion checks; it is not counted as passing evidence.
Both final C01 corpus reports are byte-identical to S15 (selected1107, ordinary2504),
with no counter or trace change. All481 source identities match capture. No
process remains active. Stop15/30 for C01 disposition; recommend bounded shared
legacy formatter conversion repair, with quoted breadth still separately guarded.
[Review](evidence/b27-c01-format-number-review-2026-11-06.md).

### B27-C01 approved repair — 2026-11-08

Maintainer approved the bounded legacy formatter conversion repair. Inspect and
repair string versus numeric ingress through existing shared semantics; preserve
modern behavior, numeric infinities, picture timing and controls. No selected
quoted-input breadth, new API, profile/default change or architecture change.
Stop after focused controls and both conserved replays establish disposition.
This repair remains outside the breadth count (15/30).

### B27-C01 closed; S16 declared — 2026-11-08

Approved repair closes C01. Selected 1107 and ordinary 2504 reports are unchanged;
full gates and WASM pass. [Repair evidence](evidence/b27-c01-repair-2026-11-08.md).
Count remains 15/30. No new mandatory obligation or architectural decision.

S16 starts from unchanged Lotus/numberformat_numberformat38#1, refused at
`format-number('foo','#############')`. Admit direct quoted first arguments of
0..128 bytes without embedded comma, using the existing default-picture guard
(1..128 bytes of 0/#/comma/period) and shared formatter. Exclude number() wrappers,
variables, paths, named/custom formats, scaling/affixes, third arguments, quote
escaping, longer operands and comma-bearing strings. No new runtime semantics.
Pin legacy conversion across declared versions, diagnostics, budgets/cancellation
and reuse; replay both full profiles. Stop at this scope; do not widen formatting.

### B27 S16 complete — 2026-11-08 — 16/30

Selected 1107->1108/3173 (+1): Lotus/numberformat_numberformat38#1 now exact.
Initialized 1158->1159, successful 1145->1146, initialization failure 2012->2011.
No other counters or frontier traces changed; no exact regression. Ordinary
2504/3173 report remains byte-identical. C01 repair itself caused no corpus change.
Focused 320 passed / 1 ignored; workspace 2647 passed / 105 ignored. Full gates,
links, both conserved replays and WASM pass. All 481 source identities match.
[Selected](evidence/b27-s16-selected-report-2026-11-08.txt),
[ordinary](evidence/b27-s16-baseline-report-2026-11-08.txt),
[identity](evidence/b27-s16-run-identity-2026-11-08.json).
S16 objective is complete; no S17 declared. C01 closed, no provisional blocker.
Continue from a fresh unchanged-case frontier within the remaining 14 slices;
do not infer named-format, wrapper, variable or source-path admission from S16.
Changes remain uncommitted. No worker/test process remains active.

### B27 S17 declared — 2026-11-08 — 16/30 completed

Fresh S16 refusal ranking: template220, variable174, dispatch121, output118,
value106, sort105, number100, iteration55 (unique filename span matches only;
not exhaustive semantic counts). The formatting value cluster has unchanged
numberformat36 at `format-number(239236.588,'00000.00')`.
Admit signed fixed-decimal literals with a decimal point, at most32 bytes,
using existing XPath lexical validation and finite conversion; retain the
S15/S16 default picture guard. Exclude exponent/plus syntax, larger integers,
arithmetic, paths/variables, named formats, scaling/affixes and subpictures.
One shared formatter; no runtime change. Pin sign, zero, rounding, fractional
padding and explicit exclusions with versions1/2/3, budgets, cancellation/reuse.
Stop after focused/full gates, both conserved replays and WASM; no adjacent
arithmetic or picture expansion is implied.

### B27 S17 complete; S18 declared — 2026-11-08 — 17/30

Selected1108->1112 (+4 exact): Lotus/numberformat_numberformat36 and
Microsoft/FormatNumber_FormatNumberWithPattern.00/.000/TestGrpSepr. One separate
expected-error credit: Microsoft/Errors_InvalidFormatPattern1 moves from
unsupported/nonsemantic to execution error. Initialized1159->1164, success1146->1150,
initialization failures2011->2006, execution failures13->14, error credits121->122,
nonsemantic-uncredited305->304. numberformat45/46 now stop in x45import; bvt024
reaches a later value instruction. No old exact regression or other trace movement.
Ordinary2504 report unchanged. Focused321/1 ignored; workspace2648/105 ignored;
full gates, both replays and WASM pass; all481 identities match.
[Selected](evidence/b27-s17-selected-report-2026-11-08.txt),
[ordinary](evidence/b27-s17-baseline-report-2026-11-08.txt),
[identity](evidence/b27-s17-run-identity-2026-11-08.json).

S18 follows refreshed S17 refusals, targeting unchanged numberformat01/02:
`format-number(2392.14*36.58,'000,000.000000')` and equivalent direct product.
Admit exactly one multiplication of two numeric literals already bounded by
S15/S17 (signed i32 or fixed decimal <=32 bytes). Retain picture/total bounds.
Exclude parentheses, repeated/mixed operators, quoted operands, functions,
variables/paths, exponents, named/custom formats and new picture syntax.
Use shared numeric evaluation, not admission-time arithmetic. Pin IEEE-754
legacy conversion, signs, zero, grouping/padding and controls across versions.
Stop at this scope after focused/full gates, both conserved replays and WASM.

S18 preflight refinement: `format-number(1.25 * -2,'0.00')` returns explicit
Unsupported/FXRT1007 from the existing shared evaluator. No wrong result or
control failure occurred. Narrow S18 before replay to a nonnegative right-hand
literal (signed left remains allowed), and pin negative RHS as Unsupported
regardless of whitespace. No evaluator repair, grammar normalization or broader
scope is taken. The original positive corpus targets remain within this smaller
scope. This is a deferred unsupported shape, not a new mandatory blocker.

### B27 S18 complete; S19 declared — 2026-11-08 — 18/30

Selected1112->1114 (+2): numberformat01/02 exact. Initialized1164->1166,
success1150->1152, initialization failures2006->2004; no other counters/traces
changed. Ordinary2504 report byte-identical; no regressions. Focused322/1 ignored,
workspace2649/105 ignored. Full gates, dual replay, WASM and481 identities pass.
[Selected](evidence/b27-s18-selected-report-2026-11-08.txt),
[ordinary](evidence/b27-s18-baseline-report-2026-11-08.txt),
[identity](evidence/b27-s18-run-identity-2026-11-08.json).

S19 starts from fresh S18 refusals numberformat37/39 (`1 div 0`, `-1 div 0`).
Admit one space-delimited `div` between signed i32 numerator and nonnegative
i32 denominator (including zero), within existing default picture/total bounds.
Exclude fractional, quoted, variable/path, function, parenthesized operands,
negative denominator, repeated/mixed operators and new picture syntax.
Reuse shared IEEE-754 evaluation and default formatter; no runtime change.
Pin finite quotient, positive/negative infinity, NaN, picture validation and
budget/cancel/reuse across versions1/2/3. Stop after full conserved dual replay,
focused/full gates and WASM. Do not generalize into arithmetic trees.

### B27 S19 complete; S20 declared — 2026-11-08 — 19/30

Selected1114->1116 (+2): numberformat37/39 exact. Initialized1166->1168,
success1152->1154, initialization failures2004->2002; no other counters/traces
changed. Ordinary2504 report byte-identical; no regressions. Focused323/1 ignored,
workspace2650/105 ignored. Full gates, dual replay, WASM and481 identities pass.
[Selected](evidence/b27-s19-selected-report-2026-11-08.txt),
[ordinary](evidence/b27-s19-baseline-report-2026-11-08.txt),
[identity](evidence/b27-s19-run-identity-2026-11-08.json).

S20 starts from fresh S19 refusal numberformat03:
`format-number(2792.14*(-36.58),'000,000.000###')`.
Admit exactly one pair of parentheses around the multiplication RHS numeric
literal, signed or nonnegative, using S15/S17 literal bounds and existing
picture/total bounds. Left remains ungrouped literal. Exclude nested/left/global
grouping, grouped arithmetic, other operators, functions, variables/paths,
quoted operands and new pictures. Bare negative RHS remains excluded as in S18.
The existing grouped-expression evaluator owns semantics; no normalization,
rewriting or runtime change. Pin sign combinations, spacing, zero and controls
across versions, then full gates, dual replay and WASM. Stop at this one grouped
literal composition, not general arithmetic trees.

### B27 S20 complete — 2026-11-08 — 20/30

Selected1116->1117 (+1), numberformat03 exact. Initialized1168->1169,
success1154->1155, initialization failures2002->2001; no other counters/traces
changed. Ordinary2504 report byte-identical. No regressions or provisional
blockers. Focused324/1 ignored; workspace2651/105 ignored. Formatting, Clippy,
docs/links, conformance checks, both full3173-case replays and WASM pass.
All481 source identities match. [Selected](evidence/b27-s20-selected-report-2026-11-08.txt),
[ordinary](evidence/b27-s20-baseline-report-2026-11-08.txt),
[identity](evidence/b27-s20-run-identity-2026-11-08.json).

This continuation completed S17-S20: selected1108->1117 (+9 exact), one separate
expected-error credit, ordinary unchanged. B27 total1080->1117 (+37 exact),
20/30 completed, ten authorized slices remain. S18's bare negative RHS remains
explicitly unsupported; grouped literal admission is not general arithmetic.
[Tranche evidence](evidence/b27-formatting-progress-2026-11-08.md).
No S21 declared. Re-rank current value/iteration refusals before the next slice;
no routine maintainer approval needed. All processes finished. Changes uncommitted.

### B27 S21 declared — 2026-11-08 — 20/30 complete

Fresh S20 refusal ranking finds95 value starts, including numberformat05/06
(percent/per-mille default formatting) and string110 (percent padding). Larger
template/variable/dispatch families remain outside this local scope. Counts
reflect unique-filename span matches, not exhaustive semantic blocker totals.
Admit one trailing percent or per-mille marker after the existing numeric picture
characters, retaining1..128 total picture bytes and all operand bounds. Exclude
prefix/repeated/mixed scaling markers, general affixes, subpictures, names/custom
formats and broader numeric expressions. Reuse shared picture parsing and scaling;
no runtime changes. Pin sign, padding, grouping, NaN/infinity, invalid pictures,
versions1/2/3 and budget/cancel/reuse. Stop after full gates, both3173-case replays
and WASM; do not broaden into arbitrary picture syntax.

### B27 S21 complete; S22 declared — 2026-11-08 — 21/30

Selected1117->1120 (+3): numberformat05/06 and string110 exact. Initialized1169->1172,
success1155->1158, initialization failures2001->1998; no other counters/traces
changed. Ordinary2504 report byte-identical; no regressions. Focused325/1 ignored,
workspace2652/105 ignored. Full gates, dual replay, WASM and481 identities pass.
[Selected](evidence/b27-s21-selected-report-2026-11-08.txt),
[ordinary](evidence/b27-s21-baseline-report-2026-11-08.txt),
[identity](evidence/b27-s21-run-identity-2026-11-08.json).

S22 follows refreshed S21 refusal numberformat08:
`format-number(2.14*86.58,'PREFIX##00.000###SUFFIX')`.
Admit optional ASCII-letter-only prefix and/or suffix around a nonempty existing
numeric picture, total picture<=128 bytes, preserving operand bounds. Exclude
internal letters, non-ASCII/punctuation affixes, quote escaping, no-numeric
pictures, scaling combined with affixes, subpictures and named/custom formats.
Use existing shared picture semantics. Pin positive/negative/zero, padding/grouping,
NaN/infinity, invalid picture, versions1/2/3 and controls. Stop at full dual replay,
focused/full gates and WASM; no arbitrary picture-language expansion.

### B27 S22 complete; S23 declared — 2026-11-08 — 22/30

Selected1120->1121 (+1): numberformat08 exact. Initialized1172->1173,
success1158->1159, initialization failures1998->1997; no other counters/traces
changed. Ordinary2504 report byte-identical; no regressions. Focused326/1 ignored,
workspace2653/105 ignored. Full gates, dual replay, WASM and481 identities pass.
An initial scripted edit assertion failed before source mutation; its zero-test
filter run is not validation. The corrected named probe and all gates ran normally.
[Selected](evidence/b27-s22-selected-report-2026-11-08.txt),
[ordinary](evidence/b27-s22-baseline-report-2026-11-08.txt),
[identity](evidence/b27-s22-run-identity-2026-11-08.json).

S23 starts from fresh S22 refusals numberformat04/28: two numeric subpictures,
with parentheses or explicit sign decorations. Admit exactly one semicolon
separating two nonempty numeric pictures; each may have one leading plus/minus
or one enclosing parenthesis pair. Keep total<=128 picture bytes and existing
operand bounds. Exclude letter/scaling/quoted affixes in two-subpicture form,
extra separators, empty branches, mixed/nested decorations and named formats.
Reuse existing shared positive-shape/negative-affix semantics; no runtime change.
Pin sign selection, negative zero, positive precision governing negative output,
NaN/infinity, invalid positive-picture diagnostics and controls across versions.
Stop at full gates, both3173-case replays and WASM; no general picture grammar.

### B27 S23 complete — 2026-11-08 — 23/30

Selected1121->1123 (+2): numberformat04/28 exact. Initialized1173->1175,
success1159->1161, initialization failures1997->1995. bvt024 reaches a later
unsupported value instruction (offset836 instead of716); no other counter/trace
changes. Ordinary2504 report byte-identical; no regressions or provisional blockers.
Focused327/1 ignored; workspace2654/105 ignored. Full gates, dual3173-case replay,
WASM and all481 source identities pass.
[Selected](evidence/b27-s23-selected-report-2026-11-08.txt),
[ordinary](evidence/b27-s23-baseline-report-2026-11-08.txt),
[identity](evidence/b27-s23-run-identity-2026-11-08.json).
S23's first scripted edit also missed a formatted guard and stopped at its
assertion before mutation. The resulting zero-test filter run is not evidence;
the corrected named probe and full gates passed. No semantic repair was required.

S21-S23 added6 exact cases, with no new expected-error credits. Batch total1080->1123
(+43 exact); ordinary remains2504. Seven authorized slices remain; no S24 declared.
Refresh current value/iteration refusals before continuing; do not infer named
formats, general affixes, arbitrary arithmetic or combined picture syntax from
these slices. No runtime/authority/API/default/promotion change. All processes
finished; changes remain uncommitted. No routine approval is needed.

### B27 S24 declared — 2026-11-08 — 23/30 complete

Fresh S23 ranking shifts priority from the remaining custom/named-format frontier
to iteration predicates. Unchanged predicate48 refuses `bar[@a='1' and @b='1']`.
Admit a named child with exactly two named-attribute/quoted-string equalities
joined by ` and `; each literal<=128 bytes, total expression<=4096. Iteration only.
Exclude or, extra terms, grouping, wildcard/namespaced names, numeric comparisons,
variables/functions and quote escaping. Shared path evaluation owns semantics.
Pin independent true/false/missing/empty attributes, namespace exclusion, selected
position/last, restored outer focus, whitespace views, versions1/2/3 and controls.
Stop after focused/full gates, both3173-case replays and WASM. No new runtime or
architecture, and no automatic admission to value/dispatch/other predicate roles.

### B27 S24 complete; S25 declared — 2026-11-08 — 24/30

Selected1123->1124 (+1): predicate48 exact. Initialized1175->1176,
success1161->1162, initialization failures1995->1994; no other counters/traces
changed. Ordinary2504 report byte-identical; no regressions. Focused328/1 ignored,
workspace2655/105 ignored. Full gates, dual replay, WASM and481 identities pass.
[Selected](evidence/b27-s24-selected-report-2026-11-08.txt),
[ordinary](evidence/b27-s24-baseline-report-2026-11-08.txt),
[identity](evidence/b27-s24-run-identity-2026-11-08.json).

S25 starts from freshly ranked unchanged predicate56:
`bar[@a='1' or @b='1' or @c='1']`. Admit named-child iteration with two to eight
flat named-attribute/string-literal equalities joined by ` or `. Keep128-byte
literals and4096-byte expression bound. Exclude mixed operators, grouping,
operator-bearing literals, wildcard/prefixed names, numeric comparisons,
variables/functions, additional path steps and admission to other roles.
Use shared XPath evaluation; pin duplicate matches once, document order,
position/last, missing/empty attributes, namespaces, effective whitespace views,
versions1/2/3, bounded controls/cancellation and reuse. Stop at focused/full gates,
both3173-case replays and WASM; no automatic widening into mixed Boolean trees.

### B27 S25 complete; S26 declared — 2026-11-08 — 25/30

Selected1124->1125 (+1): predicate56 exact. Initialized1176->1177,
success1162->1163, initialization failures1994->1993; no other counters/traces
changed. Ordinary2504 report byte-identical; no regressions. Focused329/1 ignored,
workspace2656/105 ignored. Full gates, dual replay and WASM pass.
[Selected](evidence/b27-s25-selected-report-2026-11-08.txt),
[ordinary](evidence/b27-s25-baseline-report-2026-11-08.txt),
[identity](evidence/b27-s25-run-identity-2026-11-08.json).

S26 starts from fresh unchanged predicate51/55 refusals: flat mixed attribute
string-equality conjunction/disjunction in named-child iteration. Admit two to
four OR groups, each one to four AND atoms, at most eight total atoms, with both
operators present. Keep literal128/expression4096 bounds. Exclude grouping,
operator-bearing literal text, prefixes/wildcards, numeric comparisons,
variables/functions, further path steps and all other instruction roles.
Shared XPath parsing/evaluation owns precedence and selection. Pin AND-before-OR,
missing/empty and namespace behavior, unique ordered selection, focus/restoration,
views, versions and controls. Stop at focused/full gates, both conserved replays
and WASM; nested Boolean predicates remain unsupported. ADR-0004: move this small
attribute-Boolean eligibility family into a private child of value_admission;
no runtime, ownership or cross-layer dependency changes.

### B27 S26 complete — 2026-11-08 — 26/30

Selected1125->1127 (+2): predicate51/55 exact. Initialized1177->1179,
success1163->1165, initialization failures1993->1991; no other counters/frontier
changes. Ordinary2504 report byte-identical; no regressions or provisional blockers.
Focused330/1 ignored; workspace2657/105 ignored. Full gates, both3173-case replays,
WASM and all482 source identities pass. First preflight caught documentation markup,
then newline style; both corrected before this complete successful run.
[Selected](evidence/b27-s26-selected-report-2026-11-08.txt),
[ordinary](evidence/b27-s26-baseline-report-2026-11-08.txt),
[identity](evidence/b27-s26-run-identity-2026-11-08.json),
[predicate evidence](evidence/b27-predicate-progress-2026-11-08.md).

S24-S26 added4 exact cases; batch1080->1127 (+47), ordinary2504 unchanged.
Four authorized slices remain. No S27 declared. Re-rank current refusals first;
grouped Boolean predicates require their own bounded scope and parity evidence.
No runtime/authority/API/default/promotion change. All processes finished; changes
remain uncommitted. No routine approval needed; retain all early-stop rules.

### B27 S27 declared — 2026-11-09 — 26/30 complete

Fresh S26 replay/ranking identifies predicate49/50/52/53/54 at grouped Boolean
attribute-string equality iteration. Admit named-child predicates containing OR
and grouping, with only named-attribute/quoted-string equality leaves, at most
8 leaves, 8 opening/closing parentheses, recursion16, literal128 and expression4096.
Reuse existing compiler grouping/operator split helpers solely for eligibility;
shared XPath still parses/evaluates and owns precedence. Exclude numeric operands,
functions/variables, wildcard/prefixed names, operator/parenthesis-bearing literal
text, other roles and later path steps. Pin grouping versus precedence, missing/
empty attributes, unique document order and focus, views, versions and controls.
Stop at full gates, both3173-case replays and WASM; no adjacent Boolean expansion.
Move the growing attribute-Boolean tests into a private child of the iteration
predicate tests, retaining existing helpers/assertions and dependency direction.

### B27 S27 complete; S28 declared — 2026-11-09 — 27/30

Selected1127->1132 (+5): predicate49/50/52/53/54 exact. Initialized1179->1184,
success1165->1170, initialization failures1991->1986; no other counter/trace
changes. Ordinary2504 report byte-identical; no regressions. Focused331/1 ignored,
workspace2658/105 ignored; full gates, both full replays and WASM pass.
The first extraction preflight needed an explicit private test-module path;
corrected before the successful gates. No semantic repair was needed.
[Selected](evidence/b27-s27-selected-report-2026-11-09.txt),
[ordinary](evidence/b27-s27-baseline-report-2026-11-09.txt),
[identity](evidence/b27-s27-run-identity-2026-11-09.json).

Fresh S27 refusals predicate14/15/16 motivate S28: named-child iteration with
Boolean existence tests on named attributes, using AND/OR and optional grouping.
Require OR; at most8 leaves,8 parenthesis pairs, recursion16, expression4096.
Existence leaves only: exclude comparisons, not/functions/variables, prefixes,
wildcards, child tests, further steps and all other roles. Reuse existing Boolean
split/group helpers and shared path evaluator. Pin empty/zero/false strings as
present, absent attributes, grouping/precedence, namespaced exclusion, focus/views,
versions and budget/cancel/reuse. Stop after full gates, dual3173 replay and WASM.

### B27 S28 complete; S29 declared — 2026-11-09 — 28/30

Selected1132->1135 (+3): predicate14/15/16 exact. Initialized1184->1187,
success1170->1173, initialization failures1986->1983; no other counter/trace
changes. Ordinary2504 byte-identical. Focused332/1 ignored; full repository gates,
both3173-case replays and WASM pass. No regressions or provisional blockers.
[Selected](evidence/b27-s28-selected-report-2026-11-09.txt),
[ordinary](evidence/b27-s28-baseline-report-2026-11-09.txt),
[identity](evidence/b27-s28-run-identity-2026-11-09.json).

Fresh S28 refusal predicate18 motivates S29: wildcard-child iteration filtered
by starts-with(name(.) or name(), quoted literal). Bound literal128/expression4096.
Exclude descendant/other axes, named/prefixed selectors, local-name/namespace-uri,
other string functions, variable/function arguments, Boolean composition and
other roles. Reuse shared name-prefix semantics. Pin case sensitivity, Unicode,
lexical namespace prefix, empty prefix, child-only selection, order/focus/views,
versions, XPathOperation/node/result budgets, active cancellation and reuse.
Stop at focused/full gates, both conserved replays and WASM.

### B27 S29 complete; S30 declared — 2026-11-09 — 29/30

Selected1135->1136 (+1): predicate18 exact. Initialized1187->1188,
success1173->1174, initialization failures1983->1982; no other counter/trace
changes. Ordinary2504 byte-identical. Focused333/1 ignored; workspace2660/105 ignored.
Full gates, both3173-case replays and WASM pass; no regressions/provisional blockers.
[Selected](evidence/b27-s29-selected-report-2026-11-09.txt),
[ordinary](evidence/b27-s29-baseline-report-2026-11-09.txt),
[identity](evidence/b27-s29-run-identity-2026-11-09.json).

Fresh S29 refusal predicate19 motivates S30: descendant::* iteration with
string-length(name(.) or name()) equal to a literal unsigned integer0..128.
Require function on the left; expression<=4096. Exclude child/other axes,
named/prefixed selectors, local-name/namespace-uri, noninteger/signed operands,
variables/functions, other comparisons, Boolean composition and other roles.
Reuse shared Unicode character-count/name semantics. Pin Unicode characters versus
UTF-8 bytes, lexical namespace prefixes, descendant-only selection, document order,
focus/views, versions, XPathOperation/node/result budgets, cancellation and reuse.
Stop after full gates, both conserved replays and WASM, then request the required
30/30 maintainer review. No further slice is authorized in this batch.

### B27 completion 30/30 — maintainer review required — 2026-11-09

S30 selected1136->1137 (+1): predicate19 exact. Initialized1188->1189,
success1174->1175, initialization failures1982->1981; no other counters/traces
changed. Ordinary2504 byte-identical. Focused334/1 ignored; workspace2661/105 ignored.
Full gates, both3173-case replays, WASM and all484 source identities pass.
[Selected](evidence/b27-s30-selected-report-2026-11-09.txt),
[ordinary](evidence/b27-s30-baseline-report-2026-11-09.txt),
[identity](evidence/b27-s30-run-identity-2026-11-09.json).

Batch1080->1137 (+57 exact). All30 ordinary reports byte-identical at2504.
Three additional semantic expected-error credits remain separate. C01 remains
verified closed; no unresolved provisional blockers or unexplained regressions.
S27-S30 add10 exact cases. All processes finished; changes uncommitted.
Stop here under the maintainer-approved thirty-slice interval: no B28 or S31
is authorized. Request review using the [completion review](evidence/b27-completion-review-2026-11-09.md).
Recommended continuation: approve another bounded batch, re-rank current refusals
first, preserve all early-stop rules and do not infer broader selector/Boolean/
formatting semantics from this batch.

## Live B28 register (2026-11-09)

Maintainer's continuation accepts B27 and authorizes the next bounded30-slice batch.
Start selected1137/3173; ordinary2504/3173. B27 remains uncommitted; no commit/push
was requested. R0 stays9/9; C01 closed. All existing early-stop and verification
rules persist. **B28 0/30; S1 declared.**

### B28 S1 declared — descendant equality OR attribute existence

Fresh B27-S30 replay/ranking retains unchanged predicate12:
`a[('target'=descendant::*) or @squish]`. Admit named-child iteration with exactly
one literal-left descendant::* string equality (optionally grouped) OR one
named-attribute existence test. Literal<=128 bytes, expression<=4096. Exclude
other operand order/axes, inequality, prefixed/wildcard names, extra Boolean
terms, negation, equality-bearing literal text, further steps and other roles.
Use shared Boolean splitting and path evaluation; no second evaluator. Pin later
matching descendants, combined descendant text, empty versus missing descendants,
namespace exclusions, ordered unique selection/focus/views, versions1/2/3,
XPath/node/string/result control accounting, cancellation and reuse. Stop after
focused/full gates, both3173-case replays and WASM; predicate13 remains separate.

### B28 S1 complete; S2 declared — 2026-11-09 — 1/30

Selected1137->1138 (+1), predicate12 exact. Initialized1189->1190,
success1175->1176, initialization failures1981->1980; no other counters/traces.
Ordinary2504 byte-identical. Focused335/1 ignored; full gates, dual3173-case
replays and WASM pass. Initial test-only cancellation-argument/domain assumptions
were corrected; production accounting was unchanged. No provisional blocker.
[Selected](evidence/b28-s1-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s1-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s1-run-identity-2026-11-09.json).

Fresh S1 refusal predicate13 motivates S2: xsl:value-of on a named-child selection
with exactly one outer not() around S1's descendant-equality OR attribute-existence
predicate. Same literal128/expression4096 bounds and lexical exclusions. Value
selection only; do not admit positive S1 to values or negation to iteration.
Shared legacy selection/string conversion owns first-node behavior and empty
selection. Pin negation versus inequality, later-descendant matches, empty/missing
sets, first node in document order, namespaced attributes, versions/views, charged
node/string/result work, active cancellation and reuse. Stop after focused/full
gates, both3173-case replays and WASM; no general negation/comparison expansion.

### B28 S2 complete; S3 declared — 2026-11-09 — 2/30

Selected1138->1139 (+1), predicate13 exact. Initialized1190->1191,
success1176->1177, initialization failures1980->1979; no other counters/traces.
Ordinary2504 byte-identical. Focused336/1 ignored; full gates, both3173-case
replays and WASM pass. No regressions or provisional blockers.
[Selected](evidence/b28-s2-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s2-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s2-run-identity-2026-11-09.json).

Fresh S2 refusal predicate57 begins at count(//tr[count(./td) = 3]); the same
unchanged stylesheet iterates //tr[count(./td) = 3] later. S3 admits that one bounded
selector family in outer count() values and iteration: rooted //named descendant,
count(./named-child) equals unsigned literal0..128, total expression<=4096.
Exclude wildcard/prefixed names, other axes, reversed/other comparisons, additional
steps/predicates, other numeric operands and direct value/dispatch/copy roles.
Shared path selection and count own semantics. Pin direct-child counting, namespace
exclusion, zero/nonmatching counts, document order/focus, views, versions, charged
node/result work, active cancellation and reuse. Stop after full gates, both3173
replays and WASM even if a later body guard prevents exact output.
ADR-0004: extract recent bounded selection predicates from value_admission into
one private selection_predicates child; re-export eligibility only, retain owners.

### B28 S3 complete; S4 declared — 2026-11-09 — 3/30

Selected remains1139; ordinary2504 byte-identical. Predicate57 advances from
count(//tr[count(./td) = 3]) at597..650 to if following-sibling::td at825..862.
No counters or other frontier traces changed. This closes the named filtered-count
admission blocker rather than gaining an exact case. Focused337/1 ignored;
workspace2664/105 ignored. Full gates, dual replay, WASM and486 identities pass.
[Selected](evidence/b28-s3-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s3-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s3-run-identity-2026-11-09.json).

S4 starts from that newly exposed unchanged predicate57 condition. Admit a bare
following-sibling::unqualified-name effective-Boolean test in xsl:if only, length
<=4096. Exclude wildcard/prefixed names, other axes, grouping, Boolean composition,
predicates, extra path steps and choose/other roles. Invoke the existing shared
Boolean compiler under the selected legacy policy; do not duplicate evaluation.
Pin future versus preceding sibling, no-sibling false, namespace exclusions,
unchanged focus, views, versions and node/result budgets/cancellation/reuse.
Stop after focused/full gates, both3173-case replays and WASM; no automatic wider
node-set effective-Boolean admission.

### B28 S4 complete — 2026-11-09 — 4/30

Selected1139->1140 (+1): predicate57 exact. Initialized1191->1192,
success1177->1178, initialization failures1979->1978; no other counters/traces.
Ordinary2504 report byte-identical. Focused338/1 ignored; workspace2665/105 ignored.
Full gates, both3173-case replays, WASM and all486 source identities pass.
[Selected](evidence/b28-s4-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s4-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s4-run-identity-2026-11-09.json),
[progress](evidence/b28-progress-2026-11-09.md).

Batch1137->1140 (+3 exact); ordinary2504 unchanged across all four reports.
No regressions, new expected-error credits or unresolved provisional blockers.
S3 closed a named admission blocker with zero exact gain; S4 closes the remaining
observed conditional guard and earns predicate57. Twenty-six authorized slices
remain; no S5 declared. Re-rank current refusals before choosing the next scope;
do not automatically widen count, axis-Boolean or negation forms. No routine
approval needed. All processes finished; changes remain uncommitted. No public,
default, authority, ownership or promotion change.

### B28 S5 declared — 2026-11-09 — 4/30 complete

Fresh S4 ranking identifies Microsoft Output__84009/84014 at unchanged
name(@*) value expressions. Admit exactly name(@*) in the selected value path;
reuse shared first-node name projection. Do not widen local-name/namespace-uri,
attribute iteration/sorting, general name arguments, construction or other roles.
Pin empty attribute sets (xmlns declarations are not attributes), plain/qualified/
Unicode/xml names, existing first-attribute ordering, unchanged outer focus,
views, versions1/2/3, charged node/result limits, cancellation and reuse. Attribute
order tests pin the engine convention, not a universal standards order. Stop after
focused/full gates, both3173-case replays and WASM; no automatic related expansion.

### B28 S5 complete; S6 declared — 2026-11-09 — 5/30

Selected1140->1142 (+2): Microsoft Output__84009/84014 exact via the existing
wrapped-text comparison path (xml-wrapped-text-comparison-pass2, a subset of the
exact counter, not additional credits). Initialized1192->1194, success1178->1180,
initialization failures1978->1976; no other changes. Ordinary2504 byte-identical.
Focused339/1 ignored; full gates, both3173 replays and WASM pass. No regressions.
[Selected](evidence/b28-s5-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s5-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s5-run-identity-2026-11-09.json).

Fresh S5 ranking retains Microsoft Value-of_ValueOf_BooleanExpressionsConvertedToStringEquivalent
at string(boolean(0)). S6 admits only string(boolean(signed-i32-literal)) in the
value path, expression<=4096, no leading plus. Exclude decimal/exponent/string/
source/variable/arithmetic operands, not(), nested Boolean composition and other
roles. Reuse shared constant conversion/evaluation; do not compute results in
admission. Pin zero/negative-zero, signed nonzero and both integer endpoints,
versions1/2/3, result budgets, cancellation and reuse. Stop after full gates,
both conserved replays and WASM; no general conversion expansion.

### B28 S6 complete; S7 declared — 2026-11-09 — 6/30

Selected1142->1143 (+1): Microsoft Value-of BooleanExpressionsConvertedToStringEquivalent
exact. Initialized1194->1195, success1180->1181, initialization failures1976->1975;
no other counters/traces. Ordinary2504 byte-identical. Focused340/1 ignored; full
gates, both3173 replays and WASM pass. Initial cancellation test expected a second
result-node charge, but shared constant folding yields one text node; corrected
to cancel at the first real charge. Exact/one-less budgets retained; no runtime
charging changes or unresolved blocker.
[Selected](evidence/b28-s6-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s6-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s6-run-identity-2026-11-09.json).

Fresh S6 refusals Microsoft Output__84428/84429 start at //TEXT[1] and both later
use //TEXT[2]. S7 admits rooted //unqualified-name[unsigned-index0..128] in selected
value expressions only, expression<=4096. Exclude wildcard/prefixed names, grouped
global indexing, relative/other axes, predicates beyond that integer, additional
steps, arithmetic/variable indices and iteration/count/dispatch roles. Shared
location-path semantics select per parent; shared legacy value conversion uses
the first selected node. Pin multiple parents (distinguishing //name[2] from
(//name)[2]), namespace exclusions, empty selection and empty first selected node,
index bounds, restored focus, views/versions and node/string/result controls.
Stop after focused/full gates, dual3173 replays and WASM; no broader path grammar.

### B28 S7 complete; S8 declared — 2026-11-09 — 7/30

Selected1143->1144 (+1): Microsoft Output__84428 exact. Output__84429 now executes
but reaches the existing unusable-reference-result classification (10->11); no
exact credit. Initialized1195->1197, success1181->1183, initialization failures
1975->1973. No other counter/trace changes; ordinary2504 byte-identical. Focused341/1
ignored; full gates, dual3173 replay and WASM pass. No regression or new blocker.
[Selected](evidence/b28-s7-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s7-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s7-run-identity-2026-11-09.json).

Fresh S7 ranking retains Lotus select02 at bare current() in xsl:value-of. S8
admits exactly current() in selected value expressions outside predicates, through
the existing shared path/value compiler. Exclude current-relative steps, wrappers,
count, predicate use, variable bindings and iteration/dispatch/copy roles. No new
current-item owner or dynamic-context semantics. Pin document/element/text/comment/
PI contexts, nested iteration and restored focus, effective whitespace views,
versions1/2/3, controlled string/node/result work, cancellation and reuse. Stop
after full gates, both3173-case replays and WASM; do not generalize current() usage.

### B28 S8 complete — 2026-11-09 — 8/30

Selected1144->1151 (+7): Lotus select02, Microsoft Miscellaneous78298 and
XSLTFunctions84175/84176/84177/84178/84179 exact. Initialized1197->1204,
success1183->1190, initialization failures1973->1966. No other counter/trace
changes. Ordinary2504 byte-identical. Focused342/1 ignored; workspace2669/105
ignored. Full gates, both3173-case replays, WASM and all488 source identities pass.
[Selected](evidence/b28-s8-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s8-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s8-run-identity-2026-11-09.json),
[progress](evidence/b28-progress-2026-11-09.md).

B28 total1137->1151 (+14); ordinary2504 unchanged. S5-S8 add11 exact cases;
S7 also reaches one unusable-reference classification without credit. No unexplained
regressions or provisional blockers. Twenty-two authorized slices remain. No S9
is declared: re-rank unchanged refusals before choosing its scope. Do not widen
current(), conversions or indexed selectors automatically. No routine approval
needed; no public/default/authority/ownership/promotion change. Processes finished;
changes remain uncommitted.

### B28 S9 declared — 2026-11-09 — 8/30 complete

Fresh S8 ranking retains Lotus string123/string131 at zero-argument string().
S9 admits exactly string() in selected value expressions through the existing
shared context-node string conversion. Exclude arbitrary arguments, nested
conversions, predicates, variable binding and other instruction roles. No new
focus or value owner. Pin document/element/text/comment/PI and empty context-node
values, nested iteration/restored focus, whitespace views, versions1/2/3,
node/string/result limits, active cancellation and reuse. Stop after focused/full
gates, both conserved3173-case replays and WASM; no automatic wider conversions.

S9 preflight: the new semantic/control test passes, including empty elements.
The first full focused run exposed two historical B13 exclusions of string().
Removed only those obsolete exclusions; neighboring argument forms stay guarded.
The rerun passes343 focused tests (one manual probe ignored). No runtime
accounting or diagnostic behavior was changed. Full gates/replays remain pending.

### B28 S9 complete; S10 declared — 2026-11-09 — 9/30

Selected1151->1153 (+2): Lotus string123/string131 exact. Initialized1204->1206,
success1190->1192, initialization failures1966->1964. No other counter/trace
changes; ordinary2504 byte-identical. Focused343/1 ignored; full repository gates,
both3173 replays and WASM pass. No unexplained regression or provisional blocker.
[Selected](evidence/b28-s9-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s9-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s9-run-identity-2026-11-09.json).

Fresh S9 ranking retains Lotus select70 at for-each select="current()". S10 admits
exactly bare current() to selected node iteration via shared selection/execution.
Exclude relative steps, predicates, wrappers, variables, sorting and other roles;
existing bounded body guards remain. Pin singleton position/size, document,
element/text/comment/PI, nested iteration/restored focus, whitespace views,
versions1/2/3, node/string/result controls, cancellation and reuse. No new current
item owner. Stop after focused/full gates, dual3173 replay and WASM.

S10 preflight: a guard-only change initially reached the generic selection parser,
which rejects current(). Routed this exact form through the already shared
parse_xslt10_location_path branch, independently of local version. No parser or
runtime semantics changed. The focused singleton/focus/control probe passes;
full verification and replays remain pending.

### B28 S10 complete — 2026-11-09 — 10/30

Selected1153->1154 (+1): Lotus select70 exact. Initialized1206->1207,
success1192->1193, initialization failures1964->1963. No other counters/traces;
ordinary2504 byte-identical. Focused344/1 ignored; workspace2671/105 ignored.
All repository gates, dual3173 replays, WASM and489 source identities pass.
[Selected](evidence/b28-s10-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s10-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s10-run-identity-2026-11-09.json),
[progress](evidence/b28-progress-2026-11-09.md).

B28 total1137->1154 (+17); ordinary2504 unchanged. This continuation S9-S10 adds3
exact cases. No unexplained regression, provisional blocker or new authority,
public/default/profile-promotion behavior. Twenty authorized slices remain;
no S11 declared. Re-rank the unchanged corpus before choosing the next narrow
scope; current-relative forms, predicates and general conversions remain guarded.
All processes finished; changes remain uncommitted. No routine approval needed.

### B28 S11 declared — 2026-11-09 — 10/30 complete

Fresh S10 ranking retains Microsoft Whitespaces91449-91452 at
count(html/h1/following-sibling::text()). S11 admits count of terminal
following-sibling::text() after1..8 relative unqualified named-child steps,
expression<=4096. Exclude rooted/wildcard/prefixed paths, other axes/kinds,
predicates, additional steps and iteration/copy/dispatch roles. Shared path/count
semantics own effective navigation and duplicate elimination. Pin overlapping
origins, nested-text exclusion, missing selections, namespace distinctions,
strip/preserve views, versions1/2/3, node/result limits, cancellation and reuse.
Stop after focused/full gates, both3173 replays and WASM; no adjacent axis expansion.

### B28 S11 complete; S12 declared — 2026-11-09 — 11/30

Selected1154->1158 (+4): Microsoft Whitespaces91449-91452 exact. Initialized
1207->1211, success1193->1197, initialization failures1963->1959. No other counters
or traces; ordinary2504 byte-identical. Focused345/1 ignored; full gates,
both3173 replays and WASM pass. No regressions or provisional blockers.
[Selected](evidence/b28-s11-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s11-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s11-run-identity-2026-11-09.json).

Fresh S11 ranking retains Microsoft Whitespaces_WhitespaceStripTest1 at
string-length(string(text())). S12 admits exactly this selected value composition;
shared legacy first-node string conversion and Unicode length semantics remain
owners. Exclude arbitrary nested conversions, other node tests, arguments,
predicates and other roles. Pin first direct text versus concatenated/descendant
text, empty set, Unicode scalar length, comment boundaries, strip/preserve views,
versions1/2/3 and node/string/result controls, cancellation/reuse. Stop after
focused/full gates, dual3173 replay and WASM; no broader conversion admission.

### B28 S12 complete — 2026-11-09 — 12/30

Selected1158->1159 (+1): Microsoft Whitespaces_WhitespaceStripTest1 exact.
Initialized1211->1212, success1197->1198, initialization failures1959->1958.
No other counters/traces; ordinary2504 byte-identical. Focused346/1 ignored;
workspace2673/105 ignored (S11 workspace2672/105). Full repository gates,
both3173-case replays, WASM and490 source identities pass.
[Selected](evidence/b28-s12-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s12-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s12-run-identity-2026-11-09.json),
[progress](evidence/b28-progress-2026-11-09.md).

S11-S12 add5 exact cases; B28 total1137->1159 (+22), ordinary2504 unchanged.
No unexplained regression or provisional blocker. Eighteen authorized slices
remain; no S13 declared. Re-rank unchanged refusals before choosing the next
bounded scope. Do not infer other axis/kind combinations or general nested
conversions. All processes finished; changes remain uncommitted. No routine
approval needed; no public/default/authority/ownership/promotion change.

### B28 S13 declared — 2026-11-09 — 12/30 complete

Fresh S12 ranking retains Lotus select78 at current()/@name. S13 admits only
current()/@unqualified-name in selected value expressions, length<=4096. Shared
legacy current-path lowering owns navigation; no new focus/node owner. Exclude
prefixed/wildcard attributes, further steps, predicates, wrappers, variable and
iteration/dispatch/copy roles. Pin missing/empty attributes, namespace distinctions,
Unicode values, nested iteration/restored focus, versions1/2/3, views, exact/one-less
node/string/result controls, cancellation and reuse. Stop after focused/full gates,
dual3173 replay and WASM; do not widen other current-relative paths.

### B28 S13 complete; S14 declared — 2026-11-09 — 13/30

Selected1159->1160 (+1): Lotus select78 exact. Initialized1212->1213,
success1198->1199, initialization failures1958->1957; no other counters/traces.
Ordinary2504 byte-identical. Focused347/1 ignored; full gates, both3173 replays
and WASM pass. Clippy caught101-line admitted_value; moved context eligibility
into its existing private value-admission owner, without suppressing the gate.
Updated only the obsolete value-role exclusion; iteration remains guarded.
[Selected](evidence/b28-s13-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s13-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s13-run-identity-2026-11-09.json).

Fresh S13 ranking retains Lotus string122 at string(av//*). S14 admits exactly
string(unqualified-child-name//*) in selected values, expression<=4096. Shared
legacy first-node conversion owns selection and string value. Exclude prefixed
or wildcard starting names, rooted/multiple child steps, predicates, other axes,
additional steps and other roles. Pin document-order selection across parents,
empty first selected element, no descendants, namespace exclusion at the starting
step, namespace inclusion in wildcard descendants, Unicode, whitespace views,
versions1/2/3, node/string/result controls, cancellation and reuse. Stop after
focused/full gates, dual3173 replay and WASM; no general conversion expansion.

### B28 S14 complete — 2026-11-09 — 14/30

Selected1160->1161 (+1): Lotus string122 exact. Initialized1213->1214,
success1199->1200, initialization failures1957->1956. No other counters/traces;
ordinary2504 byte-identical. Focused348/1 ignored; workspace2675/105 ignored
(S13 workspace2674/105). Full repository gates, both3173 replays, WASM and490
source identities pass.
[Selected](evidence/b28-s14-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s14-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s14-run-identity-2026-11-09.json),
[progress](evidence/b28-progress-2026-11-09.md).

S13-S14 add2 exact cases; B28 total1137->1161 (+24), ordinary2504 unchanged.
No unexplained regression or provisional blocker. Sixteen authorized slices
remain; no S15 declared. Re-rank unchanged refusals before choosing the next
scope. Preserve current-relative and string-conversion exclusions. The private
value-admission parent is1981 lines; review responsibility pressure before further
substantial additions rather than suppressing size gates. All processes finished;
changes remain uncommitted. No routine approval needed; no public/default/authority/
ownership/promotion change.

### B28 S15 declared — 2026-11-09 — 14/30 complete

Fresh S14 ranking retains Lotus select86 at count(current()); its later
following-sibling predicate remains outside this slice. S15 admits exactly
count(current()) as a selected value through shared legacy count lowering.
Exclude predicates, relative paths, wrappers, alternate arguments and other roles.
Pin document/element/text/comment/PI singleton counts, nested/restored focus,
views, versions1/2/3, node/result controls, cancellation/reuse. Stop after full
gates, dual3173 replay and WASM even if only a named admission blocker closes.
ADR-0004 review: the1981-line value-admission parent remains private eligibility,
with arithmetic/predicate subjects already extracted; this exact addition extends
its existing small context-value helper, with no new responsibility. Retain it
for this bounded slice; review any larger family addition separately.

### B28 S15 complete; S16 declared — 2026-11-09 — 15/30

Selected1161 unchanged; ordinary2504 byte-identical. All counters unchanged.
Lotus select86 advances to following-sibling::*[count(current())] at810..873;
this closes its named singleton-count admission blocker, not an exact case.
Focused349/1 ignored; full gates, both3173 replays and WASM pass. No regression.
[Selected](evidence/b28-s15-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s15-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s15-run-identity-2026-11-09.json).

Fresh S15 trace motivates S16: admit exactly
following-sibling::*[count(current())] as a selected value. Shared existing legacy
current-path lowering owns the singleton-count numeric predicate and first-node
conversion. Exclude other axes, named tests, current() Boolean predicates, nested
predicates/steps, and iteration/dispatch/copy roles. Pin first following element
rather than text/preceding sibling, no following element, empty first element,
namespace wildcard, multiple contexts/restored focus, views, versions1/2/3,
node/string/result controls, cancellation and reuse. Stop after focused/full gates,
dual3173 replay and WASM; no wider predicate admission.

### B28 S16 complete — 2026-11-09 — 16/30

Selected1161->1162 (+1): Lotus select86 exact. Initialized1214->1215,
success1200->1201, initialization failures1956->1955. No other counters/traces;
ordinary2504 byte-identical. Focused350/1 ignored; workspace2677/105 ignored
(S15 workspace2676/105). Full repository gates, both3173 replays, WASM and490
source identities pass.
[Selected](evidence/b28-s16-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s16-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s16-run-identity-2026-11-09.json),
[progress](evidence/b28-progress-2026-11-09.md).

S15 closes a named admission blocker with no exact gain; S16 earns select86.
B28 total1137->1162 (+25), ordinary2504 unchanged. No unexplained regression or
provisional blocker. Fourteen authorized slices remain; no S17 declared. Re-rank
unchanged refusals before the next scope, rather than continuing current() by
habit. Wider predicates and roles remain guarded. All processes finished; changes
remain uncommitted. No routine approval needed; no public/default/authority/
ownership/promotion change.

### B28 S17 declared — 2026-11-09 — 16/30 complete

Fresh S16 ranking retains Lotus select85 at following-sibling::ch[current()]
and the same stylesheet's grouped first-node form. S17 admits only selected
value following-sibling::unqualified-name[current()] and (that-expression)[1],
length<=4096. Existing shared legacy current-path lowering owns semantics.
Exclude wildcard/prefixed tests, other axes, other group indices, nested predicates,
additional steps and iteration/dispatch/copy roles. Pin nonempty current-node
Boolean truth independently of its string value, first matching following sibling,
namespace exclusion, absent/empty first result, grouping parity, restored focus,
views, versions1/2/3 and node/string/result controls, cancellation/reuse. Stop after
full gates, dual3173 replay and WASM; no general predicate or grouping admission.

### B28 S17 complete; S18 declared — 2026-11-09 — 17/30

Selected1162->1163 (+1): Lotus select85 exact. Initialized1215->1216,
success1201->1202, initialization failures1955->1954. No other counters/traces;
ordinary2504 byte-identical. Focused351/1 ignored; full gates, dual3173 replay
and WASM pass. No unexplained regression or provisional blocker.
[Selected](evidence/b28-s17-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s17-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s17-run-identity-2026-11-09.json).

Fresh S17 ranking retains Lotus select18 at for-each comment (). S18 admits
comment followed by optional XML whitespace and empty parentheses as selected
iteration, length<=4096; use the shared lexical helper and path normalization.
Exclude argument whitespace/arguments, prefixed names, other spaced node tests,
extra steps/predicates and other roles. Existing body admission remains unchanged;
xsl:copy in the fixture may remain the next blocker. Pin comment-only direct
children, no recursive selection, source order/focus, empty content, XML whitespace
spellings, versions1/2/3, node/string/result controls, cancellation/reuse. Stop after
full gates, dual3173 replay and WASM, without widening copy semantics.

### B28 S18 complete — 2026-11-09 — 18/30

Selected1163 unchanged; ordinary2504 byte-identical. All counters unchanged;
only Lotus select18 advances from comment () iteration to xsl:copy at504..515.
This closes a named lexical admission blocker without exact credit; copy remains
unsupported. Focused352/1 ignored; workspace2679/105 ignored (S17 workspace2678/105).
Full gates, both3173 replays, WASM and490 source identities pass. Clippy initially
flagged the nested Boolean guard; named the bounded comment_selection alongside
existing selection checks, preserving scope without suppression, then reran gates.
[Selected](evidence/b28-s18-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s18-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s18-run-identity-2026-11-09.json),
[progress](evidence/b28-progress-2026-11-09.md).

S17 earns select85; S18 closes the select18 lexical blocker only. B28 total
1137->1163 (+26); ordinary2504 unchanged. No unexplained regression or provisional
blocker. Twelve authorized slices remain; no S19 declared. Re-rank before the next
scope. Copy semantics require fresh scope/ownership review; do not widen them just
to finish select18. The value-admission parent is1998 lines, so inspect decomposition
before another family addition. All processes finished; changes remain uncommitted.
No routine approval needed; no public/default/authority/ownership/promotion change.

### B28 S19 declared — 2026-11-09 — 18/30 complete

Fresh S18 ranking retains Lotus position86/87 at chapter//footnote[1/2]. S19
admits iteration on unqualified-name//unqualified-name[unsigned0..128], length
<=4096. Shared legacy path selection owns per-parent indexing, ordering and focus.
Exclude rooted/wildcard/prefixed names, global grouped indexing, other predicates,
extra steps and value/count/dispatch/copy roles. Existing body guards stay closed;
position86 may advance to xsl:copy without exact credit. Pin multiple parents,
nested groups, namespace exclusions, zero/out-of-range indices, document order,
position/size/restored focus, views, versions1/2/3, budgets/cancellation/reuse.
Use existing private selection_predicates and descendant-iteration test modules;
no new responsibility in the1998-line eligibility parent. Stop after full gates,
dual3173 replay and WASM; no automatic copying or broader position semantics.

### B28 S19 complete; S20 declared — 2026-11-09 — 19/30

Selected1163->1164 (+1): Lotus position87 exact. Position86 advances to xsl:copy
at652..662 without credit. Initialized1216->1217, success1202->1203,
initialization failures1954->1953; no other counters/traces. Ordinary2504
byte-identical. Focused353/1 ignored; full gates, dual3173 replay and WASM pass.
Replaced one historical B26 exclusion of the now-admitted indexed family with
index129; neighboring exclusions stay guarded. No unexplained regression.
[Selected](evidence/b28-s19-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s19-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s19-run-identity-2026-11-09.json).

Fresh S19 ranking retains Lotus position88 at (chapter//footnote)[2]. S20 admits
one grouping pair around the same named-child/named-descendant path followed by
unsigned0..128 index, selected iteration only, length<=4096. Shared path parser
owns global document-order indexing; do not rewrite it as the per-parent form.
Exclude nested grouping, wildcard/prefixed names, other predicates/steps and other
roles. Pin global versus per-parent selection, multiple parents, namespace
exclusions, zero/out-of-range positions, focus/size, views, versions1/2/3,
node/result budgets, cancellation/reuse. Reuse the existing small private
selection predicate owner. Stop after full gates, dual3173 replay and WASM.

### B28 S20 withdrawn; early review — 2026-11-09 — 19/30 complete

The S20 preflight failed with Unsupported/FXXP1001 for (chapter//footnote)[0].
Inspection of parse_complete_path_position_filter shows the shared complete-path
filter recognizes only [last()], not general numeric indices. Existing reverse-axis
specializations do not establish support for this descendant sequence. Thus the
planned admission-only slice cannot meet its objective through existing parsing.
No production parser change was attempted. Withdrew the S20 admission and test
candidate; all490 source/script/catalog hashes match the verified S19 capture.
No S20 corpus replay or exact credit is claimed. S19 remains19/30, selected1164,
ordinary2504. Workspace2680/105 ignored, focused353/1 ignored, full gates and WASM
passed at that identical source checkpoint. No unexplained corpus regression.

Early stop: completing the declared slice requires expanding into shared parser
support, invoking the maintainer's beyond-declared-scope review rule. S20 is not
completed and does not consume a slice; eleven remain in this batch. Recommended
review: authorize a revised bounded slice for whole-sequence numeric position
filters using the existing sequence_position_predicate owner, with shared parser/
runtime regressions and both-profile replay; alternatively defer position88 and
resume a fresh frontier ranking. This is a scope decision, not yet evidence that
an AR/ADR is required. Do not rewrite grouped indexing into per-parent indexing.
Changes remain uncommitted; all work processes finished.

### B28 S20 revised scope authorized — 2026-11-09 — 19/30 complete

Maintainer authorized bounded shared-parser support after the early review.
Extend the existing complete-sequence position-filter parser with unsigned integer
literal indices representable as usize (zero selects none); reuse its existing
PositionPredicate and charged complete-sequence evaluator. Preserve [last()] and
reverse-axis behavior. Selected admission remains one grouping pair around
name//name followed by index0..128, iteration only. No general expression predicates,
new runtime owner, facade/default or profile promotion. Pin whole-sequence versus
step-local order, reverse-axis order, empty/zero/out-of-range, overflow refusal,
provenance, selected views/focus/control and shared parser regressions. Run focused
shared/selected tests, full gates, both conserved replays and WASM. Stop after that
scope; no general grouping grammar expansion. This supersedes withdrawn S20 scope,
not its recorded failure; completion still counts as one slice.

S20 preflight correction: unrestricted numeric grouping recognition captured
QT3 K2-Axes-43's arithmetic sequence (1, 5 * /)[1], changing expected dynamic
missing-context behavior into static XPST0003. The unchanged workspace regression
caught it before corpus replay. Restricted the new numeric recognition to simple
location-path steps (existing names/axes/wildcards/parent/self); unsupported grouped
arithmetic, function and sequence shapes stay with existing compiler handling.
The unchanged QT3 missing-context suite and new parser probe now pass. No diagnostic
expectation was weakened. Also corrected the new test's PathFailure enum access
and Clippy's single_match_else style finding. Full rerun pending.

### B28 revised S20 complete; scope blocker closed — 2026-11-09 — 20/30

Selected1164->1165 (+1): Lotus position88 exact. Initialized1217->1218,
success1203->1204, initialization failures1953->1952; no other counters/traces.
Ordinary2504 report byte-identical. Focused354/1 ignored; workspace2682/105 ignored.
Shared parser tests, unchanged QT3 missing-context regression, all repository
gates, dual3173 replay, WASM and491 source identities pass.
[Selected](evidence/b28-s20-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s20-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s20-run-identity-2026-11-09.json),
[progress](evidence/b28-progress-2026-11-09.md).

Authorized parser-scope blocker closed. S20 counts once; the withdrawn candidate
is historical evidence only. B28 total1137->1165 (+28); ordinary2504 unchanged.
No unresolved correctness or architectural blocker and no unexplained regression.
Ten authorized slices remain; no S21 declared. Re-rank unchanged refusals before
another scope. Numeric complete-sequence parsing remains limited to simple paths;
no broad arithmetic/function grouping, public/default or promotion change.
All processes finished; changes remain uncommitted. Routine continuation needs no
new approval within the remaining authorization and existing early-stop rules.

### B28 S21 declared — 2026-11-09 — 20/30 complete

Fresh S20 ranking retains Lotus position90 at chapter/descendant::footnote[6].
S21 admits ungrouped name/descendant::name[unsigned0..128] in selected iteration,
length<=4096. Shared legacy path selection owns descendant proximity per origin;
no parser/runtime change. Exclude grouped explicit-axis forms, prefixed/wildcard
names, other axes, extra steps/predicates and value/count/dispatch/copy roles.
Pin per-origin descendants versus per-parent // and global grouping, nested and
multiple origins, namespace exclusions, zero/out-of-range, ordering/focus, views,
versions1/2/3, node/result budgets, cancellation/reuse. Extend only existing private
selection-predicate owner; stop after full gates, dual3173 replay and WASM.

### B28 S21 complete; S22 declared — 2026-11-09 — 21/30

Selected1165->1166 (+1): Lotus position90 exact. Initialized1218->1219,
success1204->1205, initialization failures1952->1951. No other counters/traces;
ordinary2504 byte-identical. Focused355/1 ignored; full gates, dual3173 replay
and WASM pass. No unexplained regression or provisional blocker.
[Selected](evidence/b28-s21-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s21-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s21-run-identity-2026-11-09.json).

Fresh S21 ranking retains Lotus select14 at preceding-sibling::child1|//child3.
S22 admits exactly two union branches: one unqualified named preceding-sibling,
one root-descendant unqualified name, either presentation order, selected iteration
only, expression<=4096. Preserve existing pure descendant-union admission. Shared
selection owns document order/dedup and focus. Exclude other axes, wildcard/prefixed
names, predicates/extra steps, third mixed branch and other roles. Pin reverse-axis
versus union order, overlapping selections/dedup, empty arms, namespace exclusions,
restored focus, views, versions1/2/3, node/result budgets and cancellation/reuse.
ADR-0004: move existing union eligibility unchanged into the existing private
selection-predicate module, then extend that owner; retain all old union tests.
Stop after full gates, both3173 replays and WASM; no general union grammar expansion.

### B28 S22 complete — 2026-11-09 — 22/30

Selected1166->1167 (+1): Lotus select14 exact. Initialized1219->1220,
success1205->1206, initialization failures1951->1950. No other counters/traces;
ordinary2504 byte-identical. Focused356/1 ignored; workspace2684/105 ignored
(S21 workspace2683/105). Full gates, dual3173 replay, WASM and491 source identities
pass. Union eligibility extraction corrected a missing private re-export during
preflight; no semantics changed outside declared admission. Parent1985 lines;
selection_predicates157 lines, private eligibility only, no runtime dependency.
[Selected](evidence/b28-s22-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s22-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s22-run-identity-2026-11-09.json),
[progress](evidence/b28-progress-2026-11-09.md).

S21-S22 add2 exact cases; B28 total1137->1167 (+30), ordinary2504 unchanged.
No unexplained regression or provisional blocker. Eight authorized slices remain;
no S23 declared. Re-rank current refusals before another slice; no automatic
expansion of axes, unions or construction. All processes finished; changes remain
uncommitted. No routine approval needed; no public/default/authority/ownership/
promotion change.

### B28 S23 declared — 2026-11-09 — 22/30 complete

Fresh S22 ranking retains Lotus position91 at (section//@title)[7]. S23 admits
(name//@name)[unsigned0..128] in selected iteration, expression<=4096, unqualified
names and one grouping pair only. Existing shared complete-sequence position and
ordinary source-node owners remain unchanged. Exclude ungrouped indexed attributes,
wildcard/prefixed names, extra steps/predicates and other roles. No construction,
namespace-node or ownership expansion. Pin attributes on origin and descendants,
multiple origins/global order, namespace distinctions, zero/out-of-range, focus/
size/outer restoration, views, versions1/2/3, budgets/cancellation/reuse. Body guards
stay closed. Stop after full gates, dual3173 replay and WASM.

### B28 S23 complete — 2026-11-09 — 23/30

Selected1167 unchanged; position91 advances from grouped attribute iteration to
name(..) at764..797. No other trace/counter change; ordinary2504 byte-identical.
Focused357/1 ignored; workspace2685/105 ignored. Full gates, dual3173 replay,
WASM and491 source identities pass. This closes the named iteration blocker;
no exact credit claimed. Seven slices remain authorized; no S24 declared.
[Selected](evidence/b28-s23-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s23-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s23-run-identity-2026-11-09.json).
No unexplained regression or new ownership/authority seam. Changes uncommitted.

### B28 S24 declared — 2026-11-09 — 23/30 complete

Fresh S23 ranking and unchanged position91 now identify name(..) at764..797.
Admit exactly name(..) in selected value expressions using the existing shared
parent-path/name evaluator. Exclude other parent-path forms, local-name/namespace-uri
parent arguments, namespace-node focus, constructed-tree/secondary-document
ownership and other expression roles. Pin document/element/attribute/text/comment
focus, qualified owner names, empty parent, focus restoration, whitespace views,
versions1/2/3, exact/one-less work budgets, cancellation and reuse. No runtime or
parser change intended. Stop after full gates, dual3173 replay and WASM; if shared
behavior fails, stop rather than extending this scope.

### B28 S24 complete — 2026-11-09 — 24/30

Selected1167->1168 (+1): Lotus position91 exact. Initialized1220->1221,
success1206->1207, initialization failures1950->1949. No other trace/counter
change; ordinary2504 byte-identical. Focused358/1 ignored; workspace2686/105
ignored. Full verification, dual3173 replay, WASM and491 source identities pass.
The existing shared parent-name evaluator required no implementation change.
[Selected](evidence/b28-s24-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s24-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s24-run-identity-2026-11-09.json),
[progress](evidence/b28-progress-2026-11-09.md).

S23-S24 add1 exact case; B28 total1137->1168 (+31), ordinary2504 unchanged.
No unexplained regression or provisional blocker. Six authorized slices remain;
no S25 declared. Re-rank unchanged refusals before continuing; no automatic
expansion of parent paths or construction. All processes finished; changes remain
uncommitted. No routine approval needed; no public/default/authority/ownership/
promotion change.

### B28 S25 declared — 2026-11-09 — 24/30 complete

Fresh S24 ranking identifies Microsoft Whitespaces91429–91432 at
count(html/child::node()). Admit count(name/child::node()) for one unqualified
named origin, value expressions only and existing4096-byte bound. Reuse shared
path/count semantics. Exclude additional origin steps, wildcards/prefixes,
predicates, descendant queries and other roles. The fixtures' second query
count(//child::node()[parent::html]) stays guarded. Pin direct versus descendant
children, element/text/comment/PI children, attribute exclusion, multiple origins,
namespace distinctions, whitespace views, versions1/2/3, exact/one-less budgets,
cancellation and reuse. Stop after full gates, both3173 replays and WASM; no
runtime/parser expansion intended or authorized by this slice.

### B28 S25 complete — 2026-11-09 — 25/30

Selected1168 unchanged; all four Whitespaces91429–91432 advance to the second
count query. No other counter/trace change; ordinary2504 byte-identical.
Focused359/1 ignored; workspace2687/105 ignored. Full gates, dual3173 replay,
WASM and491 source identities pass. Named child-node count blocker closed;
no exact credit claimed. Five slices remain authorized.
[Selected](evidence/b28-s25-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s25-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s25-run-identity-2026-11-09.json).

### B28 S26 declared — 2026-11-09 — 25/30 complete

Fresh S25 ranking confirms Whitespaces91429–91432 now first refuse
count(//child::node()[parent::html]). Admit exactly the generalized family
count(//child::node()[parent::name]), one unqualified parent name, expression
bound4096, value role only. Reuse shared root-descendant traversal, parent-name
predicate, normalization and count. Exclude self/following axes, wildcard/prefixed
parent names, compound/additional predicates and relative variants. Pin rooted
behavior under nested focus, multiple/nested parents, node kinds, namespace
exclusions, deduplication, whitespace views, versions1/2/3, budgets/cancellation
and reuse. Stop after full gates, dual3173 replay and WASM. No parser/runtime
change is within this slice; unexpected missing support returns for reassessment.

### B28 S26 complete — 2026-11-09 — 26/30

Selected1168->1172 (+4): Microsoft Whitespaces91429–91432 exact.
Initialized1221->1225, success1207->1211, initialization failures1949->1945.
No other counter/trace change; ordinary2504 byte-identical. Focused360/1 ignored;
workspace2688/105 ignored. Full gates, dual3173 replay, WASM and491 source
identities pass. The initial focused run caught S25's now-obsolete negative
assertion; replace it with the still-excluded extra predicate, while S26's positive
and control probes own the admitted family. No shared parser/runtime changes.
[Selected](evidence/b28-s26-selected-report-2026-11-09.txt),
[ordinary](evidence/b28-s26-baseline-report-2026-11-09.txt),
[identity](evidence/b28-s26-run-identity-2026-11-09.json).

ADR-0004 cohesion review: value_admission/mod.rs is2003 lines after two small
branches in the existing child-kind-count eligibility helper. Retain this bounded
change: it adds no runtime state, ownership, dependency or evaluator and remains
private lexical admission. The213-line axis-count test unit is cohesive. Before
another count-family extension, reassess moving count eligibility together into
an existing private subject module; no mechanical line-count-only split here.

S25-S26 add4 exact cases; B28 total1137->1172 (+35), ordinary2504 unchanged.
No unexplained regression or provisional blocker. Four slices remain authorized;
no S27 declared. Re-rank unchanged refusals before continuing. All processes
finished; changes uncommitted. No routine approval needed; preserve early stops.

### B28 S27 declared — 2026-11-11 — 26/30 complete

Fresh S26 ranking identifies Microsoft Whitespaces91433–91436 at
count(//self::node()[parent::html]). Admit this rooted count family with exactly
one unqualified parent name,4096-byte bound, value role only. Reuse shared
self-axis traversal, parent filtering, deduplication and counting. Exclude other
axes, relative forms, wildcard/prefixed parents and extra predicates. Pin nested
focus/root origin, nested/multiple parents, node kinds, namespace distinctions,
views, versions1/2/3, exact/one-less limits, cancellation and reuse.
Before extension, move existing child_kind_count eligibility unchanged to the
existing private selection_predicates owner, then add the self alternative there.
No runtime/parser/authority/ownership change. Stop after full verification,
dual3173 replay and WASM; shared-semantic failure requires reassessment.

### B28 S27 complete — 2026-11-11 — 27/30

Selected1172->1176 (+4): Microsoft Whitespaces91433–91436 exact.
Initialized1225->1229; success1211->1215; initialization failures1945->1941.
No other trace/counter movement; ordinary2504 byte-identical. Focused361/1;
workspace2689/105. Full verification, dual3173 replay, WASM and491 identity
checks pass. Count eligibility moved to the existing private selection-predicate
module; no evaluator/state/dependency boundary changed. S26's negative self-query
control is now covered positively by S27; a following-axis exclusion remains.
[Selected](evidence/b28-s27-selected-report-2026-11-11.txt),
[ordinary](evidence/b28-s27-baseline-report-2026-11-11.txt),
[identity](evidence/b28-s27-run-identity-2026-11-11.json).
Three authorized slices remain; changes uncommitted.

### B28 S28 declared — 2026-11-11 — 27/30 complete

Fresh S27 ranking retains Microsoft Attributes84169 (and catalog83822) at bare
parent iteration. Admit exactly .. in selected xsl:for-each via shared ordinary
node selection. Exclude repeated/explicit/named parent paths, other roles,
namespace-node and temporary/secondary-owner expansion; body guards stay closed.
Pin empty document parent, element/document/attribute navigation, singleton
position/last, outer-focus restoration, views, versions1/2/3, limits/cancellation
and reuse. Stop after full gates, dual3173 replay and WASM. No runtime/parser
change intended; unexpected shared-semantic failure returns for reassessment.

### B28 S28 complete — 2026-11-11 — 28/30

Selected1176 unchanged. Attributes83822 and84169 advance past bare-parent
iteration to later guards at325..360 and329..369 respectively (84169's next
iteration is ancestor::node()). No other trace/counter change; ordinary2504
byte-identical. Focused362/1 ignored; workspace2690/105 ignored. Full verification,
dual3173 replay, WASM and491 source identities pass.
[Selected](evidence/b28-s28-selected-report-2026-11-11.txt),
[ordinary](evidence/b28-s28-baseline-report-2026-11-11.txt),
[identity](evidence/b28-s28-run-identity-2026-11-11.json).

S27-S28 add4 exact cases; B28 total1137->1176 (+39). The S27 extraction leaves
value_admission/mod.rs1973 lines and selection_predicates.rs199 lines. That child
owns lexical eligibility only; no runtime state, ownership or new dependency.
No unexplained regression or provisional blocker. Two authorized slices remain;
no S29 declared. Re-rank unchanged refusals before continuing; do not broaden
ancestor semantics merely because it is the next visible guard. All processes
finished; changes uncommitted. No routine approval needed; preserve early stops.

### B28 S29 declared — 2026-11-11 — 28/30 complete

Fresh S28 ranking confirms Attributes83822 at ancestor::* and84169 at
ancestor::node() iteration. Admit exactly these two ancestor selections through
shared XPath/runtime. Exclude named ancestors, predicates, extra steps and other
roles. Pin empty document ancestors, element versus document inclusion, attribute
owners, document-order iteration, position/last and restored outer focus, views,
versions1/2/3, exact/one-less limits, cancellation and reuse. No runtime/parser or
ownership change. Stop after full gates, dual3173 replay and WASM; unexpected
shared behavior requires reassessment rather than expanding this slice.

### B28 S29 complete — 2026-11-11 — 29/30

Selected1176->1178 (+2): Attributes83822/84169 exact. Initialized1229->1231,
success1215->1217, initialization failures1941->1939. No other trace/counter
change; ordinary2504 byte-identical. Focused363/1 ignored; workspace2691/105
ignored. Full gates, dual3173 replay, WASM and491 identities pass. B18's old
ancestor::* refusal assertion now checks still-excluded ancestor::*[1]; S29
positively covers the admitted family. No shared evaluator or parser changes.
[Selected](evidence/b28-s29-selected-report-2026-11-11.txt),
[ordinary](evidence/b28-s29-baseline-report-2026-11-11.txt),
[identity](evidence/b28-s29-run-identity-2026-11-11.json).
One slice remains authorized; changes uncommitted.

### B28 S30 declared — 2026-11-11 — 29/30 complete

Fresh S29 ranking identifies rooted all-element iteration in Lotus variable49,
Microsoft Completeness84351 and Elements89107. Admit exactly //* in for-each
through shared selection. Exclude corresponding value/copy roles, predicates,
extra steps and other newly guarded bodies. Pin root origin under nested focus,
every element exactly once in document order (including root and namespace-qualified
elements), non-element exclusion, position/last, restored focus, empty outer selection,
views, versions1/2/3, exact/one-less budgets, cancellation and reuse. No parser,
runtime, ownership or authority change. Stop after full gates, dual3173 replay,
WASM and B28 completion review; no S31 or next batch without maintainer review.

### B28 S30 complete — 2026-11-11 — 30/30

Selected1178->1180 (+2): Completeness84351 and Elements89107 exact.
Initialized1231->1233, success1217->1219, initialization failures1939->1937.
Variable49, Attributes89461 and AVTs77589/77592 advance to later guarded body
locations; the latter three remain unsupported expected-error cases, not credits.
No other counter/trace change; ordinary2504 byte-identical. Focused364/1 ignored;
workspace2692/105 ignored. Full gates, dual3173 replay, WASM and491 identities
pass. Old descendant negative assertion //* now checks excluded //*[1]; positive
coverage moved to S30. Empty-input control uses an empty outer selection over a
valid XML document, not an invented rootless principal XML document.
[Selected](evidence/b28-s30-selected-report-2026-11-11.txt),
[ordinary](evidence/b28-s30-baseline-report-2026-11-11.txt),
[identity](evidence/b28-s30-run-identity-2026-11-11.json).

### B28 completion — 30/30 — maintainer review required — 2026-11-11

Selected1137->1180 (+43), ordinary2504 unchanged across all30 reports (one hash).
No unexplained regression or unresolved provisional blocker. S20's scope issue
was explicitly authorized and closed; its rejected candidate is not a slice.
[Completion review](evidence/b28-completion-review-2026-11-11.md) records gains,
dispositions, controls and recommendation. No further slice authorized in B28.
Stop for maintainer review under the approved thirty-slice interval. Changes
remain uncommitted; no new default/public/profile-promotion/conformance claim.

## Live B29 register — 2026-11-11

Maintainer instruction to commit and continue accepts B28 and authorizes another
bounded30-slice batch. B28 committed as34b9d44b with preceding B27 work. Start:
selected1180/3173, ordinary2504/3173. R0 remains9/9. Existing scope and early-stop
rules apply; no new architecture, authority, public/default/promotion decision.
Count persists across sessions and commits. Status0/30; no provisional blockers.

### B29 S1 declared — 2026-11-11 — 0/30 complete

Fresh B28-S30 ranking identifies Whitespaces91437–91440 at
count(html/following::text()). Admit count(name/following::text()) with one
unqualified origin name and4096-byte bound, value role only. Reuse shared following
axis and count; no parser/runtime expansion. Exclude multiple origin steps,
wildcard/prefixed names, predicates, other node kinds and rooted parent-filter
query (the fixtures' next guard). Pin descendant exclusion, following subtree
text inclusion, multiple-origin deduplication, empty sets, namespace distinctions,
views, versions1/2/3, budgets/cancellation/reuse. Stop after full gates, dual3173
replay and WASM. Keep eligibility in the existing private selection module.

### B29 S1 complete — 2026-11-11 — 1/30

Selected1180 unchanged; Whitespaces91437–91440 advance to rooted following-text
parent-filter counts. No other trace/counter change; ordinary2504 byte-identical.
Focused365/1; workspace2693/105. Full gates, dual3173 replay, WASM and491 source
identities pass. Named-origin following-count blocker closed; no exact credit.
[Selected](evidence/b29-s1-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s1-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s1-run-identity-2026-11-11.json).

### B29 S2 declared — 2026-11-11 — 1/30 complete

Fresh S1 ranking confirms the same four cases at
count(//following::text()[parent::html]). Admit this exact family with one
unqualified parent name and4096-byte bound, value role only. Existing shared
following traversal, named-parent predicate and deduplication retain ownership.
Exclude relative variants, wildcard/prefixed parent names, node() selection,
extra predicates and other roles. Pin root origin under nested focus, first text
without a preceding node versus later text, following subtree inclusion,
multi-origin deduplication, direct-parent filtering, namespaces, views,
versions1/2/3, exact/one-less limits, cancellation and reuse. No parser/runtime
expansion. Stop after full gates, dual3173 replay and WASM.

### B29 S2 complete — 2026-11-11 — 2/30

Selected1180->1184 (+4): Whitespaces91437–91440 exact. Initialized1233->1237,
success1219->1223, initialization failures1937->1933. No other trace/counter
change; ordinary2504 byte-identical. Focused366/1 ignored; workspace2694/105
ignored. Full gates, dual3173 replay, WASM and491 source identities pass.
S1's excluded rooted query is now positively covered by S2; its negative check
uses an additional predicate that remains excluded. No runtime/parser changes.
[Selected](evidence/b29-s2-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s2-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s2-run-identity-2026-11-11.json),
[progress](evidence/b29-progress-2026-11-11.md).

B29 status2/30 complete;28 slices remain authorized. No unexplained regression
or provisional blocker. No S3 declared; re-rank unchanged refusals first. All
processes finished. B27/B28 committed as34b9d44b; subsequent B29 work uncommitted.
No routine approval needed; retain all early-stop and authority boundaries.

### B29 S3 declared — 2026-11-11 — 2/30 complete

Fresh S2 ranking identifies Whitespaces91441–91444 at
count(html/my:element/preceding::text()). Admit only count(name/prefix:name/
preceding::text()), two named origin steps, expression bound4096, value role.
Shared static namespace resolution and XPath traversal/count remain authoritative.
Exclude wildcard names, extra/rooted steps, predicates, sibling axis and other
roles. Pin prefix aliases and rebinding, unprefixed/default namespace distinctions,
undeclared-prefix failure, preceding subtrees and ancestor/self exclusion,
multi-origin deduplication, views, versions1/2/3, budgets/cancellation/reuse.
No parser/runtime/authority change intended. Stop after full gates, dual3173
replay and WASM; any unsupported shared seam requires reassessment.

### B29 S3 complete — 2026-11-11 — 3/30

Selected1184->1186 (+2): Whitespaces91441/91442 exact. All four cases execute;
91443/91444 have unusable references and remain uncredited (exclusions11->13).
Initialized1237->1241; success1223->1227; initialization failures1933->1929.
No other trace/counter change; ordinary2504 byte-identical. Focused367/1;
workspace2695/105. Full gates, dual3173 replay, WASM and491 identities pass.
[Selected](evidence/b29-s3-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s3-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s3-run-identity-2026-11-11.json).

### B29 S4 declared — 2026-11-11 — 3/30 complete

Fresh S3 ranking identifies Whitespaces91445–91448 at the sibling variant,
count(name/prefix:name/preceding-sibling::text()). Admit only that sibling
alternative under S3's bounded two-step namespace-aware value-count grammar.
Reuse shared sibling traversal and count. Exclude other axes, predicates,
rooted/extra origin steps and other roles. Pin direct sibling text versus text
inside earlier subtrees, multi-origin deduplication, namespaces/aliases and
undeclared-prefix diagnostics, views, versions1/2/3, limits/cancellation/reuse.
Stop after full gates, dual3173 replay and WASM; no runtime/parser expansion.

### B29 S4 complete — 2026-11-11 — 4/30

Selected1186->1190 (+4): Whitespaces91445–91448 exact. Initialized1241->1245,
success1227->1231, initialization failures1929->1925. No other trace/counter
change; ordinary2504 byte-identical. Focused368/1 ignored; workspace2696/105
ignored. Full gates, dual3173 replay, WASM and491 source identities pass.
S3's excluded sibling form is now positively covered by S4; a following-axis
negative control replaces it. No parser/runtime change or widened ownership.
[Selected](evidence/b29-s4-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s4-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s4-run-identity-2026-11-11.json),
[progress](evidence/b29-progress-2026-11-11.md).

B29 status4/30;26 slices remain authorized. Total1180->1190 (+10); ordinary2504
unchanged. S3/S4 add6 exact and2 additional successful but unusable-reference
cases, uncredited. No unexplained regression or provisional blocker. No S5
declared; re-rank first. All processes finished; B29 work remains uncommitted.

### B29 S5 declared — 2026-11-11 — 4/30 complete

Fresh S4 ranking identifies Lotus namespace21 at em:foo iteration. Admit exactly
one prefix:local child step in selected for-each (two ASCII NCNames,4096-byte
bound). Shared static namespace resolution and ordinary source-node traversal
retain ownership. Exclude qualified multi-step/rooted paths, wildcard QNames,
predicates, axes and other roles; namespace nodes remain guarded. Pin URI-based
matching despite different source prefixes, differing/rebound bindings, default
namespace distinctions, undeclared-prefix diagnostics/provenance, child-only
order/focus/restoration, views, versions1/2/3, exact/one-less limits, cancellation
and reuse. Stop after full gates, dual3173 replay and WASM. No parser/runtime or
public/authority changes intended; unexpected missing support returns for review.

### B29 S5 complete — 2026-11-11 — 5/30

Selected1190->1191 (+1): namespace21 exact. Initialized1245->1246;
success1231->1232; initialization failures1925->1924. No other trace/counter
change; ordinary2504 byte-identical. Focused369/1; workspace2697/105. Full gates,
dual3173 replay, WASM and491 source identities pass.
[Selected](evidence/b29-s5-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s5-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s5-run-identity-2026-11-11.json).

### B29 S6 declared — 2026-11-11 — 5/30 complete

Fresh S5 ranking confirms Import91048/91116 at value-of my:title. Admit one
prefix:local child step in selected legacy value expressions, under S5's4096-byte
lexical bound. Reuse shared static resolution and legacy first-node conversion.
Rename the pure eligibility helper qualified_child_step to reflect its two roles;
no evaluator/representation change. Exclude qualified multi-step/rooted paths,
wildcards/predicates/axes and other roles. Pin prefix URI matching/rebinding,
empty/multiple matches and first-node descendant string value, undeclared-prefix
Invalid diagnostics/provenance, views, versions1/2/3, budgets/cancellation/reuse.
Stop after full gates, dual3173 replay and WASM; no parser/runtime expansion.

### B29 S6 complete — 2026-11-11 — 6/30

Selected1191->1193 (+2): Import91048/91116 exact. Initialized1246->1248;
success1232->1234; initialization failures1924->1922. No other trace/counter
change; ordinary2504 byte-identical. Focused370/1; workspace2698/105. Full gates,
dual3173 replay, WASM and491 source identities pass. Existing p:r refusal now
checks p:r/a, retaining a multi-step guard; S6 owns positive one-step coverage.
[Selected](evidence/b29-s6-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s6-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s6-run-identity-2026-11-11.json),
[progress](evidence/b29-progress-2026-11-11.md).

B29 status6/30;24 slices remain authorized. Total1180->1193 (+13); ordinary2504
unchanged. S5/S6 add3 exact cases without parser/runtime/ownership changes.
No unexplained regression or provisional blocker. No S7 declared; re-rank first.
All processes finished; B29 changes remain uncommitted. No routine approval needed.

### B29 S7 declared — 2026-11-11 — 6/30 complete

Fresh S6 ranking identifies Lotus position80 at count of ancestor::section |
ancestor::simplesect | ancestor::articleinfo. Admit count of2–8 union branches,
each ancestor::unqualified-name, expression bound4096, value role only. Reuse
shared axis evaluation/union deduplication/count. Exclude wildcards/prefixes,
other axes, predicates, grouping, additional steps and other roles. Later indexed
iteration and attribute construction remain guarded. Pin repeated alternatives,
nested repeated ancestor names, ancestor versus self, namespace exclusions,
empty sets, views, versions1/2/3, exact/one-less limits, cancellation and reuse.
Stop after full gates, dual3173 replay and WASM; no parser/runtime expansion.

### B29 S7 complete — 2026-11-11 — 7/30

Selected1193 unchanged; position80 advances from count to grouped indexed ancestor
iteration at659..763. No other trace/counter change; ordinary2504 byte-identical.
Focused371/1; workspace2699/105. Full gates, dual3173 replay, WASM and491 identities
pass. Named union-count blocker closed; no exact credit claimed.
[Selected](evidence/b29-s7-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s7-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s7-run-identity-2026-11-11.json).

### B29 S8 declared — 2026-11-11 — 7/30 complete

Fresh S7 ranking retains string57 at contains(concat(.,literal),concat(literals)).
Admit only that form: left concat has exactly context-node . then one string
literal; right concat has2–8 string literals; total expression<=4096. Value role
only. No general recursive strings, variables, other functions, other argument
order or role. Reuse shared string conversion/concatenation/contains semantics.
Move the existing source-literal string-function eligibility into a private
string_composition module before extending it; shared source-string operand
recognition stays with its current owner. Pin Unicode, embedded commas, empty
strings, descendant string value, views, versions1/2/3, budgets/cancellation/reuse.
Stop after full gates, dual3173 replay and WASM; no runtime/parser expansion.

### B29 S8 complete — 2026-11-11 — 8/30

Selected1193->1194 (+1): string57 exact. Initialized1248->1249;
success1234->1235; initialization failures1922->1921. No other trace/counter
change; ordinary2504 byte-identical. Focused372/1; workspace2700/105. Full gates,
dual3173 replay, WASM and492 source identities pass. New private composition
module54 lines; admission parent1947 lines. Coupling remains lexical eligibility
and the existing source operand helper, with no runtime state or new authority.
Preflight corrected Clippy doc backticks and reapplied repository newline style;
no semantic failures. Existing string-function tests remain in the focused suite.
[Selected](evidence/b29-s8-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s8-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s8-run-identity-2026-11-11.json),
[progress](evidence/b29-progress-2026-11-11.md).

B29 status8/30;22 slices remain authorized. Total1180->1194 (+14), ordinary2504
unchanged. S7 closed the named ancestor count blocker without exact credit; S8
adds1 exact. No unexplained regression or provisional blocker. No S9 declared;
re-rank first. All processes finished; B29 changes remain uncommitted.

### B29 S9 declared — 2026-11-11 — 8/30 complete

Fresh S8 ranking identifies Lotus string105 at concat(/*, /*[@attr='whatsup']).
Admit exactly two concat arguments: one /* and one /*[@name=string-literal],
either order, unqualified attribute name and4096-byte bound. Shared rooted path,
attribute equality and legacy string conversion remain authoritative. Exclude
other paths, wildcard/prefixed attributes, nonliteral comparison, extra arguments
or predicates and other roles. Pin matching/missing/empty/mismatched attributes,
namespace distinctions, root origin under nested focus, descendant string value,
views, versions1/2/3, exact/one-less limits, cancellation and reuse. Stop after
full gates, dual3173 replay and WASM; no parser/runtime expansion.

### B29 S9 complete — 2026-11-11 — 9/30

Selected1194->1195 (+1): string105 exact. Initialized1249->1250;
success1235->1236; initialization failures1921->1920. No other trace/counter
change; ordinary2504 byte-identical. Focused373/1; workspace2701/105. Full gates,
dual3173 replay, WASM and492 source identities pass.
[Selected](evidence/b29-s9-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s9-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s9-run-identity-2026-11-11.json).

### B29 S10 declared — 2026-11-11 — 9/30 complete

Fresh S9 ranking retains position85 at ancestor::foo[1]/@att1. Admit exactly
ancestor::name[1]/@name (unqualified names,4096-byte bound), value role only.
Existing shared reverse-axis position and ordinary attribute selection own
semantics. Exclude grouping, other indices, wildcard/prefixed names, extra steps
and other roles; later grouped variants remain guarded. Pin nearest matching
ancestor rather than first document-order ancestor, ancestor-not-self, missing
attribute on nearest owner (no fallback to farther owner), namespace distinctions,
views, versions1/2/3, limits/cancellation/reuse. Stop after full gates, dual3173
replay and WASM; unexpected shared behavior requires reassessment.

### B29 S10 complete — 2026-11-11 — 10/30

Selected1195 unchanged; position85 advances from ancestor::foo[1]/@att1 to
its grouped ancestor expression. No other trace/counter change; ordinary2504
byte-identical. Focused374/1; workspace2702/105. Full gates, dual3173 replay,
WASM and492 source identities pass. No unexplained regression or provisional
blocker. This slice closes the named ungrouped reverse-axis blocker without
claiming the later grouped forms or an exact-case gain.
[Selected](evidence/b29-s10-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s10-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s10-run-identity-2026-11-11.json),
[progress](evidence/b29-progress-2026-11-11.md).

B29 status10/30;20 slices remain authorized. Total1180->1195 (+15), ordinary2504
unchanged. No S11 declared; re-rank unchanged refusals before continuing.
All processes finished; B29 changes remain uncommitted.

### B29 S11 declared — 2026-11-11 — 10/30 complete

Fresh S10 ranking confirms position85 at grouped ancestor selection. Admit the
four bounded value forms (ancestor::name[1])/@name, (ancestor::name)[1]/@name,
((ancestor::name))[1]/@name and (((ancestor::name)[1])/@name), with unqualified
names and4096-byte cap. Preserve shared reverse-axis versus grouped document-order
position semantics; grouping must not be erased as cosmetic. Exclude other
indices, arbitrary nesting, extra steps/predicates, prefixed/wildcard names and
other roles. Pin inner/outer owner differences, absent attributes without fallback,
self exclusion, namespaces, views, versions1/2/3, limits/cancellation/reuse.
Stop after focused controls, full gates, dual3173 replay and WASM. No shared
parser/runtime expansion; unexpected semantics require review.

### B29 S11 complete — 2026-11-11 — 11/30

Selected1195->1196 (+1): position85 exact. Initialized1250->1251;
success1236->1237; initialization failures1920->1919. No other trace/counter
movement; ordinary2504 byte-identical. Focused375/1; workspace2703/105.
Full gates, dual3173 replay and WASM pass. Grouped versus reverse-axis position
uses the unchanged shared evaluator. No regression or provisional blocker.
[Selected](evidence/b29-s11-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s11-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s11-run-identity-2026-11-11.json).

### B29 S12 declared — 2026-11-11 — 11/30 complete

Fresh S11 ranking retains position82 at count(alpha/*[last()][name()='z']).
Admit count(name/*[last()][name()=literal]) only, unqualified parent name,
string literal<=128 bytes and whole expression<=4096 bytes. Value role only.
Shared per-parent child selection, predicate sequencing, name semantics and
count remain authoritative. Exclude reversed/additional predicates, other
indices/functions, extra path steps and other roles. Pin multiple parents,
empty children, last child mismatches despite an earlier match, namespace names,
text/comment siblings, views, versions1/2/3, exact/one-less controls, cancellation
and reuse. Stop after focused tests, full gates, dual3173 replay and WASM.

### B29 S12 complete — 2026-11-11 — 12/30

Selected1196->1197 (+1): position82 exact. Initialized1251->1252;
success1237->1238; initialization failures1919->1918. No other trace/counter
movement; ordinary2504 byte-identical. Focused376/1; workspace2704/105.
Full gates, dual3173 replay and WASM pass; no regressions or provisional blockers.
[Selected](evidence/b29-s12-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s12-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s12-run-identity-2026-11-11.json).

### B29 S13 declared — 2026-11-11 — 12/30 complete

Fresh S12 ranking retains position10 at foo/a/num/@val. Admit relative paths of
1–8 unqualified named child steps ending in one unqualified named attribute,
4096-byte cap, iteration role only. Existing source attribute-node iteration
already supports //name/@name; reuse the same shared selection and focus model.
Exclude rooted/descendant paths, predicates, wildcard/prefixed names, variables,
sorting and construction. The fixture's later sort remains a separate guard.
Pin order, position/size, attribute name/value, missing attributes, namespaces,
focus restoration, views, versions1/2/3, limits/cancellation/reuse. Stop after
full gates, dual3173 replay and WASM. No ownership or shared runtime change.

### B29 S13 complete — 2026-11-11 — 13/30

Selected1197 unchanged; position10 advances from foo/a/num/@val to its sort
instruction. No other trace/counter movement; ordinary2504 byte-identical.
Focused377/1; workspace2705/105. Full gates, dual3173 replay, WASM and492 source
identities pass. No unexplained regression or provisional blocker.
Preflight replaced B19's obsolete c/@x refusal with positive controlled execution
(including existing parent/following consumers), retaining c/@x[1] as excluded.
Clippy's iteration-function size trigger moved the new pure eligibility helper
to the existing private selection module; no evaluator or ownership change.
[Selected](evidence/b29-s13-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s13-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s13-run-identity-2026-11-11.json),
[progress](evidence/b29-progress-2026-11-11.md).

B29 status13/30;17 slices remain authorized. Total1180->1197 (+17), ordinary2504
unchanged. No S14 declared. Fresh ranking is available; sorting is not implicitly
approved as the next slice. All processes finished; changes remain uncommitted.

### B29 S14 declared — 2026-11-11 — 13/30 complete

Fresh S13 ranking identifies select69 at attribute::*. Admit exactly that explicit
axis in iteration, using existing shared attribute-node selection/focus. Exclude
namespace nodes, predicates, path suffixes, other roles, sorting and attribute
construction. Pin empty-valued and namespaced attributes, namespace declaration
exclusion, empty selection, position/size, parent navigation and focus restoration,
views, versions1/2/3, limits/cancellation/reuse. Attribute order is the existing
private order, not a new standards guarantee. Stop after focused tests, full
gates, dual3173 replay and WASM; the later sort stays separately guarded.

### B29 S14 complete — 2026-11-11 — 14/30

Selected1197 unchanged; select69 advances from attribute::* to sorting. No other
trace/counter movement; ordinary2504 byte-identical. Focused378/1;
workspace2706/105. Full gates, dual3173 replay and WASM pass. Initial test
compilation required the existing controlled-execution import; no semantic defect.
[Selected](evidence/b29-s14-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s14-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s14-run-identity-2026-11-11.json).

### B29 S15 declared — 2026-11-11 — 14/30 complete

Fresh S14 ranking retains position41 at ../../a/b[1]. Admit exactly two parent
steps, two unqualified named child steps and terminal [1] in iteration,4096-byte
cap. Use selected legacy shared path parsing regardless of local version.
Exclude other parent depths/indices, grouping, additional predicates/steps,
namespace-qualified/wildcard names, sorting and other roles. Pin first matching
child per parent rather than one global first, document order and position/size,
empty/missing parents, namespaces, focus restoration, views, versions1/2/3,
limits/cancellation/reuse. Stop after full gates, dual3173 replay and WASM.

### B29 S15 complete — 2026-11-11 — 15/30

Selected1197 unchanged; position41 advances from ../../a/b[1] to its compound
positional xsl:if test. No other trace/counter movement; ordinary2504 byte-identical.
Focused379/1; workspace2707/105. Full gates, dual3173 replay, WASM and492 source
identities pass. S14/S15 each closes a named unchanged-case blocker despite no
exact gain; neither widens automatically into the next guarded instruction.
No unexplained regression or provisional blocker.
[Selected](evidence/b29-s15-selected-report-2026-11-11.txt),
[ordinary](evidence/b29-s15-baseline-report-2026-11-11.txt),
[identity](evidence/b29-s15-run-identity-2026-11-11.json),
[progress](evidence/b29-progress-2026-11-11.md).

B29 status15/30;15 slices remain authorized. Total1180->1197 (+17), ordinary2504
unchanged. No S16 declared. Fresh ranking records position41's positional
condition separately from sorting. All processes finished; changes uncommitted.

### B29 S16 declared — 2026-11-12 — 15/30 complete

Current S15 replay places position41 at position() >= 2 and position() <= 6.
Admit conditional leaves comparing position() with a u32 unsigned literal using
<, <=, > or >=, either operand order;4096-byte expression cap. Existing bounded
Boolean composition and shared lowering remain authoritative. Exclude last()
ordered comparisons, arithmetic, variables, negative/decimal operands and value
or selection roles. Pin inclusive/exclusive boundaries, operand reversal,
compound and/or/not, nested focus/restoration, false-branch static diagnostics,
versions1/2/3, limits/cancellation/reuse. Stop after focused tests, full gates,
dual3173 replay and WASM; no parser/runtime expansion.

### B29 S16 complete — 2026-11-12 — 16/30

Selected1197->1198 (+1): position41 exact. Initialized1252->1253;
success1238->1239; initialization failures1918->1917. No other trace/counter
movement; ordinary2504 byte-identical. Full gates, dual3173 replay and WASM pass.
[Selected](evidence/b29-s16-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s16-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s16-run-identity-2026-11-12.json).

### B29 S17 declared — 2026-11-12 — 16/30 complete

Fresh S16 conditional ranking retains conditional17 at foo < 2. Admit conditional
leaf unqualified-child-name < u32 literal only,4096-byte cap. Shared legacy
node-set numeric comparison and existing Boolean/choose execution remain owners.
Exclude other comparison operators/operand orders, attributes, qualified names,
paths, arithmetic and other roles. Pin existential comparison across children,
empty/NaN/nonnumeric values, descendant text conversion, namespaces, first matching
when only, versions1/2/3, exact/one-less budgets, cancellation/reuse and static
failure in an unexecuted branch. Stop after full gates, dual3173 replay and WASM.

### B29 S17 complete — 2026-11-12 — 17/30

Selected1198->1199 (+1): conditional17 exact. Initialized1253->1254;
success1239->1240; initialization failures1917->1916. No other trace/counter
movement; ordinary2504 byte-identical. Focused381/1; workspace2709/105.
S16 verification totals were380/1 focused and2708/105 workspace.
Full gates, dual3173 replay, WASM and492 current source identities pass.
No unexplained regression or provisional blocker. Both slices use shared
Boolean compilation and execution; no new evaluator or public/default change.
[Selected](evidence/b29-s17-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s17-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s17-run-identity-2026-11-12.json),
[progress](evidence/b29-progress-2026-11-11.md).

B29 status17/30;13 slices remain authorized. Total1180->1199 (+19), ordinary2504
unchanged. No S18 declared; re-rank unchanged cases before further breadth.
All processes finished; changes remain uncommitted.

### B29 S18 declared — 2026-11-12 — 17/30 complete

Fresh S17 conditional ranking retains conditional18 at 2+2 = 4. Admit conditional
leaf u32 + u32 = u32 only,4096-byte cap, through shared Boolean compilation.
Exclude other arithmetic/operators, negative/decimal literals, source/variable
operands and other roles. Pin true/false equality, maximum-u32 operands, existing
Boolean composition, nested conditionals, versions1/2/3, limits/cancellation/reuse
and static failure in unexecuted content. Stop after full gates, dual3173 replay
and WASM; later name(..) equality stays separately guarded. ADR-0004 review:
the1216-line descendant test file now mixes selection and conditional tests;
extract the two recent conditional tests into a private sibling module before
adding this test. Preserve helper access and unchanged reference semantics.

### B29 S18 complete — 2026-11-12 — 18/30

Selected1199 unchanged; conditional18 advances from literal-sum equality to
name(..)='letters'. No other trace/counter movement; ordinary2504 byte-identical.
Full gates, dual3173 replay and WASM pass. Updated obsolete B14 refusal2+2=4 to
excluded three-term sum; new positive/control coverage replaces it. Test-module
path corrected during preflight. Descendant tests1216->1061 lines; cohesive
conditional sibling232 lines. Helpers and evaluator ownership unchanged.
[Selected](evidence/b29-s18-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s18-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s18-run-identity-2026-11-12.json).

### B29 S19 declared — 2026-11-12 — 18/30 complete

Fresh S18 ranking places conditional18 at name(..)='letters'. Admit name(..)
equality with a string literal in either operand order, conditional role only,
through existing source-string conditional/shared Boolean compilation. Exclude
other axes, name arguments/functions, inequality and other roles. Pin lexical
prefix spelling versus namespace URI, default namespace names, document parent
empty name, nested focus, true/false/empty literal comparisons, versions1/2/3,
limits/cancellation/reuse and static errors in unexecuted branches. Stop after
full gates, dual3173 replay and WASM. No navigation or ownership changes.

S19 preflight narrowing: shared Boolean lowering supports unqualified name
literal on the right only. The broader probe returned Unsupported, not an
incorrect result. Keep only name(..)=NCName-literal; prefixed/empty literals and
operand reversal remain explicitly unsupported. Test prefix absence versus
source namespace identity and document-parent false behavior for nonempty names.
No shared compiler expansion is authorized or performed.

### B29 S19 withdrawn / C01 stop — 2026-11-12 — 18/30 complete

Narrowed S19 exposed incorrect shared name(..) equality for a default-namespaced
unprefixed parent. Candidate withdrawn; no S19 completion/corpus credit.
[Correctness stop and reproducer](evidence/b29-c01-parent-name-correctness-stop-2026-11-12.md).
All493 source/script/catalog hashes restored exactly to verified S18.
S18 focused382/1; workspace2710/105; full gates, dual3173 replay and WASM pass.
Selected1199 and ordinary2504 unchanged. B29 is stopped18/30 under the early
correctness-review rule;12 slices remain in the authorized interval but no
further breadth proceeds through C01. Request bounded shared correctness repair
review, not routine slice approval. Changes uncommitted; all processes finished.

### B29 C01 repair authorized — 2026-11-12 — 18/30 complete

Maintainer instructed continuation after the explicit repair recommendation.
Repair shared name(path)=NCName equality: lexical prefix absence, not namespace
URI absence; only the first selected node supplies the name. Keep existing
compiler/admission boundaries, full charged path selection and no new retained
allocation. Pin default namespaces, prefixed nodes, first-node-only behavior,
empty/document parents, attribute names, views and controls. Replay both profiles
before retrying S19; unexpected regressions stop. This is blocker repair, not
an additional semantic breadth slice or authority/public/default change.

### B29 C01 repaired — 2026-11-12 — 18/30 complete

Shared repair passes focused controls, full repository gates, dual3173 replay
and WASM. Selected1199 and ordinary2504 reports unchanged; no trace/disposition
movement. First-node lexical name comparison keeps full charged path selection
and adds no retained allocation. C01 closed; proceed with narrowed S19 only.
[Selected](evidence/b29-c01-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-c01-baseline-report-2026-11-12.txt),
[identity](evidence/b29-c01-run-identity-2026-11-12.json).

### B29 S19 resumed — 2026-11-12 — 18/30 complete

Retain the narrowed scope: name(..)=right-hand NCName literal in conditions.
Prefixed/empty literals, reversed operands, other axes/functions and roles remain
guarded. Reuse the repaired shared Boolean helper. Prove selected versions1/2/3,
default namespaces, prefixed parents, document parents, controls and static
failure behavior; then full gates, dual3173 replay and WASM. Count S19 once only
when these gates pass; withdrawn candidate remains historical evidence.

### B29 S19 complete / C01 closed — 2026-11-12 — 19/30

Selected1199->1200 (+1): conditional18 exact. Initialized1254->1255;
success1240->1241; initialization failures1916->1915. No other trace/counter
movement; ordinary2504 byte-identical. Focused384/1; workspace2712/105.
Full gates, dual3173 replay, WASM and493 source identities pass. C01 shared repair
was independently verified before this slice:383/1 focused,2711/105 workspace,
no corpus movement. No unexplained regression or provisional blocker remains.
[Closure](evidence/b29-c01-parent-name-correctness-stop-2026-11-12.md),
[selected](evidence/b29-s19-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s19-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s19-run-identity-2026-11-12.json).

B29 active19/30;11 slices remain authorized. Total1180->1200 (+20), ordinary2504
unchanged. S19 counted once; C01 repair does not inflate the slice count.
No S20 declared; re-rank before continuation. All processes finished; uncommitted.

### B29 S20 declared — 2026-11-12 — 19/30 complete

Fresh S19 conditional ranking identifies conditional21/22 at 9 mod 3 = 0.
Admit literal u32 mod u32 = u32 conditional leaves only,4096-byte cap, alongside
already admitted literal addition equality. Shared numeric/Boolean lowering owns
remainder and zero-divisor behavior. Exclude negative/decimal operands, other
operators, variables, source operands and other roles. Pin nonzero remainders,
zero dividend/divisor, maximum-u32, nested if within when/otherwise, composition,
versions1/2/3, limits/cancellation/reuse and unexecuted-body static failures.
Stop after full gates, dual3173 replay and WASM; unexpected shared behavior stops.

S20 preflight narrowing: nonzero literal divisors execute correctly; modulo by
zero remains unsupported in the shared constant-comparison path. Require positive
u32 divisors for new modulo admission. Zero-divisor forms stay explicitly
Unsupported, with negative tests; do not expand shared NaN handling for this slice.

### B29 S20 complete — 2026-11-12 — 20/30

Selected1200->1202 (+2): conditional21/22 exact. Initialized1255->1257;
success1241->1243; initialization failures1915->1913. No other trace/counter
movement; ordinary2504 byte-identical. Full gates, dual3173 replay and WASM pass.
Positive literal divisor only; zero remains Unsupported, not a claimed NaN result.
[Selected](evidence/b29-s20-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s20-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s20-run-identity-2026-11-12.json).

### B29 S21 declared — 2026-11-12 — 20/30 complete

Fresh S20 ranking retains conditional19 at name(following-sibling::*[1])='d'.
Admit equality between name(PATH) and right-hand NCName literal where PATH is
following-sibling::*[1], ../following-sibling::*[1], or
../../following-sibling::*[1]. Conditional role only; reuse C01-repaired shared
name comparison and existing path evaluator. Exclude other depths/indices/axes,
reversed operands, prefixed/empty literals, arithmetic and other roles. Pin first
element sibling rather than later match, text/comment exclusion, default versus
prefixed namespace names, empty sets, ancestor-relative navigation, focus
restoration, versions1/2/3, controls and static-error timing. Stop after full
gates, dual3173 replay and WASM; no compiler/runtime generalization.

### B29 S21 complete — 2026-11-12 — 21/30

Selected1202->1203 (+1): conditional19 exact. Initialized1257->1258;
success1243->1244; initialization failures1913->1912. No other trace/counter
movement; ordinary2504 byte-identical. S20 focused385/1, workspace2713/105;
S21 focused386/1, workspace2714/105. Full gates, dual3173 replay, WASM and493
source identities pass. No unexplained regression or provisional blocker.
[Selected](evidence/b29-s21-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s21-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s21-run-identity-2026-11-12.json),
[progress](evidence/b29-progress-2026-11-11.md).

B29 active21/30;9 slices remain authorized. Total1180->1203 (+23), ordinary2504
unchanged. No S22 declared; re-rank unchanged refusals before further breadth.
All processes finished; changes remain uncommitted.

### B29 S22 declared — 2026-11-12 — 21/30 complete

Unchanged conditional23 refuses `(round(3.7) > 3)`. Admit conditional
round(nonnegative decimal literal) > unsigned u32 literal through the existing
shared constant comparator. Bound the argument to a u32 integer part and at most
six fractional digits. Exclude negative/source/variable/nested operands, other
functions/operators and other expression roles. Pin half ties, below/above ties,
false outcomes, versions1/2/3, static branch errors, result budgets and cancellation.
No new evaluator or arithmetic semantics. Stop at focused tests, full gates,
both conserved3173 replays and WASM; reassess the frontier afterward.

### B29 S22 complete — 2026-11-12 — 22/30

Selected1203->1204 (+1): conditional23 exact. Initialized1258->1259,
success1244->1245, initialization failures1912->1911. No other trace/counter
movement; ordinary2504 byte-identical. Focused387/1, workspace2715/105;
full gates, dual3173 replay, WASM and493 source identities pass.
[Selected](evidence/b29-s22-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s22-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s22-run-identity-2026-11-12.json).

### B29 S23 declared — 2026-11-12 — 22/30 complete

Fresh S22 ranking: copy42 first refuses iteration doc//a3[../@pick='yes'].
Admit named-child//named-descendant iteration with one parent named-attribute
string-literal equality predicate (4096-byte expression ceiling). Existing shared
path predicate owns navigation/comparison. Exclude sorting (the next visible
blocker), copying changes, construction, namespace-qualified names, inequality,
reversed operands, deeper parents and additional predicates. Pin parent versus
self/grandparent, missing attributes, exact string comparison, namespace behavior,
document order, effective whitespace views, focus restoration and controls.
Stop at full gates, both replays and WASM; a sorting refusal is a valid outcome.

### B29 S23 complete — 2026-11-12 — 23/30

Selected1204 unchanged; copy42 advances from iteration refusal to xsl:sort.
No counter movement, no added/removed refusals, no unexplained regression.
Ordinary2504 byte-identical. Focused388/1, workspace2716/105; full gates,
both conserved3173 replays, WASM and493 source identities pass.
[Selected](evidence/b29-s23-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s23-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s23-run-identity-2026-11-12.json).

B29 active23/30;7 slices remain authorized. Total1180->1204 (+24), ordinary2504
unchanged. No S24 declared; re-rank unchanged refusals before further breadth.
No provisional blocker. All processes finished; changes remain uncommitted.

### B29 S24 declared — 2026-11-12 — 23/30 complete

Fresh S23 ranking identifies Miscellaneous83996 at iteration .//@*.
Admit exactly this relative descendant-or-self attribute iteration through the
shared path evaluator. Exclude predicates, rooted variants, namespace-node
selection, new copying/construction and ownership changes. Pin document/element/
attribute focus, inclusion of starting element attributes, descendant attributes,
namespace exclusion, value/name/parent, positions, empty sets, whitespace views,
budgets, cancellation/reuse and versions1/2/3. Stop after focused tests, full
gates, both3173 replays and WASM. Same-element attribute order is private behavior,
not an additional standard ordering guarantee.

S24 validation found Clippy function-size pressure. Under ADR-0004, fixed-selector
eligibility moved to private simple_axis_iteration; no selector or execution
semantics changed beyond declared .//@*. Full gates restarted after extraction.

### B29 S24 complete — 2026-11-12 — 24/30

Selected1204->1205 (+1): Microsoft Miscellaneous83996 exact.
Initialized1259->1260, success1245->1246, initialization failures1911->1910.
No other movement; ordinary2504 byte-identical. Focused389/1, workspace2717/105;
full gates, dual3173 replay, WASM and493 source identities pass.
[Selected](evidence/b29-s24-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s24-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s24-run-identity-2026-11-12.json).

### B29 S25 declared — 2026-11-12 — 24/30 complete

Fresh S24 replay retains NamedTemplates84046 at //*[@*]. Admit exactly that
rooted element iteration with any-attribute existence through shared XPath.
Exclude named/compound/additional predicates, relative forms, construction,
namespace-node selection and template changes. Pin root anchoring under nested
focus, empty-valued and qualified attributes, namespace declarations excluded,
multiple attributes yielding one element, default-namespace elements, order,
position/last, effective whitespace views, controls and versions1/2/3.
Stop after full gates, dual3173 replay and WASM; no adjacent grammar widening.

### B29 S25 complete — 2026-11-12 — 25/30

Selected1205 unchanged; NamedTemplates84046 advances from //*[@*] to @*
iteration in its named template. No other trace/counter movement; ordinary2504
byte-identical. Focused390/1, workspace2718/105; full gates, dual3173 replay,
WASM and493 source identities pass.
[Selected](evidence/b29-s25-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s25-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s25-run-identity-2026-11-12.json).

### B29 S26 declared — 2026-11-12 — 25/30 complete

S25 unchanged NamedTemplates84046 now refuses @* iteration. Admit exactly this
abbreviation of already-admitted attribute::* using shared navigation; exclude
predicates, named/namespace axes, construction/copying, ownership and sorting.
Differentially test both spellings on document, element, attribute and text focus;
empty/default/prefixed namespaces, values, parent navigation, same-element
private order, positions, whitespace views, controls and versions1/2/3.
Stop after full gates, both conserved replays and WASM; do not widen further.

S26 focused suite found two historical iteration guards expecting @* refusal.
Replace those obsolete exclusions with still-excluded @*[1]; positive alias
parity is now pinned by S26. Other-role @* refusals remain unchanged.

### B29 S26 complete — 2026-11-12 — 26/30

Selected1205->1206 (+1): NamedTemplates84046 exact. Initialized1260->1261,
success1246->1247, initialization failures1910->1909. No other trace/counter
movement; ordinary2504 byte-identical. Focused391/1, workspace2719/105;
full gates, dual3173 replay, WASM and493 source identities pass.
[Selected](evidence/b29-s26-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s26-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s26-run-identity-2026-11-12.json).

B29 active26/30;4 slices remain authorized. Total1180->1206 (+26), ordinary2504
unchanged. No S27 declared; re-rank unchanged refusals before further breadth.
No provisional blocker. All processes finished; changes remain uncommitted.

### B29 S27 declared — 2026-11-12 — 26/30 complete

Fresh S26 ranking: Microsoft Elements89281 refuses //item[photo]. Admit rooted
named-descendant iteration with one direct named-child existence predicate;
ASCII NCNames, <=4096-byte expression. Reuse shared path selection. Exclude
qualified names, wildcard/compound/deeper predicates, relative forms, copying,
construction and ownership changes. Pin empty-valued child existence, direct
versus deeper child, namespaces, root anchoring, nested matches/deduplication,
positions/order, whitespace views, versions1/2/3 and controls. Stop after focused
and full gates, both3173 replays and WASM.

### B29 S27 complete — 2026-11-12 — 27/30

Selected1206->1207 (+1): Elements89281 exact. Initialized1261->1262,
success1247->1248, initialization failures1909->1908. No other movement;
ordinary2504 byte-identical. Focused392/1, workspace2720/105; full gates,
dual3173 replay, WASM and493 source identities pass.
[Selected](evidence/b29-s27-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s27-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s27-run-identity-2026-11-12.json).

### B29 S28 declared — 2026-11-12 — 27/30 complete

Fresh S27 ranking retains Completeness84359 at //Author/text(). Admit rooted
named-descendant/direct-text-child iteration; ASCII NCName and <=4096 bytes.
Shared path evaluator owns navigation. Exclude descendant text, other node kinds,
predicates, qualified names, copying changes, construction and ownership.
Pin direct text versus nested text, comment/PI splitting, root anchoring under
nested focus, parent/name/value, namespace exclusion, empty sets, positions/order,
whitespace views, budgets/cancellation/reuse and versions1/2/3. Stop after full
gates, both3173 replays and WASM; do not widen copy semantics for this case.

### B29 S28 complete — 2026-11-12 — 28/30

Selected1207 unchanged; Completeness84359 advances to xsl:copy refusal.
No other trace/counter movement; ordinary2504 byte-identical. Focused393/1,
workspace2721/105; full gates, dual3173 replay, WASM and493 identities pass.
[Selected](evidence/b29-s28-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s28-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s28-run-identity-2026-11-12.json).

### B29 S29 declared — 2026-11-12 — 28/30 complete

Fresh S28 ranking: Elements89713 refuses value-of //item[photo]. Reuse the S27
bounded selector guard for the existing selected first-node value lowering.
Same selector grammar/exclusions, no new conversion or iteration semantics.
Pin first matching node only, descendant string content, empty first match versus
later nonempty match, no match, namespaces, root anchoring, whitespace views,
versions1/2/3, budgets and cancellation/reuse. Exclude count/sum/Boolean roles,
new copying/construction/ownership and predicate widening. Stop after focused
and full gates, both3173 replays and WASM.

### B29 S29 complete — 2026-11-12 — 29/30

Selected1207->1208 (+1): Elements89713 exact. Initialized1262->1263,
success1248->1249, initialization failures1908->1907. No other movement;
ordinary2504 byte-identical. Focused394/1, workspace2722/105; full gates,
dual3173 replay, WASM and493 source identities pass.
[Selected](evidence/b29-s29-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s29-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s29-run-identity-2026-11-12.json).

### B29 S30 declared — 2026-11-12 — 29/30 complete

Fresh S29 ranking retains AVTs77575 at //book[@style='textbook']. Admit rooted
named-descendant iteration with existing child_attribute_equality grammar after
removing //, capped4096 bytes. No new predicate semantics. Exclude inequality,
qualified names, compound/additional predicates, relative variants, AVT changes,
construction/copying/ownership and other expression roles. Pin empty versus
missing attributes, namespaces, exact comparison, root anchoring, nested matches,
positions/order, views, versions1/2/3 and controls. Stop after full gates,
dual3173 replay and WASM, then return at30/30 for maintainer review.

### B29 S30 complete — 2026-11-12 — 30/30

Selected1208 unchanged; AVTs77575 advances to literal-result AVT firstName={*}.
No other trace/counter movement; ordinary2504 byte-identical. Focused395/1,
workspace2723/105; full gates, dual3173 replay, WASM and493 identities pass.
[Selected](evidence/b29-s30-selected-report-2026-11-12.txt),
[ordinary](evidence/b29-s30-baseline-report-2026-11-12.txt),
[identity](evidence/b29-s30-run-identity-2026-11-12.json).

### B29 completion30/30 — maintainer review required

Selected1180->1208 (+28); ordinary2504 unchanged across30 byte-identical reports.
Initialized1233->1263, successful1219->1249, initialization failures1937->1907.
Expected-error credits122, execution failures14 and mismatches5 unchanged;
unusable-reference exclusions11->13 remain uncredited. C01 closed; no unresolved
provisional blocker or unexplained regression. S29 focused394/1, workspace2722/105;
S30 focused395/1, workspace2723/105. All required gates and WASM pass.
No B30 declared or authorized. Stop breadth pending maintainer review under the
approved thirty-slice interval. All processes finished; changes uncommitted.
[Completion review](evidence/b29-completion-review-2026-11-12.md).

## Live B30 register — 2026-11-12

Maintainer accepted continuation after B29 via "continue on, work autonomously
for a while". B29 accepted; B30 authorized for up to30 semantic slices, with all
early-stop rules retained. Baselines selected1208/3173, ordinary2504/3173.
No default/public/promotion change. B29 changes remain uncommitted.

### B30 S1 declared — 2026-11-12 — 0/30 complete

Fresh final-B29 ranking has108 xsl:sort first refusals. Concrete unchanged
Lotus sort01 needs one numeric context-node key in for-each. Admit exactly one
leading sort with data-type="number", select absent or ".", order absent,
"ascending" or "descending". Exclude text/language/case/collation, AVTs, multiple
keys, child/attribute/variable/key expressions and apply-templates sorting.
Preflight selected eligibility, then shared compile_sort_keys with an explicit
legacy-conversion input; ordinary wrapper retains its local-version selection.
Shared sequence compilation excludes only returned sort nodes. No second sort
compiler/runtime. Pin stable ties/NaNs, empty and negative values, direction,
post-sort focus positions, original selection order on ties, version1/2/3,
misplaced sort/static errors, unsupported boundaries, budgets/cancel/reuse.
Stop after focused/full gates, dual3173 replay and WASM; stop early if accepted
ownership or selected error timing cannot be preserved.

### B30 S1 complete — 2026-11-12 — 1/30

Selected1208->1222 (+14); initialized1263->1277, successful1249->1263,
initialization failures1907->1893. Exact: Lotus sort01/09/12/13/38 and nine
Microsoft numeric sorting cases listed in the progress record. err092 remains
Unsupported and uncredited, advancing to a later unsupported shape. Ordinary2504
byte-identical; focused396/1, workspace2724/105, full gates, dual3173 replay,
WASM and495 identities pass. No unexplained regression or blocker.
[Selected](evidence/b30-s1-selected-report-2026-11-12.txt),
[ordinary](evidence/b30-s1-baseline-report-2026-11-12.txt),
[identity](evidence/b30-s1-run-identity-2026-11-12.json).

### B30 S2 declared — 2026-11-12 — 1/30 complete

Fresh S1 ranking: copy42 and sort28 refuse numeric sort keys @ordering/@size.
Extend the single numeric-key sort only to one unqualified named attribute
(ASCII NCName, <=4096-byte select). Reuse shared sort select compilation with
selected legacy conversion; no added comparator/runtime. Exclude qualified,
compound/path/variable keys, multiple keys, text/collation and all construction.
Pin missing/empty/invalid numeric attributes, qualified attributes excluded,
stable ties, both directions, source values untouched, sorted focus, versions1/2/3
and controls. Update S1's now-obsolete @v refusal to a qualified attribute guard.
Stop after full gates, both3173 replays and WASM.

### B30 S2 complete — 2026-11-12 — 2/30

Selected1222->1225 (+3): copy42, Microsoft Sorting77548/77559 exact.
Initialized1277->1280, success1263->1266, initialization failures1893->1890.
Sorting84186 advances to xsl:copy; no added refusals or other movement.
Ordinary2504 byte-identical. Focused397/1, workspace2725/105; full gates,
dual3173 replay, WASM and495 identities pass. No unexplained regression/blocker.
[Selected](evidence/b30-s2-selected-report-2026-11-12.txt),
[ordinary](evidence/b30-s2-baseline-report-2026-11-12.txt),
[identity](evidence/b30-s2-run-identity-2026-11-12.json).

B30 active2/30;28 slices remain authorized. Total1208->1225 (+17), ordinary2504
unchanged. No S3 declared; re-rank unchanged cases before selecting further
scope. Fresh first-refusal ranking still has97 sorts, with text, compound keys,
multiple keys and apply-templates sorting explicitly guarded. All processes
finished; changes remain uncommitted. [Progress](evidence/b30-progress-2026-11-12.md).

### B30 S3 declared — 2026-11-12 — 2/30 complete

Fresh S2 ranking retains position48 at numeric sort z[1]. Admit exactly one
unqualified named child with [1] as a single numeric key, <=4096 bytes. Reuse
shared sort-path compilation, selection and legacy numeric conversion. Exclude
other indices, unindexed/multistep/qualified paths, multiple keys, text/collation,
construction and other roles. Pin first child versus later children, direct
versus deeper child, namespaces, missing/empty/invalid values, stable NaNs/ties,
both directions, post-sort positions, versions1/2/3 and controls. Stop after
focused/full gates, both3173 replays and WASM.

### B30 S3 complete — 2026-11-12 — 3/30

Selected1225->1226 (+1): position48 exact. Initialized1280->1281,
success1266->1267, initialization failures1890->1889. No other trace/counter
movement; ordinary2504 byte-identical. Focused398/1, workspace2726/105;
full gates, dual3173 replay, WASM and495 identities pass.
[Selected](evidence/b30-s3-selected-report-2026-11-12.txt),
[ordinary](evidence/b30-s3-baseline-report-2026-11-12.txt),
[identity](evidence/b30-s3-run-identity-2026-11-12.json).

### B30 S4 declared — 2026-11-12 — 3/30 complete

Fresh S3 ranking retains sort21 at numeric position() sort. Admit exactly this
zero-argument context position as the one numeric key, reusing shared SortSelect.
Exclude last(), arithmetic, arguments, multiple keys, text and other roles.
Pin original unsorted selection focus for key evaluation versus sorted body
position/last, nested groups of different lengths, outer-focus restoration,
ascending/descending, whitespace views, versions1/2/3 and controls. Stop after
focused/full gates, both3173 replays and WASM.

### B30 S4 complete — 2026-11-12 — 4/30

Selected1226->1227 (+1): sort21 exact. Initialized1281->1282,
success1267->1268, initialization failures1889->1888. No other movement;
ordinary2504 byte-identical. Focused399/1, workspace2727/105; full gates,
dual3173 replay, WASM and495 identities pass.
[Selected](evidence/b30-s4-selected-report-2026-11-12.txt),
[ordinary](evidence/b30-s4-baseline-report-2026-11-12.txt),
[identity](evidence/b30-s4-run-identity-2026-11-12.json).

### B30 S5 declared — 2026-11-12 — 4/30 complete

Fresh S4 ranking retains sort24 at numeric string-length(.) sort. Admit only
that exact context-string key through shared SortSelect and charged string-value
visitor. Exclude other arguments/zero-argument spelling, arithmetic, multiple
keys, text/collation and other roles. Pin Unicode scalar rather than byte/UTF16
length, combining characters, descendant text, empty keys, stable ties, effective
whitespace views, both directions, versions1/2/3 and controls. Preserve archival
expectations regardless of the fixture's historical comment. Stop after focused/
full gates, dual3173 replay and WASM.

### B30 S5 complete — 2026-11-12 — 5/30

Selected1227->1228 (+1): sort24 exact against unchanged reference.
Initialized1282->1283, success1268->1269, initialization failures1888->1887.
No other trace/counter movement; ordinary2504 byte-identical. Focused400/1,
workspace2728/105; full gates, dual3173 replay, WASM and495 identities pass.
Decomposed test text uses an explicit Unicode escape to preserve its scalar
sequence while satisfying Clippy; no normalization or lint suppression.
[Selected](evidence/b30-s5-selected-report-2026-11-12.txt),
[ordinary](evidence/b30-s5-baseline-report-2026-11-12.txt),
[identity](evidence/b30-s5-run-identity-2026-11-12.json).

B30 active5/30;25 slices remain authorized. Total1208->1228 (+20), ordinary2504
unchanged. No S6 declared. Re-rank unchanged refusals before further breadth;
text/collation/multiple keys and apply-templates sorting remain guarded.
No unexplained regression or provisional blocker. All processes finished;
changes remain uncommitted. [Progress](evidence/b30-progress-2026-11-12.md).

### B30 S6 declared — 2026-11-12 — 5/30 complete

Fresh S5 ranking retains sort25 at numeric count(following-sibling::*) sort.
Admit exactly that one shared CountPath key. Exclude other axes/node tests,
arguments/arithmetic, multiple keys, text/collation and other roles. Pin direct
following element siblings only (not text/comments or descendants), cross-parent
stable count ties, both directions, sorted focus, whitespace views, versions1/2/3
and controls. Stop after focused/full gates, both3173 replays and WASM.

### B30 S6 complete — 2026-11-12 — 6/30

Selected1228->1229 (+1): sort25 exact. Initialized1283->1284,
success1269->1270, initialization failures1887->1886. No other movement;
ordinary2504 byte-identical. Focused401/1, workspace2729/105; full gates,
dual3173 replay, WASM and495 identities pass.
[Selected](evidence/b30-s6-selected-report-2026-11-12.txt),
[ordinary](evidence/b30-s6-baseline-report-2026-11-12.txt),
[identity](evidence/b30-s6-run-identity-2026-11-12.json).

### B30 S7 declared — 2026-11-12 — 6/30 complete

Fresh S6 ranking retains sort02 at default xsl:sort. Admit exactly one context
text key (select absent or '.', data-type absent or 'text'), static direction.
Reuse existing shared legacy English/lower-first compatibility defaults selected
by the graph's explicit legacy conversion flag; this introduces no new locale
policy or completeness claim. Existing numeric eligibility stays unchanged.
Exclude language/case-order/collation hints, text attribute/path/function keys,
AVTs, multiple keys and apply-templates sorting. Pin case tie behavior, stable
equal strings, empty/descendant strings, both directions, explicit/default parity,
versions1/2/3, static timing and controls. Replace obsolete default-sort refusal
with a still-excluded text-attribute key. Stop after focused/full gates, both3173
replays and WASM; unexplained collation regressions trigger early review.

### B30 S7 complete — 2026-11-12 — 7/30

Selected1229->1234 (+5): Lotus position10, sort02/10/11 and Microsoft
Sorting77529 exact. Initialized1284->1290, success1270->1276,
initialization failures1886->1880. sort08 reaches the unchanged host-collation
policy exclusion (not exact). err092's late sort and err096's nonempty sort now
reach shared structural validation: expected-error credits122->124 and
nonsemantic-uncredited304->302. Numbering24/25/26 and Sorting77544 move to later
explicitly unsupported shapes. No previously exact regression; mismatches5 and
execution failures14 unchanged. Ordinary2504 remains byte-identical.

Focused402/1, workspace2730/105; full gates, dual3173 replay, WASM and495
source/script/catalog identities pass. The full gate exposed one additional
obsolete default-sort refusal; it now guards still-excluded text-attribute
sorting, while the positive tests pin admitted context sorting. No gate or
comparison rule was weakened.
[Selected](evidence/b30-s7-selected-report-2026-11-12.txt),
[ordinary](evidence/b30-s7-baseline-report-2026-11-12.txt),
[identity](evidence/b30-s7-run-identity-2026-11-12.json).

B30 active7/30;23 slices remain authorized. Total1208->1234 (+26), ordinary2504
unchanged. No S8 declared. Re-rank unchanged refusals before further breadth;
text attribute/path/function keys, collation hints, multiple keys and
apply-templates sorting remain guarded. No provisional blocker or unexplained
regression. All processes finished; changes remain uncommitted.
[Progress](evidence/b30-progress-2026-11-12.md).

### B30 S8 declared — 2026-11-12 — 7/30 complete

Fresh S7 ranking retains position69 at text @value sorting. Admit one bounded
unqualified named-attribute text key through shared sorting, with default or
explicit text type and static direction. Missing/empty attributes compare as
empty strings; namespace-qualified attributes must not supply an unqualified
key. Pin stable ties, lexical rather than numeric ordering, both directions,
sorted focus, versions1/2/3, budgets/cancellation/reuse and static failures.
Exclude qualified/wildcard/path/function keys, multiple keys, collation hints,
AVTs and apply-templates sorting. position69 has a later apply-templates sort
and need not become exact. Replace obsolete attribute-text refusals with
qualified-attribute refusals. Stop at full gates, both3173 replays and WASM.

### B30 S8 complete — 2026-11-12 — 8/30

Selected1234->1235 (+1): Microsoft Sorting77557 exact. Initialized1290->1291,
success1276->1277, initialization failures1880->1879. Fourteen frontier traces
advance to later explicit refusals, including position69; none regress.
Other counters unchanged; ordinary2504 byte-identical. Focused403/1,
workspace2731/105; full gates, both3173 replays and WASM pass.
[Selected](evidence/b30-s8-selected-report-2026-11-12.txt),
[ordinary](evidence/b30-s8-baseline-report-2026-11-12.txt),
[identity](evidence/b30-s8-run-identity-2026-11-12.json).

### B30 S9 declared — 2026-11-12 — 8/30 complete

Fresh S8 ranking retains sort04 at direct child affiliation text sorting. Admit
one unqualified named direct-child text key through the existing shared path
sort evaluator. Pin first matching child in document order, no later-value
substitution, descendant string value, missing/empty keys, namespace filtering,
stable ties, sorted focus, both directions, effective whitespace views,
versions1/2/3 and exact/one-less/cancellation/reuse controls. Exclude compound
paths, predicates, wildcard/qualified names, functions, multiple keys, collation
hints and apply-templates sorting. Stop after full gates, both3173 replays and
WASM; do not widen into the adjacent compound-path family.

### B30 S9 complete — 2026-11-12 — 9/30

Selected1235->1241 (+6): Lotus sort04; Microsoft Attributes81483/81546 and
Sorting77530/81685/81686 exact. Initialized1291->1297, success1277->1283,
initialization failures1879->1873. Sorting81687 reaches the existing missing
xsl:value-of select diagnostic (FXST0008): expected-error credits124->125,
nonsemantic-uncredited302->301. Five other traces advance to later explicit
refusals (BVT083, Sorting77560/81691/81692/81693). No previously exact regression;
ordinary2504 byte-identical. Focused404/1, workspace2732/105; full gates,
both3173 replays, WASM and495 captured identities pass.
[Selected](evidence/b30-s9-selected-report-2026-11-12.txt),
[ordinary](evidence/b30-s9-baseline-report-2026-11-12.txt),
[identity](evidence/b30-s9-run-identity-2026-11-12.json).

B30 active9/30;21 slices remain authorized. Total1208->1241 (+33), ordinary2504
unchanged. No S10 declared. Re-rank unchanged failures before the next slice;
compound text keys, qualified names, collation hints, multiple keys and
apply-templates sorting remain guarded. No provisional blocker or unexplained
regression. All processes finished; changes remain uncommitted.
[Progress](evidence/b30-progress-2026-11-12.md).

### B30 S10 declared — 2026-11-12 — 9/30 complete

Fresh S9 ranking retains sort03/05/06/07 at compound named-child text sort
keys. Admit slash-separated unqualified child names within the existing4096-byte
eligibility bound. Reuse shared LocationPath selection and first-node string
conversion. Pin document-order first match across branches, empty/missing keys,
descendant string value, namespace filtering, stable ties, both directions,
versions1/2/3, effective views and budget/cancellation/reuse controls.
Exclude predicates, wildcards, qualified names, descendant/absolute paths,
attribute-ending paths, functions, multiple keys, collation hints and
apply-templates sorting. Replace obsolete compound-child negative tests with
predicate-bearing paths. Stop after full gates, both3173 replays and WASM.

### B30 S10 disposition — 2026-11-12 — candidate withdrawn

Full candidate replay is identical to S9 for both profiles, including every
frontier trace. Inspection shows sort03/05/06/07 are apply-templates sorts,
not for-each sorts. Ranking the failing child without its parent gave an
incorrect consumer mapping. The candidate's focused tests pass but do not remove
the named corpus blocker. Withdraw its production eligibility and dedicated
synthetic test; do not retain unused breadth or widen this slice into dispatch.

The candidate capture is retained as negative evidence:
[selected](evidence/b30-s10-selected-report-2026-11-12.txt),
[ordinary](evidence/b30-s10-baseline-report-2026-11-12.txt),
[identity](evidence/b30-s10-run-identity-2026-11-12.json).
S10 counts as one completed no-gain investigation only after restored-state
verification. Next ranking must include the parent instruction. This is the
first consecutive zero-gain/no-blocker-closure slice, not an architectural issue
or unexplained regression. No adjacent expansion authorized by this declaration.

### B30 S10 restored closure — 2026-11-12 — 10/30

Restored source passes focused404/1, workspace2732/105, all gates, dual3173
replay and WASM. Both reports and every frontier trace equal S9: selected1241,
ordinary2504. All495 captured identities match. No unused candidate widening
remains. First consecutive no-gain/no-blocker-closure slice recorded.
[Restored selected](evidence/b30-s10-restored-selected-report-2026-11-12.txt),
[ordinary](evidence/b30-s10-restored-baseline-report-2026-11-12.txt),
[identity](evidence/b30-s10-restored-run-identity-2026-11-12.json).

### B30 S11 declared — 2026-11-12 — 10/30 complete

Rechecked select69's parent: for-each select=attribute::* contains exactly one
name(.) sort. Admit only that exact text key through shared ContextNodeName.
Pin attributes/elements, prefix-sensitive lexical names, stable equal names,
both directions, sorted focus, versions1/2/3 and controls. Exclude name() and
other arguments/functions, numeric function keys, collation hints, multiple
keys and apply-templates sorting. Stop after full gates, both3173 replays and
WASM; two consecutive no-gain/no-blocker-closure slices require early review.

### B30 S11 complete — 2026-11-12 — 11/30

Selected1241->1242 (+1): select69 exact. Initialized1297->1298,
success1283->1284, initialization failures1873->1872. No other counters or
frontier traces changed; ordinary2504 byte-identical. Focused405/1,
workspace2733/105; full gates, both3173 replays, WASM and495 identities pass.
[Selected](evidence/b30-s11-selected-report-2026-11-12.txt),
[ordinary](evidence/b30-s11-baseline-report-2026-11-12.txt),
[identity](evidence/b30-s11-run-identity-2026-11-12.json).

B30 active11/30;19 slices remain authorized. Total1208->1242 (+34), ordinary2504
unchanged. S10 is a completed withdrawn/no-gain investigation; S11 resets the
consecutive no-gain counter. No S12 declared. Re-rank unchanged failures with
parent/consumer context before the next slice. Compound text paths, qualified
keys, other name-function spellings, collation hints, multiple keys and
apply-templates sorting remain guarded. No provisional blocker or unexplained
regression. All processes finished; changes remain uncommitted.
[Progress](evidence/b30-progress-2026-11-12.md).

### B30 S12 declared — 2026-11-13 — 11/30 complete

Fresh S11 ranking and parent inspection confirm position69's remaining sort is
inside apply-templates. Admit one unqualified attribute text key only for the
existing non-key-lookup apply selection surface, with default/explicit text type
and static direction. Reuse shared dispatch, mode/focus and sort machinery;
supply selected legacy sort lowering before artifact construction, never relabel
baseline-lowered keys. No parameters combined with sorts in this slice. Exclude
other key expressions, numeric keys, multiple keys, key lookup dispatch,
collation hints, new selection shapes or argument semantics. Pin mode dispatch,
stable ties, missing attributes, sorted position/last, caller focus restoration,
versions1/2/3, budgets/cancellation/reuse and static timing. Stop after full gates,
both3173 replays and WASM.

### B30 S12 complete — 2026-11-13 — 12/30

Selected1242->1243 (+1): position69 exact. Initialized1298->1299,
success1284->1285, initialization failures1872->1871. Eight unsupported traces
move from child spans to the enclosing invocation's exclusion check; categories
and counters are unchanged (sort03/05/06/07, variable62, Sorting77541/84467,
err002). They are not frontier advances or credits. Ordinary2504 byte-identical;
no previously exact regression or other disposition change.

Focused406/1, workspace2734/105; full gates, both3173 replays, WASM and495
captured identities pass. Clippy's size gate required separating private sort
eligibility and existing argument validation; no lint suppression or check
removal. Shared invocation lowering accepts a private sort-lowering callback,
while ordinary wrappers retain their existing lowerer. Selected sort semantics
are chosen before artifact construction, not rewritten afterward.
[Selected](evidence/b30-s12-selected-report-2026-11-13.txt),
[ordinary](evidence/b30-s12-baseline-report-2026-11-13.txt),
[identity](evidence/b30-s12-run-identity-2026-11-13.json).

B30 active12/30;18 slices remain authorized. Total1208->1243 (+35), ordinary2504
unchanged. No S13 declared; re-rank with parent context. Compound text paths,
multiple keys, collation hints and apply-templates sorts other than the bounded
attribute-text key remain guarded. No provisional blocker or unexplained
regression. All processes finished; changes remain uncommitted.
[Progress](evidence/b30-progress-2026-11-12.md).

### B30 S13 declared — 2026-11-13 — 12/30 complete

Fresh S12 ranking and parent inspection identify sort28: default-child
apply-templates with numeric @size key. Extend the existing one-attribute apply
sort to explicit number type, reusing shared selected legacy numeric conversion.
Pin default selection of mixed text/element children, missing/invalid numeric
keys and stable NaNs, numeric ties, both directions, sorted position/last,
versions1/2/3 and exact/one-less/cancellation/reuse controls. Exclude other
expressions, qualified/wildcard keys, dynamic type/order, multiple keys,
parameters with sorts, collation hints and key-lookup dispatch. Stop after
full gates, both3173 replays and WASM.

### B30 S13 complete — 2026-11-13 — 13/30

Selected1243->1244 (+1): sort28 exact. Initialized1299->1300,
success1285->1286, initialization failures1871->1870. No other counters/traces
change; ordinary2504 byte-identical. Focused407/1, workspace2735/105; full gates,
both3173 replays, WASM and495 identities pass.
[Selected](evidence/b30-s13-selected-report-2026-11-13.txt),
[ordinary](evidence/b30-s13-baseline-report-2026-11-13.txt),
[identity](evidence/b30-s13-run-identity-2026-11-13.json).

### B30 S14 declared — 2026-11-13 — 13/30 complete

Fresh S13 ranking and parent inspection retain sort27 at a single default
text sort under apply-templates. Admit one context text key (select absent or
'.', type absent or 'text') through existing selected shared sort lowering.
Preserve the existing sort27 host-collation exclusion; initialization is not an
exact-output credit. Pin default/explicit parity, mixed text/element child
selection, empty/descendant values, stable equal keys, both directions,
versions1/2/3 and controls. Exclude numeric context keys, other expressions,
parameters with sorts, multiple keys, collation hints and key-lookup dispatch.
Stop after full gates, both3173 replays and WASM.

### B30 S14 complete — 2026-11-13 — 14/30

Selected exact1244 unchanged. sort27 now initializes and executes through the
shared apply-templates sorter, then reaches the unchanged host-collation-policy
exclusion: initialized1300->1301, success1286->1287, initialization
failures1870->1869, collation exclusions1->2. Its named unsupported dispatch
blocker is closed; no exact credit claimed and no comparator/reference edited.
No other trace/counter changes or regressions; ordinary2504 byte-identical.
Focused408/1, workspace2736/105; full gates, both3173 replays, WASM and495
captured identities pass.
[Selected](evidence/b30-s14-selected-report-2026-11-13.txt),
[ordinary](evidence/b30-s14-baseline-report-2026-11-13.txt),
[identity](evidence/b30-s14-run-identity-2026-11-13.json).

B30 active14/30;16 slices remain authorized. Total1208->1244 (+36), ordinary2504
unchanged. S14 gains no exact case but closes the concrete sort27 dispatch
blocker; it is not a no-gain/no-blocker-closure slice. No S15 declared. Re-rank
with parent context. Compound text paths, multiple keys, collation hints,
parameters combined with sorts and other apply-sort expressions remain guarded.
No provisional blocker or unexplained regression. All processes finished;
changes remain uncommitted. [Progress](evidence/b30-progress-2026-11-12.md).

### B30 S15 declared — 2026-11-13 — 14/30 complete

Fresh S14 ranking and parent inspection confirm sort23 has a single numeric
@height*@width sort inside for-each. Admit only two unqualified attribute
operands joined by one multiplication operator, allowing surrounding XML
whitespace and retaining the4096-byte bound. Reuse shared binary-numeric sort
compilation/evaluation under selected legacy policy. Pin missing/invalid and
qualified-only attributes, signed values, stable product ties and NaNs, both
directions, sorted focus, versions1/2/3 and resource controls. Exclude other
operators, chained operations, variables/constants/paths, text products,
multiple keys and this expression in apply-templates. Stop after full gates,
both3173 replays and WASM.

### B30 S15 complete — 2026-11-13 — 15/30

Selected1244->1245 (+1): sort23 exact. Initialized1301->1302,
success1287->1288, initialization failures1869->1868. No other counters/traces
change; ordinary2504 byte-identical. Focused409/1, workspace2737/105; full gates,
both3173 replays, WASM and495 identities pass.

The initial focused probe exposed nested local-version inference in shared
binary-numeric sort compilation: selected legacy policy reached the sort owner
but not its numeric helper for declared versions2/3. The helper now accepts an
explicit existing compatibility mode; its ordinary element-derived wrapper is
retained for existing callers. Sort lowering passes its already-selected legacy
mode before artifact construction. No second evaluator, profile relabeling or
new policy decision. All three declared-version tests and the full ordinary
replay pass. Other numeric-expression roles retain their existing wrappers.
[Selected](evidence/b30-s15-selected-report-2026-11-13.txt),
[ordinary](evidence/b30-s15-baseline-report-2026-11-13.txt),
[identity](evidence/b30-s15-run-identity-2026-11-13.json).

B30 active15/30;15 slices remain authorized. Total1208->1245 (+37), ordinary2504
unchanged. No S16 declared. Re-rank unchanged failures with parent context.
Only the declared two-attribute numeric multiplication was added; general
arithmetic, multiple keys, collation hints and other dispatch expressions stay
guarded. No provisional blocker or unexplained regression. All processes
finished; changes remain uncommitted.
[Progress](evidence/b30-progress-2026-11-12.md).

### B30 S16 declared — 2026-11-13 — 15/30 complete

Fresh S15 ranking plus parent inspection confirms Microsoft Sorting77516 has
for-each sort keys @frequency then title, both already admitted individually.
Admit at most two for-each keys from the existing selected key grammar, using
shared lexicographic sorting without new key expressions or evaluator behavior.
Pin primary precedence, independent ascending/descending directions, mixed
text/numeric keys, numeric NaNs, stable equal tuples, sorted focus, versions1/2/3
and controls. Retain static sort-placement checks. Replace obsolete two-key
refusals with three-key refusals. Exclude three-plus keys, new expressions,
collation hints and multiple keys/parameters under apply-templates. Stop after
full gates, both3173 replays and WASM.

### B30 S16 complete — 2026-11-13 — 16/30

Selected1245->1257 (+12): Microsoft Namespace77704 and
Sorting77516/77563/77565/77566/81691/81692/81693/84465/84468/84469/84470 exact.
Sorting77977 executes but reaches the unchanged host-collation exclusion.
Initialized1302->1315, success1288->1301, initialization failures1868->1855,
collation exclusions2->3. BVT083 and Sorting77527/77528/77535/77544 move to later
explicit refusals. No previously exact regression; ordinary2504 byte-identical.
Focused410/1, workspace2738/105; full gates, both3173 replays, WASM and495
identities pass.
[Selected](evidence/b30-s16-selected-report-2026-11-13.txt),
[ordinary](evidence/b30-s16-baseline-report-2026-11-13.txt),
[identity](evidence/b30-s16-run-identity-2026-11-13.json).

### B30 S17 declared — 2026-11-13 — 16/30 complete

Fresh S16 ranking confirms sort22 has for-each text substring(@key,2,1).
Admit substring of one unqualified attribute with two literal unsigned integer
bounds (positive start, nonnegative length, each fitting u32), within4096 bytes.
Reuse shared substring compilation and scalar-character evaluation. Pin Unicode
scalar indexing rather than UTF8/UTF16 units, missing/empty/short values,
zero length and out-of-range start, stable equal keys, both directions,
versions1/2/3 and controls. Exclude fractional/negative/dynamic bounds, alternate
arguments, two-argument spelling, arithmetic/nesting, numeric substring keys
and this expression under apply-templates. Stop after full gates, both3173
replays and WASM.

### B30 S17 complete — 2026-11-13 — 17/30

Selected1257->1258 (+1): sort22 exact. Initialized1315->1316,
success1301->1302, initialization failures1855->1854. No other counters/traces
change; ordinary2504 byte-identical. Focused411/1, workspace2739/105; full gates,
both3173 replays, WASM and495 identities pass.
[Selected](evidence/b30-s17-selected-report-2026-11-13.txt),
[ordinary](evidence/b30-s17-baseline-report-2026-11-13.txt),
[identity](evidence/b30-s17-run-identity-2026-11-13.json).

B30 active17/30;13 slices remain authorized. Total1208->1258 (+50), ordinary2504
unchanged. No S18 declared. Re-rank unchanged failures with parent context;
three-plus keys, other substring shapes, collation hints and additional
apply-templates sort expressions remain guarded. No provisional blocker or
unexplained regression. All processes finished; changes remain uncommitted.
[Progress](evidence/b30-progress-2026-11-12.md).

### B30 S18 declared — 2026-11-13 — 17/30 complete

Fresh S17 ranking and parent inspection confirm Sorting77560 uses for-each
text title followed by numeric price. Admit an unqualified direct-child numeric
key, using shared first-node string/numeric conversion (existing name[1] remains).
Pin first versus later matching values, empty/missing/invalid and qualified-only
children, stable NaNs/ties, both directions, versions1/2/3 and controls. Exclude
compound paths, qualified/wildcard names, new predicates and numeric child keys
under apply-templates. Stop after full gates, both3173 replays and WASM.

### B30 S18 complete — 2026-11-13 — 18/30

Selected1258->1262 (+4): Sorting77560/77561/77567/84471 exact.
Initialized1316->1320, success1302->1306, initialization failures1854->1850.
Sorting77568/84472 advance to later explicit refusals; no previously exact
regression or other counter change. Ordinary2504 byte-identical. Focused412/1,
workspace2740/105; full gates, both3173 replays, WASM and495 identities pass.
[Selected](evidence/b30-s18-selected-report-2026-11-13.txt),
[ordinary](evidence/b30-s18-baseline-report-2026-11-13.txt),
[identity](evidence/b30-s18-run-identity-2026-11-13.json).

### B30 S19 declared — 2026-11-13 — 18/30 complete

Fresh S18 ranking and parent inspection confirm Sorting77527 has three
for-each keys (@frequency, title, context), all individually admitted. Admit
at most three keys from existing grammar; shared lexicographic evaluation stays
unchanged. Pin primary/secondary/tertiary precedence, independent directions,
text/numeric combinations, empty tertiary values, stable equal tuples, focus,
versions1/2/3 and controls. Replace obsolete three-key refusals with four-key
refusals. Exclude four-plus keys, new expressions/collations and multiple keys
under apply-templates. Stop after full gates, both3173 replays and WASM.

### B30 S19 complete — 2026-11-13 — 19/30

Selected1262->1267 (+5): Sorting77527/77528/77535/77568/84472 exact.
Initialized1320->1325, success1306->1311, initialization failures1850->1845.
Sorting77544 advances to a later explicit refusal; no previously exact regression
or other counter change. Ordinary2504 byte-identical. Focused413/1,
workspace2741/105; full gates, both3173 replays, WASM and495 identities pass.
[Selected](evidence/b30-s19-selected-report-2026-11-13.txt),
[ordinary](evidence/b30-s19-baseline-report-2026-11-13.txt),
[identity](evidence/b30-s19-run-identity-2026-11-13.json).

B30 active19/30;11 slices remain authorized. Total1208->1267 (+59), ordinary2504
unchanged. No S20 declared. Re-rank unchanged failures with parent context;
four-plus keys, compound text paths, collation hints and additional dispatch
expressions remain guarded. No provisional blocker or unexplained regression.
All processes finished; changes remain uncommitted.
[Progress](evidence/b30-progress-2026-11-12.md).

### B30 S20 declared — 2026-11-13 — 19/30 complete

Fresh S19 ranking and parent inspection confirm Sorting77544 uses four for-each
keys: context, @x, @y, @z with mixed directions. Admit at most four keys from
the already bounded key grammar using the existing shared lexicographic sorter.
Pin fourth-key precedence only after three equal keys, independent directions,
stable equal tuples, versions1/2/3 and resource controls. Replace obsolete
four-key refusals with five-key refusals. Exclude five-plus keys, new expressions,
collation hints and multi-key apply-templates. Stop after full gates, both3173
replays and WASM; do not infer an unbounded key profile from this fixture.

### B30 S20 complete — 2026-11-13 — 20/30

Selected1267->1268 (+1): Sorting77544 exact. Initialized1325->1326,
success1311->1312, initialization failures1845->1844. No other counters/traces
change; ordinary2504 byte-identical. Focused414/1, workspace2742/105; full gates,
both3173 replays, WASM and495 identities pass.
[Selected](evidence/b30-s20-selected-report-2026-11-13.txt),
[ordinary](evidence/b30-s20-baseline-report-2026-11-13.txt),
[identity](evidence/b30-s20-run-identity-2026-11-13.json).

### B30 S21 declared — 2026-11-13 — 20/30 complete

Fresh S20 ranking confirms sort14 is a for-each text sort with literal
en-US language hint. Shared compilation already maps en-US and selected legacy
absence of lang to the same English ordering. Admit only that literal hint on
for-each text keys, preserving the current lower-first default and unchanged
comparators. No new locale algorithm, host collation policy or completeness
claim. Pin default/explicit parity, case ordering, stable equal strings, empty
values, directions, versions1/2/3 and controls. Exclude other language tags,
dynamic hints, case-order attributes, numeric hinted keys and apply-templates
hints. Stop after full gates, both3173 replays and WASM; existing historical
collation exclusions stay unchanged.

### B30 S21 complete — 2026-11-13 — 21/30

Selected1268->1269 (+1): sort14 exact. Initialized1326->1327,
success1312->1313, initialization failures1844->1843. No other counters/traces
change; historical collation exclusions unchanged. Ordinary2504 byte-identical.
Focused415/1, workspace2743/105; full gates, both3173 replays, WASM and495
identities pass. Existing shared English ordering is reused; no locale-policy
or conformance claim was added.
[Selected](evidence/b30-s21-selected-report-2026-11-13.txt),
[ordinary](evidence/b30-s21-baseline-report-2026-11-13.txt),
[identity](evidence/b30-s21-run-identity-2026-11-13.json).

B30 active21/30;9 slices remain authorized. Total1208->1269 (+61), ordinary2504
unchanged. No S22 declared. Re-rank unchanged failures with parent context;
five-plus keys, other language hints, case-order controls, compound text paths
and additional dispatch expressions remain guarded. No provisional blocker or
unexplained regression. All processes finished; changes remain uncommitted.
[Progress](evidence/b30-progress-2026-11-12.md).

### B30 S22 declared — 2026-11-17 — 21/30 complete

Fresh S21 ranking and parent inspection confirm sort15/16 are for-each text
sorts with literal en-US and upper-first/lower-first controls. Admit only these
two static case-order values on for-each text sorts, using existing shared
English/default comparison. Pin upper/lower-first, both directions, stable equal
strings, empty values, explicit/default English parity, versions1/2/3 and
controls. Replace the obsolete upper-first refusal with a dynamic refusal.
Exclude dynamic/other values, numeric hinted keys, other languages and
apply-templates hints. No new collation implementation or completeness claim.
Stop after full gates, both3173 replays and WASM.

### B30 S22 complete — 2026-11-17 — 22/30

Selected1269->1273 (+4): sort15/16 and Sorting91693/91694 exact.
Initialized1327->1331, success1313->1317, initialization failures1843->1839.
No other counters/traces change; ordinary2504 byte-identical. Focused416/1,
workspace2744/105; full gates, both3173 replays, WASM and495 identities pass.
[Selected](evidence/b30-s22-selected-report-2026-11-17.txt),
[ordinary](evidence/b30-s22-baseline-report-2026-11-17.txt),
[identity](evidence/b30-s22-run-identity-2026-11-17.json).

### B30 S23 declared — 2026-11-17 — 22/30 complete

Fresh S22 ranking and parent inspection confirm sort20 uses numeric for-each
sorting with literal fr-CA lang. Shared numeric compilation already ignores
literal lang metadata without consulting a locale comparator. Admit bounded
literal lang values (at most4096 bytes, no AVT braces) for numeric for-each
sorts only; this adds no text language/collation implementation. Pin parity with
unhinted numeric sorting for several hints, signed values, stable NaNs/ties,
both directions, versions1/2/3 and controls. Exclude dynamic hints, numeric
case-order hints and apply-templates hints. Replace obsolete literal numeric
lang refusals with dynamic refusals. Stop after full gates, both3173 replays
and WASM; keep historical collation exclusions unchanged.

### B30 S23 complete — 2026-11-17 — 23/30

Selected1273->1275 (+2): sort20 and Sorting91705 exact. Initialized1331->1333,
success1317->1319, initialization failures1839->1837. No other counters/traces
change; ordinary2504 byte-identical. Focused417/1, workspace2745/105; full gates,
both3173 replays, WASM and495 identities pass. Shared numeric handling ignores
the admitted static language metadata; text collation behavior stays unchanged.
[Selected](evidence/b30-s23-selected-report-2026-11-17.txt),
[ordinary](evidence/b30-s23-baseline-report-2026-11-17.txt),
[identity](evidence/b30-s23-run-identity-2026-11-17.json).

B30 active23/30;7 slices remain authorized. Total1208->1275 (+67), ordinary2504
unchanged. No S24 declared. Re-rank unchanged failures with parent context;
five-plus keys, dynamic hints, additional text languages, compound text paths
and additional dispatch expressions remain guarded. No provisional blocker or
unexplained regression. All processes finished; changes remain uncommitted.
[Progress](evidence/b30-progress-2026-11-12.md).

### B30 S24 declared — 2026-11-17

Concrete unchanged blocker: Microsoft/Sorting__77534#1, for-each text sort select="*". Admit only the direct child-element wildcard text key through shared sorting. Exclude numeric wildcard keys, broader paths, dynamic hints and apply-template widening. Stop after focused first-node/empty/stability/control evidence and both conserved replays; classify later refusals separately.

### B30 S24 complete — 2026-11-17 — 24/30

Wildcard text sorting passes first-child conversion, empty selection, stable ties, both directions, versions1/2/3 and exact/one-less/cancellation/reuse controls. The old wildcard refusal assertion now uses excluded */v. Sorting77534 advances to its later //title value expression (302..334); no exact gain or disposition-counter change. Selected1275, ordinary2504 byte-identical. All gates, both3173 replays and WASM pass;495 hashes verified. Named sort blocker closed; no widening into the next expression.

### B30 S25 declared — 2026-11-17 — 24/30 complete

Fresh unchanged Sorting91695/91696 request for-each lang="en" with static case-order. Admit exactly literal en as an alias of the existing English sort comparator (already en-US). Exclude additional languages, dynamic hints, numeric case-order and apply-template hints. Stop after alias/case/direction/version/control parity and both full replays. No new collation semantics or profile claim.

ADR-0004 S24/S25 cohesion inspection: selected_sort_tests.rs is1004 lines. It remains one selected-sort integration/control test owner using sort_controls; selector and metadata tests exercise the same shared compilation/runtime path. Retain this cohesive unit for this tranche; no new adjacent file or production responsibility. Reassess if further independent test families accumulate.

### B30 S25 complete — 2026-11-17 — 25/30

Literal en reuses English metadata lowering. Existing English/case-order tests now compare absent/en-US/en across versions1/2/3, directions, ties, empty values and exact/one-less/cancellation/reuse controls. The older en refusal now uses en-GB; apply hints remain guarded.

Selected1275->1286 (+11), initialized1333->1344, success1319->1330, initialization failures1837->1826. Newly exact Microsoft Sorting: 91695,91696,91752, Sort_AllTextElementsAreSame, Sort_LongTextWithTrailingNumbers, Sort_MixedCaseWithUpperSet, Sort_SortTextWithNonTextCharacters, Sort_SortWithUpperCharactersInMiddleOfTextLowerCaseFirst, Sort_SortWithUpperCharactersInMiddleOfTextUpperCaseFirst, Sort_TextNodesSpanMultipleLines, Sort_UpperFirstOnTextWithUpper. 91701/91753 reach later refusals. No lost exact cases, expected-error/mismatch/exclusion changes or provisional blockers. Ordinary2504 report byte-identical.

Focused418/1 and workspace2746/105 pass, as do fmt/Clippy/docs/links/corpus gates, both3173 replays and WASM;495 hashes verified. B30 active25/30;5 slices remain authorized. Total1208->1286 (+78); no S26 declared. Re-rank unchanged failures and inspect parents before choosing the next slice. Changes uncommitted.

### B30 S26 declared — 2026-11-17 — 25/30 complete

Fresh unchanged Sorting89758 refuses for-each text sort elem/@a. Admit only ASCII unqualified child/@attribute paths (4096-byte ceiling) through shared sorting. Exclude numeric keys, namespace qualification, predicates, additional steps and apply-template widening. Pin first-node conversion, absent attributes, ties, both directions/versions and controls; stop after both conserved replays.

### B30 S26 complete — 2026-11-17 — 26/30

Sorting89758 exact: selected1286->1287, initialized1344->1345, success1330->1331, initialization failures1826->1825. No other trace/disposition changes. Ordinary2504 byte-identical. Focused419/1, workspace2747/105, all gates, both3173 replays and WASM pass;495 hashes verified. Old x/@v refusal now tests excluded g/x/@v. No provisional blocker.

### B30 S27 declared — 2026-11-17 — 26/30 complete

Fresh unchanged Sorting77532/84466 refuse for-each text key my:country. Admit one prefixed ASCII QName child key (4096-byte ceiling), resolving through existing shared static namespaces. Exclude qualified attributes, numeric QName keys, wildcard namespaces, predicates, longer paths and apply-template widening. Pin URI matching across different prefixes, namespace rebinding, unqualified distractors, absent/multiple matches, static unbound-prefix diagnostics, versions/directions and controls; then both full replays.

### B30 S27 complete — 2026-11-17 — 27/30

Sorting77532/84466 exact: selected1287->1289, initialized1345->1347, success1331->1333, initialization failures1825->1823. No other trace/disposition changes or regressions. QName tests preserve URI identity across source prefixes, local static rebinding, unqualified distractors, absent/multiple matches and controls across versions1/2/3 and directions; unbound prefixes fail compilation. Old direct QName negative uses an excluded longer wildcard path. Qualified attributes, numeric QName keys and longer paths remain guarded. Shared QName resolution/sorting owns meaning.

Focused420/1, workspace2748/105, fmt/Clippy/docs/links/corpus gates, both3173 replays and WASM pass;495 source/script/catalog hashes verified. Ordinary2504 byte-identical. B30 active27/30;3 slices remain authorized; total1208->1289 (+81). No S28 declared or provisional blocker. Re-rank unchanged cases with parent context before continuing. All processes finished; changes uncommitted.

### B30 S28 declared — 2026-11-18 — 27/30 complete

Fresh unchanged Sorting81684 uses for-each text sort //Title. Admit only // plus one unqualified ASCII name (4096 bytes), using shared document-rooted sorting. Exclude relative descendants, predicates, namespaces, longer paths, numeric keys and apply sorting. Pin document-root scope versus per-item descendants, missing keys, stable input order, versions/directions and controls, then replay both conserved profiles.

### B30 S28 complete — 2026-11-18 — 28/30

Sorting81684 exact: selected1289->1290, initialized1347->1348, success1333->1334, initialization failures1823->1822. No other trace/disposition changes; ordinary2504 byte-identical. Focused421/1, workspace2749/105, all gates, both3173 replays and WASM pass;495 hashes verified.

### B30 S29 declared — 2026-11-18 — 28/30 complete

Fresh unchanged Sorting77517 uses ancestor::fruit/@name in for-each text sorting. Admit only named unqualified ancestor plus named unqualified attribute (4096 bytes). Exclude other axes, namespace qualification, predicates, longer paths, numeric keys and apply-template widening. Pin first-document-order conversion versus nearest ancestor, missing keys, ties, versions/directions and controls; stop after both full replays.

### B30 S29 complete — 2026-11-18 — 29/30

Selected1290 unchanged. Sorting77517 advances from its sort key to later value-of ancestor::fruit/@name (349..395); no disposition-counter change. Named sort blocker closed; no broader value admission. Ordinary2504 byte-identical. Focused422/1, workspace2750/105, all gates, both3173 replays and WASM pass;495 hashes verified.

### B30 S30 declared — 2026-11-18 — 29/30 complete

Fresh unchanged BVT021 first refuses literal string sort key before a separate Boolean key. Admit only bounded XPath1 quoted string literals (4096 bytes), for-each text sorts, via the existing shared literal helper. Exclude numeric literal sorting, variables, Boolean keys, concat/functions and apply-template widening. Pin quote forms, empty/Unicode/colon content, stable ties, later-key priority, versions/directions and controls. Stop after both full replays and return for30/30 review, even if the fixture stops at its next guard.

### B30 S30 complete — 2026-11-18 — 30/30 review stop

Selected1290 unchanged. BVT021 advances from its literal key to the separate Boolean sort key; no disposition-counter change. Literal keys retain stable ties and later-key ordering across quote forms, empty/Unicode/colon strings, versions and directions; controls pass. No Boolean/numeric/apply broadening. Ordinary2504 byte-identical. Focused423/1, workspace2751/105, all gates, both3173 replays and WASM pass;495 hashes verified.

B30 complete30/30: selected1208->1290 (+82), ordinary2504 unchanged. All31 recorded ordinary reports (including withdrawn/restored S10 evidence) share one SHA256. No unexplained regression or unresolved provisional blocker. Stop for maintainer review before B31 under the approved30-slice interval. [Completion review](evidence/b30-completion-review-2026-11-18.md). All processes finished; changes uncommitted.

## Live B31 register — 2026-11-18

Maintainer accepted B30 and authorized another bounded30-slice batch. Baselines selected1290/3173, ordinary2504/3173. All early-stop rules persist; no default, public API, authority, profile-promotion or conformance change. Count survives sessions/commits/handoffs.

Fresh full-frontier ranking: template220, variable174, apply128, output118, number103, element86, decimal-format44, copy42, value-of42. Counts are first-refusal categories, not feature-yield estimates. Reusable value integration is chosen before new construction/ownership; sorting is not continued by inertia.

### B31 S1 declared — 2026-11-18 — 0/30 complete

Unchanged Sorting77534 now refuses value-of //title. Admit only document-rooted // plus one unqualified ASCII name, bounded4096 bytes, through shared first-node value lowering. Exclude relative descendant paths, qualified names, wildcard/longer paths and new predicate grammar. Pin root scope under changing focus, first-document-order value, absent result, namespace distractors, versions1/2/3 and resource/cancellation/reuse controls. Stop after both3173 replays and all gates.

### B31 S1 complete — 2026-11-18 — 1/30

Selected1290->1293 (+3): Attributes81484/81547 and Sorting77534 exact. Initialized1348->1351, success1334->1337, initialization failures1822->1819. No other trace changes; ordinary2504 byte-identical. Focused424/1, workspace2752/105, all gates, both full replays and WASM pass;495 hashes verified.

### B31 S2 declared — 2026-11-18 — 1/30 complete

Unchanged Sorting77517 now refuses value-of ancestor::fruit/@name. Extend existing named-ancestor attribute eligibility to the unpositioned form, bounded4096 ASCII names. No new evaluator; shared first-node conversion selects document order. Exclude other axes, qualified names, longer paths and broader predicates. Pin nested versus nearest ancestor, absent and namespaced attributes, focus restoration, versions and controls; replay both profiles.

### B31 S2 complete — 2026-11-18 — 2/30

Sorting77517 exact: selected1293->1294, initialized1351->1352, success1337->1338, initialization failures1819->1818. No other trace/disposition changes. Ordinary2504 byte-identical. Focused425/1, workspace2753/105, all gates, both full3173 replays and WASM pass;495 hashes verified. Test scaffold name(r) was replaced with already-admitted document-focus name(.) rather than expanding the slice.

B31 active2/30;28 slices remain authorized. Total1290->1294 (+4); ordinary2504 unchanged. No S3 declared, unexplained regression or provisional blocker. Re-rank unchanged value/iteration/dispatch refusals before continuing. All processes finished; changes uncommitted.

### B31 S3 declared — 2026-11-18 — 2/30 complete

Fresh dispatch ranking identifies unchanged conflictres04 at foo/@test. Admit only one ASCII named child followed by one unqualified named attribute,4096-byte ceiling, through shared apply-templates lowering. Exclude longer paths, qualified names, wildcard attributes and predicates. Pin attribute versus element dispatch, mode/priority, selected position/size, missing attributes, focus restoration, versions and controls. Stop after both full replays and gates.

S3 fixture correction: plain node() uses the child axis and does not match attributes ([XSLT1.0 patterns](https://www.w3.org/TR/xslt-10/#patterns)); shared builtin output AB is correct. Explicit @a matched templates remain selected-profile unsupported, so retain that guard rather than widen patterns to inspect position/size. S3 proves builtin attribute order, mode isolation, source focus restoration and controls; explicit attribute-template focus is deferred. No runtime defect or architectural ambiguity was found.

### B31 S3 complete — 2026-11-18 — 3/30

conflictres04 exact: selected1294->1295, initialized1352->1353, success1338->1339, initialization failures1818->1817. No other trace/disposition changes. Ordinary2504 byte-identical. Focused426/1, workspace2754/105, all gates, both full replays and WASM pass;495 hashes verified.

### B31 S4 declared — 2026-11-18 — 3/30 complete

Fresh template ranking identifies axes44/58/93/98/130 and conflictres18/19 at match=@*. Admit only lexical wildcard attribute pattern under selected legacy policy, through existing shared typed matching. No named attributes, unions, predicate patterns, selectors, temporary-tree expansion or public/default changes. Pin source attribute wildcard identity (including namespaces), mode and element/node priority isolation, selected focus and controls across versions. Full replay will classify later selector/pattern refusals separately.

S4 test maintenance: the old @* pattern refusal now asserts @a remains guarded. The qualified-attribute probe uses already-admitted .//@* iteration; absolute //@* remains guarded. ADR-0004 cohesion inspection retains composition_tests.rs (just above1000 lines) as the existing composed-dispatch/control owner, using its shared controls helper; no new module, dependency or runtime responsibility.

### B31 provisional C01 — 2026-11-18 — S4 withdrawn, early review stop

Candidate S4 passed gates but replay exposes variable48 invalid/XPST0008 at with-param $request although the stylesheet declares global param request. Candidate exact1295 unchanged;26 cases advance to later FXAR0031 guards, variable48 to incorrect Invalid classification. This is a correctness/classification blocker, not a corpus gain or accepted unsupported outcome. Preserve candidate reports/hash and patch; withdraw S4 source/test changes and restore S3. Count remains3/30 completed; S4 not admitted. C01 is provisional outside the approved denominator. No further breadth until maintainer disposition under the early-stop rule.

### B31 C01 restored checkpoint verified — 2026-11-18

Restored S3 source matches495 captured hashes. Both selected and ordinary restored reports are byte-identical to S3; no trace/counter changes. Full verification and WASM pass (focused426/1, workspace2754/105). B31 remains3/30 completed, selected1295 (+5), ordinary2504 unchanged; S4 withdrawn. [C01 review](evidence/b31-c01-global-argument-classification-stop-2026-11-18.md) requires maintainer disposition before further breadth. No processes remain; changes uncommitted.

### B31 C01 repair authorized — 2026-11-18

Maintainer continuation authorizes the proposed bounded diagnostic repair. Existing lower_sequence_element already owns separate locals and graph globals; pass the immutable global list to argument validation only. Local references remain supported; global-only direct argument references become Unsupported; truly absent names retain XPST0008. No global argument evaluation, new declaration scanning or owner. Verify independently before restoring S4.

### B31 C01 repair verified independently — 2026-11-18

Existing graph-global names now reach direct argument validation; absent locals plus known global returns Unsupported, absent from both remains XPST0008, local shadowing still executes. Focused428/1, workspace2756/105, all gates, both full replays and WASM pass;495 hashes verified. Selected1295 and ordinary2504 reports are unchanged from S3. Restore preserved S4 candidate and independently replay variable48 before closing C01. This is repair evidence, not a new semantic slice.

### B31 C01 closed and S4 complete — 2026-11-18 — 4/30

Resumed standalone @* admission passes focused429/1, workspace2757/105, full gates, both3173 replays and WASM;495 hashes verified. Selected1295 unchanged;27 FXAR0031 traces advance to later explicit guards, including variable48 now correctly Unsupported at its declared-global argument. No counter changes or lost exact cases. Ordinary2504 byte-identical. C01 closed under the authorized bounded classification repair; candidate and restored evidence retained. No global argument execution, named attribute patterns or union-pattern broadening admitted.

B31 active4/30;26 slices remain authorized. Total1290->1295 (+5). No S5 declared or unresolved provisional blocker. Re-rank the new attribute selector/pattern guards against the full frontier before choosing the next slice. All processes finished; changes uncommitted.

### B31 S5 declared — 2026-11-18 — 4/30 complete

Fresh ranking: axes58 attribute::*, axes93/130 @* in apply-templates. Admit only direct wildcard attribute axis in either spelling; shared selection/dispatch owns semantics. Exclude named attributes, path suffixes, unions, predicates and temporary-tree expansion. Pin namespace declaration exclusion, namespaced attributes, empty/multiple selection, selected position/size, modes, restoration, versions and controls. Stop after both3173 replays and all gates.

### B31 S5 complete — 2026-11-18 — 5/30

Direct wildcard attribute selection gains axes58, axes93 and node12: selected1295->1298. Initialized1353->1356, success1339->1342, initialization failures1817->1814; axes130 advances to a later guard. No regression; ordinary2504 byte-identical. Focused430/1, workspace2758/105, full gates, both3173 replays and WASM pass;495 hashes verified. Old direct @* refusal now pins @*[1] as excluded.

### B31 S6 declared — 2026-11-18 — 5/30 complete

Fresh replay identifies axes44 attribute::center-attr-2 and dflt01 @test in apply-templates. Admit only direct unqualified ASCII named attribute selection in abbreviated/explicit-axis spelling, bounded4096 bytes, through shared dispatch. Exclude qualified names, predicates, unions, longer paths and new match patterns. Pin missing attributes, namespace distractors, built-in versus explicit wildcard dispatch, mode, position/size, focus restoration, versions and controls. Stop after both full3173 replays and gates.

### B31 S6 complete — 2026-11-18 — 6/30

Direct named attribute dispatch gains axes44 and dflt01: selected1298->1300. Initialized1356->1358, success1342->1344, initialization failures1814->1812. No other trace changes or regression; ordinary2504 byte-identical. Focused431/1, workspace2759/105, full gates, both3173 replays and WASM pass;495 hashes verified. Eligibility helper keeps the direct-axis bound explicit; no named match-pattern or qualified-name expansion.

B31 active6/30;24 slices remain authorized. Total1290->1300 (+10), ordinary2504 unchanged. No S7 declared or unresolved blocker. Re-rank unchanged corpus refusals with parent context before the next slice. All processes finished; changes uncommitted.

### B31 S7 declared — 2026-11-19 — 6/30 complete

Fresh whole-frontier ranking identifies axes60 match=attribute::* and axes61 match=child::*; their selectors already pass selected admission. Admit these explicit-axis wildcard spellings only as standalone patterns through shared typed matching. Exclude named attribute patterns, predicates and new union combinations. Pin abbreviation parity, element/attribute separation, namespace distractors, default priority, modes, versions and resource/cancellation/reuse controls. Stop after both full3173 replays and all gates.

### B31 S7 complete — 2026-11-19 — 7/30

Explicit-axis wildcard patterns gain axes60/61 and node16: selected1300->1303. Initialized1358->1361, success1344->1347, initialization failures1812->1809. node15 advances to a later guard. Ordinary2504 byte-identical; no regression. Focused432/1, workspace2760/105, full gates, both3173 replays and WASM pass;495 hashes verified.

### B31 S8 declared — 2026-11-19 — 7/30 complete

Unchanged conflictres18/19/25, modes14 and select83 refuse standalone @name patterns. Admit only @ followed by an ASCII NCName, bounded4096 bytes, through shared pattern lowering. Exclude explicit attribute::name spelling, qualified names, namespace wildcards, predicates, paths and new union combinations. Pin default named-versus-wildcard priority, explicit priority override, namespace separation, modes, versions and controls. conflictres19's later qualified patterns remain outside scope. Stop after both full replays and gates.

S8 test maintenance: former @a refusals now either exercise supported dispatch or retain predicate exclusions. The compiler-family test specifically requires FXAR0031, so its obsolete @val negative becomes @val|text(); @val[1] and attribute::val instead receive shared-compiler FXST1005 and are not equivalent witnesses. No diagnostic remapping or syntax broadening was made. ADR-0004 review retains the existing composed-dispatch test owner and shared controls helper; these probes add no runtime ownership or cross-layer dependency.

### B31 S8 complete — 2026-11-19 — 8/30

Standalone named attribute patterns gain conflictres18/25 and modes14: selected1303->1306. Initialized1361->1364, success1347->1350, initialization failures1809->1806. conflictres19 and select83 advance to later guards. Ordinary2504 byte-identical; no regression. Focused433/1, workspace2761/105, full gates, both3173 replays and WASM pass;495 hashes verified.

B31 active8/30;22 slices remain authorized. Total1290->1306 (+16), ordinary2504 unchanged. No S9 declared or unresolved provisional blocker. Re-rank unchanged failures with parent context before continuation; no automatic qualified-pattern or union expansion. All processes finished; changes uncommitted.

### B31 S9 declared — 2026-11-21 — 8/30 complete

Fresh ranking identifies position107/108 /doc/north and select82/83/84 /doc/b/bb/bbb at apply-templates. Admit only rooted one-to-eight ASCII named-child steps, bounded4096 bytes, through shared XPath dispatch. Exclude root-only, wildcard, qualified names, predicates, attributes, unions and axis suffixes. Pin root scope from a moved focus, document order, position/size, missing targets, namespace distractors, modes and controls across versions. Stop after full gates and both3173 replays.

### B31 S9 complete — 2026-11-21 — 9/30

Rooted named child dispatch gains select82: selected1306->1307, initialized1364->1365, success1350->1351, initialization failures1806->1805. position107/108, select83/84 and SortExprWithCurrentInApplyTemplates advance to later guards. Ordinary2504 byte-identical. Focused434/1, full workspace verification, both3173 replays and WASM pass;495 hashes verified. Already-supported named rooted unions were preserved; the negative test uses an excluded attribute union.

### B31 S10 declared — 2026-11-21 — 9/30 complete

New unchanged refusals select83 //@x and select84 //@* motivate rooted descendant attribute dispatch. Admit only //@ followed by one ASCII NCName or *, bounded4096 bytes, through shared selection. Exclude qualified names, predicates, relative variants, suffixes and new unions. Pin root scope under moving focus, attribute parent/name/value and selected focus, namespace declaration exclusion, namespace distractors, versions and controls. Avoid claiming relative order of multiple attributes on one owner. Stop after both full replays and gates.

### B31 S10 complete — 2026-11-21 — 10/30

Rooted descendant attribute dispatch gains select83/84: selected1307->1309, initialized1365->1367, success1351->1353, initialization failures1805->1803. No other trace changes; ordinary2504 byte-identical. Focused435/1, full workspace gates, both3173 replays and WASM pass;495 hashes verified.

### B31 S11 declared — 2026-11-21 — 10/30 complete

position107/108 now refuse name(preceding-sibling::*[last()]) and name(following-sibling::*[last()]). Admit exactly these two forms alongside the existing preceding::* last-name shape through shared lowering. Exclude arithmetic positions, other axes and broader name-function operands. Pin reverse/forward proximity, empty sibling sets, prefixed names, caller focus, versions and controls. Stop after both full replays and gates.

### B31 S11 complete — 2026-11-21 — 11/30

Last-sibling name values gain position107/108: selected1309->1311, initialized1367->1369, success1353->1355, initialization failures1803->1801. No other changes; ordinary2504 byte-identical. Focused436/1, full gates, both3173 replays and WASM pass;495 hashes verified. Historical preceding-last negative now excludes arithmetic sibling position rather than the newly admitted form.

### B31 S12 declared — 2026-11-21 — 11/30 complete

Ranked axes03/18/19/20/45 refuse *|@*, with other node/copy cases at node-kind unions. Admit two-to-eight already-recognized wildcard/node-kind arms (*, @*, child::*, attribute::*, node(), text(), comment(), processing-instruction()), bounded4096 bytes. Shared pattern compilation retains arm priority and dispatch semantics. Exclude named/qualified attributes, namespaced wildcards, predicates, paths and empty arms. Pin node-kind isolation, overlap executed once, explicit/default priority, modes, versions and controls. Copy bodies and later selectors remain independently guarded. Stop after both replays and gates.

### B31 S12 complete — 2026-11-21 — 12/30

Wildcard/node-kind union patterns gain axes03/19/45: selected1311->1314, initialized1369->1372, success1355->1358, initialization failures1801->1798. Fifteen traces advance to later guards, with no other counter changes; ordinary2504 byte-identical. Focused437/1, full gates, both3173 replays and WASM pass;495 hashes verified.

### B31 S13 declared — 2026-11-21 — 12/30 complete

Fresh node15 refusal is apply-templates select=*|@*|comment()|processing-instruction()|text(). Admit two-to-eight direct wildcard/node-kind selection arms, bounded4096 bytes, through existing shared mixed-union normalization. Arms limited to *, @*, child::*, attribute::*, node(), text(), comment(), processing-instruction(). Exclude qualified/named attributes, predicates, longer paths and new cross-document selection. Pin mixed document order, deduplication of overlapping arms, focus size, modes, versions and controls. Stop after both replays and gates; no copy/conditional widening.

### B31 S13 complete — 2026-11-21 — 13/30

Mixed wildcard/node-kind selection unions gain node11 and position70: selected1314->1316, initialized1372->1374, success1358->1360, initialization failures1798->1796. node15 advances to a later guard. Ordinary2504 byte-identical; no regression. Focused438/1, full gates, both3173 replays and WASM pass;495 hashes verified.

### B31 S14 declared — 2026-11-21 — 13/30 complete

axes18/20 now refuse attribute::*[2] and @*[2] dispatch. Admit only wildcard attribute axis with a literal nonnegative u32 position, both spellings, bounded4096 bytes. Shared axis selection owns existing stable attribute order; do not infer a cross-processor ordering guarantee from archival output. Exclude last(), arithmetic, named/qualified attributes, multiple predicates and suffixes. Pin empty/zero/out-of-range behavior, selected focus size, namespace exclusion, spelling parity, versions and controls; full replay independently earns exact outcomes.

### B31 S14 complete — 2026-11-21 — 14/30

Literal-position wildcard attributes gain axes18/20: selected1316->1318, initialized1374->1376, success1360->1362, initialization failures1796->1794. No other changes; ordinary2504 byte-identical. Focused439/1, full gates, both3173 replays and WASM pass;495 hashes verified.

### B31 S15 declared — 2026-11-21 — 14/30 complete

axes98 uses @*/self::node() and @*/.; axes99 uses @*/descendant-or-self::node(). Admit exactly these three self-preserving source attribute paths through shared selection. Exclude predicates, further steps, named/qualified attribute expansion and new node ownership. Pin attribute name/value/parent, namespace exclusion, empty input, selected size, mode, caller restoration, versions and controls. Stop after both replays and gates.

### B31 S15 complete — 2026-11-21 — 15/30

Self-preserving attribute paths gain axes98/99: selected1318->1320, initialized1376->1378, success1362->1364, initialization failures1794->1792. No other changes; ordinary2504 byte-identical. Focused440/1, full gates, both3173 replays and WASM pass;495 hashes verified.

### B31 S16 declared — 2026-11-21 — 15/30 complete

axes130 refuses self::node() in xsl:when and subsequently requires self::*, self::text(), self::center-attr. Admit only self-axis existence leaves with node(), text(), *, or one ASCII NCName, bounded4096 bytes, through shared Boolean compilation and existing condition timing. Exclude qualified names, other kinds/axes, predicates and new expression grammar. Pin document/element/attribute/text distinction, principal-node-kind rules, if/choose, versions and controls. Stop after both replays and gates.

### B31 S16 complete — 2026-11-21 — 16/30

Self-axis Boolean leaves gain axes130: selected1320->1321, initialized1378->1379, success1364->1365, initialization failures1792->1791. No other changes; ordinary2504 byte-identical. Focused441/1, full gates, both3173 replays and WASM pass;495 hashes verified.

### B31 S17 declared — 2026-11-21 — 16/30 complete

Fresh template ranking identifies axes120 a:root and namespace07/09/10/11/12/26/27 baz2:doc variants. Admit only standalone prefix:local ASCII element patterns, bounded4096 bytes, through shared QName resolution. Exclude qualified attributes, namespace wildcards, paths, predicates and new union combinations. Pin URI identity versus prefix spelling, no-namespace and other-URI distractors, compilation-bound namespace bindings, default priority, modes, undeclared-prefix failure, versions and controls. Stop after full gates and both replays; later qualified selectors remain guarded.

### B31 provisional C02 — 2026-11-21 — S17 withdrawn, early review stop

Candidate S17 passes gates and reaches1324 exact (+3), but exposes NamedTemplates84040/84041 empty/whitespace template names as Unsupported/FXST1013. Shared normalization trims then rejects without distinguishing invalid lexical names. Targeted FXST1013 replay confirms exact declaration spans. This is a correctness/classification blocker under the campaign early-stop rule. Preserve candidate reports, trace and patch; withdraw S17 and restore S16 (all495 hashes match). Count remains16/30, selected1321, ordinary2504. C02 is provisional outside the approved denominator. No further breadth until maintainer disposition. [C02 review](evidence/b31-c02-empty-template-name-classification-stop-2026-11-21.md).

### B31 C02 restored checkpoint verified — 2026-11-21

Restored S16 passes focused441/1, workspace2769/105, all repository gates, both3173 replays and WASM. Both reports are byte-identical to S16; all495 source/script/catalog hashes match. S17 remains withdrawn; C02 requires maintainer disposition before further breadth. Admitted count16/30, selected1321 (+31 batch; +15 this session), ordinary2504 unchanged. All processes finished; changes uncommitted.

### B31 C02 repair authorized — 2026-11-21

Maintainer authorized the bounded diagnostic repair and continuation. Verified S16 and the C02 stop were committed as775d16f8. Keep S17 withdrawn while repairing only empty/whitespace named-template name classification in shared normalization. Preserve unsupported valid name shapes, existing code/provenance, one compiler and profile defaults. Test declarations and calls across declared versions, dependency provenance and successful reuse; replay both profiles independently before restoring S17.

### B31 C02 repair independently verified — 2026-11-21

Shared blank-name normalization now emits Invalid/FXST1013 with original provenance. Declarations, calls, false-branch calls and dependency provenance are pinned across declared versions; existing Unicode template names remain executable. Focused443/1, workspace2771/105, all gates, both3173 replays and WASM pass;495 hashes verified. Selected1321 report is byte-identical to S16. Ordinary2504 and every counter are unchanged; only the blank-name diagnostic example text changed. Restore S17 next and confirm exact-case classifications before closing C02. Repair is not a breadth slice.

### B31 C02 closed and S17 complete — 2026-11-21 — 17/30

Resumed S17 gains namespace26/27 and node06: selected1321->1324, initialized1379->1382, success1365->1368, initialization failures1791->1788. Both blank-name corpus cases now Invalid/FXST1013 at unchanged spans; expected-error credits125->127, separately from exact coverage. Twenty-nine FXAR0031 traces reach later guards; the previously recorded reserved-XML-namespace source rejection is unchanged from candidate. No regression. Ordinary2504 unchanged and report byte-identical to independent repair. Focused444/1, workspace2772/105, all gates, both replays and WASM pass;495 hashes verified. C02 closed. B31 active17/30;13 slices remain authorized.

### B31 S18 declared — 2026-11-21 — 17/30 complete

Fresh namespace07/node04 refusals local-name(prefix:child), namespace10 namespace-uri(child) and node05 namespace-uri(*) identify direct child name functions. Admit name/local-name/namespace-uri over exactly one unqualified or qualified child name or *, bounded4096 bytes, through shared first-node name lowering. Exclude qualified attributes, namespace-axis nodes, predicates, unions and longer paths. Pin first-document-order conversion over multiple matches, prefix versus URI identity, empty selection, compilation bindings, versions and controls. Stop after both full replays and gates.

### B31 provisional C03 — 2026-11-21 — S18 withdrawn

Focused S18 control confirms name(absent:n) loses its undeclared-prefix error in shared compile_name_path and reports Unsupported/FXXP1001. Preserve candidate and failure evidence; withdraw S18. All495 hashes match verified S17. Count17/30, selected1324, ordinary2504, C02 closed. No further breadth pending [C03 disposition](evidence/b31-c03-name-path-error-classification-stop-2026-11-21.md). Recommend bounded shared diagnostic propagation repair before restoring S18.

### B31 C03 repair authorized — 2026-11-21

Maintainer authorized continuation. Repair only shared name-path diagnostic propagation; preserve unsupported recognizer fallthrough and existing error timing. S18 remains withdrawn during independent repair verification. No scope/default/API change.

### B31 C03 repair independently replayed — 2026-11-21

All repository gates, both conserved replays and WASM passed. Selected1324 and ordinary2504 reports unchanged. Restore S18 and add the direct shared-compiler regression before final closure; no corpus gain credited to repair.

### B31 C03 closed; S18 complete — 2026-11-21 — 18/30

Shared name-path compilation now preserves XPST0081 undeclared-prefix diagnostics, retaining other recognizer fallthrough. A direct helper regression pins valid QName resolution, provenance and unsupported fallback; restored S18 controls pass across declared versions. All gates, dual replays and WASM pass;495 hashes verified. Selected1324->1332 (+8): namespace07/10/12, node04/05, string32/33/34. Initialized1382->1390, success1368->1376, initialization failures1788->1780; namespace11 reaches a later guard. No other counter change; ordinary2504 byte-identical. Focused445/1, workspace2774/105. C03 closed; B31 active18/30.

### B31 S19 declared — 2026-11-21 — 18/30 complete

Unchanged namespace09 first refuses local-name(baz2:b/@baz1:attrib2). Admit name/local-name/namespace-uri over exactly one named child followed by one named attribute, with either name optionally qualified, through shared path/name compilation. Require at least one qualified name;4096-byte bound. Exclude wildcards, additional steps, predicates, unions, construction and ownership changes. Pin first-document-order conversion, namespace URI versus lexical prefix, missing attributes, unbound prefixes, versions and controls. Stop after full gates and both conserved replays.

### B31 S19 complete — 2026-11-21 — 19/30

Qualified child/attribute name functions gain namespace09, string30/31/35/36: selected1332->1337 (+5), initialized1390->1395, success1376->1381, initialization failures1780->1775. namespace11 reaches another guard. No other changes; ordinary2504 byte-identical. Focused446/1, workspace2775/105, all gates, both replays and WASM passed;495 hashes verified.

### B31 S20 declared — 2026-11-21 — 19/30 complete

Unchanged node15 now refuses name(.)!='' in xsl:when. Admit shared context-name equality/inequality against a string literal, either operand order, using existing shared recognizer and Boolean compiler. Bound4096 bytes and selected-legacy contexts. Exclude path arguments, ordered comparison, dynamic operands, namespace-node expansion and new grammar. Pin document/element/attribute/text/comment/PI names, lexical prefix identity, empty name, if/choose, versions, static body errors and budget/cancellation/reuse. Stop after gates and both replays.

### B31 S20 complete — 2026-11-21 — 20/30

Context-name inequality removes node15's named blocker; it now refuses .!=''. Selected1337 and all counters unchanged; ordinary2504 byte-identical. Focused447/1, workspace2776/105, all gates, both replays and WASM passed;495 hashes verified. Historical B20 negative name(.)!='item' was replaced by still-excluded ordered comparison; positive mixed-node/control regression verifies new behavior. No unexplained regression.

### B31 S21 declared — 2026-11-21 — 20/30 complete

Unchanged node15 next refuses .!=''. Admit only shared context-string inequality to a literal (either operand order), bounded4096 bytes, through canonical comparison recognition and compiler. Exclude path/variable/dynamic operands and ordered comparisons; no other functions or axes. Pin all ordinary node kinds, empty/nonempty strings, document/element string-value excluding comments/PIs, reversed operands, versions and controls. Stop after gates and both conserved replays; no automatic adjacency widening.

### B31 S21 complete — 2026-11-21 — 21/30

Context-string inequality makes node15 exact: selected1337->1338, initialized1395->1396, success1381->1382, initialization failures1775->1774. No other movement; ordinary2504 byte-identical. Focused448/1, workspace2777/105, all gates, both replays and WASM pass;495 hashes verified. Older inequality refusal became an ordered-comparison refusal, with positive/control coverage for admitted inequality.

### B31 S22 declared — 2026-11-21 — 21/30 complete

Unchanged namespace11 refuses namespace-uri(baz2:b-three/c-four). Admit name/local-name/namespace-uri over exactly two named child steps (each optionally qualified; at least one qualified), bounded4096 bytes. Reuse shared name/path compilation and first-document-order conversion. Exclude wildcards, attributes, predicates, unions, further steps and ownership changes. Pin multiple matches, prefix/URI identity, absent descendants, unbound prefixes, declared versions and controls. Stop after full gates and both replays.

### B31 S22 complete — 2026-11-21 — 22/30

Two-child name functions make namespace11 exact: selected1338->1339, initialized1396->1397, success1382->1383, initialization failures1774->1773. No other changes; ordinary2504 byte-identical. Focused449/1, workspace2778/105, all gates, both replays and WASM passed;495 hashes verified. Clippy size pressure in admitted_value was resolved by grouping the existing name-function checks in their private admission owner; no semantics moved and no lint waiver.

### B31 S23 declared — 2026-11-21 — 22/30 complete

Unchanged position98/99 refuse count(ancestor-or-self::node()) before later ancestor dispatch. Admit exactly this count expression through shared path/count semantics. Exclude other count axes, predicates, namespace nodes and dispatch expansion. Pin document, element, attribute, text, comment and PI focus, root inclusion and depth, selected versions and controls. Stop after full gates and both conserved replays; later dispatch is separately ranked.

### B31 S23 complete — 2026-11-21 — 23/30

Ancestor-or-self node count removes the named position98/99 blocker; both now refuse ancestor-or-self::node() apply-templates. Selected1339 and all counters unchanged; ordinary2504 byte-identical. Focused450/1, workspace2779/105, all gates, both replays and WASM passed;495 hashes verified.

### B31 S24 declared — 2026-11-21 — 23/30 complete

Position98/99 now refuse ancestor-or-self::node() dispatch in mode census. Admit exactly that selector for apply-templates via existing shared selection/dispatch. Exclude iteration expansion, predicates, namespace nodes and other new axes. Pin document/element/attribute focus, root inclusion, document order versus reverse-axis proximity, position/size, modes, caller restoration, versions and controls. Stop after gates and both replays.

### B31 S24 complete — 2026-11-21 — 24/30

Ancestor-or-self node dispatch makes position98/99 exact: selected1339->1341, initialized1397->1399, success1383->1385, initialization failures1773->1771. No other changes; ordinary2504 byte-identical. Focused451/1, workspace2780/105, all gates, both replays and WASM passed;495 hashes verified.

### B31 S25 declared — 2026-11-21 — 24/30 complete

Unchanged Microsoft ConflictResolution84477 and Elements89108 refuse value-of * and //* respectively. Admit exactly these element-wildcard value paths under selected-legacy first-node string conversion. Exclude predicates, other axes, attributes, unions and construction changes. Pin multiple nodes, empty first node, descendant text aggregation excluding comments/PIs, empty selection and attribute context, declared versions and controls. Stop after full gates and both replays.

### B31 S25 complete — 2026-11-21 — 25/30

Wildcard value conversion gains Microsoft ConflictResolution84477 and Elements89108: selected1341->1343, initialized1399->1401, success1385->1387, initialization failures1771->1769. Direct-DTD frontier109->110 is Elements89108's existing internal ELEMENT declaration becoming reachable after successful compilation; no DTD policy change. All other counters unchanged; ordinary2504 byte-identical. Focused452/1, workspace2781/105, all gates, both replays and WASM passed;495 hashes verified.

### B31 S26 declared — 2026-11-21 — 25/30 complete

Unchanged Microsoft XSLTFunctions_testWithNumber refuses format-number(-1234.5, '###0.00 '). Admit U+0020 spaces alongside existing ASCII-letter picture affixes for the existing bounded default-format numeric/literal operands. Preserve4096 expression bytes and128 picture bytes. Exclude internal spaces in active numeric sections, currency signs, named formats, new numeric expressions and formatter changes. Pin leading/trailing spaces, sign placement, NaN/Infinity, invalid picture diagnostics and result controls across declared versions. Stop after full gates and both replays.

### B31 S26 complete — 2026-11-21 — 26/30

Space affixes remove testWithNumber's format-number blocker; it now refuses number(format-number(...)). Selected1343 and all counters unchanged; ordinary2504 byte-identical. Focused453/1, workspace2782/105, all gates, both replays and WASM passed;495 hashes verified. Older PRE 0 refusal replaced by internal-space PRE 0 0; new execution/control evidence covers admitted affixes.

### B31 S27 declared — 2026-11-21 — 26/30 complete

Unchanged testWithNumber next refuses number(format-number(-1234.5, '###0.00 ')). Admit a single number() wrapper around the already admitted bounded literal default-format call, through shared formatted-number conversion. Keep4096-byte outer bound and all inner limits. Exclude arbitrary nested conversion, source operands, named formats and new numeric grammar. Pin trimmed decimal conversion, grouping/affix/Infinity/NaN conversion to NaN under selected1.0, versions and result controls. Stop after gates and both replays.

### B31 S27 complete — 2026-11-21 — 27/30

Number-of-formatted-literal composition makes testWithNumber exact: selected1343->1344, initialized1401->1402, success1387->1388, initialization failures1769->1768. No other changes; ordinary2504 byte-identical. Focused454/1, workspace2783/105, all gates, both replays and WASM passed;495 hashes verified.

### B31 S28 declared — 2026-11-21 — 27/30 complete

Unchanged Microsoft XSLTFunctions_testOn-0.00 refuses format-number(round(-.5), '#,##0.00'). Admit one round() of an already-bounded finite numeric literal as the existing default formatter's numeric operand. Preserve all expression/picture limits and shared rounding/legacy zero formatting. Exclude nested round, dynamic operands, other arithmetic/functions and named formats. Pin half ties, negative fractions, signed zero formatting, result budgets/cancellation and versions. Stop after full gates and both conserved replays.

### B31 S28 complete — 2026-11-21 — 28/30

Round-literal format admission makes testOn-0.00 exact: selected1344->1345, initialized1402->1403, success1388->1389, initialization failures1768->1767. No other changes; ordinary2504 byte-identical. Focused455/1, workspace2784/105, all gates, both replays and WASM passed;495 hashes verified.

### B31 S29 declared — 2026-11-21 — 28/30 complete

Unchanged variable07 refuses item[$n]. Preflight/admit only one unqualified named child step with one bare unqualified visible variable predicate, bounded4096 bytes, using existing binding validation and shared variable-position lowering. Exclude explicit position equality, longer/qualified paths, other predicates and new ownership. Pin numeric position versus string/Boolean/node-set effective Boolean value and temporary-tree behavior, local shadowing/unbound diagnostics, versions and controls. Stop immediately on a shared type-conversion defect; otherwise run gates and both replays.

### B31 provisional C04 — 2026-11-21 — S29 withdrawn, stopped28/30

Admitted string variable n='2' used in item[$n] returns B instead of A. Shared runtime converts the variable string value into a position, violating the numeric-versus-Boolean predicate distinction. Temporary-tree control passes; numeric initializer controls were unsupported and not widened. Preserve failing test/patch, withdraw S29, and stop under the correctness rule. All495 restored hashes match verified S28; selected1345 (+55 batch), ordinary2504 unchanged. S29 does not count; S30 not started. C02/C03 closed; [C04 review](evidence/b31-c04-variable-predicate-type-stop-2026-11-21.md) is provisional outside the denominator and requires maintainer disposition. No further breadth pending review.

### B31 C04 repair authorized — 2026-11-21 — 28/30 complete

Maintainer authorized the recorded bounded shared runtime repair. Reuse the existing typed grouped-predicate resolver for bare child/axis value predicates, their sort-key consumer, and the equivalent descendant-child value consumer. Preserve explicit position comparisons and numeric proximity behavior; no initializer grammar expansion or new evaluator. Resume the previously declared S29 only after typed correctness/control evidence. Full verification and both conserved replays remain mandatory. Numeric/global initializer forms outside existing admission are not added to make probes compile.

### B31 S29 complete / C04 closed — 2026-11-21 — 29/30

Authorized typed-predicate repair and resumed child[$variable] admission pass verification, both full replays and WASM. Selected 1345 -> 1346 exact (Lotus variable07); initialized 1403 -> 1404, successful 1389 -> 1390, initialization failures 1767 -> 1766. Other counters unchanged; ordinary 2504 report byte-identical. Focused 456 passed / 1 ignored. The original C04 failure remains preserved; hand-authored string-fraction expectation corrected with an explicit numeric-comparison control. No imported expectations changed.

### B31 S30 declared — 2026-11-21 — 29/30 complete

Fresh S29 frontier retains Lotus namespace142 at count(namespace::*[name(.)!='xml']); its subsequent name/local-name/namespace-uri calls use the identical filtered axis. Admit exactly those four scalar consumers of current-element namespace::* with one name(.) inequality against a bounded literal. Reuse accepted derived namespace identity and shared scalar evaluation. Limits: 4096 expression bytes, 128 literal bytes. Exclude position filters, arbitrary paths, namespace construction/copy/dispatch, string/URI predicates, other comparisons and new ownership. Pin default/implicit xml/named bindings, first-node behavior, empty selection, non-element focus, versions, exact/one-less controls, cancellation and recovery. Stop after full gates and both replays, then return at 30/30 without adjacent expansion.

### B31 S30 complete — 2026-11-21 — 30/30, review required

Filtered namespace scalar admission makes Lotus namespace142 exact: selected 1346 -> 1347; initialized 1404 -> 1405; successful 1390 -> 1391; initialization failures 1766 -> 1765. All other counters unchanged. Ordinary 2504 report byte-identical. Focused 458/1, workspace 2788/105; all repository gates, both full replays and WASM passed. All 495 source/script/catalog hashes match final capture. The non-element probe uses already admitted template dispatch rather than expanding iteration selectors.

B31 closes 30/30: selected 1290 -> 1347 (+57), ordinary 2504 unchanged; expected-error credits 125 -> 127 separately. C01-C04 closed; no unexplained regression. Stop for [maintainer completion review](evidence/b31-completion-review-2026-11-21.md). No B32 work or further breadth without disposition.

### B31 accepted; consolidation C1 authorized — 2026-12-02

Maintainer approved B31 and requested commit plus the proposed bounded compiler
consolidation. B31 is committed as e9e2d2fe. B32 breadth has not started.
[Consolidation checkpoint](evidence/compiler-consolidation-checkpoint-2026-12-02.md)
fixes C1 scope: share Boolean and/or/not recognition and assembly, preserve leaf
policy, admission bounds, errors and both full reports; stop after its gates.
This is architectural alignment under existing ADRs, not a new promotion or
permission to delete admission guards. Future consolidation scope must be named
before implementation and retain the same early-stop rules.

### Consolidation C1 complete — 2026-12-02

Shared Boolean operator composition replaces duplicated ordinary/selected
assembly. Selected leaf policy, static/deferred errors, binding checks and
admission ceilings remain unchanged. Frozen reference642 comparisons pass;
focused458/1, workspace2790/105, all gates/WASM pass. Both full corpus reports
are byte-identical to B31 S30 (selected1347, ordinary2504);497 hashes verified.
[Checkpoint](evidence/compiler-consolidation-checkpoint-2026-12-02.md) records
remaining value-admission debt and next bounded investigation. No B32 breadth
started. C1 does not establish complete ADR-0023 consolidation.

### Consolidation C2 authorized — 2026-12-02

Maintainer accepted C1 and authorized one bounded value-eligibility experiment,
including subtraction/work measurements. C2 targets finite numeric literal
admission and lowering only; [scope](evidence/compiler-consolidation-c2-2026-12-02.md).
No B32 breadth. Preserve all limits and both reports; no default/API changes.

### Consolidation C2 complete — 2026-12-02

Finite numeric admission retains canonical output for shared value-of construction.
One selected guard removed, two canonical/routing functions added; production
+35/-18 = net+17 lines. Canonical folding for an admitted standalone numeric
literal goes2->1 by source-path inspection; timing/allocations unmeasured.
Both reports byte-identical to C1; selected1347, ordinary2504. Focused459/1,
workspace2792/105; full gates/WASM pass;497 hashes verified.
[C2 evidence](evidence/compiler-consolidation-c2-2026-12-02.md) records the tradeoff,
differential tests and remaining duplicate recognition. No B32 breadth started.

### Consolidation C3 authorized — 2026-12-02

Maintainer authorized the next bounded consolidation after C2. Target: equivalent
unescaped string-literal recognition in instruction compilation and numeric
folding, reusing the static-string owner. No admission widening or B32 breadth.
[Scope and results](evidence/compiler-consolidation-c3-2026-12-02.md).

### Consolidation C3 complete - 2026-12-02

Two duplicate literal recognizers removed; net -22 production lines.
55,999 inputs / 111,998 differential comparisons pass. Focused459/1,
workspace2793/105; all gates/WASM pass. Both reports byte-identical to C2:
selected1347, ordinary2504;497 hashes verified. No B32 breadth.
[C3 evidence](evidence/compiler-consolidation-c3-2026-12-02.md).

### Consolidation C4 authorized - 2026-12-02

Maintainer continuation authorizes one equivalent path-predicate literal
recognizer removal. Scope excludes differently permissive stylesheet/attribute
recognition and all breadth. Production delta +1/-13 = net -12 lines; no new
function. Full preservation gates pending.
[C4 evidence](evidence/compiler-consolidation-c4-2026-12-02.md).

### Consolidation C4 complete - 2026-12-02

One path-predicate recognizer removed; net -12 production lines. Focused459/1,
workspace2793/105; all gates/WASM pass. Both full reports byte-identical to C3:
selected1347, ordinary2504;497 hashes verified. No breadth/profile changes.
[C4 evidence](evidence/compiler-consolidation-c4-2026-12-02.md).

## Maintainer sequencing decision - 2026-12-02

Accept and commit verified C1-C4; end standalone consolidation as a prerequisite
for completing integration/breadth. Resume corpus-driven work under accepted
ADRs and the existing thirty-slice interval. Consolidate when a concrete next
feature would otherwise duplicate recognition or semantics, or when a demonstrated
correctness, maintenance or performance problem requires it. Harmless temporary
duplication is not itself a reason to delay progress. Preserve one shared semantic
compiler/runtime with explicit policy differences; this is not permission for a
second evaluator, relaxed admission or architecture changes. No ADR amendment.

## Live B32 register - 2026-12-02

Authorized by the maintainer's instruction to record, commit and continue.
Completed: **0/30**. Start selected1347/3173; ordinary2504/3173, conserved C4
reports. Next: fresh refusal ranking and shared-owner preflight before declaring
S1. No active semantic slice yet; no known unresolved provisional blocker.
Consolidation checkpoints are not counted as breadth slices.

B32 S1 active: named-parent wildcard attribute match, unchanged axes129 witness.
Scope/exclusions and fresh ranking: [progress](evidence/b32-progress-2026-12-02.md).
Completed0/30; no automatic adjacent expansion.

### B32 S1 complete - live count1/30

Named-parent wildcard attribute matching admitted through shared typed patterns.
Selected1347, ordinary2504; both full reports byte-identical, exact gain0.
axes129 now reaches its independent scalar AVT refusal (span648..706), having
passed the named template-pattern blocker (615..644). Named blocker closed;
no unexplained regression. Focused460/1, workspace2794/105, all gates/WASM pass.
No active slice, no provisional blocker. Next: shared AVT preflight, not automatic
scope expansion. [Progress](evidence/b32-progress-2026-12-02.md).

B32 S2 active: exact whole-value {name(.)} AVT, axes129 witness. Completed1/30.
Namespace count explicitly excluded after local-version gate preflight.
Scope: [progress](evidence/b32-progress-2026-12-02.md#s2---context-lexical-name-avt).

B32 S2 complete2/30: isolated context-name AVT blocker closed; gain0. Both reports
unchanged; all gates/WASM pass. S3 active: explicit selected qualification of
existing namespace-count AVT lowering, per bounded scope in progress record.

### B32 S3 complete - live count3/30

S2/S3 admit exact context-name and namespace-count AVTs through shared lowering.
Selected1348 (+1 batch total, axes129); ordinary2504 unchanged. S2 gain0 closed
the isolated name AVT blocker; S3 gain1. Unsupported initialization -1; mismatches,
execution failures and expected-error credits unchanged. Focused462/1,
workspace2796/105; all gates/WASM pass;497 hashes verified. No provisional blocker.
S1 committed asf964ddf8; S2/S3 uncommitted. Next: fresh refusal ranking for S4.
[Evidence](evidence/b32-progress-2026-12-02.md#s3-outcome).

### B32 S4 active - 2026-12-04

S2/S3 committed asadd9e3c3. Completed3/30. Fresh literal AVT refusal ranking
selects exact {.}, using canonical context-string lowering, no other AVT breadth.
[Scope](evidence/b32-progress-2026-12-04.md). No provisional blocker.

### B32 S4 complete - live count4/30, 2026-12-04

Exact whole {.} AVTs reuse canonical context-string lowering. Selected1349
(+1 slice, +2 batch); ordinary2504 byte-identical. attribvaltemplate01 newly exact;
two Microsoft AVT cases execute but remain uncredited under existing unusable
reference rules. Unsupported -3; no mismatch/execution-failure increase.
Focused463/1, workspace2797/105; all gates/WASM pass;497 source hashes verified.
S2/S3 committed asadd9e3c3, S4 uncommitted. No active slice/provisional blocker.
Next: re-rank for S5. [Evidence](evidence/b32-progress-2026-12-04.md#s4-outcome---complete430).

B32 S5 active: exact named source-attribute AVT, attribvaltemplate08 witness.
Completed4/30. [Scope](evidence/b32-progress-2026-12-04.md#s5---named-source-attribute-avt).

B32 S5 complete5/30: selected1350 (+1); ordinary2504 unchanged. All gates/WASM
pass. S6 active: static doubled-brace text only, attribvaltemplate12 witness;
[scope](evidence/b32-progress-2026-12-04.md#s6---static-escaped-avt-braces).

B32 S6 complete6/30: selected1355 (+5), ordinary2504 unchanged; all gates/WASM
pass. S7 active: two-name descendant match, unchanged conflictres12 witness.
[Scope](evidence/b32-progress-2026-12-04.md#s7---named-ancestordescendant-match).

### B32 S7 complete - live count7/30, 2026-12-04

S5-S7 selected1349 ->1357 (+8); batch +10 from1347. Ordinary2504 byte-identical
throughout. S5 named attribute AVT +1; S6 static doubled braces +5; S7 two-name
descendant match +2. No mismatch/execution-failure increase or provisional blocker.
Focused466/1, workspace2800/105; all gates/WASM pass;497 hashes verified.
S4-S7 uncommitted. No active slice. Next: fresh frontier ranking; before more AVT
tests, apply recorded private test-cohesion extraction under ADR-0004.
[Evidence](evidence/b32-progress-2026-12-04.md#s7-outcome---complete730).

B32 S8 active: exact integral decimal priority spelling, conflictres24 unchanged
witness. Completed7/30. [Scope](evidence/b32-progress-2026-12-04.md#s8---exact-integral-decimal-priority-spelling).

B32 S8 complete8/30: selected1358 (+1), ordinary2504 unchanged; gates/WASM pass.
S9 active: one wildcard in a relative two/three-step child match path;
[scope](evidence/b32-progress-2026-12-04.md#s9---one-wildcard-in-a-relative-child-match-path).

### B32 S9 complete - live count9/30, 2026-12-04

S8 exact integral decimal priorities +1; S9 one-wildcard child match paths +4.
Selected1362 (+15 batch); ordinary2504 byte-identical. Mismatches5, execution
failures14, expected-error credits127 unchanged. Focused468/1, workspace2802/105;
all gates/WASM pass;497 hashes verified. No active slice/provisional blocker.
S4-S9 uncommitted. Next: fresh S9 frontier ranking before S10, under existing
30-slice authorization. No routine approval required.
[Evidence](evidence/b32-progress-2026-12-04.md#s9-outcome---complete930).

B32 S10 active, complete9/30: attribute node-test match spelling;
[scope](evidence/b32-progress-2026-12-04.md#s10---attribute-node-test-match-spelling).

B32 S10 complete10/30: selected1364 (+2), ordinary2504 unchanged; gates/WASM pass.
S11 active: descendant-rooted two-name matches;
[scope](evidence/b32-progress-2026-12-04.md#s11---descendant-rooted-two-name-match-path).

B32 S11 complete11/30: dual reports byte-identical, named descendant pattern
blocker closed; eight cases now reach xsl:copy. Gates/WASM pass. S12 active:
namespace-wildcard match forms; [scope](evidence/b32-progress-2026-12-04.md#s12---namespace-wildcard-match-tests).

### B32 S12 complete - live count12/30, 2026-12-04

S10 attribute node-test alias +2; S11 descendant-rooted two-name patterns +0
(named blocker closed); S12 namespace-wildcard patterns +1. Selected1365
(+18 batch), ordinary2504 byte-identical. Mismatch5/execution-failure14/error
credit127 unchanged. Focused471/1, workspace2805/105; all gates/WASM pass;
498 source hashes verified. No active slice or provisional blocker. S4-S12
uncommitted. Resume fresh S12 frontier ranking for S13 under existing30-slice
authority; no maintainer decision required.
[Evidence](evidence/b32-progress-2026-12-04.md#s12-outcome---complete1230).

B32 S13 active; complete12/30. Qualified named-attribute match;
[scope](evidence/b32-progress-2026-12-04.md#s13---qualified-named-attribute-match).

B32 S13 complete13/30: selected1366 (+1), ordinary2504 unchanged; gates/WASM pass.
S14 active: two wildcard child steps after a name;
[scope](evidence/b32-progress-2026-12-04.md#s14---two-wildcard-child-steps-after-a-name).

B32 S14 complete14/30: selected1367 (+1), ordinary2504 unchanged; gates/WASM pass.
S15 active: wildcard element with unqualified attribute presence;
[scope](evidence/b32-progress-2026-12-04.md#s15---wildcard-element-with-unqualified-attribute-presence).

### B32 S15 complete - live count15/30, 2026-12-04

S13 qualified named attribute +1; S14 two wildcard child steps +1; S15 wildcard
attribute presence +2. Selected1369 (+22 batch), ordinary2504 byte-identical.
Mismatch5/execution-failure14/error-credit127 unchanged. Focused474/1,
workspace2808/105; all gates/WASM pass;498 source hashes verified. No active
slice/provisional blocker. S4-S15 uncommitted. Next: fresh S15 ranking for S16;
existing30-slice authorization continues without routine approval.
[Evidence](evidence/b32-progress-2026-12-04.md#s15-outcome---complete1530).

B32 S16 active; complete15/30. Exactly representable quarter-step priorities;
[scope](evidence/b32-progress-2026-12-04.md#s16---exactly-representable-quarter-step-template-priorities).

B32 S16 complete16/30: selected1370 (+1), ordinary2504 unchanged; gates/WASM pass.
One profile refusal advances to canonical unsupported path syntax; no regression.
S17 active: wildcard attribute equals literal string;
[scope](evidence/b32-progress-2026-12-04.md#s17---wildcard-element-attribute-equals-literal-string).

B32 S17 complete17/30: selected1371 (+1), ordinary2504 unchanged; gates/WASM pass.
S18 active: omitted-zero exact-quarter priorities;
[scope](evidence/b32-progress-2026-12-04.md#s18---omitted-zero-exact-quarter-priority-spelling).

### B32 S18 complete - live count18/30, 2026-12-04

S16 quarter priorities +1; S17 wildcard attribute literal equality +1; S18
omitted-zero quarter spellings +3. Selected1374 (+27 batch), ordinary2504
byte-identical. Mismatch5/execution-failure14/error-credit127 unchanged. One
newly executable case reaches an existing host-parser-policy exclusion and is
uncredited; one S16 refusal advances to canonical unsupported-path syntax.
Focused477/1, workspace2811/105; all gates/WASM pass;498 hashes verified.
No active slice/provisional blocker. S4-S18 uncommitted. Re-rank S18 for S19;
existing30-slice authorization continues, no routine approval required.
[Evidence](evidence/b32-progress-2026-12-04.md#s18-outcome---complete1830).

B32 S19 active; complete18/30. Text/comment literal equality patterns;
[scope](evidence/b32-progress-2026-12-04.md#s19---textcomment-literal-string-match-predicates).

B32 S19 complete19/30: selected1376 (+2), ordinary2504 unchanged; gates/WASM pass.
S20 active: bounded PI target/content match family;
[scope](evidence/b32-progress-2026-12-04.md#s20---bounded-pi-targetcontent-match-family).

### B32 S20 complete - live count20/30, 2026-12-04

S19 text/comment literal equality +2; S20 bounded PI target/content matching +1.
Selected1377 (+30 batch), ordinary2504 byte-identical. Mismatch5/execution-
failure14/error-credit127 unchanged. node03 advances to another guarded shape,
uncredited. Focused479/1, workspace2813/105; all gates/WASM pass;498 hashes
verified. No active slice/provisional blocker. S4-S20 uncommitted. Re-rank S20
for S21 under existing30-slice authorization; no routine approval needed.
[Evidence](evidence/b32-progress-2026-12-04.md#s20-outcome---complete2030).

### B32 S21 complete - live count21/30, 2026-12-04

Explicit relative PI target dispatch closes the node03 selection blocker;
node03 now refuses xsl:copy. Selected1377 (+30 batch), ordinary2504: both full
reports byte-identical to S20, no disposition changes. Focused480/1,
workspace2814/105; all repository gates/WASM pass;498 hashes verified. No
active slice or provisional blocker. S4-S21 uncommitted. Existing30-slice
authorization continues; assess the freshly ranked copying frontier against
shared policy/body ownership before declaring S22. No automatic widening.
[Evidence](evidence/b32-progress-2026-12-04.md#s21-outcome---complete2130).

### B32 S22 complete - live count22/30, 2026-12-04

Empty shallow copy +20 exact: selected1397 (+50 batch), ordinary2504 report
byte-identical. Expected-error credits129 (+2), mismatch5 unchanged; one new
expected terminating-message failure and one existing unusable-error exclusion
are separately recorded. Focused481/1, workspace2815/105; all gates/WASM pass;
499 hashes verified. No provisional blocker. S4-S22 uncommitted.
[Evidence](evidence/b32-progress-2026-12-04.md#s22-outcome---complete2230).

### B32 S23 complete - live count23/30, 2026-12-04

Selected-policy copy content +11 exact: selected1408 (+61 batch), ordinary2504
report byte-identical. Mismatches5 ->6:84358 is independently traced to identical
ordinary/selected output versus archival indentation and remains uncredited.
Eight new parser-policy exclusions, two existing DTD denials, one malformed
namespace source; execution-failure15/error-credit129 unchanged. Focused482/1,
workspace2816/105; all gates/WASM pass;499 hashes verified. No active slice or
unresolved provisional blocker. S4-S23 uncommitted. Fresh ranking before S24;
no automatic attribute-set/construction/resolver expansion.
[Evidence](evidence/b32-progress-2026-12-04.md#s23-outcome---complete2330).

### B32 C01 provisional — early review at 23/30

Source attribute copying transferred 4,096 value bytes with a zero result-text-byte limit and zero charge in that domain. S24 has not started. Selected 1,408/3,173 and ordinary 2,504/3,173 are the last complete replays. Resolve [C01](evidence/b32-c01-source-attribute-copy-charge.md) before further breadth.

### B32 C01 closed and C02 provisional, 2026-12-05

B32 remains at 23/30. C01 passed repository verification, both full replays and WASM. Selected 1,408 and ordinary 2,504 exact, both reports byte-identical to S23. The ordinary computed-attribute constructor separately retained 13 bytes under a zero limit. S24 awaits disposition of [C02](evidence/b32-c02-computed-attribute-copy-content.md).

### B32 C02 closed, 2026-12-05

Maintainer approved the computed-attribute repair. Per-fragment byte limits and cancellation are verified. Both reports are byte-identical to C01 at 1,408 selected and 2,504 ordinary exact. Repository and WASM gates passed. B32 resumes at 23/30 with seven authorized breadth slices available. [Closure evidence](evidence/b32-c02-computed-attribute-copy-content.md).
### B32 S24 active, 2026-12-05

Microsoft Miscellaneous 84412 refuses apply-templates selecting //CCC. The S23 ranking includes seven such CCC selections and six //Author selections. Admit one root-descendant ASCII NCName within the existing 4096-byte limit. Keep predicates, qualified names, additional steps and broader unions outside this slice. Exercise root-relative scope from a nested focus, result order and size, namespaces, empty selection, cancellation, budgets and reuse. Close after both full replays and repository/WASM verification.

### S24 complete, 2026-12-05

B32 reached 24/30. Single root-descendant name dispatch gained 22 exact cases, including Microsoft Miscellaneous 84406 through 84412. Selected exact increased from 1,408 to 1,430 out of 3,173 (+83 across B32). Successful executions also increased by 22. Unsupported FXAR0031 fell by 24. The other two cases reached initialization errors for a template nested in a PI constructor (84355) and a nonempty value-of (89282). Expected-error credits rose from 129 to 131. Mismatches stayed at six and execution failures at 15. The ordinary report is byte-identical at 2,504 exact.

All 483 focused tests and 2,817 workspace tests passed. The official WASM build passed and the recorded source and report hashes were verified. The scope reuses the existing named descendant selection guard, now accepting one through eight alternatives. Six authorized slices remain.

[Selected replay](evidence/b32-s24-selected-report-2026-12-05.txt), [ordinary replay](evidence/b32-s24-baseline-report-2026-12-05.txt), [run identity](evidence/b32-s24-run-identity-2026-12-05.json).
### B32 S25 active, 2026-12-05

Three S24 refusals share the apply-templates selector in Microsoft case 84484. Admit a wildcard child step with one unqualified attribute equal to a quoted string, up to 4096 bytes, in dispatch only. Keep numeric comparisons, qualified attributes, additional predicates and path composition guarded. Verify that a missing attribute differs from an empty value, strings compare lexically, and order, position, budgets and cancellation follow shared XPath. Close after both full replays and all repository and WASM gates.

### S25 complete, 2026-12-05

Wildcard child dispatch with literal attribute equality clears the first refusal in Microsoft 78302, 84422 and 84484. All three advance to a later value-of expression. Both aggregate reports are byte-identical to S24. Selected exact stays at 1,430/3,173 (+83 across B32) and ordinary exact at 2,504/3,173. Dispositions and expected-error credits are conserved. The focused tests passed across all three declared versions and the workspace passed 2,818 tests. WASM built and all recorded hashes verified. B32 stands at 25/30 with five slices available.

[Selected replay](evidence/b32-s25-selected-report-2026-12-05.txt), [ordinary replay](evidence/b32-s25-baseline-report-2026-12-05.txt), [verified identity](evidence/b32-s25-run-identity-2026-12-05.json).

### B32 C03 provisional, 2026-12-05

B32 stops at 25/30 before S26 admission. The value-of predicate reached after S25 compares two XPath name strings. The shared ordinary evaluator also compares namespace URIs, skipping an earlier matching element when its prefix is rebound. The focused witness returned `later` in FastXSLT and `rebound` in XslCompiledTransform. Last full replays are S25, selected 1,430 and ordinary 2,504 exact out of 3,173. C03 is outside the slice denominator.

The witness uses the following source and stylesheet through the ordinary resource compiler and text serializer.

```xml
<doc><p:item xmlns:p="urn:a" cell="1"/><q:item xmlns:q="urn:a" cell="2">other prefix</q:item><p:item xmlns:p="urn:b" cell="2">rebound</p:item><p:item xmlns:p="urn:a" cell="2">later</p:item></doc>
```

```xml
<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="doc/*[@cell='1']"/></xsl:template><xsl:template match="*"><xsl:value-of select="//*[name()=name(current()) and @cell='2']"/></xsl:template></xsl:stylesheet>
```

The different-prefix element is ineligible. Both remaining candidates spell their name `p:item`, so document order selects the rebound element. The shared helper `same_lexical_name` compares expanded names and prefixes. Request a bounded shared comparison repair with rebound-prefix, different-prefix and default-namespace controls across affected callers, then replay both profiles and run repository and WASM gates before resuming breadth.

### B32 C03 repair and C04 provisional, 2026-12-05

The approved runtime repair compares the stored prefix and local name directly. The rebound-prefix witness now returns `rebound`, skipping the earlier different-prefix element. Default-namespace controls exercise the descendant/following test, descendant count, and positional child comparison. All three end-to-end tests passed.

During S26 preflight the ordinary workbench accepted a malformed selector. Using the C03 source and stylesheet above, replace only the leftmost `name()` in the predicate:

```xpath
//*[n ame()=name(current()) and @cell='2']
```

Ordinary compilation and execution returned `rebound`. XslCompiledTransform rejected the stylesheet at `ame` during compilation. The shared value compiler's `parse_xslt10_same_name_attribute_descendants` removes all whitespace from the name comparison before matching it, joining two distinct tokens. C04 is a compiler correctness blocker outside the breadth denominator. Pause before S26. The proposed repair is confined to recognition of this predicate: preserve token boundaries, exercise legal whitespace and malformed split names, and verify diagnostic timing before selected admission.

C03 closed after 2,819 workspace tests, both conserved 3,173-case replays, repository verification and the official WASM build. Both reports are byte-identical to S25 at 1,430 selected and 2,504 ordinary exact. All source and report hashes verified. B32 remains at 25/30 pending C04 review.

[Selected replay](evidence/b32-c03-selected-report-2026-12-05.txt), [ordinary replay](evidence/b32-c03-baseline-report-2026-12-05.txt), [run identity](evidence/b32-c03-run-identity-2026-12-05.json).

### B32 C04 closed, 2026-12-05

The shared predicate recognizer preserves XPath function-name tokens and uses the shared top-level Boolean splitter. Legal whitespace between tokens compiles. Splitting either occurrence of `name` or the inner `current` fails ordinary compilation with XPST0003. All 2,820 workspace tests and repository/WASM gates passed. Both full reports are byte-identical to C03, with all captured hashes verified. [Selected replay](evidence/b32-c04-selected-report-2026-12-05.txt), [ordinary replay](evidence/b32-c04-baseline-report-2026-12-05.txt), [run identity](evidence/b32-c04-run-identity-2026-12-05.json).

### B32 S26 active, 2026-12-05

Microsoft 78302, 84422 and 84484 stop at value-of over all descendant elements filtered by equality to the outer current lexical name and one unqualified attribute string equality. Admit this shared first-node string-value expression in selected value-of, bounded to 4,096 bytes. Preserve source order, empty selection, traversal charges and selected static versus deferred syntax errors. Additional predicates, numeric comparisons, other consumers and general current() paths stay outside this slice. Close after focused controls, both conserved replays and repository/WASM verification.

### S26 complete, 2026-12-05

Microsoft 78302, 84422 and 84484 advanced from FXAR0031 to exact output. Selected exact rose from 1,430 to 1,433/3,173 (+86 across B32). Initializations and successful executions each rose by three. Mismatches, execution failures and expected-error credits were conserved. The ordinary report was byte-identical at 2,504/3,173. All 485 selected entry tests and 2,821 workspace tests passed, along with repository and WASM verification. All captured hashes verified.

B32 is at 26/30 with C01–C04 closed. Four slices remain authorized. Re-rank the remaining first refusals before choosing S27.

[Selected replay](evidence/b32-s26-selected-report-2026-12-05.txt), [ordinary replay](evidence/b32-s26-baseline-report-2026-12-05.txt), [run identity](evidence/b32-s26-run-identity-2026-12-05.json).

### B32 S27 declared, 2026-12-05

Lotus namespace30 and namespace31 first refuse relative descendant dispatch to comments and text. Both selectors reuse shared location-path navigation. Admit exactly `.//comment()` and `.//text()` for selected apply-templates. Exclude positions, unions, other node kinds and other instructions. Check subtree bounds, document order, whitespace visibility, mode, charges and cancellation, then stop this slice after both conserved replays and repository/WASM verification.

### S27 complete, 2026-12-05

Lotus namespace30 and namespace31 now match exactly through relative descendant dispatch. Selected exact rose from 1,433 to 1,435/3,173 (+88 across B32). Two more cases initialized and executed successfully. Mismatches, expected-error credits and execution failures were unchanged. The ordinary report was byte-identical at 2,504/3,173. All 486 focused tests, 2,822 workspace tests, repository gates and the official WASM build passed. All source and report hashes verified.

[Selected replay](evidence/b32-s27-selected-report-2026-12-05.txt), [ordinary replay](evidence/b32-s27-baseline-report-2026-12-05.txt), [run identity](evidence/b32-s27-run-identity-2026-12-05.json).

### B32 C05 provisional, 2026-12-05

Four Microsoft cases first refuse `//DOCUMENT[TAG1 = TAG2]`. In the ordinary evaluator a reduced conditional `//g[a = b/c]` over `<r><g><a><n>value</n></a><b><c>value</c></b></g></r>` produced literal text Y with zero XDM string-value nodes charged. The same run with the string-value-node limit set to zero also produced Y. The probe used the ordinary resource compiler and the controlled execution entry with otherwise unbounded work limits. The matching branch emits literal text to isolate predicate work. The shared child-path equality evaluator charges each XPath pair comparison and calls uncontrolled document string-value traversal on each operand.

B32 stops at 27/30 before S28 admission. Request a bounded repair in child-path node-set equality to propagate the existing invocation control through both string-value traversals. Pin one-less and exact limits, cancellation during traversal, short-circuiting, and reuse. Replay both profiles before selected admission. C05 is outside the slice denominator.

### B32 C05 closed, 2026-12-05

Both operands now traverse string values under the invoking request's control. The witness needs three node visits on the left and two on the right. Limits of zero and four fail with FXCT0002. Five succeeds even with later pairs available. Cancellation during either traversal yields FXCT0001, and the same compiled program succeeds on a fresh invocation. Repository gates, 2,823 workspace tests and WASM passed. Both 3,173-case reports are byte-identical to S27. All recorded hashes verified. [Selected replay](evidence/b32-c05-selected-report-2026-12-05.txt), [ordinary replay](evidence/b32-c05-baseline-report-2026-12-05.txt), [run identity](evidence/b32-c05-run-identity-2026-12-05.json).

### B32 S28 declared, 2026-12-05

Four Microsoft first refusals including 84427 use a root-descendant named element with an existential equality between child paths in an xsl:if test. Admit a single unqualified element on the left, one or two unqualified elements on the right, and one equality predicate on the named descendant, limited to 4,096 bytes. Reuse shared Boolean compilation and the C05 controlled evaluator. Attributes, literals, extra predicates, qualified names, other operators and other instructions remain outside this slice. Stop after checking pair semantics, control behavior, both full replays and repository/WASM gates.

### S28 complete, 2026-12-05

Four Microsoft cases advanced past the child-path equality conditional to value-of over a named child of a root-descendant selection. Both aggregate reports were byte-identical to C05 at 1,435 selected and 2,504 ordinary exact. All 487 selected-entry and 2,824 workspace tests passed, along with repository and WASM gates. All captured hashes verified.

[Selected replay](evidence/b32-s28-selected-report-2026-12-05.txt), [ordinary replay](evidence/b32-s28-baseline-report-2026-12-05.txt), [run identity](evidence/b32-s28-run-identity-2026-12-05.json).

### B32 S29 declared, 2026-12-05

The four S28 cases now first refuse `//DOCUMENT/TAG1`. Admit one unqualified child name after one root-descendant name in selected value-of, using shared lowering. Verify first-in-document-order conversion across nested matching parents, source namespaces, empty results, budgets and reuse. Exclude terminal kind tests, predicates, qualified steps, and additional steps. Close after focused verification and both conserved replays.

### S29 complete, 2026-12-05

All four Microsoft witnesses now pass the named-child read and first refuse `//TAG4/text()`. Both aggregate reports are byte-identical to S28. Selected remains 1,435 exact and ordinary remains 2,504. Focused tests, repository gates, both conserved replays and WASM passed. All captured hashes verified.

[Selected replay](evidence/b32-s29-selected-report-2026-12-05.txt), [ordinary replay](evidence/b32-s29-baseline-report-2026-12-05.txt), [run identity](evidence/b32-s29-run-identity-2026-12-05.json).

### B32 S30 declared, 2026-12-05

Admit the terminal child text test in `//NCName/text()` for selected value-of, now the first refusal in the four S29 cases. Use existing shared node-set conversion. Pin the first visible text node in document order, empty selection, preserved versus stripped whitespace and control charges. Exclude predicates, other node-kind tests and extra steps. Stop B32 for maintainer review after the focused tests, full replays and repository/WASM gates.

### S30 complete and B32 review, 2026-12-05

Five Microsoft cases gained exact credit: Miscellaneous 84427 and Namespace 77701, 77702, 77703 and 84474. Successful executions rose by five. The existing normalized non-XML comparison credited 84427. Mismatches, expected-error credits and execution failures stayed unchanged in S30. Selected finished at 1,440/3,173 (+93 across B32). Ordinary remained byte-identical at 2,504/3,173. All 488 focused and 2,825 workspace tests passed, repository gates and WASM passed, and final hashes verified. Stop at 30/30 pending maintainer disposition. All five provisional blockers are closed.

[Completion review](evidence/b32-completion-review-2026-12-05.md).

## Live B33 register, 2026-12-05

B32 accepted. B33 starts at 0/30 from 1,440 selected and 2,504 ordinary exact out of 3,173. The existing early-stop rules apply.

### B33 S1 declared

Fresh first-refusal ranking found four sorted dispatches on member and two each on magazine and //Book. The repeated iteration refusals include first comments under named descendants. Inspecting Lotus sort03 and sort05 showed two ordered child-path text keys. Admit exactly two text keys in selected apply-templates when each key is a relative path of one to three unqualified child names (up to 4,096 bytes). Retain existing selection/mode and sort-control admission. Exclude parameters, third keys, numeric or dynamic keys, locale controls and general XPath. Pin stable ties, key precedence, first-node conversion, missing keys, post-sort focus, budgets and cancellation. Stop after focused controls, repository/WASM verification and both full replays.

### B33 S1 complete, 2026-12-05

Two child-path text sort keys in selected dispatch gained six exact cases: Lotus/sort_sort03#1, Lotus/sort_sort05#1, Lotus/sort_sort06#1, Lotus/sort_sort07#1, Microsoft/Sorting__81718#1, Microsoft/Sorting__81719#1. Unsupported FXAR0031 fell by six, initializations and successful executions rose by six, and all six matched. Selected exact is 1,446/3,173; mismatches, execution failures and expected-error credits stayed unchanged. The ordinary report is byte-identical to B32 at 2,504/3,173. All 489 selected entry tests, 2,826 workspace tests, repository gates and the official WASM build passed. All recorded hashes verified.

B33 is at 1/30 with no provisional blocker. Fresh ranking still identifies Lotus position100/101 iteration over the first text or comment child of each named descendant. An ordinary-engine probe with nested parents returned the inner parent's first child before the outer parent's later first child, in document order. Selected entry and control checks remain for that candidate.

[Selected replay](evidence/b33-s01-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s01-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s01-run-identity-2026-12-05.json).

### B33 workflow update, 2026-12-05

Standing authorization for clean batch continuation applies from B33 S1 onward. Current count is 1/30, both S1 replays are recorded, and the consecutive unproductive-slice count is zero.

### B33 S2 declared

Lotus position100#1 and position101#1/#2 first refuse iteration over the first text or comment child of each named descendant. Admit only `//NCName/text()[1]` and `//NCName/comment()[1]` in selected for-each, limited to 4,096 bytes. Reuse shared legacy path lowering. Check per-parent selection, document order across nested parents, whitespace visibility, focus size and work controls. Other positions, grouped selection, qualified names and additional steps remain outside scope. Close after both full replays and repository/WASM verification.

### B33 S2 complete, 2026-12-05

Lotus position100#1 and position101#1/#2 moved from selected initialization refusal to exact output. Selected exact rose from 1,446 to 1,449 of 3,173. All three newly admitted cases executed successfully. Mismatch, execution-failure and expected-error counts held steady. The ordinary replay was byte-identical at 2,504 of 3,173.

The focused test covers nested parents, document order, both whitespace views, position and size, budgets, cancellation and reuse. The prior refusal test now exercises the still-excluded second child. All 490 focused and 2,827 workspace tests passed, along with the repository gates and official WASM build. Both replays conserved all 3,173 cases. B33 stands at 2/30 with nine exact gains and zero consecutive unproductive slices.

[Selected replay](evidence/b33-s02-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s02-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s02-run-identity-2026-12-05.json).

### B33 S3 declared

Microsoft Sorting 77541#1 and 84467#1 first refuse sorted dispatch on magazine. Admit two text keys in selected apply-templates when the first selects one unqualified attribute and the second one unqualified child name. Retain the existing 4,096-byte lexical bounds, static order controls, dispatch eligibility and shared sort compiler. Exclude the reverse pairing, multistep secondary paths, numeric or dynamic controls, additional keys and parameters. Verify missing keys, ties, post-sort focus, first-node conversion, budgets and cancellation. Close after both full corpus replays and repository/WASM verification.

### B33 S3 complete and C01 review, 2026-12-05

Both Microsoft sorting cases (77541#1 and 84467#1) moved from initialization refusal to exact output. Selected exact rose from 1,449 to 1,451 of 3,173. Successful executions increased by two. Mismatches, execution failures and expected-error credits held steady. Ordinary was byte-identical at 2,504 of 3,173. All 491 focused and 2,828 workspace tests passed, along with repository gates and the official WASM build. Both corpus reports and the recorded source hashes verified.

B33 stands at 3/30 with eleven exact gains (six in S1, three in S2, two in S3) and zero consecutive unproductive slices. Independent review of the next output declaration candidate found a pre-existing shared serializer allocation before its payload budget check. [Provisional B33 C01](evidence/b33-c01-cdata-serialization.md) records the witnesses, source finding and proposed bounded repair. Return for resource-control disposition. S4 has not started.

[Selected replay](evidence/b33-s03-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s03-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s03-run-identity-2026-12-05.json).

### B33 C01 closed and S4 declared, 2026-12-05

The approved shared unnormalized CDATA writer repair passed 2,832 workspace tests, full repository gates and official WASM. Both 3,173-case reports were byte-identical to S3. The allocation observation, differential reference and control tests are linked from the [finding](evidence/b33-c01-cdata-serialization.md). The repair leaves B33 at 3/30.

S4 targets the unchanged first refusals in Lotus output41, output43, output91–97 and output99. Admit an explicit XML output declaration with a single unprefixed ASCII NCName CDATA target (up to 4,096 bytes), empty target namespace, omitted or UTF-8 encoding and no normalization. Use the existing QName resolver, output-settings merge and shared byte serializer. Preserve these effective restrictions after graph composition. Exclude HTML/text/implicit methods, lists, qualified or default-namespaced targets, other encodings, normalization and adjacent constructors. Pin serialized bytes for target and non-target text, delimiters, budgets, cancellation, reuse and graph overrides. Stop after verification and both full replays. Downstream refusals remain separately classified.

### B33 S4 complete, 2026-12-05

All ten named Lotus witnesses moved from initialization refusal to successful execution and an exact OASIS XML comparison. Selected exact moved from 1,451 to 1,461/3,173. Standard-operation FXAR0031 first refusals fell from 1,212 to 1,202. Two Microsoft BVTs (017 and 085) still refuse initialization, now at variables xml and surrogates respectively. Six comparison mismatches, 15 execution failures and 131 expected-error credits remained. The ordinary report is byte-identical at 2,504/3,173.

Byte-level tests checked the lexical serialization that the corpus XML comparator can normalize, including namespace exclusion and delimiter handling. Include/import tests pinned the effective output method, target set and encoding. All 494 selected entry tests, 2,835 workspace tests, repository gates and the official WASM build passed. All recorded hashes verified. B33 stands at 4/30, with 21 exact gains and zero consecutive unproductive slices. C01 is closed. The next candidate from scouting is explicit single-level numbering under Microsoft Number 84680 and 91021. Recheck the current witnesses before declaring that slice.

[Selected replay](evidence/b33-s04-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s04-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s04-run-identity-2026-12-05.json).

### B33 S5 declared

Microsoft Number 84680 and 91021 first refuse xsl:number with level="single" as its sole attribute. Admit that literal spelling through the existing single-level numbering compiler. Check parity with omitted level for sibling positions, namespaces, root focus, budgets and cancellation. Exclude additional attributes in this form, other levels, dynamic values and count/from patterns. Close after focused tests, both conserved replays and repository/WASM gates.

### B33 S5 complete and S6 declared, 2026-12-05

Microsoft Number 84680 passed. Number 91021 advanced to the excluded multiple-level instruction with a from pattern. The selected profile gained one exact case (1,462/3,173). Ordinary remained byte-identical at 2,504/3,173. No case entered the refusal trace. Error credits, failures at execution and XML mismatches were unchanged. All 495 focused tests, 2,836 workspace tests, repository checks and official WASM passed. B33 reached 5/30 with 22 exact gains.

[Selected replay](evidence/b33-s05-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s05-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s05-run-identity-2026-12-05.json).

S6 targets the explicit XML output version in Lotus copy49 and variable11, 22, 27–30. Admit the literal serialization version 1.0 for explicitly selected XML with omitted or UTF-8 encoding. Preserve the same restrictions on composed output settings, existing merge refusals and CDATA restrictions. Exclude other versions, methods, encodings, named outputs and new merge behavior. Verify declaration bytes including omission, budget and cancellation, edition isolation and include/import overrides. Stop after repository/WASM verification and both full replays.

### B33 S6 complete, 2026-12-05

Lotus variable11, variable22 and variable27–30 now execute and pass the original comparisons. Lotus copy49 now reaches its copy-of attribute selection and remains unsupported. All seven first-refusal changes are accounted for. Selected exact rose from 1,462 to 1,468/3,173. No new refusal, mismatch or execution failure appeared. The six mismatches, 15 execution failures and 131 expected-error credits remain. The ordinary report is byte-identical at 2,504/3,173.

All 498 focused tests, 2,839 workspace tests, repository checks and the official WASM build passed. Both reports and source hashes verified. B33 is at 6/30, with 28 exact gains and zero consecutive unproductive slices. A scout identified childless global parameter and variable defaults in Lotus attribvaltemplate09, variable36 and variable69 as the next candidate. Confirm the current first refusals before declaring a slice.

[Selected replay](evidence/b33-s06-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s06-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s06-run-identity-2026-12-05.json).

### B33 S7 declared

Lotus attribvaltemplate09, variable36 and variable69 first refuse childless top-level parameters or variables. Admit a single name attribute with an unprefixed NCName and zero child nodes, using the existing compiler for the empty-string default. Exclude nonempty constructors, qualified binding names for this form, types, select-expression expansion and local bindings. Pin explicit empty-string parity, supplied-parameter precedence, invocation reuse, graph visibility and neighboring refusals. Stop after both full replays and the repository/WASM gates.

### B33 S7 complete, 2026-12-05

Childless global defaults gained two exact comparisons in Microsoft Variables 78110 and 78350. The selected profile reached 1,470/3,173 (+30 across B33). Successful executions rose by two. The ordinary report stayed byte-identical at 2,504/3,173. Execution failures, mismatches and expected-error credits were unchanged.

Five first refusals moved. Lotus attribvaltemplate09 reached the literal attribute expression `{$From}`, boolean43 reached a Boolean conversion, variable36 reached a substring expression and variable69 reached an absolute source path. The Microsoft expected-error case crahedOnEmptyVariable reached format-number. No new case entered the refusal trace.

All 501 focused tests, 2,842 workspace tests, repository verification and the official WASM build passed. Both report hashes and all 500 recorded source hashes verified. B33 is at 7/30.

[Selected replay](evidence/b33-s07-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s07-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s07-run-identity-2026-12-05.json).

### B33 C02 under review

[B33 C02](evidence/b33-c02-variable-attribute-result-budget.md) reproduced nine bytes retained in a literal result attribute with a zero result-text-byte limit in both ordinary and selected execution. The selected concat form was already admitted before S7. Breadth is paused at 7/30 for the resource-control review. S8 has not started.

The maintainer approved the bounded C02 repair on 2026-12-05. Verify retained UTF-8 bytes in the shared variable-backed literal attribute path before reopening admission. C02 carries no breadth credit.

C02 closed with 502 focused and 2,843 workspace tests passing, repository checks and the official WASM build passing, and byte-identical selected and ordinary reports. All 500 source hashes and both report hashes verified. See the [selected replay](evidence/b33-c02-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-c02-baseline-report-2026-12-05.txt) and [run identity](evidence/b33-c02-run-identity-2026-12-05.json).

### B33 S8 declared

Lotus attribvaltemplate09 still first refuses `<setvar name="From" value="{$From}"/>`. Admit whole-variable unqualified attribute value templates on literal result elements when the selected legacy compiler can establish an existing visible local or global binding. Limit this slice to the existing bounded ASCII NCName grammar and 4,096-byte attribute ceiling. Keep unresolved names, qualified names, embedded text/expressions, and other consumers at their current dispositions. Use the ordinary literal attribute compiler and C02 retention path. Verify empty attribute presence, static scope and shadowing, supplied values, limits, cancellation, and reuse. Close with both full replays and repository/WASM checks.

### B33 S8 complete and C03 under review, 2026-12-05

Lotus attribvaltemplate09 now passes its archival comparison, retaining a present empty attribute. Lotus variable56 advanced to its for-each child selection `./*`. No new refusal appeared. Selected exact increased from 1,470 to 1,471/3,173 (+31 across B33). The six XML mismatches, 15 execution failures and 131 expected-error credits were unchanged. The ordinary report remained byte-identical at 2,504/3,173. All 503 focused tests, 2,844 workspace tests, repository gates and the official WASM build passed. Both report hashes and all 500 recorded source hashes verified.

[Selected replay](evidence/b33-s08-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s08-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s08-run-identity-2026-12-05.json).

B33 pauses at 8/30. Lotus dflt02 still reaches the shared following-sibling axis. A release probe of the ordinary evaluator measured 786,440 bytes of peak requested allocation before the first node visit was rejected on a 65,536-child fixture. [C03 evidence and bounded repair scope](evidence/b33-c03-following-sibling-candidate-allocation.md). S9 awaits maintainer disposition.

C03 is approved under the standing repair rule. Preserve the visit charged per actual candidate and poll cancellation while locating the context. Verify order, short-circuit behavior, zero/exact/one-less budgets, cancellation and the release allocation witness before resuming breadth.

### B33 C03 closed and S9 declared, 2026-12-05

The shared following-sibling repair retained byte-identical reports at 1,471 selected and 2,504 ordinary. Both release-probe widths now peak at 8 bytes on first-child rejection. The two targeted XPath tests, 503 focused selected tests, 2,846 workspace tests, repository and WASM gates passed. The [C03 measurement](evidence/b33-c03-following-sibling-candidate-allocation.md), [selected report](evidence/b33-c03-selected-report-2026-12-05.txt), [ordinary report](evidence/b33-c03-baseline-report-2026-12-05.txt) and [run identity](evidence/b33-c03-run-identity-2026-12-05.json) close this finding without breadth credit.

S9 targets Lotus dflt02 at the unchanged apply-templates selection `following-sibling::node()`. Admit only this exact select on an otherwise unadorned, childless apply-templates in the selected legacy profile. Preserve the shared selection, document order, effective whitespace view and invocation controls. Exclude sorting, modes, parameters, predicates, path composition and broader template matching. Stop after focused tests, both full replays and the repository/WASM gates.

### B33 S9 complete, 2026-12-05

Lotus dflt02 now executes and passes the original output comparison. It was the only changed refusal. Selected exact reached 1,472/3,173 (+32 across B33). Ordinary remained byte-identical at 2,504/3,173. No mismatch, execution failure or expected-error credit changed. The selected compiler admits the exact childless dispatch; the ordinary evaluator owns its XPath order and focus. The S9 tests preserve the refusal of mode, parameter, sort, predicate and path-composition variants.

All 505 focused tests, 2,848 workspace tests, repository checks and the official WASM build passed. An initial Clippy failure in the new test fixture builder was fixed before the complete rerun. All 500 source hashes and both report hashes verified. B33 is active at 9/30 with no open C03 decision.

[Selected replay](evidence/b33-s09-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s09-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s09-run-identity-2026-12-05.json).

### B33 S10 declared, 2026-12-05

Microsoft Output 84016 and 84017 first refuse an explicit text output declaration with unparameterized media-type metadata. Admit a bounded ASCII type/subtype (each component consists of letters, digits or hyphens and begins with a letter), up to 127 bytes per component, for explicit text output with omitted or UTF-8 encoding. Preserve the literal metadata and the shared text serializer. Check final composed settings, metadata retention, exact output, budgets and cancellation. Exclude parameters, non-text methods, other encodings, named outputs and new merge behavior. Use both full replays and repository/WASM gates to close the slice.

### B33 S10 complete and S11 declared, 2026-12-05

The two Microsoft Output cases (84016 and 84017) passed the existing normalized non-XML comparison. They were the only cases that left the refusal trace. Selected exact reached 1,474/3,173 (+34 across B33), with 1,531 successful executions. Ordinary stayed byte-identical at 2,504/3,173. Mismatches, execution failures and expected-error credits stayed unchanged. All 508 focused and 2,851 workspace tests, repository checks and official WASM build passed. Both report hashes and 500 source hashes verified.

[Selected replay](evidence/b33-s10-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s10-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s10-run-identity-2026-12-05.json).

S11 targets Lotus numbering09 and numbering23, Microsoft Number 84698 and Number_TestFormatPattern_1 and Number_TestFormatPattern01. Each first refuses xsl:number with the exact value expression position(). Admit this expression alone or with a single static ASCII decimal format token (zero or more zeros followed by one), optionally surrounded by literal punctuation or space, up to 64 format bytes. Exclude AVTs, grouping, language, level, count/from and other expressions. Reuse the shared numbering compiler, XPath focus and formatter. Verify width, punctuation, iteration/sort focus, cancellation, exact/short limits and reuse. Stop after both conserved replays and repository/WASM checks.

### B33 S11 complete, 2026-12-05

Lotus numbering09 and Microsoft Number 84698 now compare exactly. The remaining three witnesses (Lotus numbering23 and both Microsoft Number_TestFormatPattern cases) advanced to the same value-of expression, `count(/doc/chapter/note)`. No new case entered the refusal trace. Selected exact rose to 1,476/3,173 (+36 across B33), including 1,533 successful executions overall. The six XML mismatches, 15 execution failures and 131 expected-error credits stayed unchanged. The ordinary report remained byte-identical at 2,504/3,173.

All 510 focused tests, 2,853 workspace tests, repository gates and the official WASM build passed. All 500 source hashes and both report hashes verified. B33 is active at 11/30. The shared absolute-path count is a concrete candidate for the next independent slice.

[Selected replay](evidence/b33-s11-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s11-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s11-run-identity-2026-12-05.json).

### B33 C04 declared, 2026-12-05

The next three numbering cases reach an absolute child-path count. Its shared XPath evaluator copies the complete visible child ID slice before charging the first child candidate. Repair that child-axis allocation under standing authority, using the existing borrowed candidate representation. Preserve ordering, effective visibility, exact per-candidate charges and cancellation. Exclude other axes and accounting changes. Measure a wide parent at zero visits before and after, check the focused controls and replay both profiles before S12. This repair does not count as a breadth slice.

### B33 C04 closed and S12 declared, 2026-12-05

The allocation test reproduced width-proportional copying before the repair and passed after it. Peak requested bytes on the absolute three-step rejection dropped from 524,320 to 72 on a 65,536-child parent. Both corpus reports and all traced refusals stayed identical. The 510 focused and 2,854 workspace tests, repository/WASM gates and source/report hashes passed. [Allocation evidence](evidence/b33-c04-child-axis-allocation.md), [selected report](evidence/b33-c04-selected-report-2026-12-05.txt), [ordinary report](evidence/b33-c04-baseline-report-2026-12-05.txt), [run identity](evidence/b33-c04-run-identity-2026-12-05.json).

S12 targets the first refusal of Lotus numbering23 and Microsoft Number_TestFormatPattern_1 and Number_TestFormatPattern01. For selected value-of, admit count over a document-rooted path of one through eight unqualified ASCII named child steps, under the existing 4,096-byte ceiling. Reuse the rooted named-child admission rule already used by template dispatch and the shared count evaluator. Preserve existing counts outside this slice; exclude new relative paths, axis/predicate/attribute/wildcard grammar, namespace rules and output behavior. Verify root focus across nested contexts, empty and multiple matches, effective source views, exact/short limits, cancellation and reuse. Close after both full replays and repository/WASM checks.

### B33 S12 complete, 2026-12-05

Lotus numbering23 and Microsoft Number_TestFormatPattern_1 and Number_TestFormatPattern01 now pass their original comparisons. They were the only changes to the refusal trace. Selected exact rose from 1,476 to 1,479/3,173 (+39 across B33), and successful executions rose from 1,533 to 1,536. The six XML mismatches, 15 execution failures and 131 expected-error credits stayed unchanged. The ordinary baseline report remained byte-identical at 2,504/3,173.

A focused negative test caught the shared rooted-path helper accepting Unicode names. The selected count now enforces its declared ASCII ceiling separately, preserving dispatch behavior. All 512 focused tests, 2,856 workspace tests, repository checks and the official WASM build passed. Both report hashes and 501 source hashes verified. B33 is active at 12/30 with C04 closed.

[Selected replay](evidence/b33-s12-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s12-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s12-run-identity-2026-12-05.json).

### B33 S13 declared, 2026-12-05

Lotus message14, Microsoft BVTs_bvt060 and Microsoft Number_format01 first refuse positive integer literal values on xsl:number. Admit unquoted positive ASCII integer literals of one through fifteen digits, all exactly representable as XPath numbers. Use the same omitted or static decimal format ceiling already exercised for position(), with no further attributes. Preserve canonical value compilation, formatting and enforcement inside constructors. Exclude zero, signs, quoted strings, decimal fractions, exponents, general expressions and new format families. Check leading zeros, large literals, exact bytes, budget boundaries, cancellation, reuse and nearby exclusions, then close with both full replays and the repository/WASM gates.

### B33 S13 complete, 2026-12-05

Positive integer literals in xsl:number gained four exact comparisons. The three declared witnesses passed, as did Microsoft Number 91030. Microsoft Number 91022 reached a later unsupported attribute. No new refusals appeared. Selected exact rose from 1,479 to 1,483/3,173 (+43 across B33), and successful executions rose from 1,536 to 1,540. The six XML mismatches, 15 execution failures and 131 expected-error credits held steady. The ordinary report stayed byte-identical at 2,504/3,173.

All 515 focused tests, 2,859 workspace tests, repository checks and the official WASM build passed. Both report hashes and all 501 source hashes verified. B33 is active at 13/30.

[Selected replay](evidence/b33-s13-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s13-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s13-run-identity-2026-12-05.json).

### B33 S14 declared, 2026-12-05

Lotus output66 and output67 first refuse xsl:output with an explicit XML method and standalone="no" or "yes". Admit those two-property declarations under selected legacy policy. Keep the shared output compiler, merge rules, serializer and byte controls. Limit retained standalone settings to effective UTF-8 XML with its declaration emitted. Other lexical values, implicit methods, additional properties on the declaring element and new encodings remain outside this slice. Check exact header bytes, short limits, cancellation/reuse, nearby refusals and composed output settings, then close after both corpus replays and repository/WASM gates.

### B33 S14 complete, 2026-12-05

Lotus output66 and output67 passed their archived comparisons. These were the only changes to the refusal trace. Successful executions rose from 1,540 to 1,542 and selected exact rose from 1,483 to 1,485/3,173 (+45 across B33). The six XML mismatches, 15 execution failures and 131 expected-error credits stayed unchanged. The ordinary report remained byte-identical at 2,504/3,173.

All 518 focused tests, 2,862 workspace tests, repository checks and the official WASM build passed. Both report hashes and 501 source hashes verified. B33 is active at 14/30.

[Selected replay](evidence/b33-s14-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s14-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s14-run-identity-2026-12-05.json).

### B33 S15 declared, 2026-12-05

Lotus output98, output100, output101, output104 and output105 first refuse the same single qualified CDATA target. Admit a single ASCII QName up to 4,096 bytes using the shared output compiler's in-scope namespace resolution, including the default namespace on unprefixed targets. Retain one expanded name after graph composition and the current UTF-8 XML method and normalization restrictions. Exclude reserved xml/xmlns prefixes, QName lists, broader lexical acceptance, new encodings and serializer changes. Check URI/local matching across aliases and shadowing, unknown prefix diagnostics, controls and graph limits. Stop after both full replays and repository/WASM verification.

### B33 S15 complete, 2026-12-05

Lotus output98, output100, output101 and output103 through output107 passed the archived comparisons. Those eight cases account for all changes to the refusal trace. Selected successful executions rose from 1,542 to 1,550 and exact comparisons from 1,485 to 1,493/3,173 (+53 across B33). XML mismatches (6), execution failures (15) and expected-error credits (131) held steady. The ordinary report remained byte-identical at 2,504/3,173.

All 521 focused tests and 2,865 workspace tests passed, together with repository checks and the official WASM build. Both report hashes and all 501 source hashes verified. B33 is active at 15/30.

[Selected replay](evidence/b33-s15-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s15-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s15-run-identity-2026-12-05.json).

### B33 S16 declared, 2026-12-05

Lotus copy45 first refuses explicit UTF-8 on the same XML standalone declaration. Admit optional ASCII case-insensitive UTF-8 in that declaration alongside the required XML method and yes/no standalone value. Preserve all effective graph checks, exact header bytes, work limits and the shared copy/serialization paths. Exclude other encodings, extra properties, and changes to temporary tree handling. Check explicit and implicit UTF-8, near misses, byte limits, cancellation and reuse. Close after both full replays and repository/WASM gates.

### B33 S16 complete and C05 declared, 2026-12-05

Lotus copy45 passed the output declaration guard and reached its temporary variable constructor. That was the only refusal trace change. Both aggregate reports remained byte-identical at 1,493 selected and 2,504 ordinary exact. All 521 focused and 2,865 workspace tests, repository checks, WASM and run hashes passed. B33 is active at 16/30. [Selected replay](evidence/b33-s16-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s16-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s16-run-identity-2026-12-05.json).

Before extending single-level numbering, verify whether ordinary named-element number patterns and their sibling positions count processing instructions or attributes sharing the element's expanded name. Reproduce with an ordinary transform; if confirmed, enforce element kind at the existing shared name checks. Preserve traversal order and per-visit charging. Exclude new pattern syntax and selected admission. Close separately after both full replays, tests and WASM checks.

### B33 C05 closed, 2026-12-05

The ordinary end-to-end test number_pattern_element_kind emitted `2/1;3/;@[1]` on an input with two item elements, a preceding item processing instruction and an item attribute. The repaired shared number-pattern evaluator emits the expected `1/;2/1;@[]`. Named element patterns and sibling-position predicates now compare node kind as well as expanded name. Sibling traversal still charges every visited candidate. Both full reports and the selected refusal trace stayed identical. The regression test, 521 selected focused tests, 2,866 workspace tests, repository checks, WASM and the source/report hashes passed. The repair leaves B33 at 16/30. Reassess single-level numbering with a named from boundary against the unchanged first refusals.

[Selected replay](evidence/b33-c05-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-c05-baseline-report-2026-12-05.txt), [run identity](evidence/b33-c05-run-identity-2026-12-05.json).

### B33 pre-S17 processor-policy review, 2026-12-05

Replayed the unchanged Lotus numbering06, numbering20, numbering24 and numbering25 stylesheets and sources with XslCompiledTransform. Compared the parsed output root's InnerText to the archived result root's InnerText as an independent diagnostic. Cases 06, 24 and 25 agreed on text. Case 20 differed on notes outside every chapter: the archive numbers them starting at 1, while XslCompiledTransform emits the format punctuation with no number. Notes inside chapters were numbered in both. This check awards no corpus credit.

The ordinary evaluator deliberately numbers a self-matching context without a matching from ancestor. Its original evidence records the contrary, doubts-annotated Microsoft 84687 expectation. The published 1.0 Recommendation describes the ancestor search restriction; the numbering errata E23 and E24 address other cases. Applying the ordinary interpretation in the selected strict profile is the open policy question. Recommend retaining the shared rule and recording the interoperability difference. Keep the selected guard pending disposition. S17 has not started; both verified counts remain those of C05.

[Ordinary numbering decision and doubts evidence](../oasis-xslt10/evidence/numbers/oasis-xslt10-single-number-self-before-from-boundary-2026-09-15.md) · [XSLT 1.0 numbering](https://www.w3.org/TR/xslt-10/#number) · [XSLT 1.0 errata](https://www.w3.org/1999/11/REC-xslt-19991116-errata/).

### B33 S17 declared, 2026-12-05

The maintainer approved the existing shared single-level numbering rule for the selected profile, including self-matching nodes outside a matching from ancestor. The difference from XslCompiledTransform observed above is a known compatibility difference. Lotus numbering06, numbering20, numbering24 and numbering25 first refuse an explicit single level with one unqualified ASCII element name as the from pattern. Admit that shape up to 4,096 bytes, with an empty effective XPath default namespace and the already bounded optional static decimal format. Keep the implicit count and shared numbering executor; exclude explicit counts, other levels, broader patterns and new formatting. Verify matching, absent and overlapping boundaries, empty-number controls, cancellation, budgets and both profiles before closure.

### B33 S17 complete and S18 declared, 2026-12-05

All four Lotus numbering witnesses became exact, and no other refusal trace changed. Selected exact rose from 1,493 to 1,497/3,173 and successful executions from 1,550 to 1,554. The ordinary report stayed byte-identical at 2,504. All 523 focused tests, repository/WASM gates and hashes passed. [Selected replay](evidence/b33-s17-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s17-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s17-run-identity-2026-12-05.json).

Sixteen unchanged first refusals include Lotus match14, math08, sort31 and variable23 at global variable or parameter declarations with a positive integer literal. Admit childless unqualified ASCII-named global bindings with only name and select attributes, with one through fifteen ASCII digits and a nonzero value. Reuse shared integer lowering and invocation-owned global resolution. Exclude arithmetic, signs, fractions, zero, aliases, types, new read expressions and constructed defaults. Pin numeric value and string rendering, parameter precedence, isolation, limits, cancellation and adjacent refusals. Stop after both replays and the repository/WASM gates.

### B33 S18 complete, 2026-12-05

Lotus position96 now passes the archived output using a numeric global as a positional predicate. Selected exact rose to 1,498/3,173 (+58 across B33). Five expected-error cases now receive duplicate-global diagnostic credit; credits rose from 131 to 136. A targeted diagnostic replay confirmed Lotus match14 reached FXST1005 for a variable reference in a 1.0 match pattern. Sixteen traces advanced to later refusals. XML mismatches and execution failures remained six and 15. The ordinary report stayed byte-identical at 2,504/3,173.

All 525 selected focused tests, 2,870 workspace tests, repository checks and the official WASM build passed. Both report hashes and 501 source hashes verified. B33 is active at 18/30. [Selected replay](evidence/b33-s18-selected-report-2026-12-05.txt), [ordinary replay](evidence/b33-s18-baseline-report-2026-12-05.txt), [run identity](evidence/b33-s18-run-identity-2026-12-05.json).

### ADR-0004 runtime numbering test extraction, 2026-12-06

The verified S18 checkpoint at `e02967cd` includes the C05 element-kind regression and S17 boundary coverage. The general runtime test file had 17,410 lines, 476 direct tests and 16 directly adjacent Rust files in its child directory. Give ordinary xsl:number tests a subject directory with two private modules. [Patterns](../../../crates/fastxslt/src/runtime/golden_runtime_tests/numbering/patterns.rs) owns 13 tests for numbering levels, count/from matches, boundary behavior and sibling position. [Formatting](../../../crates/fastxslt/src/runtime/golden_runtime_tests/numbering/formatting.rs) owns 14 for value conversion, tokens, separators, grouping and dynamic format parameters. Both import the same parent test setup and runtime entry points explicitly. The parent fell to 16,539 lines; the child modules have 445 and 443 lines respectively. The new directory keeps the direct Rust file count at 16. Existing paths and imports for other test families stay intact.

All 27 attributed test functions matched their original text after line-ending normalization. Workspace discovery before and after found 2,975 tests; only the 27 expected module prefixes changed. The ignored-only manifest retained the same 105 entries. All 2,870 runnable tests passed, as did the repository gates and official WASM build. Both full OASIS reports reproduced the committed S18 reports byte for byte, including 1,498 selected and 2,504 ordinary exact. The selected first-refusal trace also matched. B33 remains at 18/30.

The exceptional parent still mixes independent responsibilities. The next candidate is the sorting tests covering key evaluation and ordering, which occur in distant sections of the parent. Check existing sorting composition modules before assigning those tests; repeat the manifest and corpus comparisons after that move. [ADR-0004](../../ADR/ADR-0004-source-unit-cohesion-size-pressure-and-decomposition.md)

### ADR-0004 runtime sorting test extraction, 2026-12-06

Fourteen ordinary transform tests from two distant sections of the general runtime test file now live under `golden_runtime_tests/sorting/`. Seven cover [sort key evaluation](../../../crates/fastxslt/src/runtime/golden_runtime_tests/sorting/keys.rs) and seven cover [ordering](../../../crates/fastxslt/src/runtime/golden_runtime_tests/sorting/ordering.rs), including stable multi-key sorting, numeric ties, case order and language. Both modules use explicit imports from the existing parent setup. The existing [concat sort tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/sorting/concat_sort.rs) moved into the same directory with their module identity and specialized helpers intact. Tests whose primary subject is current-node focus, cross-document dispatch or match patterns remain with their existing owner.

The parent went from 16,539 to 16,026 lines. The two extracted units are 270 and 259 lines. The test directory now has 15 direct Rust files. All 14 extracted test functions and the relocated concat file match their original text after line-ending normalization. Compared with the numbering checkpoint, the full discovery manifest differs only by the 14 expected module prefixes. All 2,870 runnable workspace tests passed and all 105 ignored tests retained their names. Both full corpus reports matched the committed S18 reports byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30.

The parent remains exceptional. The next coherent subject to inspect is output serialization, beginning with method selection and HTML/XHTML handling. Review existing serializer tests before moving the end-to-end witnesses. [ADR-0004](../../ADR/ADR-0004-source-unit-cohesion-size-pressure-and-decomposition.md)

### ADR-0004 HTML and XHTML serialization test extraction, 2026-12-06

Ten [HTML tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/serialization/html.rs) and four [XHTML tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/serialization/xhtml.rs) now live together under the golden runtime tests' serialization directory. They pass constructed semantic results and explicit output settings to the shared serializer. The HTML module owns the two result-builder helpers used only by these tests. The XHTML module covers method selection, content-type replacement, declaration omission and doctype bytes. The private node-writer differential and allocation tests retain their existing implementation boundary.

The parent fell from 16,026 to 15,220 lines. The two private modules have 566 and 256 lines. All moved functions, including the two helpers, match their original text after line-ending normalization. Compared with the sorting checkpoint, only the expected 14 module prefixes changed across 2,975 discovered tests. All 105 ignored entries retained their names and all 2,870 runnable workspace tests passed. Both OASIS reports matched the committed S18 reports byte for byte and the selected refusal trace matched. The repository gates and official WASM build passed. B33 remains at 18/30.

The next distinct serializer subject in the parent is byte encoding: physical encoding, character fallback, BOM emission and their byte limits. Keep the HTML content-type encoding assertion with its HTML output owner.
### ADR-0004 byte encoding test extraction, 2026-12-06

Six tests now live in the private [byte encoding module](../../../crates/fastxslt/src/runtime/golden_runtime_tests/serialization/encoding.rs). They cover physical output bytes, character references, BOM handling and output limits. Their bodies match the originals after line-ending normalization. The parent fell from 15,220 to 14,789 lines.

All six focused tests and all 2,870 runnable workspace tests passed. Discovery found the same 2,975 tests with six expected module-path changes and all 105 ignored names intact. Both 3,173-case replay reports matched committed B33 S18 byte for byte, including 1,498 selected and 2,504 ordinary exact cases. The selected refusal trace also matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate for ownership review is the group covering XSLT key declarations and lookup.

### ADR-0004 XSLT key test extraction, 2026-12-06

Twenty-two ordinary runtime tests now live under the golden runtime tests' keys directory. Seven exercise [definitions and name resolution](../../../crates/fastxslt/src/runtime/golden_runtime_tests/keys/definitions.rs), twelve exercise [lookup results](../../../crates/fastxslt/src/runtime/golden_runtime_tests/keys/selection.rs), and three exercise [Muenchian grouping](../../../crates/fastxslt/src/runtime/golden_runtime_tests/keys/grouping.rs), including the indexed versus complete-scan comparison. All 22 bodies match their originals after line-ending normalization. The parent fell from 14,789 to 14,089 lines.

All 22 focused tests and 2,870 runnable workspace tests passed. Only the expected 22 module paths changed among 2,975 discovered tests, and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate for review is attribute-set composition and precedence.

### ADR-0004 attribute-set test extraction, 2026-12-06

Four [composition tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/attribute_sets/composition.rs) cover inheritance, same-name declarations, module linking and import precedence. Nine [application tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/attribute_sets/application.rs) cover applying sets to literal elements, computed elements and copies, including constructor context and attribute overrides. The adjacent duplicate-result-attribute test exercises recovery independently of attribute sets and stays in the parent.

The parent fell from 14,089 to 13,721 lines. All 13 bodies match their originals after line-ending normalization. All 2,870 runnable workspace tests passed, with only the 13 expected module-path changes in discovery and all 105 ignored names intact. Both full OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. Decimal-format declarations and their use by format-number are the next candidate for review.

### ADR-0004 decimal-format test extraction, 2026-12-06

Three [declaration tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/decimal_formats/declarations.rs) exercise binding through includes and import precedence. Six [format-number tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/decimal_formats/format_number.rs) cover argument conversion, dynamic format names, invalid pictures and use of the formatted result by number(). All nine test bodies match their originals after line-ending normalization. The parent fell from 13,721 to 13,444 lines.

All 2,870 runnable workspace tests passed. Discovery differed only in the nine expected module paths and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte, including the selected refusal trace comparison. Repository gates and the official WASM build passed. B33 remains at 18/30. Invocation-owned message delivery and termination are the next candidate for review.

### ADR-0004 invocation message test extraction, 2026-12-06

Three [invocation message tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/invocation/messages.rs) cover message capture during template and global evaluation, text-budget failure before message publication, and recording the terminating message before reporting XTMM9000. All three test bodies match their originals after line-ending normalization. The parent fell from 13,444 to 13,302 lines.

All 2,870 runnable workspace tests passed. Discovery changed only at the three expected module paths and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte. The selected refusal trace also matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next group to inspect is named-template parameter binding, including argument defaults and lexical scope.

### ADR-0004 named-template parameter test extraction, 2026-12-06

Five [parameter binding tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/named_templates/binding.rs) cover defaults, call context, lexical scope and shadowing. Eleven [argument evaluation tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/named_templates/arguments.rs) exercise select expressions and constructed values supplied through named calls, including recursive calls. The parent fell from 13,302 to 12,792 lines. All 16 test bodies match their committed originals after line-ending normalization.

All 16 moved tests and the existing recursion-depth control passed. Across 2,975 discovered tests only the expected 16 module paths changed. All 2,870 runnable workspace tests passed and the 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is parameter defaults on matched templates entered through rule dispatch.

### ADR-0004 matched-template parameter test extraction, 2026-12-06

Six [matched-template parameter tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/matched_templates/parameters.rs) exercise default evaluation and lexical scope. They cover static strings, navigation from an earlier parameter, temporary-tree construction, typed numeric values and the diagnostic for rebinding a parameter in the template body. The extracted tests retain the original modern-profile unsupported checks. All six bodies match their committed originals after line-ending normalization. The parent fell from 12,792 to 12,560 lines.

All 2,870 runnable workspace tests passed. Only the six expected module paths changed in discovery and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is template rule selection by priority and recovery when several rules match.

### ADR-0004 matched-template priority test extraction, 2026-12-06

Five [template priority tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/matched_templates/priority.rs) exercise selection within one stylesheet. They cover processing-instruction and attribute-predicate priorities, per-alternative priority in a union, declaration-order resolution when explicit priorities round equal, and the mode-owned XTDE0540 failure with request identity and location. Tests of include/import precedence retain their module-composition context. All five bodies match their committed originals after line-ending normalization. The parent fell from 12,560 to 12,404 lines.

All 2,870 runnable workspace tests passed. Discovery changed only at the five expected module paths and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is built-in template behavior when no explicit rule matches.

### ADR-0004 built-in template test extraction, 2026-12-06

Six [built-in template tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/matched_templates/built_in.rs) cover default traversal, attribute string values, shallow copy with explicit attribute templates, and skip behavior on source and temporary trees. The golden test's three relative include paths resolve to the same original fixture files after relocation. The parent fell from 12,404 to 12,200 lines.

All six focused tests and 2,870 runnable workspace tests passed. Only six module paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is xsl:apply-imports dispatch through the current template rule and its import branch.

### ADR-0004 apply-imports test extraction, 2026-12-06

Six [apply-imports tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/matched_templates/apply_imports.rs) exercise the current matched rule and its eligible import branch. They cover principal and simplified root templates, four-level dispatch, sibling precedence isolation and imports declared by an include. The tests retain their explicit compilation limits. All six bodies match their committed originals after line-ending normalization. The parent fell from 12,200 to 11,961 lines.

All 2,870 runnable workspace tests passed. Only the six expected module paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is output declaration composition across includes and imports.

### ADR-0004 output declaration composition test extraction, 2026-12-06

Four [output declaration tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/module_composition/output_declarations.rs) exercise property merging across includes and imports. They check the compiled settings and serialized output for same-precedence merging, overrides and inheritance of an unshadowed omit-xml-declaration setting. All four bodies match their committed originals after line-ending normalization. The parent fell from 11,961 to 11,810 lines.

All 2,870 runnable workspace tests passed. Only the four expected module paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is module composition for template declaration order and import precedence.

### ADR-0004 cross-module composition test extraction, 2026-12-06

Four [declaration precedence tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/module_composition/declaration_precedence.rs) cover textual include order, competing template rules and global binding precedence. Four [graph composition tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/module_composition/graph_composition.rs) exercise linear and nested dependencies, sibling branch boundaries and the XTSE0200 import-order diagnostic. Two [namespace alias tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/module_composition/namespace_aliases.rs) cover alias scope and precedence across modules. The ten bodies match their committed originals after line-ending normalization. The parent fell from 11,810 to 11,423 lines.

All ten focused tests and all 2,870 runnable workspace tests passed. Discovery changed only at the ten expected module paths and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. Source whitespace rule selection and its effect on navigation are the next candidate for review.

### ADR-0004 source whitespace test extraction, 2026-12-06

Five [source whitespace tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/invocation/source_whitespace.rs) cover concurrent preserving and stripping transforms on one immutable source, exact-name and wildcard rule precedence, the length of preserved text, and navigation over a secondary document's effective whitespace view. The tests retain their comparisons with the complete-reference representation. All five bodies match their committed originals after line-ending normalization. The parent fell from 11,423 to 11,125 lines.

All five focused tests and all 2,870 runnable workspace tests passed. Only the five expected module paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next group to inspect is base-URI resolution for secondary documents.

### ADR-0004 secondary-document base URI test extraction, 2026-12-06

Eight [base URI tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/secondary_documents/base_uri.rs) exercise relative document lookup from the declaring stylesheet module, source nodes and secondary-document nodes. They include nested lookups and explicit base nodes used by copy-of and apply-templates. All eight bodies match their committed originals after line-ending normalization. The parent fell from 11,125 to 10,834 lines.

All eight focused tests and all 2,870 runnable workspace tests passed. Only the eight expected module paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is template dispatch and iteration over nodes selected from secondary documents.

### ADR-0004 secondary-document dispatch and iteration test extraction, 2026-12-06

Seven [dispatch tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/secondary_documents/dispatch.rs) cover applying templates to secondary roots, children and descendants, including cross-document sorting, focus, parameters and stylesheet-document filtering. Two [iteration tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/secondary_documents/iteration.rs) cover qualified descendants in the stylesheet document and named children in a secondary source. All nine test bodies match their committed originals after line-ending normalization. The parent fell from 10,834 to 10,515 lines.

All nine focused tests and all 2,870 runnable workspace tests passed. Only the nine expected module paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is copying and reading selected nodes from sealed secondary documents.

### ADR-0004 secondary-document copy and value test extraction, 2026-12-06

Six [copy tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/secondary_documents/copy.rs) cover copying sealed documents and selected subtrees, including a document held by a local variable, repeated references, qualified names and predicates. Four [value tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/secondary_documents/values.rs) exercise a direct secondary-document read and the scalar semantics of principal-source variables while filtering or iterating another document. All ten bodies match their committed originals after line-ending normalization. The parent fell from 10,515 to 10,178 lines.

All ten focused tests and all 2,870 runnable workspace tests passed. Only the ten expected module paths changed in discovery and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is xsl:copy-of result construction from principal-source selections, variables and atomic values.

### ADR-0004 copy-of result construction test extraction, 2026-12-06

Six [source-node copy tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/copy_of/source_nodes.rs) cover the current document, selected subtrees, axis order and node-kind preservation. Three [value copy tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/copy_of/values.rs) exercise numeric conversion, atomic text construction and copying variables holding atomic values, source nodes or temporary trees. All nine bodies match their committed originals after line-ending normalization. The parent fell from 10,178 to 9,899 lines.

All nine focused tests and all 2,870 runnable workspace tests passed. Only the nine expected module paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is the invocation-control tests covering work limits, cancellation and failure attribution.

### ADR-0004 invocation control test extraction, 2026-12-06

Four [invocation control tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/invocation/controls.rs) cover explicit source denial, the host's serialized-byte limit, cooperative cancellation and work-limit failure attribution across eight work domains. Their dedicated work-limit helper and configuration function type moved alongside them. All four test bodies match their committed originals after line-ending normalization. The parent fell from 9,899 to 9,776 lines.

All four focused tests and all 2,870 runnable workspace tests passed. Only the four expected module paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is transform-set admission, request identity and initial invocation entries.

### ADR-0004 transform-set admission and entry test extraction, 2026-12-06

Four [transform-set tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/invocation/transform_sets.rs) cover request/result correlation, a batch of one, per-request parameter overrides and admission failures. Four [initial-entry tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/invocation/initial_entries.rs) cover initial modes, source selection, unknown template names and dynamic-focus failures. The relocated include path resolves to the same golden expected output. The parent fell from 9,776 to 9,449 lines.

All eight focused tests and all 2,870 runnable workspace tests passed. Only the eight expected module paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is XML output indentation and mixed-content preservation.

### ADR-0004 XML indentation test extraction, 2026-12-06

Two [XML indentation tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/serialization/indentation.rs) check exact output for element-only children, mixed content, and adjacent top-level elements separated by text. Both bodies match their committed originals after line-ending normalization. The parent fell from 9,449 to 9,311 lines.

Both focused tests and all 2,870 runnable workspace tests passed. Only the two expected module paths changed in discovery and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is disable-output-escaping and marker preservation across temporary-result copying.

### ADR-0004 disable-output-escaping test extraction, 2026-12-07

Two [disable-output-escaping tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/serialization/disable_output_escaping.rs) check the exact serialization of marked text and value-of output, marker preservation through temporary-tree copying, and string construction for attributes, comments and processing instructions. Both bodies match their committed originals after line-ending normalization. The parent fell from 9,311 to 9,219 lines.

Both focused tests and all 2,870 runnable workspace tests passed. Only the two expected module paths changed in discovery and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is text-method serialization of descendant text and temporary results.

### ADR-0004 text output test extraction, 2026-12-07

Three [text output tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/serialization/text_output.rs) check descendant text concatenation, processing-instruction serialization across XML, HTML and text methods, and whitespace after copying a temporary result. All three bodies match their committed originals after line-ending normalization. The parent fell from 9,219 to 9,057 lines.

All three focused tests and all 2,870 runnable workspace tests passed. Only the three expected module paths changed in discovery and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is work accounting before integer-range materialization and retention.

### ADR-0004 integer-range control test extraction, 2026-12-07

Two [integer-range control tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/invocation/range_limits.rs) cover per-item XPath work charging and budget exhaustion before a billion-item range is retained during template application. Both test bodies match their committed originals after line-ending normalization. The parent fell from 9,057 to 9,007 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the two relocated test names and preserved all 105 ignored tests. Both 3,173-case reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is namespace serialization for predefined, retained and undeclared bindings.

### ADR-0004 namespace serialization test extraction, 2026-12-07

Two [namespace serialization tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/serialization/namespace_bindings.rs) pin XML output for the predefined `xml` prefix, a retained element prefix and default namespace undeclaration on a child. Their bodies match the committed originals after line-ending normalization. The parent fell from 9,007 to 8,895 lines.

All 2,870 runnable workspace tests passed. Only the two expected test paths changed and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is local binding scope inside global variable constructors.

### ADR-0004 global constructor scope test extraction, 2026-12-07

Two [constructor scope tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/global_variables/constructor_scope.rs) cover independent local bindings in separate global constructors and continued visibility of a global across intervening local declarations. Both test bodies match the committed originals after line-ending normalization. The parent fell from 8,895 to 8,838 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the two relocated paths and preserved all 105 ignored names. Both OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is forward dependency ordering among global bindings.

### ADR-0004 global forward-dependency test extraction, 2026-12-07

Four [global forward-dependency tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/global_variables/forward_dependencies.rs) read globals declared later via an alias, concatenation, text construction and a conditional. The conditional fixture also checks compiled binding order. The source-path dependency fixture declares its bindings in dependency order and stays in the parent. All four moved bodies match their committed originals after line-ending normalization. The parent fell from 8,838 to 8,692 lines.

All 2,870 runnable workspace tests passed. Only the four expected test paths changed in discovery, and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is whitespace preservation in global variable constructors.

### ADR-0004 global constructor whitespace test extraction, 2026-12-07

Three [global constructor whitespace tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/global_variables/constructor_whitespace.rs) check inherited `xml:space` around a source value, modern preprocessing of comment-separated stylesheet text, and explicit `xsl:text` around a child element. Their fixtures and assertions match the committed originals after line-ending normalization. The parent fell from 8,692 to 8,597 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the three relocated paths and preserved all 105 ignored names. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is source-dependent content in global temporary trees.

### ADR-0004 source-dependent global tree test extraction, 2026-12-09

Four [source-dependent temporary-tree tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/global_variables/source_trees.rs) cover iteration in global and local bindings, whole-document copying, text composed from source attributes and literals, and nested source values. The document-copy and nested-value fixtures each execute one compiled program against two sources and check each request's output. All four bodies match their committed originals after line-ending normalization. The parent fell from 8,597 to 8,452 lines.

All 2,870 runnable workspace tests passed. Only the four relocated paths changed in discovery and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is static mixed content in global temporary trees.

### ADR-0004 global mixed-content test extraction, 2026-12-09

Two [global temporary-tree tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/global_variables/mixed_content.rs) check exact output after copying mixed content. One preserves literal text between top-level elements. The other retains a comment and repeats literal text once per selected source element. Both test bodies match their committed originals after line-ending normalization. The parent fell from 8,452 to 8,395 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the two relocated paths and preserved all 105 ignored names. Both OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is XPath `normalize-space()` evaluation across descendant text and its argument cardinality checks.

### ADR-0004 XPath normalize-space test extraction, 2026-12-09

Two [normalize-space tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_strings/normalize_space.rs) check exact output across descendant text boundaries, child and empty selections, and the modern two-node argument failure (`XPTY0004`, category `Invalid`). Both bodies match their committed originals after line-ending normalization. The parent fell from 8,395 to 8,334 lines.

All 2,870 runnable workspace tests passed. Only the two relocated paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is Unicode code-point counting in XPath `string-length()`.

### ADR-0004 XPath string-length test extraction, 2026-12-09

Two [string-length tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_strings/string_length.rs) exercise Unicode code-point counting. A 1.0 fixture counts three code points across descendant text nodes using the implicit context. A 2.0 fixture checks the explicit context argument on a multibyte character. Both bodies match their committed originals after line-ending normalization. The parent fell from 8,334 to 8,280 lines.

All 2,870 runnable workspace tests passed. Only the two relocated paths changed in discovery and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is XPath substring argument conversion and its edition-specific restrictions.

### ADR-0004 XPath substring test extraction, 2026-12-09

Three [substring tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_strings/substrings.rs) cover XSLT 1.0 temporary-tree string conversion and non-finite numeric arguments to `substring()`, plus the compiler's current `Unsupported` disposition for the modern variable-based `substring-before()` fixture. The three bodies match their committed originals after line-ending normalization. The parent fell from 8,280 to 8,208 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the three relocated paths and preserved all 105 ignored names. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is XSLT 1.0 `sum()` over source nodes.

### ADR-0004 XPath sum test extraction, 2026-12-09

Three [source-node sum tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_numbers/sum.rs) cover node-set variables, element and attribute conversion, empty and nonnumeric inputs, and sums passed through template parameters and computed attributes. The three bodies match their committed originals after line-ending normalization. The parent fell from 8,208 to 8,086 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the three relocated paths and preserved all 105 ignored names. Both OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is XPath 1.0 non-finite division for literal and variable operands.

### ADR-0004 non-finite division test extraction, 2026-12-09

Two [division tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_numbers/non_finite_division.rs) cover positive infinity, negative infinity and NaN with literal and variable operands. The literal fixture also checks Boolean conversion and requires compilation of the corresponding modern stylesheet to fail. Both bodies match their committed originals after line-ending normalization. The parent fell from 8,086 to 8,022 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the two relocated paths and preserved all 105 ignored names. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is XPath numeric conversion with finite and NaN results.

### ADR-0004 XPath number conversion test extraction, 2026-12-09

Five [number conversion tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_numbers/number_conversion.rs) cover finite and NaN results for literals, context and selected nodes. They retain the 1.0 first-node global conversion and the modern multi-node failure (`XPTY0004`, category `Invalid`). Their bodies match the committed originals after line-ending normalization. The parent fell from 8,022 to 7,853 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the five relocated paths and preserved all 105 ignored names. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is compile-time composition of static string and number conversions.

### ADR-0004 static string and number conversion test extraction, 2026-12-09

Two fixtures moved into the existing [number conversion module](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_numbers/number_conversion.rs). One checks that two nearby numeric literals retain distinct strings through `string(number(...))`. The other checks that `number(string(1.0)) = 1` evaluates to true. Both retain the corresponding modern compilation refusal. Their bodies match the committed originals after line-ending normalization. The parent fell from 7,853 to 7,775 lines.

All seven module tests and all 2,870 runnable workspace tests passed. Discovery changed only the two relocated paths and preserved all 105 ignored names. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is XPath 1.0 comparison of atomic literals.

### ADR-0004 XPath atomic literal comparison test extraction, 2026-12-09

Two [atomic literal comparison tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_comparisons/atomic_literals.rs) cover numeric, Boolean and string operands. The ordered-comparison fixture checks 1.0 numeric coercion and the modern compilation failure for the same stylesheet body. Both test bodies match their committed originals after line-ending normalization. The parent fell from 7,775 to 7,712 lines.

All 2,870 runnable workspace tests passed. Only the two relocated paths changed in discovery and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is XPath 1.0 existential comparison of source node-sets.

### ADR-0004 XPath node-set equality test extraction, 2026-12-09

Four [node-set equality tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_comparisons/node_set_equality.rs) cover independent existential equality and inequality, relative child-path predicates, and string-value comparison between the context node and a source variable. The variable fixture retains the modern compilation refusal. All four bodies match their committed originals after line-ending normalization. The parent fell from 7,712 to 7,544 lines.

All 2,870 runnable workspace tests passed. Only the four relocated paths changed in discovery and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is XPath 1.0 comparison between node-sets and Boolean or numeric operands.

### ADR-0004 XPath node-set/scalar comparison test extraction, 2026-12-09

Three [node-set/scalar comparison tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_comparisons/node_set_scalar.rs) cover effective Boolean value, equality with string and numeric operands, and ordering decimal node values against zero. All three bodies match their committed originals after line-ending normalization. The parent fell from 7,544 to 7,424 lines.

All 2,870 runnable workspace tests passed. Only the three relocated paths changed in discovery and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is position and size of the current sequence in focus-dependent comparisons.

### ADR-0004 XPath sequence focus test extraction, 2026-12-09

Five [sequence focus tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_comparisons/sequence_focus.rs) cover position and size during template application and iteration. They check direct values, equality, first/last delimiters, a bounded position range and middle-item selection. All five bodies match their committed originals after line-ending normalization. The parent fell from 7,424 to 7,277 lines.

All 2,870 runnable workspace tests passed. Only the five relocated paths changed in discovery and all 105 ignored names matched. Both full OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is position modulo in predicates and numeric Boolean tests.

### ADR-0004 position modulo test extraction, 2026-12-09

Three fixtures moved into the existing [sequence focus module](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_comparisons/sequence_focus.rs). They cover odd/even comparisons during iteration, numeric effective Boolean value with a parameter divisor in XSLT 1.0, and the modern variable-divisor Boolean compilation failure (`FXXP1002`, category `Unsupported`). All three bodies match their committed originals after line-ending normalization. The parent fell from 7,277 to 7,204 lines.

All eight module tests and all 2,870 runnable workspace tests passed. Only the three relocated paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is positional template matching and its relationship to sibling position and template focus.

### ADR-0004 positional template pattern test extraction, 2026-12-09

Five [positional template pattern tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/matched_templates/positional_patterns.rs) cover named sibling position under sorted dispatch, template-body focus with intervening text nodes, descendant positions within each parent, and positional predicates combined with attribute filters. Three fixtures exercise the same patterns on source and temporary trees. All five bodies match their committed originals after line-ending normalization. The parent fell from 7,204 to 7,029 lines.

All 2,870 runnable workspace tests passed. Only the five relocated paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is focus recomputation across consecutive template-match predicates.

### ADR-0004 consecutive match-predicate test extraction, 2026-12-09

Two fixtures moved into the existing [positional template pattern module](../../../crates/fastxslt/src/runtime/golden_runtime_tests/matched_templates/positional_patterns.rs). One applies seven predicate chains to both source and temporary trees. The other checks exact book IDs after reordering filters and after two successive `position() < last()` filters. Both bodies match their committed originals after line-ending normalization. The parent fell from 7,029 to 6,969 lines.

All seven module tests and all 2,870 runnable workspace tests passed. Only the two relocated paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is attribute presence, value and expanded-name testing in template match patterns.

### ADR-0004 attribute match-pattern test extraction, 2026-12-09

Three [attribute pattern tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/matched_templates/attribute_patterns.rs) cover attribute presence and value predicates on source and temporary trees, paired attribute conditions, and namespace-aware dispatch on elements and attributes. All three bodies match their committed originals after line-ending normalization. The parent fell from 6,969 to 6,843 lines.

All 2,870 runnable workspace tests passed. Only the three relocated paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is template matching by node string value and text containment.

### ADR-0004 string-value match-pattern test extraction, 2026-12-09

Two [string-value pattern tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/matched_templates/string_value_patterns.rs) cover exact string-value comparisons on several node kinds and text containment during dispatch on source and temporary trees. Both bodies match their committed originals after line-ending normalization. The parent fell from 6,843 to 6,765 lines.

All 2,870 runnable workspace tests passed. Only the two relocated paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is XPath path filtering by a variable position.

### ADR-0004 variable position path test extraction, 2026-12-09

Four [variable position tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/variable_positions.rs) cover filtering a bound node sequence, numeric versus Boolean treatment of predicate values, per-parent positions on descendant child steps, and reverse-axis proximity. All four bodies match their committed originals after line-ending normalization. The parent fell from 6,765 to 6,622 lines.

All 2,870 runnable workspace tests passed. Only the four relocated paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is positional filtering of complete node sequences, including unions and parenthesized paths.

### ADR-0004 whole-sequence position test extraction, 2026-12-10

Four [sequence position tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/sequence_positions.rs) cover literal and last-relative positions on a bound sequence, first and last selection from unions, a positional filter on a parenthesized descendant path, and navigation after filtering a grouped path. All four bodies match their committed originals after line-ending normalization. The parent fell from 6,622 to 6,501 lines.

All 2,870 runnable workspace tests passed. Only the four relocated paths changed in discovery and all 105 ignored names matched. Both OASIS reports matched committed B33 S18 byte for byte, and the selected refusal trace matched. Repository gates and the official WASM build passed. B33 remains at 18/30. The next candidate is sequential path predicates and their axis-relative positions.
### ADR-0004 sequential path predicate test extraction, 2026-12-10

Two [sequential predicate tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/sequential_predicates.rs) exercise successive filters on a child step and an ancestor step. Both bodies match their committed originals. The ancestor fixture also pins the modern unsupported diagnostic. Its second-of-three selection distinguishes predicate order but gives the same middle ancestor in either axis direction. The parent fell from 6,501 to 6,429 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the two relocated names and preserved all 105 ignored names. Both 3,173-case OASIS reports and the selected refusal trace matched B33 S18. The repository gates and official WASM build passed. B33 remains at 18/30. The next candidate is path navigation from multiple roots bound to a source variable.

### ADR-0004 variable-rooted path test extraction, 2026-12-10

Three [variable-rooted path tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/variable_path_roots.rs) check the last flagged child per bound parent, descendant text in document order across two bound roots, and the XPTY0004 error for descendant navigation from an XSLT 1.0 result-tree fragment. All bodies match their committed originals. The parent fell from 6,429 to 6,337 lines.

All 2,870 runnable workspace tests passed under the required all-features configuration. Only three discovered names moved and all 105 ignored names matched. Both OASIS reports matched B33 S18 byte for byte, including the separately compared selected refusal trace. Repository and WASM gates passed. An additional default-feature library test invocation failed to compile references to workbench-only facilities elsewhere in the crate. B33 remains at 18/30. The next candidate is outer current-node focus in name predicates.

### ADR-0004 outer current-node name predicate extraction, 2026-12-10

Five [current-node name predicate tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/current_name_predicates.rs) cover outer focus across axes, name and attribute filtering, lexical QName comparison under prefix rebinding, function-name token boundaries, and an attribute lookup using the outer node's name. Their bodies match the committed originals. The parent fell from 6,337 to 6,183 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the five relocated paths and preserved all 105 ignored names. Both 3,173-case OASIS reports matched B33 S18 byte for byte and the selected refusal trace matched. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is predicate comparison of candidate values with the outer current node.

### ADR-0004 outer current-node value predicate extraction, 2026-12-10

Three [predicate comparison tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/current_value_predicates.rs) check candidate and outer-node attributes during sorting and copying, a candidate's sibling ID reached through its parent, and node string-value equality across distinct candidates. All three bodies match their committed originals. The parent fell from 6,183 to 6,084 lines.

All 2,870 runnable workspace tests passed. Only the three relocated names changed in discovery and all 105 ignored names matched. Both full OASIS reports matched B33 S18 byte for byte, as did the selected refusal trace. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is document order and deduplication in unions of source nodes held in variables.

### ADR-0004 variable union test extraction, 2026-12-10

Two fixtures joined the existing [path union tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/path_unions.rs). A repeated variable operand produces two distinct nodes in document order before counting and iteration. A union of disjoint variable-bound groups dispatches templates in interleaved document order. Both bodies match their committed originals. The parent fell from 6,084 to 6,017 lines.

All 13 path union tests and all 2,870 runnable workspace tests passed. Discovery changed only the two relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is string-value construction in computed attributes.

### ADR-0004 computed attribute string construction test extraction, 2026-12-10

Four [computed attribute string tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/result_construction/attribute_strings.rs) cover joining values in iteration order, retaining text produced by template dispatch while skipping a constructed element, reading descendant text from source and temporary nodes, and constructing the same source string inside a shallow copy. All four bodies match their committed originals. The parent fell from 6,017 to 5,894 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the four relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is comment and processing-instruction content construction and delimiter recovery.

### ADR-0004 comment and processing-instruction constructor test extraction, 2026-12-10

Three [result construction tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/result_construction/comments_and_processing_instructions.rs) cover text assembly and delimiter recovery in comments and processing instructions, plus per-item evaluation of a processing-instruction target. All three bodies match their committed originals. The parent fell from 5,894 to 5,805 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the three relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is the paired XSLT 1.0 and modern behavior of copy-of inside computed attribute content.

### ADR-0004 computed attribute copy-of content test extraction, 2026-12-10

Two fixtures joined the existing [computed attribute string tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/result_construction/attribute_strings.rs). The XSLT 1.0 fixture checks copied text and attribute values, element recovery, byte accounting and cancellation. The modern fixture checks compilation failure with FXST1033. The move imports the same controlled-execution helper from its existing owner. The parent fell from 5,805 to 5,720 lines.

All six focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the two relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is the paired runtime behavior for unattached result attributes.

### ADR-0004 result attribute attachment test extraction, 2026-12-10

Six [result attribute attachment tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/result_construction/attribute_attachment.rs) cover attributes produced by copying or calling a template, unattached attributes at the document root, and attributes produced before or after child content. The XSLT 1.0 fixture preserves a valid attachment while recovering from orphan and late attributes. The modern orphan fixture pins the dynamic XTDE0410 code and Invalid category. The parent fell from 5,720 to 5,543 lines.

All six focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the six relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is expression composition in literal result attribute value templates.

### ADR-0004 literal result attribute value template extraction, 2026-12-11

Nine [attribute value template tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/result_construction/attribute_value_templates.rs) cover lexical names, path and numeric interpolation, escaped braces, first-node and empty selections, and string and Boolean expressions within literal attribute text. Their bodies match the committed originals. The parent fell from 5,543 to 5,272 lines.

All nine focused tests and all 2,870 runnable workspace tests passed. Only the nine relocated paths changed in discovery and all 105 ignored names matched. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is XPath string concatenation with variable and node operands.

### ADR-0004 XPath string concatenation test extraction, 2026-12-11

Four [concatenation fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_strings/concat.rs) cover an outer binding used in a local initializer, two concatenations passed to contains(), explicit string conversion of a source node-set variable, and the resulting string for static atomic arguments. Their bodies match the committed originals. The parent fell from 5,272 to 5,162 lines.

All four focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the four relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is translate() with variable maps and edition-sensitive Boolean composition.

### ADR-0004 XPath translate test extraction, 2026-12-11

Four [translate fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_strings/translate.rs) cover a normalized node-set variable, concatenated variables in both character-map positions, XSLT 1.0 filtering with starts-with(), and the modern FXXP1002 unsupported diagnostic for nested composition. Their bodies match the committed originals. The parent fell from 5,162 to 5,026 lines.

All four focused tests and all 2,870 runnable workspace tests passed. Only the four relocated paths changed in discovery and all 105 ignored names matched. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is explicit string and number conversion of variable values.

### ADR-0004 explicit variable conversion test extraction, 2026-12-11

Two [variable conversion fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_strings/variable_conversions.rs) cover string formatting of division by zero and explicit string() and number() calls on atomic values, empty and nonempty constructed content, and a multi-node source variable. Both bodies match their committed originals. The parent fell from 5,026 to 4,948 lines.

Both focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the two relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is edition-sensitive node-set conversion in xsl:value-of.

### ADR-0004 value-of node sequence test extraction, 2026-12-11

Two [value-of fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/result_construction/value_of.rs) exercise the same two-node selection. The 1.0 stylesheet emits the first node's string value. The modern stylesheet joins both values with the default space and an explicit slash. Both bodies match their committed originals. The parent fell from 4,948 to 4,886 lines.

Both focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the two relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is computed element names and namespace resolution in xsl:element.

### ADR-0004 computed element name and namespace test extraction, 2026-12-11

Seven [element name fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/result_construction/element_names.rs) cover default and prefixed namespace bindings, path-derived names and namespaces, and names built from focus position and variables. They retain the XTDE0820 invalid QName and XPTY0019 result-tree fragment navigation checks. The separate nested sequence constructor fixture remains in the parent. All seven bodies match their committed originals. The parent fell from 4,886 to 4,510 lines.

All seven focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the seven relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is count() over source paths in computed attribute content.

### ADR-0004 computed attribute counts and duplicate recovery extraction, 2026-12-11

Two [attribute content fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/result_construction/attribute_strings.rs) exercise counts over descendant and ancestor paths and over a node-set variable bound inside the attribute constructor. The [attachment tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/result_construction/attribute_attachment.rs) now also cover duplicate attributes taking the last value and an attribute produced after child content. All three test bodies match their committed originals. The parent fell from 4,510 to 4,405 lines.

All 15 tests in the receiving modules and all 2,870 runnable workspace tests passed. Discovery changed only the three relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is constructing attributes inside xsl:copy with source-node focus.

### ADR-0004 attribute construction inside source copies, 2026-12-11

Three [attribute attachment fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/result_construction/attribute_attachment.rs) exercise xsl:attribute inside xsl:copy. They check reading a present or missing source attribute, numbering into a namespaced attribute, and taking the first selected text node while retaining a copied attribute. All three bodies match their committed originals. The parent fell from 4,405 to 4,300 lines.

All ten attachment tests and all 2,870 runnable workspace tests passed. Only the three relocated paths changed in discovery and all 105 ignored names matched. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is shallow copying of source and temporary nodes.

### ADR-0004 shallow copy test extraction, 2026-12-11

Three [shallow copy fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/result_construction/shallow_copy.rs) cover execution of the copy body on temporary elements, retention of an inherited namespace binding on an isolated source element under both copy instructions, and copying source comments in order. All three bodies match their committed originals. The parent fell from 4,300 to 4,208 lines.

All three focused tests and all 2,870 runnable workspace tests passed. Only the three relocated paths changed in discovery and all 105 ignored names matched. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is matched template dispatch and focus on temporary-tree selections.

### ADR-0004 temporary-tree template dispatch test extraction, 2026-12-11

Three [temporary-tree dispatch fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/matched_templates/temporary_trees.rs) cover built-in traversal of mixed text, position and size of a selection passed to templates in a named mode, and selection of a higher-priority qualified union pattern. All three bodies match their committed originals. The parent fell from 4,208 to 4,109 lines.

All three focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the three relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is construction and resource accounting of local temporary trees.

### ADR-0004 local temporary-tree construction test extraction, 2026-12-11

Five [local variable fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/local_variables/temporary_trees.rs) cover temporary text and structured content, passing constructed values to named templates, and XDM-node accounting during materialization. The budget fixture imports the same private helper and checks the limit code, category, request identity and work domain. The parent fell from 4,109 to 3,954 lines.

All five focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the five relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is local variable shadowing across nested scopes.

### ADR-0004 local variable lexical scope test extraction, 2026-12-11

Two [lexical scope fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/local_variables/lexical_scope.rs) check same-name string bindings in separate matched templates and text-tree bindings read by attribute value templates before and inside a nested for-each. Their assertions cover the outer and inner reads up to the end of the inner scope. Both bodies match their committed originals. The parent fell from 3,954 to 3,880 lines.

Both focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the two relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is typed atomic local bindings and aliases.

### ADR-0004 local atomic binding test extraction, 2026-12-11

Four [local binding fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/local_variables/atomic_bindings.rs) check a Boolean binding consumed by a condition, copying an arithmetic result, reading a string through an alias, and using integer literals in output and comparison. Their assertions compare serialized results. All four bodies match their committed originals. The parent fell from 3,880 to 3,711 lines.

All four focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the four relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is variable lookup during local initialization and fallback to globals during named-template invocation.

### ADR-0004 global lookup during local initialization and template calls, 2026-12-11

The [local scope fixture](../../../crates/fastxslt/src/runtime/golden_runtime_tests/local_variables/lexical_scope.rs) reads a constructed global from a same-named local initializer. The [named-template binding fixture](../../../crates/fastxslt/src/runtime/golden_runtime_tests/named_templates/binding.rs) checks that an undeclared argument leaves the global parameter visible to the called template under XSLT 1.0. Both bodies match their committed originals. The parent fell from 3,711 to 3,613 lines.

All nine tests in the receiving modules and all 2,870 runnable workspace tests passed. Discovery changed only the two relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. The next candidate is expression evaluation in template arguments. B33 remains at 18/30.

### ADR-0004 matched-template argument test extraction, 2026-12-11

Three [matched-template argument fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/matched_templates/arguments.rs) cover passing existential path comparisons, preserving the caller's current node across dispatch, and binding content or selected nodes through qualified and unqualified parameter names. All three bodies match their committed originals. The parent fell from 3,613 to 3,496 lines.

All three focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the three relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is for-each iteration over source nodes bound to local and global variables.

### ADR-0004 iteration over variable-bound source nodes, 2026-12-11

Two fixtures joined the [variable-rooted path tests](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/variable_path_roots.rs). One iterates children of nodes selected by a global parameter. The other reads the first node of a local binding with value-of and visits both nodes with for-each and apply-templates. Both bodies match their committed originals. The parent fell from 3,496 to 3,407 lines.

All five tests in the receiving module and all 2,870 runnable workspace tests passed. Discovery changed only the two relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is evaluation and conversion of path and variable arguments to id().

### ADR-0004 XPath ID lookup test extraction, 2026-12-11

Three [ID lookup fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/id_lookup.rs) exercise literal, path and variable arguments against sources with ordinary id attributes and no typed IDs. Their output assertions cover empty selections, zero counts and skipped iteration. All three bodies match their committed originals. The parent fell from 3,407 to 3,322 lines.

All three focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the three relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is source-node identity and cardinality in generate-id().

### ADR-0004 generated source-node identity test extraction, 2026-12-11

Three [generate-id fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/generate_id.rs) cover stable and distinct IDs within an invocation, empty selections, the modern XPTY0004 error for multiple nodes, and agreement between an attribute value template and text output for the current source node. All three bodies match their committed originals. The parent fell from 3,322 to 3,237 lines.

All three focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the three relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is lexical QName preservation by name() on current and path-selected source nodes.

### ADR-0004 lexical source QName test extraction, 2026-12-11

Six [lexical name fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/lexical_names.rs) exercise name() on current nodes, selected elements and attributes, and parent nodes. They retain the checks for source prefix spelling, empty selections and the modern XPTY0004 error for multiple nodes. All six bodies match their committed originals. The parent fell from 3,237 to 3,058 lines.

All six focused tests and all 2,870 runnable workspace tests passed. Discovery changed only the six relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is expanded-name access through local-name() and namespace-uri().

### ADR-0004 expanded-name accessor test extraction, 2026-12-11

Three [expanded-name fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/expanded_names.rs) cover local-name() and namespace-uri() on the current node and path selections, including an empty selection and a multi-node cardinality error. Their bodies match the committed originals. The parent fell from 3,058 to 2,969 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the three relocated paths and preserved all 105 ignored names. Both 3,173-case OASIS reports and the selected refusal trace matched B33 S18. The repository and official WASM gates passed. B33 remains at 18/30. The next candidate is string() conversion of the context item and path-selected nodes.

### ADR-0004 XPath string conversion test extraction, 2026-12-11

Three [string conversion fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/string_conversion.rs) cover implicit and explicit context arguments, conversion of atomic values and selected nodes, empty selections and multi-node cardinality errors. Their bodies match the committed originals. The parent fell from 2,969 to 2,888 lines.

The workspace run caught an accidental encoding change in a neighboring Unicode fixture. Its original bytes were restored and all 2,870 runnable tests passed on replay. Discovery changed only the three relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is qualified source-path selection in value-of, for-each and apply-templates.

### ADR-0004 qualified source-path test extraction, 2026-12-11

Three [qualified source-path fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_paths/qualified_source_paths.rs) cover prefixed element and attribute reads, selection through for-each and apply-templates, and XPath 1.0 source-name resolution under a default result namespace. All three bodies match the committed originals. The parent fell from 2,888 to 2,791 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the three relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is XPath 1.0 string-function argument conversion for path and variable operands.

### ADR-0004 XPath 1.0 string-function argument conversion test extraction, 2026-12-11

Four [argument conversion fixtures](../../../crates/fastxslt/src/runtime/golden_runtime_tests/xpath_strings/argument_conversions.rs) cover first-node selection in document order, empty path arguments, constructed variable values and two variable operands to contains(). Their bodies match the committed originals. The parent fell from 2,791 to 2,669 lines.

All 2,870 runnable workspace tests passed. Discovery changed only the four relocated paths and preserved all 105 ignored names. Both full OASIS reports and the selected refusal trace matched B33 S18. Repository and official WASM gates passed. B33 remains at 18/30. The next candidate is the distinction between empty string bindings and constructed temporary-tree values in XSLT 1.0.

### B33 S19 declared, 2026-12-11

S18 first refused Lotus numbering48, numbering50, numbering82 and Microsoft Number 84684 on xsl:number attributes. Admit a single unqualified ASCII element count name of at most 4,096 bytes with empty effective XPath default namespace, omitted or explicit single level, and optional existing bounded decimal format. Exclude from, value, additional attributes, other levels, general patterns and new formatting. Reuse shared pattern compilation and execution. Stop after focused semantic, rejection and control tests, both full profile replays, repository gates and official WASM verification.

### B33 S19 complete, 2026-12-11

Lotus numbering48, numbering50, numbering82 and Microsoft Number 84684 moved from FXAR0031 to exact. Selected exact rose from 1,498 to 1,502, successful executions from 1,555 to 1,559, and expected-error credits stayed at 136. The four witnesses were the only trace changes. The ordinary report matched the committed S18 report byte-for-byte at 2,504/3,173. Both profiles conserved all 3,173 cases. Focused tests covered ancestor and sibling position, missing matches, padding, name limits, neighboring exclusions, work limits, cancellation and reuse. The repository gates, 2,872 runnable workspace tests and official WASM build passed.

B33 is at 19/30. A control scout identified a potential ResultTextByte omission in computed scalar attribute construction. Reproduce against the owned semantic result before another breadth slice. [Selected replay](evidence/b33-s19-selected-report-2026-12-11.txt), [ordinary replay](evidence/b33-s19-baseline-report-2026-12-11.txt), [run identity](evidence/b33-s19-run-identity-2026-12-11.json).

### B33 C06 confirmed, 2026-12-11

With a zero result-text budget the ordinary engine returned an owned attribute containing three formatted numbering bytes, a one-byte count or a one-byte normalized string length. The ResultTextByte counter remained zero. Under standing repair authority, charge the evaluated scalar's UTF-8 length before transferring it into the semantic attribute. Cover formatted and empty numbers, path and union counts, local and variable counts, and normalized string length. Preserve separate evaluation, result-node and serialization accounting. Close after zero, one-less, exact, cancellation and reuse controls, repository/WASM gates and both full replays. The repair is outside the breadth count.

### B33 C06 closed and S20 declared, 2026-12-11

The [scalar attribute repair](evidence/b33-c06-computed-scalar-attribute-result-budget.md) passes the focused regression and all 2,873 runnable workspace tests. Repository and official WASM gates passed. Selected and ordinary reports and the selected refusal trace matched S19. B33 remains 19/30.

The fresh trace still refuses Lotus numbering53 at the explicit single level with decimal format 1. Admit explicit single with default count/from and the existing bounded static decimal format, at most 64 bytes. Exclude additional attributes, dynamic or nondecimal pictures, other levels and broader count/from patterns. Reuse shared numbering compilation and execution. Stop after explicit/omitted level parity, length limits, work and cancellation controls, repository/WASM gates and both profile replays.

### B33 S20 complete, 2026-12-11

Lotus numbering53 moved from FXAR0031 to exact. Explicit single level with a bounded decimal format matched omitted-level output and node-visit charges. The selected replay recorded one additional initialization, successful execution and exact comparison, reaching 1,503/3,173 (+63 across B33). Numbering53 was the only changed refusal. Expected-error credits (136), XML mismatches (6) and execution failures (15) held steady. The ordinary report matched S19 at 2,504/3,173.

All 528 runnable selected-entry tests, 2,874 runnable workspace tests, repository gates and the official WASM build passed. B33 is at 20/30 with zero consecutive unproductive slices and no open provisional blocker. Lotus output42 remains a candidate for S21. Its two unqualified CDATA targets would require checking both declaration admission and the effective target count after include/import composition. Multiple-level numbering remains guarded pending an allocation measurement of intermediate formatting buffers on deep sources. [Selected replay](evidence/b33-s20-selected-report-2026-12-11.txt), [ordinary replay](evidence/b33-s20-baseline-report-2026-12-11.txt), [run identity](evidence/b33-s20-run-identity-2026-12-11.json).

### B33 S21 declared, 2026-12-12

Lotus output42 stops at FXAR0031 for two CDATA targets, example and test. Admit two distinct unprefixed ASCII NCNames in a declaration of at most 4,096 bytes, with at most two effective targets in no namespace after composition. Preserve existing single expanded-name behavior. Reuse shared name resolution, output merging and serialization. Exclude larger lists, qualified pairs, new methods, encodings and normalization. Stop after exact byte, rejection, include/import, budget and cancellation controls, full replays and repository/WASM gates.

### B33 S21 complete and S22 declared, 2026-12-12

Lotus output42 moved from FXAR0031 to exact. Lotus output88 advanced to a refusal in impo88.xsl. Selected exact rose to 1,504/3,173 with one more initialization and successful execution. The ordinary report matched S20 at 2,504/3,173. All 529 selected tests, 2,875 runnable workspace tests, repository gates and the WASM build passed. B33 is at 21/30. [Selected replay](evidence/b33-s21-selected-report-2026-12-12.txt), [ordinary replay](evidence/b33-s21-baseline-report-2026-12-12.txt), [run identity](evidence/b33-s21-run-identity-2026-12-12.json).

Microsoft Attributes 81431 and Sorting 81710–81713 and 81717 first refuse one named child text sort under apply-templates. Admit an unqualified ASCII NCName up to 4,096 bytes using existing sort controls and shared execution. Exclude numeric child sorts, qualified names, paths with several steps, predicates, dynamic order and locale options. Stop after checking first-node conversion, missing keys, stable ties, focus, length bounds, cancellation and reuse, both full replays and repository/WASM gates.

### B33 S22 complete, 2026-12-12

All six targeted Microsoft cases and Attributes 81544 moved from FXAR0031 to exact. The seventh stylesheet uses an internal entity for the child name common. Its DTD observation advanced from the stylesheet internal subset to the source external subset as initialization completed. The existing corpus preparation path handled both resources. Seven more cases initialized and executed successfully. Selected exact rose to 1,511/3,173 (+71 across B33). Expected-error credits stayed at 136, XML mismatches at six and execution failures at 15. The ordinary report again matched S20 byte-for-byte at 2,504/3,173.

All 530 runnable selected-entry tests, 2,876 runnable workspace tests, repository checks and the official WASM build passed. Both full reports and 588 source hashes verified. B33 remains active at 22/30 with zero consecutive unproductive slices and no open blocker. Re-rank the remaining S22 refusals before selecting S23. [Selected replay](evidence/b33-s22-selected-report-2026-12-12.txt), [ordinary replay](evidence/b33-s22-baseline-report-2026-12-12.txt), [run identity](evidence/b33-s22-run-identity-2026-12-12.json).

### B33 S23 declared, 2026-12-12

Microsoft Sorting 77979, 77981 and 89760 first refuse a sole apply-templates sort on a child attribute. Admit child/@attribute and child::child/@attribute with two unqualified ASCII NCNames, at most 4,096 bytes total, existing numeric or text types and static orders. Reuse shared path compilation, key conversion and dispatch. Exclude predicates, longer paths, additional axes, multi-key expansion, locale controls and changes to for-each. Stop after first-node, missing and nonnumeric keys, ties, sorted focus, work limits, cancellation, adjacent refusals, repository/WASM gates and both conserved profile replays.

### B33 S23 complete and S24 declared, 2026-12-12

Microsoft Sorting 77979, 77981, 84479 and 89760 moved from FXAR0031 to exact. Selected exact reached 1,515/3,173 with four more initializations and successful executions. The ordinary report matched S22 at 2,504/3,173. All 532 runnable selected tests, 2,878 runnable workspace tests, repository gates and official WASM build passed. B33 is at 23/30. [Selected replay](evidence/b33-s23-selected-report-2026-12-12.txt), [ordinary replay](evidence/b33-s23-baseline-report-2026-12-12.txt), [run identity](evidence/b33-s23-run-identity-2026-12-12.json).

Microsoft Sorting 77980 still refuses child::elem/@a in a numeric for-each sort. Admit a sole numeric key in the S23 child-attribute family through the same shared compiler, restricted to existing static order controls. Exclude additional keys, language hints for the new key, wider paths and changes to text sorts or dispatch. Stop after checking numeric order, first-node conversion, missing keys and ties, work limits, cancellation, neighboring exclusions, repository/WASM gates and both replays.

### B33 S24 complete, 2026-12-12

Microsoft Sorting 77980 was the only changed refusal. It initialized, executed and matched exactly. Selected exact reached 1,516/3,173 (+76 across B33). Expected-error credits stayed at 136, XML mismatches at six and execution failures at 15. The ordinary report remained byte-identical at 2,504/3,173. All 533 runnable selected tests, 2,879 runnable workspace tests, repository checks and the official WASM build passed. Both reports and 588 source hashes verified.

B33 is active at 24/30 with no open blocker and zero consecutive unproductive slices. Lotus variable32 and variable33 still refuse global aliases. Check forward and backward references through the shared resolver before widening global admission. [Selected replay](evidence/b33-s24-selected-report-2026-12-12.txt), [ordinary replay](evidence/b33-s24-baseline-report-2026-12-12.txt), [run identity](evidence/b33-s24-run-identity-2026-12-12.json).

### B33 S25 declared, 2026-12-12

Lotus variable32 and variable33 stop on a childless global variable selecting a global parameter declared before or after it. Admit one direct alias in a standalone stylesheet with unqualified ASCII names up to 4,096 bytes and an already admitted parameter default. Use the shared global compiler and resolver. Exclude aliases in dependency graphs, aliases declared as parameters, variable targets, chains, cycles, missing targets, qualified names, expressions and document aliases. Stop after testing both declaration orders, supplied overrides, isolation, shadowing, exclusion boundaries, cancellation, reuse and both full replays with repository/WASM gates.

### B33 S25 complete, 2026-12-12

Lotus variable32, variable33 and variable35 moved from FXAR0031 to exact. All three initialized and executed successfully. Selected exact reached 1,519/3,173 (+79 across B33). The ordinary report matched S24 at 2,504/3,173. Expected-error credits stayed at 136, XML mismatches at six and execution failures at 15. These were the only three changed refusals.

A complete graph with no dependencies permits one direct alias to an admitted global parameter. Dependency leaves remain excluded because an importer can replace a local binding. The existing resolver preserves the parameter's atomic type and host override across either declaration order. Tests cover isolation, shadowing, cancellation, reuse and refusal of other target kinds, chains and include/import graphs. All 536 runnable selected tests, 2,882 runnable workspace tests, repository checks and official WASM build passed. Both report hashes and all 588 source hashes verified.

B33 remains active at 25/30 with zero consecutive unproductive slices and no open blocker. Re-rank S25 refusals before the next admission. [Selected replay](evidence/b33-s25-selected-report-2026-12-12.txt), [ordinary replay](evidence/b33-s25-baseline-report-2026-12-12.txt), [run identity](evidence/b33-s25-run-identity-2026-12-12.json).

### B33 C07 declared, 2026-12-12

The shared any-level traversal counts earlier attributes. Its node-kind test expects 4 then 5 for two attributes of the same element. [XSLT 1.0 §7.7](https://www.w3.org/TR/1999/REC-xslt-19991116#number), [E23](https://www.w3.org/1999/11/REC-xslt-19991116-errata/) and [XPath 1.0 §2.2](https://www.w3.org/TR/1999/REC-xpath-19991116/#axes) give both contexts the same three ancestors plus self. Restrict count candidates accordingly while preserving charged traversal and separate from-boundary processing. Test same-owner, previous-owner and nonattribute focus. No selected admission or numeric conversion changes. Stop after both replays and repository/WASM verification.

C07 control follow-up. The nonattribute witness exposed decimal padding of an empty any-level list to "0". Preserve [the existing empty-list decision](../oasis-xslt10/evidence/numbers/oasis-xslt10-empty-any-number-list-2026-09-07.md) by using the shared empty sequence formatter for zero matches, preserving punctuation without a numeric token. Keep positive numbers unchanged.

### B33 C07 closed and C08 declared, 2026-12-12

C07 passed 14 numbering tests, 536 runnable selected tests, 2,882 runnable workspace tests, repository gates and official WASM. All 588 source and two report hashes verified. Selected stayed byte-identical at 1,519/3,173. An attribute-only control replay reproduced the entire S25 ordinary report. With E23 empty-list decimal formatting the ordinary exact count fell from 2,504 to 2,497, mismatches rose from 16 to 23 and doubt-annotated mismatches from two to seven. The seven new Lotus mismatches are numbering21, 29, 49, 61, 68, 69 and 83. Each archived output requires a zero for an empty count. The catalog doubts for 21, 61, 68 and 69 identify use-zero, while 83 records return-empty despite its archived zeros. Keep the standards result and all seven raw disagreements. No corpus edits or adjusted credits. [Selected](evidence/b33-c07-selected-report-2026-12-12.txt), [ordinary](evidence/b33-c07-baseline-report-2026-12-12.txt), [identity](evidence/b33-c07-run-identity-2026-12-12.json).

The position49–51 dispatch review found that cached index construction, uncached lookup and static key matching copy every candidate before charging the first visit. Cached positional selection also copies and sorts a complete bucket for one result. C08 replaces the temporary candidate vector with a charged preorder walk and uses direct indexing for a single ordered bucket with a position predicate. Keep existing effective views, duplicate suppression, multiple-value normalization, match order, budgets and publication. No grammar changes. Stop after cancellation, limit, cache/reference and reuse tests, repository/WASM verification and both full replays. B33 remains at 25/30.

### B33 C08 closed and S26 declared, 2026-12-12

Both C08 reports were byte-identical to C07. All 537 focused and 2,883 workspace tests passed, along with repository checks, official WASM and 588 source and two report hashes. The 129-match witness exercises cold cancellation before publication, cached and uncached reuse, first, last and missing positions, one build with two hits and exact/one-less visit limits. [Selected](evidence/b33-c08-selected-report-2026-12-12.txt), [ordinary](evidence/b33-c08-baseline-report-2026-12-12.txt), [identity](evidence/b33-c08-run-identity-2026-12-12.json).

Lotus position49–51 refuse apply-templates selecting a named child after an indexed literal key lookup. S26 admits only key(literal,literal)[N]/child in the existing select-only dispatch path, with ASCII unqualified key and child names, 1–1024 decimal positions and 4,096 expression bytes. Reuse shared compilation, key indexing and dispatch. Exclude mode, sort, arguments, dynamic keys, other predicates, wider paths and changes to value-of or iteration. Stop after order and focus, missing results, cancellation, limits, adjacent exclusions, both replays and repository/WASM verification.

### B33 S26 complete, 2026-12-12

Lotus position49, position50 and position51 were the only changed refusals. All three initialized, executed and matched. Selected exact reached 1,522/3,173 (+82 across B33), with 136 expected-error credits, six XML mismatches and 15 execution failures unchanged. Ordinary remained byte-identical to C08 at 2,497/3,173. C07 accounts for the seven ordinary disagreements since S25.

Tests cover position before child selection, ordered focus and restoration, namespace distinctions, Unicode lookup values, missing matches, cached/reference parity, exact and one-less limits, cancellation, 4,096/4,097 bytes and adjacent refusals. A negative test caught a legal sort child misclassified as invalid. The new select-only guard now refuses child content as unsupported. All 539 runnable selected tests, 2,885 runnable workspace tests, repository checks and official WASM passed. All 588 source and two report hashes verified. A separate default-feature cargo test --lib invocation during C07 could not compile existing test dependencies on workbench-only helpers. Required all-feature runs passed.

B33 is active at 26/30 with zero consecutive unproductive slices. Recheck Microsoft Elements 89710 and 89711 for descendant selection followed by wildcard children. Keep unrestricted number value conversion outside that scope pending review of E24 recovery. [Selected](evidence/b33-s26-selected-report-2026-12-12.txt), [ordinary](evidence/b33-s26-baseline-report-2026-12-12.txt), [identity](evidence/b33-s26-run-identity-2026-12-12.json).

### B33 S27 declared, 2026-12-12

Microsoft Elements 89710 and 89711 refuse select="//item/*" in apply-templates. Admit only a single rooted descendant ASCII NCName followed by a wildcard child step, up to 4,096 bytes, with select alone and no children. Reuse shared path evaluation and template dispatch. Exclude modes, arguments, sorts, predicates, unions, longer paths, qualified parent names and other consumers. Stop after checking nested document order, wildcard element kinds and namespaces, focus, empty selections, bounds, cancellation and reuse, repository/WASM gates and both full replays.

### B33 S27 paused for C09, 2026-12-12

The shared descendant walk copies every pending child ID before the first child visit can reject. Restore S26 admission and compare 64 and 65,536 siblings on direct and nested walks. Replace only the eager pending list with borrowed iteration, preserving preorder, visible relationships, one charge per visit, cancellation and exact failure accounting. Exclude other axes and changes to successful result ownership. Stop after verifying rejected allocation, successful ordering, exact limits, workspace/WASM and both reports against S26. This repair does not advance 26/30.

### B33 C09 closed and S27 resumed, 2026-12-12

The rejected descendant walk previously peaked at 512 and 524,288 requested bytes for 64 and 65,536 children respectively. With a single parent visit already accepted, peaks were 544 and 524,320. Borrowing sibling slices reduced both widths to zero bytes for direct refusal and 32 for the nested witness, with zero remaining after failure. Measured around traversal only, excluding the source. Both deterministic cancellation and budget exhaustion agreed. The mixed-node preorder test pins exact and one-less visit counts and attribute exclusion.

All 539 runnable selected tests, 2,887 runnable workspace tests, repository gates, official WASM and 588 source and two report hashes passed. Both full reports were byte-identical to S26. Resume S27 as declared at 26/30. [Selected](evidence/b33-c09-selected-report-2026-12-12.txt), [ordinary](evidence/b33-c09-baseline-report-2026-12-12.txt), [identity](evidence/b33-c09-run-identity-2026-12-12.json).

### B33 S27 complete and S28 declared, 2026-12-12

Microsoft Elements 89710 and 89711 plus Attributes 89434 moved from FXAR0031 to exact, increasing initializations, successful executions and exact matches by three. The DTD reference for 89434 now reaches source parsing. Selected reached 1,525/3,173 (+85 in B33). Ordinary stayed byte-identical at 2,497/3,173. No added or displaced refusals. All 541 runnable selected and 2,889 runnable workspace tests passed, plus repository checks, official WASM and 588 source and two report hashes. B33 at 27/30, unproductive streak zero. [Selected](evidence/b33-s27-selected-report-2026-12-12.txt), [ordinary](evidence/b33-s27-baseline-report-2026-12-12.txt), [identity](evidence/b33-s27-run-identity-2026-12-12.json).

Microsoft Elements 89279 and 89280 still refuse //item[photo] in apply-templates. Admit one named direct-child existence predicate on a rooted named descendant through the same select-only route and shared XPath predicate evaluation. Both names must be unqualified ASCII NCNames, total length at most 4,096 bytes. No modes, arguments, sorts, other predicates, extra steps, unions or non-dispatch changes. Stop after testing positive and negative node kinds, namespaces, repeated children, nested focus and order, bounds, cancellation, reuse, repository/WASM and both conserved replays.

### B33 S28 complete and S29 declared, 2026-12-12

Microsoft Elements 89279 and 89280 alone moved from FXAR0031 to exact. Selected reached 1,527/3,173 (+87 in B33), with two more initializations and successful executions. Ordinary remained byte-identical at 2,497/3,173. All 543 runnable selected and 2,891 runnable workspace tests, repository and official WASM gates passed, including verification of 588 source and two report hashes. B33 at 28/30, unproductive streak zero. [Selected](evidence/b33-s28-selected-report-2026-12-12.txt), [ordinary](evidence/b33-s28-baseline-report-2026-12-12.txt), [identity](evidence/b33-s28-run-identity-2026-12-12.json).

Lotus position103 refuses named child dispatch with [last()-1] and [last()]. Admit one such predicate on a direct ASCII NCName within 4,096 bytes, through shared selection and select-only apply-templates. Exclude further predicates, paths, qualified names, other offsets, sorts, modes and parameters. Stop after verifying empty, singleton and multiple matching children, nonmatching siblings, selected focus and restoration, limits, cancellation, adjacent exclusions, repository/WASM and both conserved replays.

### B33 S29 complete and S30 declared, 2026-12-12

Only Lotus position103 moved from FXAR0031 to exact. Selected reached 1,528/3,173 (+88 across B33). Ordinary stayed byte-identical at 2,497/3,173. A scratch review table with links relative to its intended evidence destination initially failed Markdown verification. Keeping the draft as plain text until publication resolved this without changing checks. All 545 runnable selected and 2,893 runnable workspace tests, repository/WASM gates, 588 source and two report hashes passed. At 29/30 the unproductive streak is zero. [Selected](evidence/b33-s29-selected-report-2026-12-12.txt), [ordinary](evidence/b33-s29-baseline-report-2026-12-12.txt), [identity](evidence/b33-s29-run-identity-2026-12-12.json).

Lotus position104 and position105 still refuse sequential positional filters on a named child in apply-templates. Permit exactly two predicates with first [1], [last()] or [last()-1] and second [1] or [last()] under the S29 select-only, ASCII and byte limits. Rely on shared sequential focus evaluation. Exclude single [1] expansion, longer chains, other positions, paths, attributes, mode, sorts and arguments. Stop after all six pairs, empty and singleton sources, order, caller restoration, control limits, cancellation, adjacent refusals, repository/WASM, both full replays and batch review.

### B33 S30 complete and batch reviewed, 2026-12-12

Lotus position104 and position105 alone moved from FXAR0031 to exact, with two more successful initializations and executions. Selected 1,530/3,173 (+90 across B33), ordinary byte-identical to S29 at 2,497/3,173. All 546 runnable selected and 2,894 runnable workspace tests, repository checks, official WASM, 588 source and two report hashes passed. [Selected](evidence/b33-s30-selected-report-2026-12-12.txt), [ordinary](evidence/b33-s30-baseline-report-2026-12-12.txt), [identity](evidence/b33-s30-run-identity-2026-12-12.json).

**Continue under standing maintainer authorization.** [B33 review](evidence/b33-completion-review-2026-12-12.md) records the 30 slices, C01–C09, disposition changes and verification. No unresolved provisional blocker.

## Live B34 register, 2026-12-12

Start at 0/30 with zero consecutive unproductive slices. Next review at 30/30 or the first earlier trigger. [B33 review](evidence/b33-completion-review-2026-12-12.md), [selected baseline](evidence/b33-s30-selected-report-2026-12-12.txt) 1,530/3,173 and [ordinary baseline](evidence/b33-s30-baseline-report-2026-12-12.txt) 2,497/3,173.

### B34 S1 declared

Lotus numbering28 and numbering47 still refuse count="a|b|c|d|e". Admit two through five unqualified ASCII NCNames joined by vertical bars without whitespace, at most 4,096 total bytes, in the existing single-level count route with omitted or explicit single level. Keep the existing decimal format guard. No from, value, namespace changes, other levels, wildcards, predicates or expanded patterns. Use the shared pattern compiler and executor. Stop after checking duplicate branches, ancestor fallback, namespaces, empty matches, sibling order, byte and branch bounds, limits, cancellation, reuse, both replays and repository/WASM gates.

### B34 S1 complete and S2 declared, 2026-12-12

Lotus numbering28 and numbering47 alone moved from FXAR0031 to exact. Selected reached 1,532/3,173 with two more initializations and successful executions. Ordinary matched B33 S30 byte for byte at 2,497. All 547 runnable selected and 2,895 runnable workspace tests, repository checks, official WASM and 588 source and two report hashes passed. B34 at 1/30, zero unproductive streak. [Selected](evidence/b34-s01-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s01-baseline-report-2026-12-12.txt), [identity](evidence/b34-s01-run-identity-2026-12-12.json).

Lotus numbering62, numbering63 and axes59 refuse explicit single-level numbering with a named from boundary and a count pattern. Combine a single unqualified ASCII from name with S1 count eligibility, 4,096 bytes per pattern, retaining existing decimal format controls. Exclude omitted level with from, from unions, predicates, qualified names, value, other levels and other instructions. Keep the documented shared self, ancestor and overlapping-boundary rule. Stop after boundary, exclusion, cancellation, exact/one-less and reuse tests, repository/WASM gates and both replays.

### B34 S2 complete and S3 declared, 2026-12-12

Lotus numbering62 and numbering63 advanced from FXAR0031 to exact. Lotus axes59 advanced to the separate namespace-axis loop at 681..717 without credit. Selected reached 1,534/3,173 with two more initializations and successful executions. Ordinary stayed byte-identical at 2,497. All 548 runnable selected and 2,896 runnable workspace tests, repository checks, official WASM and 588 source and two report hashes passed. B34 at 2/30, zero unproductive streak. [Selected](evidence/b34-s02-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s02-baseline-report-2026-12-12.txt), [identity](evidence/b34-s02-run-identity-2026-12-12.json).

Lotus numbering72–74 still refuse from="doc|chapter". For explicit single-level numbering, admit two through five unqualified ASCII from names joined by bars using the same 4,096-byte pattern ceiling as count. Preserve implicit count, S2 named counts, decimal format, and shared boundary behavior. No predicates, paths, qualified names, whitespace around separators, value, additional levels or namespace-axis work. Stop after testing both boundary branches, repeated names, missing and intervening boundaries, namespace exclusion, bounds, cancellation, reuse, both replays and repository/WASM gates.

### B34 S3 complete, 2026-12-12

Lotus numbering72, numbering73 and numbering74 alone moved from FXAR0031 to exact, with three more initializations and successful executions. Selected reached 1,537/3,173 (+7 across B34). Expected-error credits stayed at 136, XML mismatches at six and execution failures at 15. Ordinary stayed byte-identical at 2,497/3,173 throughout S1–S3. All 549 runnable selected and 2,897 runnable workspace tests, repository checks, official WASM and 588 source and two report hashes passed. [Selected](evidence/b34-s03-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s03-baseline-report-2026-12-12.txt), [identity](evidence/b34-s03-run-identity-2026-12-12.json).

B34 is active at 3/30 with zero consecutive unproductive slices and no new blocker. Recheck Microsoft Sorting 77539, which still refuses a qualified child text sort key in dispatch. Compare the existing iteration guard and shared sort compiler before selecting scope. Keep axes59 and numeric conversion separate.

### B34 S4 declared, 2026-12-12

Microsoft Sorting 77539 stops at the sole my:country text sort in apply-templates. Admit one prefix-qualified direct child key with ASCII NCName components and a 4,096-byte total ceiling through the existing selected dispatch and shared sort compiler. Retain default or explicit text and static orders. Exclude numeric keys, multi-key extension, locale controls, wider paths, attributes, wildcards and changes to iteration or namespace ownership. Stop after checking expanded names and sort-local prefix binding, first child, stable ties, missing keys, sorted focus and restoration, unbound-prefix diagnostics, bounds, cancellation and reuse, repository/WASM gates and both conserved replays.

### B34 S4 complete and S5 declared, 2026-12-12

Microsoft Sorting 77539 alone moved from FXAR0031 to exact. Selected reached 1,538/3,173 (+8 across B34) with one additional initialization and execution. Ordinary stayed byte-identical at 2,497/3,173. All 551 runnable selected and 2,899 runnable workspace tests, repository gates, official WASM and 588 source and two report hashes passed. B34 at 4/30 with zero unproductive streak. [Selected](evidence/b34-s04-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s04-baseline-report-2026-12-12.txt), [identity](evidence/b34-s04-run-identity-2026-12-12.json).

Microsoft Sorting 91704 still refuses static upper-first on a numeric context sort. For a sole numeric for-each key with absent select or dot and no language, admit upper-first and lower-first through the shared numeric compiler. Preserve static order. Exclude dynamic controls, combined language controls, other keys, multiple sorts, dispatch changes and text collation changes. Stop after parity with no hint, ascending and descending, nonnumeric values, zero and equal numeric ties, exclusions, limits, cancellation and reuse, repository/WASM and both replays.

### B34 S5 complete, 2026-12-12

Microsoft Sorting 91704 and Sorting_Sort_SortOnNumbersWithAttributeCaseOrder alone moved from FXAR0031 to exact. Selected reached 1,540/3,173 (+10 across B34), with two additional initializations and successful executions. Expected-error credits remained 136, XML mismatches six and execution failures 15. Ordinary stayed byte-identical at 2,497/3,173.

The earlier numeric case-order exclusion now tests stable document order on all-NaN keys while still rejecting the combined language hint. Clippy prompted extraction of iteration-only text key eligibility. All 552 runnable selected and 2,900 runnable workspace tests, repository checks, official WASM and 588 source and two report hashes passed on the final run. [Selected](evidence/b34-s05-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s05-baseline-report-2026-12-12.txt), [identity](evidence/b34-s05-run-identity-2026-12-12.json).

B34 active at 5/30, zero consecutive unproductive slices and no open blocker. Recheck Microsoft Sorting_SortOnAttributeWithNamespacePrefix for a sole qualified numeric attribute key in dispatch. Verify shared attribute prefix resolution and numeric conversion before admission.

### B34 C01 declared, 2026-12-12

Microsoft Sorting_SortOnAttributeWithNamespacePrefix still refuses the sole numeric @test:foo key. Before admission, the shared attribute candidate path copies all attribute IDs before the first visit charge. Compare rejected qualified lookups on narrow and wide elements. Borrow the existing effective attribute slice, preserving order, visits, cancellation, diagnostics and the owned result. Exclude other axes, new accounting, and grammar changes. Stop after allocation, exact/one-less, cancellation, reuse and order tests, repository/WASM and byte-identical replays against S5. B34 remains at 5/30.

### B34 C01 closed and C02 declared, 2026-12-12

Borrowing attribute IDs lowered the measured peak on 32 and 4,096 attributes from 264 and 32,776 requested bytes to 8 bytes at both widths. Measurement covers lookup only. First and final visit rejection agreed for cancellation and exhaustion, with zero retained bytes. Exact limits and wildcard order passed. All 552 runnable selected and 2,901 runnable workspace tests, repository/WASM gates, 588 source and two report hashes passed. Both reports and refusal traces matched S5. [Selected](evidence/b34-c01-selected-report-2026-12-12.txt), [ordinary](evidence/b34-c01-baseline-report-2026-12-12.txt), [identity](evidence/b34-c01-run-identity-2026-12-12.json).

The S6 numeric attribute review also found the shared compatibility sort converts strings with a token parser that trims Unicode whitespace. [XSLT 1.0 §10](https://www.w3.org/TR/1999/REC-xslt-19991116/#sorting), [XPath 1.0 §4.4](https://www.w3.org/TR/1999/REC-xpath-19991116/#function-number) and [the sorting erratum](https://www.w3.org/1999/11/REC-xslt-19991116-errata/) require numeric string conversion and stable NaN handling. Test XML whitespace and non-XML spaces in both orders. Reuse the existing XPath 1.0 numeric string helper only for compatibility numeric key conversion. No grammar, modern conversion, comparator or collation changes. Stop after exact/one-less and cancellation checks, repository/WASM gates and both replays.

### B34 C02 closed and S6 declared, 2026-12-12

The ascending witness previously sorted the em-space suffix and nonbreaking-space prefix as numbers. The shared compatibility converter now groups both with the other NaNs in stable order, while XML whitespace still permits a number. Both directions passed with controls. All 553 runnable selected and 2,902 runnable workspace tests, repository/WASM gates, 588 source and two report hashes passed. Both reports and refusal traces stayed byte-identical to C01. [Selected](evidence/b34-c02-selected-report-2026-12-12.txt), [ordinary](evidence/b34-c02-baseline-report-2026-12-12.txt), [identity](evidence/b34-c02-run-identity-2026-12-12.json).

Microsoft Sorting_SortOnAttributeWithNamespacePrefix remains blocked at 254..303. Admit only a sole numeric @prefix:local key in apply-templates, ASCII NCName components and 4,096 bytes total, using the existing qualified path compiler and static order controls. Exclude iteration, text, multi-key, locale, wildcard, predicate and path extensions. Stop after alias and namespace discrimination, sort-local rebinding, unbound diagnostics, missing and nonnumeric keys, stable ties, sorted focus, exact/one-less limits, cancellation, reuse, both full replays and repository/WASM gates.

### B34 S6 complete and S7 declared, 2026-12-12

Microsoft Sorting_SortOnAttributeWithNamespacePrefix alone moved from FXAR0031 to exact. Selected reached 1,541/3,173 with one more initialization and successful execution. Ordinary stayed byte-identical at 2,497. All 555 runnable selected and 2,904 runnable workspace tests, repository/WASM gates, 588 source and two report hashes passed. B34 at 6/30 with zero unproductive streak. [Selected](evidence/b34-s06-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s06-baseline-report-2026-12-12.txt), [identity](evidence/b34-s06-run-identity-2026-12-12.json).

Lotus sort26 refuses a sole apply-templates text sort on name/last | primary/name/last. Admit exactly two relative paths of one to three unqualified ASCII child names each, with optional XML whitespace surrounding the separator and at most 4,096 bytes in total. Retain static orders and default or explicit text, shared union compilation and document-order selection. Exclude extra alternatives, multi-key extension, numeric sort, locale controls, attributes, qualified names, predicates, wildcard steps and iteration changes. Stop after first document-order node, branch reversal, duplicate paths, missing keys, stable ties, focus, controls, adjacent exclusions, repository/WASM and both full replays.

### B34 S7 complete, 2026-12-12

Only Lotus/sort_sort26#1 moved from unsupported initialization to exact output. Selected exact rose from 1,541 to 1,542/3,173. Initializations rose from 1,613 to 1,614 and successful executions from 1,598 to 1,599. Execution failures stayed at 15, XML mismatches at six and expected-error credits at 136. Ordinary remained byte-identical at 2,497/3,173. No regressions or provisional blockers.

All 557 focused tests, 2,906 runnable workspace tests, repository and WASM gates passed. Verified 588 source hashes and both report hashes. B34 stands at 7/30 with twelve additional exact matches and zero unproductive streak. Recheck the Lotus boolean43 refusal against shared Boolean conversion before choosing S8.

[Selected](evidence/b34-s07-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s07-baseline-report-2026-12-12.txt), [identity](evidence/b34-s07-run-identity-2026-12-12.json).

### B34 S8 scope, 2026-12-12

Lotus boolean43 refuses value-of boolean($emptyResultTreeFragTest) on a childless global. Admit a direct boolean call with one already-bound unqualified ASCII variable in selected legacy value-of, at most 4,096 bytes, through the existing shared parser and evaluator. Leave missing bindings unsupported on this route. Exclude new initializer forms, namespaced variables, nested conversions, condition changes and modern witness changes. Stop after truth and scope tests, controls and reuse, neighboring refusals, both replays and repository/WASM gates.

### B34 S8 complete, 2026-12-12

Lotus/boolean_boolean43#1 alone moved from unsupported initialization to exact output. The childless global converts to false through the shared variable effective Boolean value path. Selected exact rose from 1,542 to 1,543/3,173, initializations to 1,615 and successful executions to 1,600. Execution failures (15), XML mismatches (6) and expected-error credits (136) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. No regressions.

All 558 focused and 2,907 runnable workspace tests passed, including scope, cancellation, limits and reuse. Repository and WASM gates passed. Verified 588 source hashes and both report hashes. B34 stands at 8/30 with thirteen additional exact matches and zero unproductive streak.

Next candidate is Lotus math08, which refuses subtraction of two bound variables. Before admitting position18 or variable08, check explicit position comparisons for Boolean and node-set operands. The shared explicit path currently parses a single string as a number. This is a separate audit lead outside S8.

[Selected](evidence/b34-s08-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s08-baseline-report-2026-12-12.txt), [identity](evidence/b34-s08-run-identity-2026-12-12.json).

### B34 C03 declared, 2026-12-12

Before math08, test the existing 1 + $v path for plus-prefixed and non-XML whitespace strings. The shared decimal eligibility check accepts both. If reproduced, keep existing magnitude and unsupported lexical limits and modern arithmetic unchanged, but convert eligible legacy operands through the existing XPath 1.0 numeric string rule used for source values. Stop after lexical parity, precision and signed-zero regressions, repository/WASM verification and both replays. No subtraction or positional admission here.

### B34 C03 closed and S9 declared, 2026-12-12

The ordinary 1 + $v witness produced 3 for the string "+2" before repair. Retaining decimal eligibility and using shared XPath numeric conversion afterward gives NaN on both paths for plus and non-XML whitespace. XML whitespace and negative decimals still work. Existing unsupported and precision controls passed. All 559 focused and 2,908 runnable workspace tests, repository and WASM gates passed. Both reports were byte-identical to S8 (1,543 selected, 2,497 ordinary), with 588 source and two report hashes checked. No breadth credit.
[Selected](evidence/b34-c03-selected-report-2026-12-12.txt), [ordinary](evidence/b34-c03-baseline-report-2026-12-12.txt), [identity](evidence/b34-c03-run-identity-2026-12-12.json).

S9 targets Lotus/math_math08#1 at the second value-of. Admit one XML-whitespace-delimited subtraction of two already-bound unqualified ASCII variable references in legacy value-of up to 4,096 bytes. Use shared arithmetic lowering and evaluation, preserving runtime lexical limits. Exclude parentheses, chained arithmetic, other operators, initializer changes and unbound or qualified operands. Stop after hyphenated names, signed results, scope, lexical controls, reuse, neighboring refusals and all gates with both replays.

Independent follow-up for position18 and variable08 remains outside S9. Source review found explicit position equality collapses variables to one string in both value and sort consumers. Reproduce Boolean, multi-node and reverse proximity behavior before admitting either case. Preserve retained source owners and existing work controls.

### B34 S9 complete, 2026-12-12

Only Lotus/math_math08#1 moved from unsupported initialization to exact. Selected exact rose from 1,543 to 1,544/3,173 with 1,616 initialized and 1,601 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (136) stayed fixed. Ordinary stayed byte-identical at 2,497/3,173. No regressions. All 560 focused and 2,909 runnable workspace tests passed, as did repository and WASM gates. Verified 588 source hashes and both report hashes. B34 stands at 9/30 with fourteen additional exact matches and zero unproductive streak. Next investigate explicit position comparisons as a shared repair before any dependent admission.

[Selected](evidence/b34-s09-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s09-baseline-report-2026-12-12.txt), [identity](evidence/b34-s09-run-identity-2026-12-12.json).

### B34 C04 declared, 2026-12-12

Before position18 or variable08, reproduce the single-path explicit position() = $v and reversed equality defect in ordinary 1.0 value-of and sort. Preserve Boolean type, numeric proximity, XPath numeric conversion of strings and temporary trees, existential node-set comparison and first matching document-order result including reverse axes. Use shared typed operand and owner-aware reads with work controls. Exclude bare predicates, grouped/descendant paths, new grammar, selected admission and ownership changes. Stop after both consumers, control boundaries, reuse, repository and WASM gates and both full reports.

### B34 C04 closed and S10 declared, 2026-12-12

The ordinary witness returned no node for true(), C for a node-set containing positions 3 then 1, and xy for both associated sorts. After repair it returns A, A and yx respectively. Value and sort share typed equality, axis-relative positions and document-order selection. The scan reads retained nodes through their owner and keeps only the best matching index. Tests also cover false, the string true, temporary trees, reverse proximity, exact and one-less XPath work, cancellation and reuse. All 560 selected tests, 2,910 runnable workspace tests, repository/WASM gates, 589 source and two report hashes passed. Both reports stayed byte-identical to S9. No breadth credit.
[Selected](evidence/b34-c04-selected-report-2026-12-12.txt), [ordinary](evidence/b34-c04-baseline-report-2026-12-12.txt), [identity](evidence/b34-c04-run-identity-2026-12-12.json).

S10 targets Lotus/position_position18#1 (numeric global) and Lotus/variable_variable08#1 (local temporary tree). Admit one unqualified ASCII child name with a single explicit position equality to one unqualified ASCII variable in legacy value-of, either equality order, within 4,096 bytes. Reuse existing predicate parsing, binding validation and C04. Exclude new bare predicates, sorts, other axes, qualified names, multiple steps, other relations and initializer changes. Stop after type, scope, controls, neighboring refusal tests and all gates with both replays.

### B34 S10 complete, 2026-12-12

Only Lotus/position_position18#1 and Lotus/variable_variable08#1 moved from unsupported initialization to exact output. Selected exact rose from 1,544 to 1,546/3,173 with 1,618 initialized and 1,603 successful executions. Execution failures (15), mismatches (6) and expected-error credits (136) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. No regressions or outstanding C04 blockers.

All 561 focused and 2,911 runnable workspace tests passed, including the temporary-tree distinction between a[$n] and a[position()=$n], both operand orders, XPST0008, cancellation, exhaustion and reuse. Repository and WASM gates passed. Verified 589 source hashes and both report hashes. B34 stands at 10/30 with sixteen additional exact matches and zero unproductive streak. Re-rank remaining selected refusals before S11.

[Selected](evidence/b34-s10-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s10-baseline-report-2026-12-12.txt), [identity](evidence/b34-s10-run-identity-2026-12-12.json).

### B34 S11 declared, 2026-12-12

S10 trace ranking found six repeated first-refusal spellings among uniquely resolved value-of, for-each, apply-templates and if starts (two each). Prefer Microsoft/Variables__78116#1 and __78354#1 over namespace iteration, current(), template conditions or sorted iteration. They exercise existing grouped position lowering with a variable and parameter and require no new runtime semantics.

Admit legacy value-of (a/b)[$v]/c only, with unqualified ASCII names, a bare variable checked against existing bindings and at most 4,096 bytes. Exclude literal or explicit comparisons, nested groups, extra steps, other axes, wildcards and new bindings. Stop after grouped versus per-parent focus, typed predicate, empty suffix, scope, control, reuse and adjacent refusal tests, both replays and repository/WASM gates.

### B34 S11 complete and S12 declared, 2026-12-12

Microsoft/Variables__78116#1 and __78354#1 alone moved from unsupported to exact. Selected exact rose to 1,548/3,173, with 1,620 initialized and 1,605 successful executions. Execution failures (15), mismatches (6) and expected-error credits (136) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. All 562 focused and 2,912 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. No regressions. B34 at 11/30, +18, zero unproductive streak.
[Selected](evidence/b34-s11-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s11-baseline-report-2026-12-12.txt), [identity](evidence/b34-s11-run-identity-2026-12-12.json).

Microsoft/Sorting__77526#1 and __77569#1 both stop at for-each sorttest/numbers[@dtype = 'text']. S12 admits two relative unqualified ASCII child names with a single final named attribute equality to a simple string literal and optional XML whitespace around equals, up to 4,096 bytes. Reuse shared selection. Exclude wildcard, qualified or deeper paths, other predicates, dispatch, sort changes and any additional blockers. Stop after missing/empty attributes, focus, controls, exclusions, both replays and repository/WASM gates.

### B34 S12 complete, 2026-12-12

Microsoft/Sorting__77526#1 moved from unsupported to exact. Microsoft/Sorting__77569#1 passed the outer attribute filter but still refuses the nested apply-templates numeric context sort (XSLT18208.xsl bytes 295..336). No credit for the latter. Selected exact rose to 1,549/3,173 with 1,621 initialized and 1,606 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (136) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. No regressions or provisional blockers.

All 563 focused and 2,913 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 12/30, +19, zero unproductive streak. Inspect the newly exposed numeric context sort against the shared dispatch compiler before S13.
[Selected](evidence/b34-s12-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s12-baseline-report-2026-12-12.txt), [identity](evidence/b34-s12-run-identity-2026-12-12.json).

### B34 S13 declared, 2026-12-12

Microsoft/Sorting__77569#1 now stops at XSLT18208.xsl bytes 295..336. Admit a single numeric context sort under apply-templates, with explicit dot or its omitted-select equivalent, default or static ascending/descending order. Reuse shared sort lowering and execution. Exclude named child numeric keys, unions, multi-key changes, language, case-order, dynamic controls and any further refusal. Replace the old numeric default refusal with positive coverage and an adjacent refusal. Stop after stable NaN and numeric ties, mixed text, sorted focus and restoration, limits, cancellation, reuse, repository and WASM gates and both reports.

### B34 S13 complete and S14 declared, 2026-12-12

Only Microsoft/Sorting__77569#1 moved from unsupported to exact. Selected exact rose to 1,550/3,173 with 1,622 initialized and 1,607 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (136) stayed fixed. Ordinary stayed byte-identical at 2,497/3,173. Replaced two previous refusal expectations with positive numeric context coverage including mixed text and element ties. All 564 focused and 2,914 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 13/30, +20, zero unproductive streak. No regressions.
[Selected](evidence/b34-s13-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s13-baseline-report-2026-12-12.txt), [identity](evidence/b34-s13-run-identity-2026-12-12.json).

Lotus/axes_axes119#1 stops at bytes 392..478. S14 admits only childless select-only apply-templates with an absolute path of one to eight unqualified ASCII child names followed by /ancestor-or-self::*, up to 4,096 bytes overall. Reuse shared navigation. Exclude mode, arguments, sorting, other axes, predicates, qualified names and relative paths. Stop after duplicate ancestor elimination, document order, element-only selection, missing matches, focus restoration, controls, bounds and all gates with both replays.

### B34 S14 complete, 2026-12-12

Only Lotus/axes_axes119#1 moved from unsupported to exact. Selected exact rose to 1,551/3,173 with 1,623 initialized and 1,608 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (136) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. No regressions or provisional blockers.

All 566 focused and 2,916 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 14/30, +21, zero unproductive streak. Re-rank selected refusals for S15. The apparent doc/@* opportunity in Lotus copy61 also involves late attribute recovery, so check that contract before treating it as a simple selector gain.
[Selected](evidence/b34-s14-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s14-baseline-report-2026-12-12.txt), [identity](evidence/b34-s14-run-identity-2026-12-12.json).

### B34 S15 declared, 2026-12-12

The S14 trace ranking still has two occurrences each for namespace iteration, current-dependent conditions, named-template recursion and sorted path unions. Prefer Lotus/copy_copy61#1 at bytes 617..655 for a narrower select-only change. Existing ordinary attribute_attachment tests already pin late attribute recovery in 1.0. Admit one relative unqualified ASCII child name followed by /@* in legacy childless select-only apply-templates, at most 4,096 bytes. Reuse shared traversal, dispatch and result attachment. Exclude modes, arguments, sorting, deeper or qualified paths, new copy behavior and recovery changes. Stop after attribute focus, namespaces, missing children, early and late copy, controls, bounds and full gates with both reports.

### B34 S15 complete, 2026-12-12

Only Lotus/copy_copy61#1 moved from unsupported to exact. Selected exact rose to 1,552/3,173 with 1,624 initialized and 1,609 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (136) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Existing 1.0 attachment recovery handled the late copy. The formerly refused doc/@* now matches ordinary output and XPath node visit and XSLT instruction charges. Mode and indexed variants remain guarded.

All 569 focused and 2,919 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 15/30, +22, zero unproductive streak. No regressions or provisional blockers. For S16 inspect the shared arithmetic path for Lotus math97–99. Each starts with literal arithmetic but also uses source and variable operands, so assess the whole fixture before estimating yield.
[Selected](evidence/b34-s15-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s15-baseline-report-2026-12-12.txt), [identity](evidence/b34-s15-run-identity-2026-12-12.json).

### B34 S16 declared, 2026-12-12

Lotus/math_math97#1, math_math98#1 and math_math99#1 first refuse repeated literal arithmetic at bytes 411..458, 444..486 and 425..463 respectively. The subsequent expressions mix integer literals, named children and bound variables. Admit selected legacy value-of chains of three to eight additive terms (plus or minus), each a single operand or a two-operand product. Operands are nonnegative i32 decimal integers, unqualified ASCII child names or bound ASCII variables. Keep the 4,096-byte limit and use the shared operator splitter, compiler and runtime. Require a separator before subtraction following a name. Exclude grouping, unary signs, division, paths, predicates, new initializers or binding changes. Stop after associativity, precedence, numeric precision, name boundaries, missing nodes, bindings, controls, adjacent exclusions, both reports and repository/WASM gates.

### B34 S16 complete, 2026-12-12

Lotus math97, math98 and math99 alone moved from unsupported to exact. Selected exact rose from 1,552 to 1,555/3,173 with 1,627 initialized and 1,612 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (136) stayed fixed. Ordinary remained byte-identical at 2,497/3,173.

Shared arithmetic lowering and evaluation were unchanged. Three-term expressions previously pinned as refusals now have positive execution checks. Nine-term chains, ambiguous subtraction after digit-ending names, unbound variables and adjacent grammar remain guarded. All 570 focused and 2,920 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 16/30, +25, zero unproductive streak. No regressions or provisional blockers. Re-rank remaining selected refusals before S17 rather than extending arithmetic without a witness.

[Selected](evidence/b34-s16-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s16-baseline-report-2026-12-12.txt), [identity](evidence/b34-s16-run-identity-2026-12-12.json).

### B34 S17 declared, 2026-12-12

S16 ranking shows four repeated positive expression starts with two cases each. Microsoft Sorting 78286 and 78291 stop at sorttest/c|sorttest/a. Expected-error neighbors 78288 and 84006 have non-whitespace content before the sort. Prefer this family over namespace iteration, current-dependent comparisons and recursive argument arithmetic because shared selection, sorting and placement diagnostics already exist.

Admit only legacy for-each with a union of two relative ASCII named child paths and one sort using a union of the same shape. Reuse the existing one-to-three-step, 4,096-byte union guard independently for selection and key. Allow default or static text/number and ascending/descending. Exclude unsorted or multi-key unions, other key shapes, dynamic controls, lang, case-order, modes, predicates and dispatch changes. Stop after document order, duplicates, stable ties, first key, missing keys, focus, placement errors, control and refusal tests, repository/WASM gates and both replays. Record any expected-error movement separately.

### B34 S17 complete, 2026-12-12

All four Microsoft sorting fixtures cleared the selected FXAR0031 refusal. Cases 78286 and 78291 executed successfully but the existing host-collation policy excludes their outputs from exact comparison (three to five exclusions). Cases 78288 and 84006 now fail at initialization with XTSE0010 for misplaced sort instructions. Expected-error credits rose from 136 to 138 and uncredited nonsemantic expected errors fell from 289 to 287. No comparison or exclusion rules changed.

Selected exact stayed 1,555/3,173 with 1,629 initialized and 1,614 successful executions. Execution failures (15) and XML mismatches (6) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. All 572 focused and 2,922 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 17/30, +25 exact, zero unproductive streak because the named union blocker closed and two expected errors were confirmed. No regressions or provisional blockers. Re-rank remaining refusals for S18 without expanding collation policy.

[Selected](evidence/b34-s17-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s17-baseline-report-2026-12-12.txt), [identity](evidence/b34-s17-run-identity-2026-12-12.json).

### B34 S18 declared, 2026-12-12

S17 traces still pair namespace iteration, current-dependent comparisons and recursive template conditions. Microsoft Sorting 89762 and 89763 share a smaller selector gap across two consumers, /ROOT/node() at bytes 202..238 and 201..244. Admit one absolute unqualified ASCII element name followed by /node() within 4,096 bytes in selected legacy for-each and apply-templates. Keep existing independent instruction, sort, mode and argument restrictions. Exclude relative, deeper, wildcard or qualified parent paths, predicates, new node tests and changes to match, sort, whitespace or collation semantics. Stop after mixed children, absolute focus, missing matches, both sorted and unsorted routes, bounds, control tests, both full replays and repository/WASM gates.

### B34 S18 complete and S19 declared, 2026-12-12

Microsoft Sorting 89762 and 89763 alone moved from unsupported to exact. Selected exact rose to 1,557/3,173 with 1,631 initialized and 1,616 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. All 574 focused and 2,924 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 18/30, +27 exact, zero unproductive streak. No regressions.
[Selected](evidence/b34-s18-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s18-baseline-report-2026-12-12.txt), [identity](evidence/b34-s18-run-identity-2026-12-12.json).

S19 targets Lotus node20 and node21 at bytes 475..535 and 477..539. Admit childless legacy apply-templates with exactly parent::node() or ancestor::node() in the default or already admitted named mode. Use existing path navigation and dispatch. Exclude new modes, arguments, sorts, predicates, other axes, path composition or runtime changes. Stop after recursion to the document node, ancestor document order, empty selection at root, focus restoration, controls, neighboring refusals and full gates with both reports.

### B34 S19 complete, 2026-12-12

Only Lotus node20 and node21 moved from unsupported to exact. Selected exact rose to 1,559/3,173 with 1,633 initialized and 1,618 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Tests cover recursive parent dispatch stopping at the document, ancestor document order, caller focus restoration, mode isolation, limits and reuse. Indexed, sorted and parameterized variants remain guarded.

All 575 focused and 2,925 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 19/30, +29 exact, zero unproductive streak. No regressions or provisional blockers. Re-rank remaining dispatch refusals before S20, including the rooted attribute equality selector in Lotus select81.
[Selected](evidence/b34-s19-selected-report-2026-12-12.txt), [ordinary](evidence/b34-s19-baseline-report-2026-12-12.txt), [identity](evidence/b34-s19-run-identity-2026-12-12.json).

### B34 S20 declared, 2026-12-13

Lotus select81 first refuses dispatch at bytes 457..516. Admit only childless default-mode legacy apply-templates with an absolute two-name path filtered by the existing nested child literal attribute equality grammar, ASCII and 4,096 bytes including the slash. Preserve all argument, mode, sort and shared path checks. Exclude broader predicates, descendant text dispatch and changes to iteration or runtime. Stop once nested focus, filtering, bounds, controls and refusals pass and both profiles and repository/WASM gates have run. The two text selectors later in this fixture may still block it.

### B34 S20 complete, 2026-12-13

Both reports remained byte-identical at 1,559 selected and 2,497 ordinary exact of 3,173. Only Lotus select81 advanced from its rooted filter refusal to parent-relative text dispatch at 583..626. The named blocker closed. All 576 focused and 2,926 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 20/30, +29 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b34-s20-selected-report-2026-12-13.txt), [ordinary](evidence/b34-s20-baseline-report-2026-12-13.txt), [identity](evidence/b34-s20-run-identity-2026-12-13.json).

### B34 S21 declared, 2026-12-13

Lotus select81 now reaches ..//text() and also uses //text() in the same template. Admit these two descendant text selectors only in childless default-mode legacy select-only dispatch. Preserve shared XPath navigation and built-in templates. Exclude arguments, sorts, named modes, further steps, predicates and changes to whitespace behavior. Stop after discriminating parent/document contexts, Unicode, empty selection, controls, refusals, full replays and repository/WASM gates.

### B34 S21 complete, 2026-12-13

Only Lotus select81 moved from unsupported to exact. Selected exact rose to 1,560/3,173 with 1,634 initialized and 1,619 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. All 577 focused and 2,927 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 21/30, +30 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b34-s21-selected-report-2026-12-13.txt), [ordinary](evidence/b34-s21-baseline-report-2026-12-13.txt), [identity](evidence/b34-s21-run-identity-2026-12-13.json).

### B34 S22 declared, 2026-12-13

Lotus position71 refuses ./processing-instruction()[2] at 395..456. Admit only childless default-mode legacy select-only dispatch to ./processing-instruction() with one positive ASCII decimal u32 position within 4,096 bytes. Exclude target tests with predicates, other indices or compositions, modes, sorts, parameters and runtime changes. Stop after checking proximity among mixed nodes, absent positions, bounds, controls and adjacent refusals with both full replays and repository/WASM gates.

### B34 S22 complete, 2026-12-13

Only Lotus position71 moved from unsupported to exact. Selected exact rose to 1,561/3,173 with 1,635 initialized and 1,620 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. All 578 focused and 2,928 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 22/30, +31 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b34-s22-selected-report-2026-12-13.txt), [ordinary](evidence/b34-s22-baseline-report-2026-12-13.txt), [identity](evidence/b34-s22-run-identity-2026-12-13.json).

### B34 S23 declared, 2026-12-13

Microsoft Attributes 89435 refuses //Section/Title at bytes 347..394. Reuse the existing rooted descendant then named child shape for childless, default-mode, select-only legacy dispatch. Require two ASCII unqualified names in at most 4,096 bytes. Exclude deeper paths, qualified steps, new wildcard or predicate forms, modes, arguments, sorts and changes to DTD or matching behavior. Stop after document order, nested parents, namespace isolation, focus, empty selection, controls, bounds and exclusions with both replays and repository/WASM gates.

### B34 S23 complete, 2026-12-13

Only Microsoft Attributes 89435 moved from unsupported to exact. Selected exact rose to 1,562/3,173 with 1,636 initialized and 1,621 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. All 579 focused and 2,929 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 23/30, +32 exact, zero unproductive streak. No regression or provisional blocker. The DTD report for this case changed from a stylesheet refusal to a parsed single external source subset as dispatch admission advanced. No DTD rules changed. S24 should inspect the repeated namespace iteration and named-template condition refusals against existing ownership and guards before choosing another selector.
[Selected](evidence/b34-s23-selected-report-2026-12-13.txt), [ordinary](evidence/b34-s23-baseline-report-2026-12-13.txt), [identity](evidence/b34-s23-run-identity-2026-12-13.json).

### B34 S24 declared, 2026-12-13

S23 traces pair Lotus namespace33 (559..595) and axes59 (681..717) at namespace::* iteration. Microsoft 84047 and 84437 also share a condition but depend on recursive parameter arithmetic. Start with the existing qualified namespace focus and shared iteration semantics. Admit only the exact wildcard namespace axis in legacy for-each with literal text, xsl:text and existing simple focus value reads. Exclude new value expressions, sorting, element construction, nested instructions, predicates, named namespace selectors and changes to ownership or navigation. Stop after testing shadowing, inheritance, implicit xml, non-element focus, focus restoration, guards, controls, repository/WASM gates and both replays. Expect axes59 to stay guarded.

### B34 S24 complete, 2026-12-13

Both reports stayed byte-identical at 1,562 selected and 2,497 ordinary exact of 3,173. Neither first refusal advanced. The integration risk closed because the selected body now goes through shared qualified-path checks without calling ordinary sequence lowering. Tests cover document focus, shadowing, inheritance, position, size, string values, implicit xml and restoration. The shared namespace body guard refuses the path IR for name(.) so it remains excluded. Two old namespace wildcard refusals now check indexed selectors instead. All 580 focused and 2,930 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 24/30, +32 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b34-s24-selected-report-2026-12-13.txt), [ordinary](evidence/b34-s24-baseline-report-2026-12-13.txt), [identity](evidence/b34-s24-run-identity-2026-12-13.json).

### B34 S25 declared, 2026-12-13

Lotus namespace33 at 559..595 still refuses the exact wildcard iteration because its only value read is namespace-uri(.). Admit this explicit context argument alongside namespace-uri() for legacy selected value-of and in S24's namespace body. The shared value compiler already maps both to ContextNodeNamespaceUri. Exclude other functions or arguments, sort keys, modes, computed elements and changes to the namespace evaluator. Stop after checking namespace-node URI versus string value, element URI, both spellings, controls, exclusions, repository/WASM gates and both full replays.

### B34 S25 complete, 2026-12-13

Only Lotus namespace33 moved from unsupported to exact. Selected exact rose to 1,563/3,173 with 1,637 initialized and 1,622 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. All 581 focused and 2,931 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 25/30, +33 exact, zero unproductive streak. No regression or provisional blocker. Re-rank S26 against the named-template pair and independent refusals. Both axes59 and axes62 also require computed element names outside this read-only slice.
[Selected](evidence/b34-s25-selected-report-2026-12-13.txt), [ordinary](evidence/b34-s25-baseline-report-2026-12-13.txt), [identity](evidence/b34-s25-run-identity-2026-12-13.json).

### B34 S26 declared, 2026-12-13

Grouping S25 refusals by path shape finds six Lotus dispatch sites (axes103–107 and axes111, all starting at byte 490). They share a larger independent blocker than the two recursive-template conditions. Admit childless select-only legacy dispatch from wildcard attributes through wildcard ancestors, one unqualified ASCII child name, a positive decimal u32-indexed wildcard child, then wildcard attributes and a terminal preceding or following axis with *, node(), text(), comment() or processing-instruction(). Keep the 4,096-byte ceiling and shared path evaluation. Exclude modes, arguments, sorts, other predicates, qualified names and changes to navigation or order. Stop after order, deduplication, attribute context, per-parent position, node kinds, negative and control checks, both full replays and repository/WASM gates.

### B34 S26 complete, 2026-12-13

Lotus axes103–107 and axes111 moved from unsupported to exact. Selected exact rose by 6 to 1,569/3,173 with 1,643 initialized and 1,628 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. All 582 focused and 2,932 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 26/30, +39 exact, zero unproductive streak. No regression or provisional blocker. Independent review recommended an extra per-parent control because following-axis output from the first parent subsumes the second. Include that assertion in S27 verification.
[Selected](evidence/b34-s26-selected-report-2026-12-13.txt), [ordinary](evidence/b34-s26-baseline-report-2026-12-13.txt), [identity](evidence/b34-s26-run-identity-2026-12-13.json).

### B34 S27 declared, 2026-12-13

Lotus select45 and select51 now refuse two-arm dispatch unions at 508..589 and 529..611. Admit only legacy childless select-only dispatch with two unqualified ASCII named-child arms, each filtered by equality between a named child or its named attribute and a quoted string. Keep the shared union splitter, 4,096-byte cap, shared path evaluation, deduplication and ordering. Exclude position tests, nested predicates, extra arms, modes, parameters and sorts. Stop after overlap, order, child versus attribute, quoting, controls and neighboring exclusions, both full replays and repository/WASM gates.

### B34 S27 complete, 2026-12-13

Lotus select45 and select51 moved from unsupported to exact. Selected exact rose by 2 to 1,571/3,173 with 1,645 initialized and 1,630 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. All 583 focused and 2,933 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 27/30, +41 exact, zero unproductive streak. No regression or provisional blocker. S26 per-parent preceding-axis assertion passed.
[Selected](evidence/b34-s27-selected-report-2026-12-13.txt), [ordinary](evidence/b34-s27-baseline-report-2026-12-13.txt), [identity](evidence/b34-s27-run-identity-2026-12-13.json).

### B34 S28 declared, 2026-12-13

Lotus string138 and string139 refuse translate at 798..864 and 801..867. Admit selected legacy value-of on one unqualified ASCII child with one literal and one concat of exactly two bound ASCII NCName variables as the mapping operands, in either order, within 4,096 bytes. Reuse existing selected concat validation and shared path translation. Exclude nested paths, both operands dynamic, arbitrary arguments, additional variables, other instructions and evaluation changes. Stop after Unicode, duplicate/deletion, missing binding, guard and control tests, both full replays and repository/WASM gates.

### B34 S28 complete, 2026-12-13

Lotus string138 and string139 moved from unsupported to exact. Selected exact rose by 2 to 1,573/3,173 with 1,647 initialized and 1,632 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. All 584 focused and 2,934 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 28/30, +43 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b34-s28-selected-report-2026-12-13.txt), [ordinary](evidence/b34-s28-baseline-report-2026-12-13.txt), [identity](evidence/b34-s28-run-identity-2026-12-13.json).

### B34 S29 declared, 2026-12-13

Lotus predicate37 refuses b[not(.="")] at 578..607. Admit the exact negated empty-string context equality predicate on one ASCII unqualified child in selected legacy xsl:if, either quote style within 4,096 bytes. Keep the shared conditional and path lowerers. Exclude other literal values, deeper steps, additional predicates, choose and value-of changes. Stop after empty, missing, whitespace, mixed child, focus, control and refusal tests, both replays and repository/WASM verification.

### B34 S29 complete, 2026-12-13

Lotus predicate37 moved from unsupported to exact. Selected exact rose by 1 to 1,574/3,173 with 1,648 initialized and 1,633 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. All 585 focused and 2,935 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 29/30, +44 exact, zero unproductive streak. No regression or provisional blocker. The first Markdown link check found campaign-relative links in the workbench review draft. Moving it to the intended evidence directory and rerunning all gates resolved the failure.
[Selected](evidence/b34-s29-selected-report-2026-12-13.txt), [ordinary](evidence/b34-s29-baseline-report-2026-12-13.txt), [identity](evidence/b34-s29-run-identity-2026-12-13.json).

### B34 S30 declared, 2026-12-13

Lotus select48 refuses the dispatch union at 518..642. Extend S27 eligibility per arm only for a parenthesized child-attribute literal equality followed by and position()=1 or and position()=last(). Retain the same two-arm, length, lexical and dispatch limits. Exclude other positions, new operands, predicate chaining, sorting, modes, parameters and evaluation changes. Stop after proving original proximity, singleton deduplication, order, controls, refusals, full replays, repository/WASM gates and B34 review.

### B34 S30 complete, 2026-12-13

Lotus select48 moved from unsupported to exact. Selected exact rose by 1 to 1,575/3,173 with 1,649 initialized and 1,634 successful executions. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. All 586 focused and 2,936 runnable workspace tests, repository and WASM gates passed. Verified 589 source and two report hashes. B34 at 30/30, +45 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b34-s30-selected-report-2026-12-13.txt), [ordinary](evidence/b34-s30-baseline-report-2026-12-13.txt), [identity](evidence/b34-s30-run-identity-2026-12-13.json).
**Continue under standing maintainer authorization.** The [B34 review](evidence/b34-completion-review-2026-12-13.md) closes all thirty slices and four separate repairs. No unresolved exceptions.

## Live B35 register, 2026-12-13

Closed at 30/30 with zero consecutive unproductive slices. Opening measurements were the [selected 1,575](evidence/b34-s30-selected-report-2026-12-13.txt) and [ordinary 2,497](evidence/b34-s30-baseline-report-2026-12-13.txt) exact matches out of 3,173 from the [B34 closing replay](evidence/b34-s30-run-identity-2026-12-13.json). Review at 30/30 or the first earlier trigger.

S30 traces still pair recursive variable conditions and current-dependent comparisons. Prioritize the independent dispatch refusals in Lotus idkey56 (466..510) and copy16 (491..533). Inspect reuse of the existing literal and two-step id() iteration eligibility before declaring S1. Preserve typed-ID metadata, lookup, duplicate handling and document order. Keep variable operands, DTD admission and copy behavior outside this objective.

### B35 S1 declared, 2026-12-13

Lotus idkey56 (466..510) and copy16 (491..533) refuse literal and two-step id() dispatch. Admit childless, select-only legacy apply-templates with precisely the existing bounded id() iteration operands and explicit legacy lookup semantics regardless of local version. Reuse shared selection, typed-ID metadata and dispatch. Exclude variables, expanded paths, modes, parameters, sorts, DTD admission, copy and runtime changes. Stop after checking order, duplicate IDs in requests, missing and untyped values, position, profile isolation, limits, cancellation, exclusions, both full replays and repository/WASM gates.

### B35 S1 complete, 2026-12-13

Only Lotus copy16 and idkey56 moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing rose from 1,575 to 1,577/3,173 (+2). Initializations rose to 1,651 and successful executions to 1,636. Both sources reached existing internal-subset ID typing, raising the observed DTD set from 112 to 114 without changing DTD policy. FXAR0031 unsupported initializations fell to 1,356. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary baseline with modern preprocessing remained byte-identical at 2,497/3,173.

All 587 focused and 2,937 runnable workspace tests, repository and official WASM gates passed. Both replays conserved 3,173 terminal dispositions. Verified 589 source hashes and both report hashes. B35 at 1/30 with zero unproductive streak and no regression or provisional blocker. The S1 trace groups three qualified variable reads (Microsoft 78162 and Lotus variable25 and variable55). Check existing binding normalization and shadowing before considering them for S2. Microsoft 84435 also requires parameter passing and remains outside S1.

[Selected](evidence/b35-s01-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s01-baseline-report-2026-12-13.txt), [identity](evidence/b35-s01-run-identity-2026-12-13.json).

### B35 S2 declared, 2026-12-13

S1 still refuses Lotus variable25 (516..548), variable55 (557..589) and Microsoft Variables 78162 (374..404). Admit a whole, visible $prefix:local reference in normal legacy xsl:value-of, ASCII NCNames within 4,096 bytes. Use the existing expanded-name normalizer, selected visible bindings and shared lowering. Exclude unresolved references, forward-compatible timing, compound expressions, new declaration/argument shapes and runtime changes. Stop after alias, rebinding, shadowing, collision, boundary, diagnostic and control tests plus both full replays and repository/WASM gates.

### B35 S2 complete, 2026-12-13

Lotus variable25, variable55 and Microsoft Variables 78162 alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing rose from 1,577 to 1,580/3,173 (+3). Initializations rose to 1,654 and successful executions to 1,639. FXAR0031 unsupported initializations fell to 1,353. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary baseline with modern preprocessing remained byte-identical at 2,497/3,173.

Tests confirm same-URI aliases, prefix rebinding, distinct unqualified names, local shadowing and restoration, duplicate declaration diagnostics and the length boundary. The first test run exposed a missing instruction-limit arm in the test helper. Added that arm and reran all gates. All 588 focused and 2,938 runnable workspace tests, repository and official WASM checks passed. Both profiles conserved 3,173 terminal dispositions. Verified 589 source hashes and both report hashes. B35 at 2/30, +5 exact, zero unproductive streak. No regression or provisional blocker. Inspect Lotus variable56 at `./*` and Microsoft Miscellaneous 84002 at the mixed element/text iteration guard before selecting S3. Keep compound variable expressions and forward-compatible error timing separate.

[Selected](evidence/b35-s02-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s02-baseline-report-2026-12-13.txt), [identity](evidence/b35-s02-run-identity-2026-12-13.json).

### B35 S3 declared, 2026-12-13

Microsoft Miscellaneous 84002 stops at *|text() in for-each at bytes 630..662. Lotus variable56 also has an iteration blocker but redeclares a local variable, so keep its separate scope check intact. Admit unsorted legacy iteration over exactly wildcard element and text children in either union order, with XML whitespace around the separator within 4,096 bytes. Use shared union selection and effective child visibility. Exclude other tests, duplicate or additional arms, predicates, sorts, dispatch and changes to copy, whitespace or runtime semantics. Stop after checking order, mixed kinds, shallow copy, strip-space, focus restoration, exclusions, limits and cancellation plus both full replays and repository/WASM gates.

### B35 S3 complete, 2026-12-13

Only Microsoft Miscellaneous 84002 moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing rose to 1,581/3,173 (+1), with 1,655 initialized, 1,640 successful and 1,352 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both runs conserved 3,173 terminal dispositions. All 589 focused and 2,939 runnable workspace tests, repository and WASM gates passed. Verified 589 source hashes and both report hashes. B35 at 3/30, +6 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b35-s03-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s03-baseline-report-2026-12-13.txt), [identity](evidence/b35-s03-run-identity-2026-12-13.json).

### B35 S4 declared, 2026-12-13

Lotus variable56 still refuses ./* at bytes 595..622. Admit this exact explicit-context spelling of the existing wildcard child selection in legacy for-each, retaining all existing sort and body checks. Exclude further steps, predicates, dispatch, value expressions, shadowing changes and serialization changes. Stop after differential checks against *, empty and mixed children, effective whitespace views, focus, duplicate local diagnostics, limits, cancellation, both full replays and repository/WASM gates. The [earlier ordinary observation](../oasis-xslt10/evidence/bindings/oasis-xslt10-local-text-tree-variable-avt-shadowing-2026-09-08.md) concerns a different processor path. No exact gain assumed.

### B35 S4 complete, 2026-12-13

Only Lotus variable56 moved. A separate selected replay with -TraceFrontier FXST0017 confirms the inner $bar declaration at bytes 630..655 triggers the existing invalid duplicate-local diagnostic. FXAR0031 unsupported initializations fell from 1,352 to 1,351 and FXST0017 rose from one to two. The archive expects output. No exact or expected-error credit was awarded. The explicit wildcard selection blocker closed with no change to binding policy.

Selected legacy with strict 1.0 preprocessing stayed at 1,581/3,173 exact with 1,655 initialized, 1,640 successful executions, 15 execution failures, six XML mismatches and 138 expected-error credits. Ordinary stayed byte-identical at 2,497/3,173. All 590 focused and 2,940 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and two report hashes and all 3,173 dispositions in each replay.

B35 at 4/30, +6 exact, zero unproductive streak. No regression or provisional blocker. Re-rank independent refusals for S5. Lotus idkey58 uses a literal string variable, but shared ID selection converts variable operands to a single string. Check whether a scalar operand can be proven under shadowing before admitting any such call. Do not extend this assumption to node sets.
[Selected](evidence/b35-s04-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s04-baseline-report-2026-12-13.txt), [identity](evidence/b35-s04-run-identity-2026-12-13.json).

### B35 S5 declared, 2026-12-13

S4 still refuses Lotus namespace28 at 727..779 and position76 at 647..693. Their name reads share the first namespace position. Prefer this existing qualified-node route over idkey58 because a visible variable name alone does not prove a scalar operand, and the current variable string conversion uses only the first retained node. Admit only name(namespace::*[1]) and local-name(namespace::*[1]) in selected legacy value reads. Exclude other positions, predicates, axes, functions and changes to namespace ordering, ownership or the shared evaluator. Stop after testing implicit xml, lexical order, default binding, inherited bindings, empty selection, controls and adjacent refusals with both replays and repository/WASM gates.

### B35 S5 complete, 2026-12-13

Only Lotus namespace28 and position76 moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing rose to 1,583/3,173 (+2), with 1,657 initialized, 1,642 successful and 1,349 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved all 3,173 dispositions.

The existing qualified-node scalar lowerer handles both reads. Tests pin lexical prefix order, inherited and shadowed bindings, the default prefix, implicit xml, empty document-node selection, cancellation, budget limits and reuse. All 591 focused and 2,941 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 5/30, +8 exact, zero unproductive streak. No regression or provisional blocker.

For S6 inspect Microsoft Sorting 89751 and the remaining dispatch guards. Five Microsoft function-available() refusals warrant separate capability evidence under ADR-0025. The ordinary static list alone cannot establish selected-profile availability. Keep idkey58 guarded pending scalar binding evidence.
[Selected](evidence/b35-s05-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s05-baseline-report-2026-12-13.txt), [identity](evidence/b35-s05-run-identity-2026-12-13.json).

### B35 S6 declared, 2026-12-13

Microsoft Sorting 89749 and 89751 first refuse the iteration key and sorted dispatch respectively. Admit exactly two static text keys, `ancestor::*[child/@attribute]` followed by `@attribute`, using bounded unqualified ASCII names and the existing shared sort compiler in non-union iteration and dispatch. Preserve placement checks. Exclude other predicates, extra keys, numeric sorting, language and case controls on this pair, and changes to selection, collation or value reads. Stop at focused controls and both full replays, reporting any later refusal separately.

### B35 S6 complete, 2026-12-13

The two sorted consumers now reach `../@name` in Microsoft Sorting 89749 (350..383) and 89751 (428..461). Both S5 reports remained byte-identical at 1,583 selected and 2,497 ordinary exact out of 3,173 each. No other refusal moved. This closed the named pair blocker and earned no case credit. B35 at 6/30, +8, unproductive streak zero.

The selected guard delegates to the shared sort compiler. Focused tests cover first ancestor in document order, empty and absent attributes, secondary ranking, stable ties, negative grammar, cancellation, limits and reuse. All 592 focused and 2,942 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. No regression or provisional blocker.
[Selected](evidence/b35-s06-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s06-baseline-report-2026-12-13.txt), [identity](evidence/b35-s06-run-identity-2026-12-13.json).

### B35 S7 declared, 2026-12-13

Target the two newly visible Microsoft Sorting 89749 and 89751 value reads. Admit only `../@name` with one bounded unqualified ASCII attribute name in legacy value admission through the shared path evaluator. Exclude additional parent steps, qualified names, wildcards, filters, dispatch and sort grammar changes. Stop after focus and control tests and both conserved replays.

### B35 S7 complete, 2026-12-13

Only Microsoft Sorting 89749 and 89751 left the refusal trace. Both now compare exactly. Selected legacy with strict 1.0 preprocessing reached 1,585/3,173 (+2), with 1,659 initialized, 1,644 successful executions and 1,347 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) were unchanged. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

Shared path evaluation preserves immediate-parent focus, empty reads and namespace distinctions. Tests cover exact and one-less visit budgets, cancellation, reuse and guarded syntax. All 593 focused and 2,943 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 7/30, +10 exact, zero unproductive streak. No regression or provisional blocker.

For S8 inspect Microsoft Keys 10051, which first refuses `bookstore/book[1]` in childless dispatch. Literal key iteration already has a selected path. Check first-per-parent focus before considering further key work.
[Selected](evidence/b35-s07-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s07-baseline-report-2026-12-13.txt), [identity](evidence/b35-s07-run-identity-2026-12-13.json).

### B35 S8 declared, 2026-12-13

Microsoft Keys 10051 first refuses `bookstore/book[1]` at 258..307. Admit only two relative unqualified ASCII child names with literal [1] on the final step, within the existing 4,096-byte childless select-only dispatch guard. Keep mode, sort, arguments, further steps, other predicates and key semantics out of scope. Require first match per parent followed by combined dispatch focus, then stop after focused controls and both full replays.

### B35 S8 complete, 2026-12-13

Microsoft Keys 10051 alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,586/3,173 (+1), 1,660 initialized, 1,645 successful executions and 1,346 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

Shared dispatch filters each parent separately and combines the results in document order. Tests verify positions, last, restored focus, expanded names, byte bounds, visit limits, cancellation, reuse and excluded forms. All 594 focused and 2,944 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 8/30, +11 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b35-s08-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s08-baseline-report-2026-12-13.txt), [identity](evidence/b35-s08-run-identity-2026-12-13.json).

### B35 S9 declared, 2026-12-13

Microsoft Sorting 77982 first refuses a single Japanese child name as a text sort key at 240..267. Use the existing XML NCName validator for one unqualified child key in dispatch within 4,096 UTF-8 bytes, following the [shared path evidence](../oasis-xslt10/evidence/compatibility-and-controls/oasis-xslt10-unicode-name-tests-2026-09-20.md). Exclude changes to qualified keys, iteration, key pairs, numeric keys, language controls, collation and downstream value admission. Stop after Unicode name and control tests and both full replays.

### B35 S9 complete, 2026-12-13

Microsoft Sorting 77982 alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,587/3,173 (+1, 50.02% exact), with 1,661 initialized, 1,646 successful executions and 1,345 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

The single dispatch text key now uses the shared XML NCName validator for unqualified names. Tests cover Japanese names, accented and combining characters, namespace isolation, first matching child, stable ties, invalid names, UTF-8 byte limits, cancellation, visit budgets and reuse. Qualified keys retain the existing ASCII guard. All 595 focused and 2,945 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 9/30, +12 exact, zero unproductive streak. No regression or provisional blocker.

For S10 inspect Lotus select75 at 675..728. Check document-root dispatch from a nested focus into a named mode, including focus restoration and control limits.
[Selected](evidence/b35-s09-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s09-baseline-report-2026-12-13.txt), [identity](evidence/b35-s09-run-identity-2026-12-13.json).

### B35 S10 declared, 2026-12-13

Lotus select75 first refuses `select="/"` in a named mode at 675..728. Admit this exact root selector only with an existing unqualified named mode on childless legacy dispatch. Reuse shared location-path lowering and effective document focus. Exclude default and qualified modes, sorts, arguments, additional path grammar and document loading. Stop at nested focus, control and exclusion tests plus both conserved replays.

### B35 S10 complete, 2026-12-13

Lotus select75 alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,588/3,173 (+1), with 1,662 initialized, 1,647 successful executions and 1,344 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

The shared document-root path restores each caller after named-mode dispatch. Tests pin nested caller positions, document comments, default and qualified mode exclusions, visit limits, cancellation and reuse. All 596 focused and 2,946 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 10/30, +13 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b35-s10-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s10-baseline-report-2026-12-13.txt), [identity](evidence/b35-s10-run-identity-2026-12-13.json).

### B35 S11 declared, 2026-12-13

Lotus axes85 first refuses the rooted wildcard dispatch at 433..489. Admit a positive count test on two wildcard child steps (`count(./*/*) > 0`) under the existing childless select-only guard. Use the [shared numeric predicate](../oasis-xslt10/evidence/paths-and-focus/oasis-xslt10-relative-element-count-predicate-2026-09-20.md). Exclude other thresholds, comparisons, depths, named steps, modes and bodies. Stop at nested document focus, exclusions and control tests plus both full replays.

### B35 S11 complete, 2026-12-13

Lotus axes85 alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,589/3,173 (+1), with 1,663 initialized, 1,648 successful executions and 1,343 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

The shared count predicate selects grandparents from the document even under nested focus. Tests pin element-only traversal, namespace handling, combined positions, exclusions, cancellation, visit limits and reuse. All 597 focused and 2,947 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 11/30, +14 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b35-s11-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s11-baseline-report-2026-12-13.txt), [identity](evidence/b35-s11-run-identity-2026-12-13.json).

### B35 S12 declared, 2026-12-13

Lotus select55 first refuses a union of two literal key lookups at 610..693. Admit two such calls in childless legacy select-only dispatch within 4,096 bytes. Share the existing union lowerer across ordinary and selected compilation without deriving processor edition from local version. Exclude variable keys, nonliteral values, mixed arms, extra arms, modes, sorts and arguments. Stop after order, deduplication, literal delimiter, cache parity and control tests and both full replays.

### B35 S12 complete, 2026-12-13

Lotus select55 alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,590/3,173 (+1), with 1,664 initialized, 1,649 successful executions and 1,342 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

Both profiles now pass already split operands to one XSLT 1.0 union lowerer. Tests cover overlapping and reversed lookups, a quoted bar, duplicate and empty results, focus, cache parity, controls and rejected forms. All 599 focused and 2,949 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 12/30, +15 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b35-s12-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s12-baseline-report-2026-12-13.txt), [identity](evidence/b35-s12-run-identity-2026-12-13.json).

### B35 S13 declared, 2026-12-13

Lotus select54 first refuses `child::article|key('key1','Carmelo Montanez')` at 560..637. Admit one explicit unqualified ASCII child name and one literal key call in either order under S12's limits. Use the [existing mixed union](../oasis-xslt10/evidence/keys-and-ids/oasis-xslt10-mixed-key-apply-union-2026-09-19.md). No implicit steps, additional axes, qualified names, predicates, resource loads, variable inputs or argument/sort extensions. Stop at document order, overlap, local focus, cache parity and control checks and both full replays.

### B35 S13 complete, 2026-12-13

Lotus select54 alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,591/3,173 (+1), with 1,665 initialized, 1,650 successful executions and 1,341 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

The mixed union combines direct children of the current node with document key matches. Tests cover reversed arms, overlapping matches, empty arms, restored focus, document order, cache parity, limits, cancellation and exclusions. All 600 focused and 2,950 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 13/30, +16 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b35-s13-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s13-baseline-report-2026-12-13.txt), [identity](evidence/b35-s13-run-identity-2026-12-13.json).

For S14 inspect Microsoft Keys SortNodesetReturnedByKey at 122..170. Check a single named-attribute text sort on literal key dispatch. Preserve selected processor qualification in forward mode and keep parameters and mixed sort shapes guarded.

### B35 S14 declared, 2026-12-13

Microsoft Keys SortNodesetReturnedByKey refuses literal key dispatch at 122..170. Admit one bounded literal lookup and one static unqualified ASCII attribute text sort in select-only legacy dispatch. Use shared selection and sorting lowerers with selected eligibility in normal and forward mode. Exclude unsorted literal calls, other key arguments, modes, parameters, additional keys, numeric and dynamic sorting. Stop at stable ordering, focus, cache parity, limits, cancellation and exclusion tests plus both conserved replays.

### B35 S14 complete, 2026-12-13

Microsoft Keys SortNodesetReturnedByKey alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,592/3,173 (+1), with 1,666 initialized, 1,651 successful executions and 1,340 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

The shared invocation compiler now combines selected key and sort lowering. Tests pin lexical ordering, stable ties, absent and qualified attributes, sorted focus, cache parity, cancellation, budgets and rejected forms. All 601 focused and 2,951 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 14/30, +17 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b35-s14-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s14-baseline-report-2026-12-13.txt), [identity](evidence/b35-s14-run-identity-2026-12-13.json).

### B35 S15 declared, 2026-12-13

Lotus idkey34 refuses `key('mykey', 'Introduction')//p` at 435..490. Admit one unqualified ASCII descendant name after a literal key call in bounded legacy iteration using the [existing relative tail](../oasis-xslt10/evidence/keys-and-ids/oasis-xslt10-key-descendant-tail-2026-09-19.md). Exclude child paths, predicates, wildcards, qualified names, dynamic lookup values, dispatch and value-of changes. Stop after overlap, relative focus, cache parity, control checks and both full replays.

### B35 S15 complete, 2026-12-13

Lotus idkey34 alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,593/3,173 (+1), with 1,667 initialized, 1,652 successful executions and 1,339 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

Tests pin relative descendant focus, overlapping matches, quoted slashes, ordering, cache parity, empty results, control failures, reuse and exclusions. All 602 focused and 2,952 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 15/30, +18 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b35-s15-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s15-baseline-report-2026-12-13.txt), [identity](evidence/b35-s15-run-identity-2026-12-13.json).

### B35 S16 declared, 2026-12-13

Lotus idkey17 first refuses `key('mykey',*//title)` at 671..716. Admit a literal unqualified key name and a single wildcard-child then named-descendant value path within the existing 4,096-byte legacy iteration guard. Use [shared context-path conversion](../oasis-xslt10/evidence/keys-and-ids/oasis-xslt10-context-path-key-values-2026-09-18.md). Exclude qualified or dynamic names, other paths, predicates, nesting, tails on this form and non-iteration consumers. Stop after repeated and reversed values, changing context, ordering, controls, cache parity, exclusions and both replays.

### B35 S16 complete, 2026-12-13

Lotus idkey17 alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,594/3,173 (+1), with 1,668 initialized, 1,653 successful executions and 1,338 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

Tests pin repeated and reversed lookup values, nested string values, empty and changing caller contexts, document order, cache parity, exclusions, limits, cancellation and reuse. All 603 focused and 2,953 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 16/30, +19 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b35-s16-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s16-baseline-report-2026-12-13.txt), [identity](evidence/b35-s16-run-identity-2026-12-13.json).

### B35 S17 declared, 2026-12-13

Lotus idkey21 refuses `key('marks',key('titles', 'Expressions')/finder)` at 523..595. Admit one inner literal key lookup with one unqualified ASCII child step as the value of a literal-name outer lookup in bounded legacy iteration. Reuse the [shared nested lookup](../oasis-xslt10/evidence/keys-and-ids/oasis-xslt10-nested-key-selection-2026-09-18.md). Exclude deeper nesting, predicates, dynamic names, additional steps, descendant tails, broader value paths, dispatch and value-of changes. Stop after multiple and missing inner values, ordering, control and cache parity checks, negative cases and both full replays.

### B35 S17 complete, 2026-12-13

Lotus idkey21 alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,595/3,173 (+1), with 1,669 initialized, 1,654 successful executions and 1,337 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

The shared nested lookup consumes every matching child value. Tests cover duplicate and missing inner values, quoted slashes, nested string values, direct child scope, document order, cache parity, controls, reuse and rejection of deeper nesting. All 604 focused and 2,954 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 17/30, +20 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b35-s17-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s17-baseline-report-2026-12-13.txt), [identity](evidence/b35-s17-run-identity-2026-12-13.json).

For S18 inspect Microsoft XSLTFunctions 84421 at 248..304, a rooted value path comparing a candidate's sibling with the outer current node. Check the [existing typed predicate](../oasis-xslt10/evidence/paths-and-focus/oasis-xslt10-outer-current-parent-child-predicate-2026-09-23.md) and preserve graph-scoped legacy lowering. Lotus idkey01 has separate grouping and current-value dependencies.

### B35 S18 declared, 2026-12-13

Microsoft XSLTFunctions 84421 refuses `//PRODUCT/NAME[../ID=current()]` at 248..304. Admit a rooted descendant then child step with one parent/child equality against current() in either operand order, unqualified ASCII names and at most 4,096 bytes, under legacy value admission. Reuse the shared outer-focus predicate. Exclude arbitrary paths, qualified names, further filters, other operators and new current() consumers. Stop after focus, existential comparison, first-result, control and exclusion tests and both full replays.

### B35 S18 paused for C01 and C02, 2026-12-13

The S18 prototype passed its selected tests but did not isolate operand conversion charges. Pause admission and test the shared engine alone. C01 concerns unbounded string conversion of both sides of the parent-child/current comparison. C02 concerns same-target processing instructions entering named-element sibling positions. Reproduce independently and repair only established control and node-kind contracts. Verify both together against S17, without counting either as breadth.

C01 reproduced zero instead of eight XDM string-value node charges. C02 selected processing instructions instead of the first and last elements (`first:first;ABlast:last;`). Check the same kind constraint on plain named-element matching, descendant sibling boundaries and position-before-attribute matching. Preserve existing per-sibling visit charges, source ordering and actual PI and attribute patterns. No change to template priorities or admission.

C02 also reproduced plain element names matching attributes and PI targets. C03 emerged while testing the source descendant boundary. The relative descendant pair shortcut returned both A and B for `r//a[position()=last()]` instead of B alone. Keep the shortcut for paths without predicates. For filtered pairs require actual membership from the shared charged path evaluator in the applicable ancestor context. Check direct and nested parents. No new grammar or cache.

### B35 C01 through C03 verified and S18 resumed, 2026-12-13

The three ordinary-engine regressions initially failed. C01 now charges eight XDM string-value node visits, with seven failing and cancellation observed inside either operand. C02 excludes same-named attributes and processing instructions from the tested source element matches and sibling positions while preserving charged traversal. C03 now checks filtered descendant membership against the controlled evaluator, including nested groups. The three focused regressions, 604 selected tests, 2,956 runnable workspace tests, repository checks and official WASM build passed without S18. Both full reports were byte-identical to S17, including all 3,173 dispositions. Verified 589 source and both report hashes. No breadth or case credit. Resume S18 with its original exclusions.

[Selected](evidence/b35-c01-c03-selected-report-2026-12-13.txt), [ordinary](evidence/b35-c01-c03-baseline-report-2026-12-13.txt), [identity](evidence/b35-c01-c03-run-identity-2026-12-13.json).

### B35 S18 complete, 2026-12-13

Microsoft XSLTFunctions 84421 alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,596/3,173 (+1), with 1,670 initialized, 1,655 successful executions and 1,336 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

Tests pin both operand orders, changing outer focus, repeated sibling IDs, first-node conversion, namespace distinctions, guarded variants and work limits. All 605 focused and 2,957 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 18/30, +21 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b35-s18-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s18-baseline-report-2026-12-13.txt), [identity](evidence/b35-s18-run-identity-2026-12-13.json).

### B35 S19 declared, 2026-12-13

S18 still refuses Lotus position08 at 490..528 and position93 at 738..776 on `a[position()=4]`. Admit only standalone unqualified ASCII element patterns with positive decimal integer position equality through the existing exact named-sibling matcher under selected legacy policy. Exclude unions, qualified names, other comparisons, last(), compound predicates and new runtime behavior. Stop after testing source sibling order independently of dispatch order, parent reset, kind and namespace filtering, controls, repository and WASM gates and both full replays.

### B35 S19 complete, 2026-12-13

Lotus position08 and position93 alone moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,598/3,173 (+2), with 1,672 initialized, 1,657 successful executions and 1,334 FXAR0031 unsupported initialization failures. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both replays conserved 3,173 dispositions.

The previous item[position()=2] refusal became a positive execution test (AxC). The negative guard now checks less-than. Tests also pin reverse dispatch, parent reset, kind and namespace distinctions, unsupported unions and signed operands, exact and one-less limits, cancellation and recovery. All 606 focused and 2,959 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 19/30, +23 exact, zero unproductive streak. No regression or provisional blocker.
[Selected](evidence/b35-s19-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s19-baseline-report-2026-12-13.txt), [identity](evidence/b35-s19-run-identity-2026-12-13.json).

Recheck Lotus match10 against the latest trace before considering last-position equality separately.

### B35 S20 declared, 2026-12-13

The S19 selected replay rejects Lotus match10 at 333..381 on `letter[position()=last()]`. Admit only standalone ASCII unqualified element patterns with the shared Last sibling boundary under legacy policy. Exclude unions, earlier siblings, other predicates, qualified names and any runtime changes. Stop after source order, parent reset, unrelated kinds and namespaces, work limits, cancellation, recovery, both conserved replays and repository/WASM verification.

### B35 S20 complete, 2026-12-13

Only Lotus match10 moved from unsupported to exact. Legacy/strict reached 1,599/3,173 (+1), 1,673 initialized, 1,658 successful, 1,333 FXAR0031 refusals. Execution failures (15), mismatches (6) and expected-error credits (138) held. Ordinary remained byte-identical at 2,497. Both profiles conserved 3,173 dispositions. Built-in descent, trailing nonmatching siblings, singleton reset, exclusions, exact and one-less visit limits, cancellation and reuse passed. All 607 focused and 2,960 runnable workspace tests, repository checks and official WASM passed. Verified 589 sources and two report hashes. B35 20/30 (+24), streak zero.
[Selected](evidence/b35-s20-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s20-baseline-report-2026-12-13.txt), [identity](evidence/b35-s20-run-identity-2026-12-13.json).

### B35 C04 investigation, 2026-12-13

The Lotus match18 scout found the shared positional parser can misinterpret a bare positive integer in a conjunction as a positional restriction. Reproduce on source and temporary trees. Preserve positional meaning for separate numeric predicates and explicit position equality. Use existing Boolean attribute equality for the true numeric operand, without widening selected admission. Stop after differential controls and full verification before resuming breadth.

### B35 C04 closed, 2026-12-13

The original matcher produced `/` instead of `AC/DF`. XPath 1.0 §§2.4 and 3.4 distinguish a numeric predicate from a number used as a Boolean operand. For an already recognized positive integer in `[N and @k='x']`, lower the remaining attribute equality through the existing named Boolean matcher. Keep `[N][@k='x']`, explicit position comparisons and attribute-first ordering positional. The regression uses attribute labels to avoid an unrelated temporary-focus dot-value limitation. Ten positional tests, 607 selected tests, 2,961 runnable workspace tests, repository and official WASM checks passed. Both 3,173-case reports were byte-identical to S20. Verified all 589 source and two report hashes. No slice credit.
[Selected](evidence/b35-c04-selected-report-2026-12-13.txt), [ordinary](evidence/b35-c04-baseline-report-2026-12-13.txt), [identity](evidence/b35-c04-run-identity-2026-12-13.json).

### B35 S21 declared, 2026-12-13

C04 still refuses Lotus match17 (444..485), match18 (449..504) and match19 (447..487). Admit standalone legacy named sibling exact position and literal attribute equality via the shared typed matcher, preserving positional-first, explicit position conjunction and attribute-first filtering. Keep bare numeric conjunctions, plus signs, unions, other relations, qualified tests, and temporary dispatch expansion out. Stop after focused order, namespace, node kind, reset, exclusion and control tests, full verification, official WASM and both replays.

### B35 S21 complete, 2026-12-13

Only Lotus match17, match18 and match19 moved from unsupported to exact. Legacy/strict 1,602/3,173 (+3), 1,676 initialized, 1,661 successful, 1,330 FXAR0031 refusals. Execution failures (15), mismatches (6) and expected-error credits (138) stayed fixed. Ordinary 2,497 byte-identical. Both runs conserved 3,173 dispositions. Ordered filtering, PI and namespace exclusions, reset, unsupported variants, exact and one-less limits, cancellation and reuse passed. All 608 focused and 2,962 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and two report hashes. B35 21/30 (+27), streak zero.
[Selected](evidence/b35-s21-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s21-baseline-report-2026-12-13.txt), [identity](evidence/b35-s21-run-identity-2026-12-13.json).

### B35 C05 investigation, 2026-12-13

Reviewing Lotus match08/09 exposed unbounded owned string reads for attribute literal equality in source template matching. Check single, wildcard, paired, Boolean and ordered position/attribute comparisons. Use the existing controlled borrowed attribute access, preserving per-attribute traversal, name qualification and value semantics. Exclude numeric, variable and other node predicates. Require measured XDM charges, failure and recovery, ordinary and selected conservation and full gates before further admission.

### B35 C05 closed, 2026-12-13

A paired match consumed zero instead of two XDM string-value node charges. Single, wildcard and Boolean literal equality now reuse the charged source attribute helper used by positional matching. Paired equality still visits every attribute but borrows only relevant values through the same controlled XDM accessor, once per physical read. No allocator or speed claim. Eleven positional tests, 608 selected tests, 2,963 runnable workspace tests, repository and WASM gates passed. Checked exact/one-less, repeated names, unrelated and qualified names, empty values and reuse. Both full reports were byte-identical to S21, with 3,173 dispositions apiece. Verified 589 source and two report hashes. No slice credit.
[Selected](evidence/b35-c05-selected-report-2026-12-13.txt), [ordinary](evidence/b35-c05-baseline-report-2026-12-13.txt), [identity](evidence/b35-c05-run-identity-2026-12-13.json).

### B35 S22 declared, 2026-12-13

C05 refuses Lotus match08 at 416..465 and match09 at 429..481. Admit standalone unqualified legacy named-element patterns with exactly two literal attribute equalities (successive predicates or conjunction) through the shared ElementWithTwoAttributeValues matcher. Exclude unions, extra predicates, qualified names, new expression grammar and any change to shared execution. Stop after attribute order, missing and repeated attributes, namespaces, exclusions and controls, repository and WASM verification and both replays.

### B35 S22 complete, 2026-12-13

Only Lotus match08 and match09 moved from unsupported to exact. Legacy/strict 1,604/3,173 (+2), 1,678 initialized, 1,663 successful, 1,328 FXAR0031 refusals. Execution failures (15), mismatches (6) and expected-error credits (138) stayed fixed. Ordinary 2,497 byte-identical. Both reports conserved 3,173 dispositions. Attribute order, missing, repeated, conflicting and qualified attributes, union exclusions and shared controls passed. All 609 focused and 2,964 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and two report hashes. B35 22/30 (+29), streak zero.
[Selected](evidence/b35-s22-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s22-baseline-report-2026-12-13.txt), [identity](evidence/b35-s22-run-identity-2026-12-13.json).

### B35 S23 declared, 2026-12-13

S22 refuses Microsoft Template_MatchPatternVariation5 (243..321) and Variation6 (159..230). Admit legacy two-arm unions up to 4096 bytes over the same unqualified element with either two already eligible named sibling boundaries (exact/last) or two paired attribute predicates. Validate existing typed arms, retain ordinary priority and dispatch. No new leaf semantics, mixed names or families, position plus attribute unions, less-than predicates or longer unions. Stop after both orders, overlapping arms, singleton, exclusions, controls, repository and WASM verification and both replays.

### B35 S23 complete, 2026-12-13

Only Microsoft Template_MatchPatternVariation5 and Variation6 moved from unsupported to exact. Legacy/strict 1,606/3,173 (+2), 1,680 initialized, 1,665 successful, 1,326 FXAR0031 refusals. Execution failures (15), mismatches (6) and expected-error credits (138) stayed fixed. Ordinary 2,497 byte-identical. Both reports conserved 3,173 dispositions. Shared dispatch delivered overlapping matches once in either order. Singleton, exclusions and control tests passed. All 610 focused and 2,965 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and two report hashes. B35 23/30 (+31), streak zero.
[Selected](evidence/b35-s23-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s23-baseline-report-2026-12-13.txt), [identity](evidence/b35-s23-run-identity-2026-12-13.json).

### B35 S24 declared, 2026-12-13

S23 still refuses Microsoft Template_MatchPatternVariation4 at 106..169 on `foo[position()<2] | foo[position()=4]`. Admit the existing Before(positive integer) named sibling boundary standalone and within S23 same-name legacy pairs. Keep BeforeLast, signs, mixed names, longer unions and new runtime semantics out. Convert prior less-than refusals to positive controls and retain nearby exclusions. Stop after strict edge, parent reset, node kind, overlapping dispatch, controls, both replays and repository/WASM verification.

### B35 S24 complete, 2026-12-13

Only Microsoft Template_MatchPatternVariation4 moved from unsupported to exact. Legacy/strict 1,607/3,173 (+1), 1,681 initialized, 1,666 successful, 1,325 FXAR0031 refusals. Execution failures (15), mismatches (6) and expected-error credits (138) held. Ordinary 2,497 byte-identical. Both profiles conserved 3,173 dispositions. Replaced stale Before(2) negatives with BeforeLast and signed exclusions. Verified strict 1/2/3 bounds, parent reset, PI and namespace filtering, overlapping arms and controls. All 611 focused and 2,966 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and two report hashes. B35 24/30 (+32), streak zero.
[Selected](evidence/b35-s24-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s24-baseline-report-2026-12-13.txt), [identity](evidence/b35-s24-run-identity-2026-12-13.json).

### B35 C06 investigation, 2026-12-13

Lotus match04–07 expose another shared control gap. Source NodeStringPredicate calls unbounded string_value after the node test. Reproduce with nested text and excluded descendants. Route through the existing controlled XDM string value, preserving node-test short circuit, XPath operation charges, matching semantics and all admission guards. No new comparison grammar. Require exact and one-less budgets, clean reuse, full controls and both reports before resuming.

### B35 C06 closed, 2026-12-13

The nested witness originally consumed zero instead of six XDM string-value node visits. Source NodeStringPredicate now checks the node test first and evaluates matching nodes with invocation control. Twelve positional and literal regressions cover exact/one-less, cancellation on the last read, reuse, nested text and excluded comments/PIs. All 611 selected tests, 2,967 runnable workspace tests, repository and official WASM gates passed. Both 3,173-case reports byte-identical to S24. Verified all 589 source and two report hashes. No slice credit.
[Selected](evidence/b35-c06-selected-report-2026-12-13.txt), [ordinary](evidence/b35-c06-baseline-report-2026-12-13.txt), [identity](evidence/b35-c06-run-identity-2026-12-13.json).

### B35 S25 declared, 2026-12-13

C06 still refuses Lotus match04 (414..450), match05 (441..486), match06 (446..487) and match07 (434..471). Admit only standalone legacy unqualified named-element NodeStringPredicate with Equals, EqualsEither or NotEquals (including negated equality). Keep contains(), unions, qualified names, other node kinds and general Boolean grammar outside the change. Stop after nested string, namespace, focus, exclusion and control tests, full checks, official WASM and both replays.

### B35 S25 complete, 2026-12-13

Only Lotus match04–07 moved from unsupported to exact. Selected legacy with strict 1.0 preprocessing reached 1,611/3,173 (+4), 1,685 initialized, 1,670 successful, 1,321 FXAR0031 refusals. Execution failures (15), XML mismatches (6) and expected-error credits (138) stayed fixed. Ordinary remained byte-identical at 2,497/3,173. Both profiles conserved 3,173 dispositions. The former B32 named element exclusion now positively distinguishes element dispatch from child text. Nested strings, namespace exclusions, guarded contains and union variants, exact and one-less XDM budgets, active cancellation and reuse passed. All 612 focused and 2,968 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and both report hashes. B35 at 25/30 (+36), streak zero. No open provisional blocker.
[Selected](evidence/b35-s25-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s25-baseline-report-2026-12-13.txt), [identity](evidence/b35-s25-run-identity-2026-12-13.json).

Re-rank the S25 refusals before S26. Lotus match03 at 413..445 is a numeric attribute comparison, outside the string-literal work. Check existing edition-specific conversion semantics and accounting before considering admission.

### B35 C07 investigation, 2026-12-13

S25 Lotus match03 at 413..445 exposes the shared wildcard numeric attribute equality route. Reproduce uncharged source string access and Unicode whitespace trimming of attribute data. Use the existing controlled source attribute accessor and XML S numeric string conversion on both source and temporary trees, preserving visit and operation charges. No changes to expression grammar, numeric literals, Boolean compositions or selected admission. Stop after focused controls, full gates and both conserved replays.

### B35 C07 closed, 2026-12-13

Source and temporary numeric wildcard equality returned NS/NT rather than S/T, treating nonbreaking space like XML whitespace. Source charged zero of one required XDM value visits. Reused XML S conversion for both and controlled borrowed attribute reads for source. Fourteen matcher and 612 focused tests passed, including non-XML space, plus, exponent, namespace, one-less, cancellation and reuse. Both 3,173-case reports byte-identical to S25. Verified 589 sources, two reports, 2,970 runnable workspace tests and repository/WASM checks. No breadth credit.
[Selected](evidence/b35-c07-selected-report-2026-12-13.txt), [ordinary](evidence/b35-c07-baseline-report-2026-12-13.txt), [identity](evidence/b35-c07-run-identity-2026-12-13.json).

### B35 S26 declared, 2026-12-13

C07 still refuses Lotus match03 at 413..445 on `*[@val=4]`. Admit standalone legacy wildcard equality with one unqualified attribute and an unsigned ASCII decimal integer in the existing typed range. No signs, fractions, Boolean compositions, unions or numeric grammar changes. Stop after XML whitespace, namespace, zero, control and exclusion tests, full gates, WASM and both replays.

### B35 S26 complete, 2026-12-13

Only Lotus match03 moved from unsupported to exact. Legacy/strict 1,612/3,173 (+1), 1,686 initialized, 1,671 successful, 1,320 FXAR0031 refusals. Execution failures (15), XML mismatches (6) and expected-error credits (138) held. Ordinary 2,497 byte-identical. Both profiles conserved 3,173 dispositions. Numeric equality includes zero and XML whitespace. Replaced former zero refusals with signed exclusions. Namespace, exponent, NBSP, composition and control checks passed. All 613 focused and 2,971 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and two report hashes. B35 26/30 (+37), streak zero.
[Selected](evidence/b35-s26-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s26-baseline-report-2026-12-13.txt), [identity](evidence/b35-s26-run-identity-2026-12-13.json).

### B35 C08 investigation, 2026-12-13

S26 Lotus match20–23 still stop on sequential position predicates. Scout found name-only candidate and sibling tests in the shared source matcher. The same function also reads attributes via unbounded owned strings, with expression-token trimming for numeric data. Reproduce all three. Restrict fixes to existing sequential matcher element identity, charged borrowed attribute values and shared XML S conversion. No new admissions. Require negative controls, exact and one-less charges, cancellation and reuse, both replays and full verification.

### B35 C08 closed, 2026-12-13

The first witness returned `hit:first;AB` rather than `hit:A;B`. Check the element kind on candidate and sibling. Sequential attribute tests also returned N rather than Y and charged zero rather than one read. Use controlled borrowed values on source and XML S conversion in the shared numeric and modulo comparisons. All 16 matcher, 613 focused and 2,973 runnable workspace tests, repository and WASM checks passed. Verified 589 source and both report hashes. Both 3,173-case reports byte-identical to S26. No slice credit.
[Selected](evidence/b35-c08-selected-report-2026-12-13.txt), [ordinary](evidence/b35-c08-baseline-report-2026-12-13.txt), [identity](evidence/b35-c08-run-identity-2026-12-13.json).

### B35 S27 declared, 2026-12-13

C08 retains S26 refusals for Lotus match20 (508..573), match21 (509..588), match22 and match23 (529..602). Admit standalone named element sequential position patterns under legacy policy. Restrict to positive position modulo, then position, then optionally another position or last(). Bound numeric operands to unsigned values within i32, without signs. Exclude attribute filters, other sequences, unions and runtime changes. Require filtered-focus recomputation, parent reset, PI, exclusions, controls, verification, WASM and both full replays.

### B35 S27 complete, 2026-12-13

Only Lotus match20–23 moved from unsupported to exact. Legacy/strict 1,616/3,173 (+4), 1,690 initialized, 1,675 successful, 1,316 FXAR0031 refusals. Execution failures (15), XML mismatches (6) and expected-error credits (138) held. Ordinary 2,497 byte-identical. Both profiles conserved 3,173 dispositions. Sequential positions recompute focus with parent reset, PI and namespace distinctions, signed/zero divisor and union exclusions, controls and reuse. All 614 focused and 2,974 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and two report hashes. B35 27/30 (+41), streak zero.
[Selected](evidence/b35-s27-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s27-baseline-report-2026-12-13.txt), [identity](evidence/b35-s27-run-identity-2026-12-13.json).

### B35 S28 declared, 2026-12-13

S27 still refuses Lotus match24 (605..672), match25 (585..652), match26 (643..706). Admit three typed stages only: position modulo / attribute number / last, attribute modulo / position / last, or position modulo / position / attribute number. Keep unsigned operand bounds, positive divisors and one unqualified attribute. No general composition, unions, mixed names or executor changes. Stop after order, XML whitespace, missing and qualified attribute tests, controls, official WASM, repository checks and both full replays.

### B35 S28 complete, 2026-12-13

Only Lotus match24–26 moved from unsupported to exact. Legacy/strict 1,619/3,173 (+3), 1,693 initialized, 1,678 successful, 1,313 FXAR0031 refusals. Execution failures (15), XML mismatches (6) and expected-error credits (138) held. Ordinary 2,497 byte-identical. Both profiles conserved 3,173 dispositions. Verified attribute placement, filtered positions, missing and qualified names, XML whitespace, zero-divisor and union guards, cancellation and reuse. All 615 focused and 2,975 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and two report hashes. B35 28/30 (+44), streak zero.
[Selected](evidence/b35-s28-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s28-baseline-report-2026-12-13.txt), [identity](evidence/b35-s28-run-identity-2026-12-13.json).

### B35 S29 declared, 2026-12-13

S28 refuses Lotus match11 at 435..465 and Microsoft XSLTFunctions_TestOfIdFunction at 248..278 on id('b'). Admit a standalone literal-only XSLT 1.0 ID match up to 4096 bytes, only where the shared compiler produces that typed pattern. No path tails, unions, changes to version rules, ID typing, document-rooted cache (ADR-0013), DTD authority or acquisition. Stop after duplicate/missing tokens, untyped and typed sources, reuse across documents, guards, controls, both full replays and official verification.

### B35 S29 complete, 2026-12-13

Only Lotus match11 and Microsoft XSLTFunctions_TestOfIdFunction moved from unsupported to exact. Legacy/strict 1,621/3,173 (+2), 1,695 initialized, 1,680 successful, 1,311 FXAR0031 refusals. Execution failures (15), XML mismatches (6) and expected-error credits (138) held. Ordinary 2,497 byte-identical. Both profiles conserved 3,173 dispositions. Both reached existing internal typed-ID parsing (direct DTD frontier 114 → 116, parsed 14 → 16). Lotus idkey22 and Microsoft TestIdFuncInComplexStruct advanced to three-step ID patterns without credit. Verified typed/untyped document isolation, duplicate and missing tokens, invocation controls, exclusions and reuse. All 616 focused and 2,976 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and two report hashes. B35 29/30 (+46), streak zero.
[Selected](evidence/b35-s29-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s29-baseline-report-2026-12-13.txt), [identity](evidence/b35-s29-run-identity-2026-12-13.json).

### B35 S30 declared, 2026-12-13

S29 refuses Lotus idkey60 (525..562) on id("abc")/l1/v, Lotus idkey22 (2336..2374) and Microsoft TestIdFuncInComplexStruct (2130..2168) on id('id0')/a/a/a. Admit only two or three plain relative unqualified ASCII named child steps on the existing standalone literal-ID pattern, still within 4096 bytes. No single-step, wildcard, descendant, predicate, union, version, authority or cache changes. Stop after exact depth, namespace, duplicate ID token, scope and control checks, full verification, WASM, both corpus reports and the batch review.

### B35 S30 complete, 2026-12-13

Only Lotus idkey60 moved from unsupported to exact. Legacy/strict 1,622/3,173 (+1), 1,696 initialized, 1,681 successful, 1,310 FXAR0031 refusals. Execution failures (15), XML mismatches (6) and expected-error credits (138) held. Ordinary 2,497 byte-identical. Both profiles conserved 3,173 dispositions. Existing typed-ID parsing reached one more source (direct DTD frontier 116 → 117). Lotus idkey22 and Microsoft TestIdFuncInComplexStruct advanced to descendant ID patterns at 2597..2645 and 2391..2439 without credit. Verified depth, namespace, duplicate tokens, document order, exclusions and controls. All 617 focused and 2,977 runnable workspace tests, repository and official WASM gates passed. Verified 589 source and two report hashes. B35 30/30 (+47), streak zero.
[Selected](evidence/b35-s30-selected-report-2026-12-13.txt), [ordinary](evidence/b35-s30-baseline-report-2026-12-13.txt), [identity](evidence/b35-s30-run-identity-2026-12-13.json).

### B35 review, 2026-12-13

[Continue under standing maintainer authorization](evidence/b35-completion-review-2026-12-13.md). All 30 slices closed, +47 selected exact and identical ordinary reports. All eight independent repairs closed without corpus changes.

## Live B36 register, 2026-12-13

Completed 30/30 with zero consecutive unproductive slices. Opening measurements were the [selected 1,622](evidence/b35-s30-selected-report-2026-12-13.txt) and [ordinary 2,497](evidence/b35-s30-baseline-report-2026-12-13.txt) exact matches out of 3,173 from the [B35 closing replay](evidence/b35-s30-run-identity-2026-12-13.json). [B36 review](evidence/b36-completion-review-2026-12-14.md) completed under standing authority.

### B36 S1 declared, 2026-12-13

B35 S30 leaves Lotus idkey22 (2597..2645) and Microsoft TestIdFuncInComplexStruct (2391..2439) at id('id8')//b. Admit a single ASCII unqualified named descendant step immediately after a standalone legacy literal ID match, within the existing 4096 bytes. Reuse the same compiled lookup, charged relative evaluation and invocation membership. Exclude text(), wildcard, predicates, multistep descendants, unions and authority or version changes. Stop after nested and unrelated subtree checks, controls, both conserved replays, repository verification and official WASM.

### B36 S1 complete, 2026-12-13

Literal ID descendant patterns passed the focused direct, nested, namespace, PI, duplicate-token, document-order, outside-subtree, budget and cancellation checks. Both full reports remained byte-identical to B35 S30, 1,622 selected and 2,497 ordinary exact out of 3,173 each. No credits or disposition changes. Only two FXAR0031 refusal locations moved. Lotus idkey22 at 1226..1271 and Microsoft TestIdFuncInComplexStruct at 1020..1065 now reach `xsl:apply-templates select="id('id0')/a/b"`. This closes the named match-pattern blocker, giving a zero unproductive streak at 1/30. All 618 focused and 2,978 runnable workspace tests, repository and official WASM gates passed. Verified 589 sources, two report hashes and both terminal totals. No unresolved regression or provisional blocker.
[Selected](evidence/b36-s01-selected-report-2026-12-13.txt), [ordinary](evidence/b36-s01-baseline-report-2026-12-13.txt), [identity](evidence/b36-s01-run-identity-2026-12-13.json).

Reassess literal ID dispatch with one to three plain child steps before S2. Both fixtures subsequently contain a separate three-arm ID union. Do not infer its admission from support for a single lookup.

### B36 S2 declared, 2026-12-13

S1 still refuses Lotus idkey22 (1226..1271) and Microsoft TestIdFuncInComplexStruct (1020..1065) on id('id0')/a/b. Admit one literal ID call followed by one to three ASCII unqualified child names in legacy select-only, childless apply-templates. Use the existing ID dispatch lowering. Exclude unions, descendant and attribute tails, nonliteral IDs, modes, sorts, arguments and iteration. Stop at the next refusal after control, ordering, typed-ID and guard checks, repository and WASM verification and both full reports.

### B36 S2 complete, 2026-12-13

Both 3,173-case reports remained byte-identical, selected 1,622 and ordinary 2,497 exact. The literal-ID child dispatch blocker closed. Only Lotus idkey22 and Microsoft TestIdFuncInComplexStruct moved, reaching a three-arm ID union. No credits or disposition changes. Verified ordering, duplicate IDs, one to three named steps, exclusions and controls. All 619 focused and 2,979 runnable workspace tests, repository and official WASM gates passed. Verified 589 sources and both report hashes. B36 2/30, unproductive streak zero.
[Selected](evidence/b36-s02-selected-report-2026-12-13.txt), [ordinary](evidence/b36-s02-baseline-report-2026-12-13.txt), [identity](evidence/b36-s02-run-identity-2026-12-13.json).

### B36 S3 declared, 2026-12-13

S2 leaves Lotus idkey22 (1793..1863) and Microsoft TestIdFuncInComplexStruct (1587..1657) at id('id2')/a | id('id5') | id('id15')/a. Admit exactly three standalone literal ID arms with zero or one named child per arm and at most 4096 bytes, under childless select-only legacy dispatch. Reuse the shared quote-aware splitter, union compiler, charged document order and deduplication. No general unions, key/ID mixtures, sort, mode, variables, argument or iteration changes. Stop after order, overlapping nodes, quoted pipe, guards, controls, repository checks, WASM and both replays.

### B36 S3 complete, 2026-12-13

Microsoft XSLTFunctions_TestIdFuncInComplexStruct moved from unsupported to exact. Lotus idkey22 moved from unsupported to XML mismatch. Selected legacy/strict 1,623/3,173 (+1), 1,698 initialized, 1,683 successful, 1,308 FXAR0031 refusals. DTD frontier 117 → 119, internal parses 17 → 19. XML mismatches 6 → 7, execution failures 15, expected-error credits 138. Ordinary byte-identical at 2,497. Both conserved 3,173 dispositions. Verified three-way union order, duplicates, quoted pipes, guards and controls. All 620 focused and 2,980 runnable workspace tests, repository and official WASM checks passed. Verified 589 source and both report hashes. B36 3/30 (+1), streak zero.

Reproduce the [ADR-0023](../../ADR/ADR-0023-compilation-scoped-stylesheet-preprocessing-profiles.md) disagreement with `scripts/measure-oasis-xslt10.ps1 -TraceCase 'Lotus/idkey_idkey22#1'` for baseline/modern, baseline/strict-xslt10 and selected-legacy/strict-xslt10 via -ProcessorProfile and -PreprocessingProfile. Both strict comparison traces had identical actual strings. The baseline modern trace retained ten additional two-space lines after comments before apply-templates. Removing only these separators in a diagnostic comparison gave the strict string exactly. The ID values and ordering agree. No change to archival expectations or comparator, no Lotus credit.
[Selected](evidence/b36-s03-selected-report-2026-12-13.txt), [ordinary](evidence/b36-s03-baseline-report-2026-12-13.txt), [identity](evidence/b36-s03-run-identity-2026-12-13.json).

### B36 S4 declared, 2026-12-13

S3 Lotus idkey35 (651..704) and Microsoft XSLTFunctions_KeyFuncTestDescendantsNodeset (489..542) fail on key('mykey','Introduction')//p. Admit only typed standalone legacy static key patterns up to 4096 bytes with one unqualified named descendant, reusing literal key-tail eligibility, qualified shared matching and invocation-local key state. No bare, child-only, predicate, union, declaration or lookup semantics changes. Stop after nested, namespace, unrelated subtree, isolation and control tests, WASM, repository gates and both profiles.

### B36 S4 complete, 2026-12-13

Only Lotus idkey35 and Microsoft XSLTFunctions_KeyFuncTestDescendantsNodeset moved from unsupported to exact. Selected legacy/strict 1,625/3,173 (+2), 1,700 initialized, 1,685 successful and 1,306 FXAR0031 refusals. Execution failures (15), XML mismatches (7) and expected-error credits (138) held. Ordinary byte-identical at 2,497. Both reports conserved 3,173 dispositions. Nested keys, quoted slashes, namespace and subtree scope, reuse across documents, controls and exclusions passed. All 621 focused and 2,981 runnable workspace tests, repository and official WASM checks passed. Verified 589 sources and both report hashes. B36 4/30 (+3), streak zero. No unresolved regression or provisional blocker.
[Selected](evidence/b36-s04-selected-report-2026-12-13.txt), [ordinary](evidence/b36-s04-baseline-report-2026-12-13.txt), [identity](evidence/b36-s04-run-identity-2026-12-13.json).

Re-rank the S4 trace before S5. Inspect Lotus idkey03 (690..743) for the separate static key child pattern. Keep ID text patterns in idkey40/41 distinct from text dispatch.

### B36 S5 declared, 2026-12-13

S4 Lotus idkey03 at 690..743 uses key('mykey', 'Introduction')/p alongside bare literal key patterns. Admit these two standalone legacy pattern shapes only via existing static typed lookup and named-tail eligibility, bounded to 4096 bytes. Keep predicates, unions, longer paths, dispatch, declarations and key ownership unchanged. Stop after direct versus nested selection, bare ownership, namespace, isolation, guard and control tests, both full replays and repository/WASM checks.

### B36 S5 complete, 2026-12-13

Static key pattern admission moved Lotus idkey03 to dispatch (401..463) and Microsoft Keys 91836, 91859 and 91860 to later guards. No added or removed refusals. Both 3,173-case reports byte-identical to S4, selected legacy/strict 1,625 exact, ordinary 2,497. Direct versus nested paths, bare indexed roots, namespace, isolation and controls passed. All 621 focused and 2,981 runnable workspace tests, repository gates and official WASM passed. Verified 589 sources and both reports. B36 5/30 (+3), streak zero because the named pattern blocker closed.
[Selected](evidence/b36-s05-selected-report-2026-12-13.txt), [ordinary](evidence/b36-s05-baseline-report-2026-12-13.txt), [identity](evidence/b36-s05-run-identity-2026-12-13.json).

### B36 C01 investigation, 2026-12-13

Pause breadth. Source template selection for homogeneous element unions compares names without checking node kind. Test same-named attributes against element unions and the related local and namespace wildcard arms. Repair only reproduced kind violations with existing element tests, retaining charging, priorities, dispatch, grammar and ownership. Stop after focused control, full repository, WASM and dual corpus verification.

### B36 C01 closed, 2026-12-13

All three ordinary dispatch probes returned EEEE instead of aaEE before repair. Element path alternatives now use is_named_element after the same visit charge. Local and namespace wildcards check element kind before expanded name. Same-named attributes now use their attribute rule. Direct and two-step unions, both wildcard forms, cancellation, exact and one-less limits and recovery passed. All 624 focused and 2,984 runnable workspace tests, repository and official WASM gates passed. Both 3,173-case reports byte-identical to S5 (selected 1,625, ordinary 2,497), no refusal movement. Verified 589 sources and both reports. Repair only, B36 stays at 5/30, streak zero.
[Selected](evidence/b36-c01-selected-report-2026-12-13.txt), [ordinary](evidence/b36-c01-baseline-report-2026-12-13.txt), [identity](evidence/b36-c01-run-identity-2026-12-13.json).

### B36 S6 declared, 2026-12-13

Lotus idkey03 (401..463) and Microsoft Keys 91836 (205..257) refuse childless apply-templates dispatch on literal key lookups. Admit legacy select-only bare and one unqualified named child forms up to 4096 bytes through shared typed lookup. Preserve sorted and positional paths. Exclude new predicates, modes, parameters, descendant tails, declarations and ownership changes. Stop after focus, cached/uncached, bounds and control tests, dual corpus, repository and WASM gates.

### B36 S6 complete, 2026-12-13

Lotus idkey03 now exact. Microsoft Keys 91836 advanced to FXXM0002 (4 to 5), independently traced to DtdUnsupported on 91836.xml at 0..457, external identifiers denied. No DTD changes or credit. Selected legacy/strict 1,626/3,173 (+1), 1,701 initialized, 1,686 successful, 1,304 FXAR0031 refusals. Execution failures 15, XML mismatches 7, expected-error credits 138 unchanged. Ordinary byte-identical at 2,497/3,173. Order, focus, cached/uncached, guards and controls passed. All 624 focused and 2,984 runnable workspace tests, repository and official WASM checks passed. Both reports and 589 source hashes verified. B36 6/30 (+4), streak zero.
[Selected](evidence/b36-s06-selected-report-2026-12-13.txt), [ordinary](evidence/b36-s06-baseline-report-2026-12-13.txt), [identity](evidence/b36-s06-run-identity-2026-12-13.json).

### B36 S7 declared, 2026-12-13

Lotus idkey40 (545..584) and idkey41 (552..592) refuse id('literal')/text() and id('literal')//text() patterns. Admit one unfiltered typed child text step with either separator on the existing bounded literal ID pattern route. Exclude unions, named path extensions, predicates, dispatch changes and DTD changes. Stop after direct, nested, unrelated, untyped, control and guard tests plus repository, WASM and both full reports.

### B36 S7 complete, 2026-12-13

Only Lotus idkey40 and idkey41 moved to later dispatch guards. Both 3,173-case reports byte-identical to S6, selected 1,626 and ordinary 2,497 exact. Direct versus descendant typed ID text, untyped reuse, controls and exclusions passed. All 625 focused and 2,985 runnable workspace tests, repository and official WASM checks passed. Verified 589 sources and both reports. B36 7/30 (+4), streak zero because the ID pattern blocker closed.
[Selected](evidence/b36-s07-selected-report-2026-12-13.txt), [ordinary](evidence/b36-s07-baseline-report-2026-12-13.txt), [identity](evidence/b36-s07-run-identity-2026-12-13.json).

### B36 S8 declared, 2026-12-13

Lotus idkey40 (437..482) and idkey41 (444..489) refuse doc/a//text(). Admit only legacy childless select-only dispatch of two relative unqualified ASCII child names then //text() within 4096 bytes. Reuse shared path and dispatch semantics. Exclude modes, predicates, parameters, unions, broader tests and ownership changes. Stop after order, focus restoration, namespace, empty, negative and control tests plus both reports, repository and WASM.

### B36 S8 complete, 2026-12-13

Lotus idkey40 and idkey41 alone advanced to exact. Both typed ID sources parsed with existing bounded DTD semantics. Selected legacy/strict 1,628/3,173 (+2), 1,703 initialized, 1,688 successful, 1,302 FXAR0031 refusals. Execution failures 15, XML mismatches 7 and expected-error credits 138 unchanged. Ordinary byte-identical at 2,497/3,173. Nested focus, empty sets, namespace, order and exclusions passed. All 626 focused and 2,986 runnable workspace tests, repository and official WASM gates passed. Verified 589 sources and both reports. B36 8/30 (+6), streak zero.
[Selected](evidence/b36-s08-selected-report-2026-12-13.txt), [ordinary](evidence/b36-s08-baseline-report-2026-12-13.txt), [identity](evidence/b36-s08-run-identity-2026-12-13.json).

### B36 S9 declared, 2026-12-13

Lotus idkey45 (386..442), 46 (338..403), 47 (340..405) and 48 (364..429) refuse key declaration matches Level1 | Level2 with optional third Level3. Admit two or three unqualified ASCII element names in a match union, maximum 4096 bytes, through the shared matcher verified in C01. Preserve the existing single-name and use guards. No new paths, predicates, attribute arms, namespaces, template patterns or cache changes. Stop after duplicate, namespace, order, cached/uncached, controls and exclusion tests, both full profiles and repository/WASM verification.

### B36 S9 complete, 2026-12-13

Lotus idkey46 now exact. Lotus idkey45, 47 and 48 moved to guarded predicate or multistep key match patterns. Selected legacy/strict 1,629/3,173 (+1), 1,704 initialized, 1,689 successful, 1,301 FXAR0031 refusals, 15 execution failures, 7 mismatches and 138 expected-error credits. Ordinary byte-identical at 2,497/3,173. Duplicate arms, namespace, ordering, cached/uncached, bounds and exclusion tests passed. All 627 focused and 2,987 runnable workspace tests, repository and official WASM checks passed. Verified 589 sources and both reports. B36 9/30 (+7), streak zero.
[Selected](evidence/b36-s09-selected-report-2026-12-13.txt), [ordinary](evidence/b36-s09-baseline-report-2026-12-13.txt), [identity](evidence/b36-s09-run-identity-2026-12-13.json).

### B36 S10 declared, 2026-12-13

Lotus numbering51 at 779..815 and Microsoft Output_MethodEqualsHtmlWithoutIndentSet and Output_UseLiteralResultElementHead at 749..775 and 733..759 refuse level="any" with implicit count, absent from and omitted or static decimal format. Admit that form only via the existing number compiler and charged traversal under ADR-0025. Keep explicit count/from, value combinations, multiple levels, dynamic formats and serializer changes out. Stop after cross-subtree, expanded-name, attribute, format, cancellation, budget, reuse and exclusion tests plus both full reports and repository/WASM gates.

### B36 S10 complete, 2026-12-13

Lotus numbering51 and Microsoft Number 84681 became exact. Microsoft Output_MethodEqualsHtmlWithoutIndentSet and Output_UseLiteralResultElementHead executed with unusable reference results (15 to 17), no credit. Selected legacy/strict 1,631/3,173 (+2), 1,708 initialized, 1,693 successful, 1,297 FXAR0031 refusals. Execution failures 15, XML mismatches 7 and expected-error credits 138 unchanged. Ordinary byte-identical at 2,497/3,173. Expanded names across subtrees, E23 attribute self, decimal padding, controls and reuse passed. All 628 focused and 2,988 runnable workspace tests, repository and official WASM gates passed. Verified 589 sources and both reports. B36 10/30 (+9), streak zero.
[Selected](evidence/b36-s10-selected-report-2026-12-13.txt), [ordinary](evidence/b36-s10-baseline-report-2026-12-13.txt), [identity](evidence/b36-s10-run-identity-2026-12-13.json).

### B36 S11 declared, 2026-12-13

Lotus numbering04 (1012..1066), 18 (899..953) and 67 (916..963) refuse level="any" with implicit count and from="chapter" or "b|d". Reuse existing selected_number_names for from only, with the same namespace, size and format restrictions, and shared E23 traversal. Exclude explicit count, value combinations, new pattern grammar, format or reset semantics. Stop after absent, preceding non-ancestor, repeated, namespaced and self boundaries, control and exclusion tests plus both reports, repository and WASM.

### B36 S11 complete, 2026-12-13

Only Lotus numbering04, numbering18 and numbering67 moved from unsupported to exact. Selected legacy/strict 1,634/3,173 (+3), 1,711 initialized, 1,696 successful, 1,294 FXAR0031 refusals. Execution failures 15, XML mismatches 7 and expected-error credits 138 unchanged. Ordinary byte-identical at 2,497/3,173. Corrected the new self-reset test to retain punctuation per the [empty list decision](../oasis-xslt10/evidence/numbers/oasis-xslt10-empty-any-number-list-2026-09-07.md) and B33 C07. No formatter change. All 629 focused and 2,989 runnable workspace tests, repository and official WASM checks passed. Verified 589 sources and both reports. B36 11/30 (+12), streak zero.
[Selected](evidence/b36-s11-selected-report-2026-12-13.txt), [ordinary](evidence/b36-s11-baseline-report-2026-12-13.txt), [identity](evidence/b36-s11-run-identity-2026-12-13.json).

### B36 S12 declared, 2026-12-13

Lotus numbering05, 29, 49, 61, 68 and 69 refuse level="any" with named count or count unions, with or without a named from boundary. Share the existing selected_number_names guard for both pattern attributes with identical namespace and decimal format restrictions. No new pattern grammar, multiple numbering, explicit value, formatting or shared traversal changes. Stop after empty, overlapping, duplicate, namespaced, budget and cancellation tests and both full reports, repository and WASM.

### B36 S12 complete, 2026-12-13

Lotus numbering05 now exact. Lotus numbering29, 49, 61, 68, 69 and 83 moved from unsupported to XML mismatch, the last four with doubt metadata. Replayed both profiles with -TraceCase Lotus/numbering_numbering. For each of the six, the actual strings are identical across profiles. Comparing just the out elements after CRLF normalization for diagnosis, the archive alone has zero digits at 1, 12, 6, 20, 13 and 23 positions respectively. This is the established B33 C07 E23 empty-list difference. No comparator or expected-output changes, no credit.

Selected legacy/strict 1,635/3,173 (+1), 1,718 initialized, 1,703 successful, 1,287 FXAR0031 refusals. XML mismatches 7 to 13, execution failures 15 and expected-error credits 138 unchanged. Ordinary byte-identical at 2,497/3,173. Overlap, duplicate count arms, namespaces, empty lists and controls passed. All 630 focused and 2,990 runnable workspace tests, repository and official WASM checks passed. Verified 589 sources and both reports. B36 12/30 (+13), streak zero. No open correctness or architectural blocker.
[Selected](evidence/b36-s12-selected-report-2026-12-13.txt), [ordinary](evidence/b36-s12-baseline-report-2026-12-13.txt), [identity](evidence/b36-s12-run-identity-2026-12-13.json).

Re-rank S12 before S13. Inspect Microsoft Number_ValueAsNodesetTest1, Number_ValueAsNodesetTest2 and Number_ValueAsEmptyNodeset at 269..307. Check shared conversion and failure timing before considering admission. No scope declared yet.

### B36 C02 compatibility review before S13, 2026-12-14

**Decision needed.** The three Microsoft Number_ValueAsNodesetTest1, Number_ValueAsNodesetTest2 and Number_ValueAsEmptyNodeset stylesheets at 269..307 all number the current note with `value="."` and `format="(1) "`. The selected legacy/strict profile refuses these with FXAR0031. The second fixture is numeric. The first and third both contain nonnumeric note strings despite the last case's name. A single admission guard would expose the same conversion for all three.

The [shared executor](../../../crates/fastxslt/src/runtime/number_executor.rs) retains a lexical override for NaN and treats finite values below half as formattable. Its context conversion also accepts Rust floating-point spellings outside the XPath 1.0 grammar. The [September lexical recovery evidence](../oasis-xslt10/evidence/numbers/oasis-xslt10-number-value-lexical-recovery-2026-09-23.md) and [discretionary disposition](../oasis-xslt10/evidence/compatibility-and-controls/oasis-xslt10-discretionary-numbering-policy-2026-09-26.md) deliberately preserve nonnumeric input. The [below-half decision](../oasis-xslt10/evidence/accounting-and-oracles/oasis-xslt10-number-below-half-recovery-reference-2026-09-28.md) already calls for numeric string recovery.

[XSLT 1.0 §7.7](https://www.w3.org/TR/1999/REC-xslt-19991116/#number) as corrected by [E24](https://www.w3.org/1999/11/REC-xslt-19991116-errata/) permits signaling an error for NaN, infinity and numbers below 0.5. Recovery instead inserts the converted number's XPath string without number formatting. [XPath 1.0 §4.4](https://www.w3.org/TR/1999/REC-xpath-19991116/#function-number) and [§4.2](https://www.w3.org/TR/1999/REC-xpath-19991116/#function-string) imply NaN for nonnumeric text and the string `NaN` on recovery. No later-edition rule is needed.

**Recommendation.** Under [ADR-0025](../../ADR/ADR-0025-compilation-graph-scoped-processor-edition-policy.md#resolving-ambiguity-in-the-selected-edition), approve replacing the established legacy pass-through with E24 recovery across shared XSLT 1.0 numbering. Preserve modern behavior. Test invalid and empty strings, XPath lexical limits, negative zero, below-half and half, infinity, error timing, controls and reuse. Retain raw expectations and separately account for any lost exact matches. Signaling is the other standards option. Pending disposition keep the guard. No S13 declaration, counter change or repair credit.

**Checks.** Replayed both 3,173-case CD04 reports using `./scripts/measure-oasis-xslt10.ps1 -TraceCase Microsoft/Number_` with ordinary defaults and again with `-ProcessorProfile selected-legacy -PreprocessingProfile strict-xslt10`. Both report bodies were byte-identical to S12. Ordinary output includes the original note twice (number then value-of) for nonnumeric notes. Microsoft Number_NaNOrInvalidValue also preserves `1ab`. These three ordinary exact matches are at risk. All three existing focused release tests passed with `cargo test --release -p fastxslt --all-features --lib -- xslt10_number_applies_bounded_decimal_format_tokens xslt10_number_value_converts_the_first_selected_node modern_number_value_retains_formatted_non_number_oracle`. No Rust, corpus, comparator or build changes.

### B36 C02 authorized, 2026-12-14

Maintainer selected E24 numeric recovery across the shared legacy number instruction, accepting archival divergence. Supersede the September pass-through, preserve modern behavior, limits and qualification. Verify the independent boundary failures before repair, then run focused tests, both unchanged reports, repository and WASM gates before starting S13. No breadth credit.

### B36 C02 closed, 2026-12-14

Legacy explicit values now use XPath 1.0 string-to-number rules, recover the converted number's string before format resolution on E24 errors and otherwise use the shared XPath round operation. No change to the modern format-first route, implicit numbering, graph policy or comparison rules. The previous executor reproduced lexical pass-through and formatted zero, negatives and sub-half values. The focused legacy literal, variable, context, path and arithmetic tests now cover these alongside infinities, signed zero, invalid and empty values, XML whitespace and half ties. The modern formatted NaN control passed.

Ordinary fell from 2,497 to 2,493 exact out of 3,173. All four became visible mismatches (23 to 27). These are intentional standards-driven divergences. Microsoft Number_NaNOrInvalidValue emits NaN instead of 1ab. Number_ValueAsNodesetTest1 and Number_ValueAsEmptyNodeset emit NaN instead of repeating each nonnumeric note. All three have doubts metadata. Lotus numbering17's Roman format would enclose its first computed zero. The corrected output starts with 0aaa instead of (0) aaa. Comparing the traced out elements after newline normalization confirmed that this was the sole difference. No exclusions or archive changes. Reproduce with ordinary -TraceCase Microsoft/Number_ and -TraceCase numbering17.

Selected legacy/strict byte-identical to S12 at 1,635/3,173. Verified 589 source and both report hashes, 630 focused tests, 2,991 runnable workspace tests, repository gates and official WASM. Repair only, 12/30, streak zero.
[Selected](evidence/b36-c02-selected-report-2026-12-14.txt), [ordinary](evidence/b36-c02-baseline-report-2026-12-14.txt), [identity](evidence/b36-c02-run-identity-2026-12-14.json).

### B36 S13 declared, 2026-12-14

Microsoft Number_ValueAsNodesetTest1, Number_ValueAsNodesetTest2 and Number_ValueAsEmptyNodeset at 269..307 refuse the context item as xsl:number value. Admit only the exact dot spelling and existing optional static decimal format via the shared legacy number instruction. Keep path, variable, arithmetic, grouping, count, level, from and dynamic format additions outside this guard. Stop after mixed and empty element values, nonnumeric recovery, rounding, budget, cancellation, reuse and negative tests plus repository, official WASM and both full replays.

### B36 S13 complete, 2026-12-14

Only the three named Microsoft cases advanced. Number_ValueAsNodesetTest2 now matches exactly. Number_ValueAsNodesetTest1 and Number_ValueAsEmptyNodeset execute with E24 NaN output and remain visible doubts-annotated mismatches. Selected and ordinary actual traces agree for all three. No earlier selected exact match lost. Mixed content, empty strings, decimal rounding, lexical recovery, cancellation, reuse, exact and one-less limits and exclusions passed.

Selected legacy/strict 1,636/3,173 (+1), 1,721 initialized, 1,706 successful, 1,284 FXAR0031 refusals, 15 execution failures, 15 XML mismatches (up two), 138 expected-error credits. Ordinary byte-identical to C02 at 2,493/3,173. Verified 589 source and both report hashes. All 631 focused and 2,992 runnable workspace tests, repository and official WASM checks passed. B36 13/30 (+14 selected), streak zero, no open blocker.
[Selected](evidence/b36-s13-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s13-baseline-report-2026-12-14.txt), [identity](evidence/b36-s13-run-identity-2026-12-14.json).

Re-rank the S13 trace before declaring S14. Keep other value expressions outside the dot guard.

### B36 S14 declared, 2026-12-14

S13 Lotus numbering54–56, 64, 75, 76, 84 and Microsoft Number__84682 refuse multiple-level numbering. Admit legacy level="multiple" only with format omitted or "1", optionally the existing named count/from grammar and namespace restrictions. Reuse shared lineage and sibling traversal. No value, new patterns, punctuation, locale or grouping. Stop after ancestor order, sibling rank, absent/self boundaries, namespace, emptiness, exclusions and control tests, both full reports, repository and WASM.

### B36 S14 complete, 2026-12-14

Only Lotus numbering54–56, 64, 75, 76, 84 and Microsoft Number__84682 moved from unsupported to exact. Selected legacy/strict 1,644/3,173 (+8), 1,729 initialized, 1,714 successful and 1,276 FXAR0031 refusals. Execution failures 15, XML mismatches 15, expected-error credits 138 unchanged. Ordinary byte-identical at 2,493/3,173. Ancestor order, omitted and named counts, boundaries, focus, controls and exclusions passed. Verified 589 sources and both report hashes, 632 focused and 2,993 runnable workspace tests, repository and official WASM. B36 14/30 (+22), streak zero.
[Selected](evidence/b36-s14-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s14-baseline-report-2026-12-14.txt), [identity](evidence/b36-s14-run-identity-2026-12-14.json).

### B36 S15 declared, 2026-12-14

Lotus numbering27, 30, 65 and 77 refuse multiple-level format sequences with two to five decimal 1 tokens separated by single + or - characters. Admit only those internal separators via the shared format plan, preserving existing pattern eligibility. Exclude prefix/suffix punctuation, padding, new counts, grouping, locale, other levels and dynamic formats. Stop after separator order, shorter/longer lists, empty lineage, guards, controls, dual corpus, repository and WASM checks.

### B36 S15 complete, 2026-12-14

Only Lotus numbering27, 30, 65 and 77 moved from unsupported to exact. Selected legacy/strict 1,648/3,173 (+4), 1,733 initialized, 1,718 successful, 1,272 FXAR0031 refusals. Execution failures 15, XML mismatches 15 and expected-error credits 138 unchanged. Ordinary byte-identical at 2,493/3,173. Empty, shorter and longer lineages, separator repetition, controls and exclusions passed. Verified 589 sources and both reports, 633 focused and 2,994 runnable workspace tests, repository and official WASM. B36 15/30 (+26), streak zero.
[Selected](evidence/b36-s15-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s15-baseline-report-2026-12-14.txt), [identity](evidence/b36-s15-run-identity-2026-12-14.json).

### B36 S16 declared, 2026-12-14

Lotus numbering21, 22, 59, 60, 70 and 71 refuse count="note[@flag='yes']". Admit one unqualified child with one unqualified literal attribute equality for explicit single or any, ASCII up to 4096 bytes via existing value admission. Exclude slash and pipe even in strings, unions, multiple, implicit level, new from patterns and format changes. Stop after missing, empty, unrelated namespace, sibling rank, boundary, cancellation, limits, exclusion tests, both profiles and repository/WASM verification.

### B36 S16 complete, 2026-12-14

Lotus numbering22, 59, 60, 70 and 71 now exact. Lotus numbering21 became a doubts-annotated mismatch. Both profiles returned identical comparison traces. After newline normalization the only content difference was () versus archived (0) before fff, the established E23 empty-list difference. No credit. Selected legacy/strict 1,653/3,173 (+5), 1,739 initialized, 1,724 successful and 1,266 FXAR0031 refusals. Execution failures 15, XML mismatches 16 (+1), expected-error credits 138. Ordinary byte-identical at 2,493/3,173. Verified 589 sources and both reports, 634 focused and 2,995 runnable workspace tests, repository and official WASM. B36 16/30 (+31), streak zero.
[Selected](evidence/b36-s16-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s16-baseline-report-2026-12-14.txt), [identity](evidence/b36-s16-run-identity-2026-12-14.json).

### B36 S17 declared, 2026-12-14

Lotus conflictres26–28 and 34 stop at explicit priorities 0.1 and -0.1. Admit signed-i32 or omitted whole plus one to three decimal digits only for selected LegacyNormal with the existing shared XPath 1.0 priority reader. Preserve the exact-quarter guard across versions. No exponent, leading plus, trailing dot, new forward-version eligibility, pattern, ranking or tie changes. Stop after default priority, ordered decimal, equivalent lexical ties, controls, forward exclusions and both corpus, repository and WASM gates.

### B36 S17 complete, 2026-12-14

Lotus conflictres26–28, 34 and Microsoft ConflictResolution 77872, 77875–77878 and Namespace 77983 became exact. Microsoft ConflictResolution 77879 executed with unusable reference (17 to 18), 77881 reached unsupported template match FXST1005. Neither credited. Eight further ConflictResolution refusals moved within FXAR0031 (77623, 77626, 77833, 77870, 77871, 77874, 77882, 84476). Selected legacy/strict 1,663/3,173 (+10), 1,750 initialized, 1,735 successful and 1,254 FXAR0031 refusals. Execution failures 15, XML mismatches 16, expected-error credits 138 unchanged. Ordinary byte-identical at 2,493/3,173. Default and ordered priorities, equivalent-spelling ties in both directions and forward exclusions passed. Verified 589 sources, both reports, 635 focused and 2,996 runnable workspace tests, repository and official WASM. B36 17/30 (+41), streak zero.
[Selected](evidence/b36-s17-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s17-baseline-report-2026-12-14.txt), [identity](evidence/b36-s17-run-identity-2026-12-14.json).

### B36 S18 declared, 2026-12-14

Microsoft ConflictResolution 84478 (187..225) refuses priority="1." and the same stylesheet uses "-1.". Admit a trailing decimal point after an existing signed i32 whole without leading plus inside the 4096-byte decimal guard. Exact in both numeric readers. Keep digitless forms, exponent and range extensions out. Stop after tie, order, guard, control and version tests plus repository, WASM and both full reports.

### B36 S18 complete, 2026-12-14

Only Microsoft ConflictResolution 84478 moved from unsupported to exact. Selected legacy/strict 1,664/3,173 (+1), 1,751 initialized, 1,736 successful, 1,253 FXAR0031 refusals. Execution failures 15, XML mismatches 16, expected-error credits 138 unchanged. Ordinary byte-identical at 2,493/3,173. Signed order, ties, invalid and overrange exclusions and controls passed. Verified 589 sources, both reports, 635 focused and 2,996 runnable workspace tests, repository and official WASM. B36 18/30 (+42), streak zero.
[Selected](evidence/b36-s18-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s18-baseline-report-2026-12-14.txt), [identity](evidence/b36-s18-run-identity-2026-12-14.json).

### B36 S19 declared, 2026-12-14

Lotus copy44 (623..662), copy47 (658..696) and copy48 (696..739) refuse two-arm child name unions in copy-of. Admit exactly two ASCII child QNames with at least one bound prefix, at most 4096 bytes, using shared CopyOfPathUnion lowering and normalization. No attribute or namespace axes, unbound prefixes, wildcard, predicates, additional arms, document access, default namespace policy or result ownership changes. Stop after prefix aliases, ordering, exclusion, controls, refusal tests, repository, WASM and both reports.

### B36 S19 complete, 2026-12-14

Only Lotus copy44, copy47 and copy48 moved from unsupported to exact. Selected legacy/strict 1,667/3,173 (+3), 1,754 initialized, 1,739 successful, 1,250 FXAR0031 refusals. Execution failures 15, XML mismatches 16 and expected-error credits 138 unchanged. Ordinary byte-identical at 2,493/3,173. Alias deduplication, source order, copied namespaces despite prefix exclusions, limits, cancellation, reuse and exclusions passed. Verified 589 sources, both reports, 636 focused and 2,997 runnable workspace tests, repository and official WASM. B36 19/30 (+45), streak zero.
[Selected](evidence/b36-s19-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s19-baseline-report-2026-12-14.txt), [identity](evidence/b36-s19-run-identity-2026-12-14.json).

### B36 S20 declared, 2026-12-14

Lotus namespace139 (665..696) refuses copy-of select="doc/s:a". Admit only a relative unqualified child followed by one prefixed child with a known binding, ASCII and 4096 bytes maximum. Reuse S19 prefix proof and shared qualified path lowering. Exclude leading slash, extra depth, standalone qualified names, predicates, attributes, new unions or namespace construction. Stop after depth, expanded name, prefix exclusion, control and refusal tests and full dual corpus, repository and WASM.

### B36 S20 complete, 2026-12-14

Only Lotus namespace139 moved from FXAR0031 to exact. Selected legacy/strict 1,668/3,173 (+1), 1,755 initialized, 1,740 successful, 1,249 FXAR0031 refusals. Execution failures 15, XML mismatches 16 and expected-error credits 138 unchanged. Ordinary byte-identical at 2,493/3,173. Expanded names, depth, prefix exclusion, refusal, cancellation, reuse and limits passed. Verified 589 sources, both reports, 636 focused and 2,997 runnable workspace tests, repository and official WASM. B36 20/30 (+46), streak zero. Re-rank remaining refusals before S21.
[Selected](evidence/b36-s20-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s20-baseline-report-2026-12-14.txt), [identity](evidence/b36-s20-run-identity-2026-12-14.json).

### B36 S21 declared, 2026-12-14

Microsoft ConflictResolution 77621 and 77802 and BVT bvt076 stop at explicit priority fractions up to 15 digits. Extend S17 only through 15 fractional digits under the same LegacyNormal and shared binary64 reader proof. Retain existing exact quarters, whole-part and lexical restrictions. Exclude new patterns, ranking changes, exponents and forward-mode widening. Stop after near-half ordering, close priorities, binary64 ties, boundary refusals, controls, both full replays, repository and WASM gates.

### B36 S21 complete, 2026-12-14

Microsoft BVT bvt076 and ConflictResolution 77621, 77802 and 77833 became exact. Refusals advanced for 77847, 77871 and 84476. Selected legacy/strict 1,672/3,173 (+4), 1,759 initialized, 1,744 successful, 1,245 FXAR0031 refusals. Failures, mismatches and credits unchanged. Ordinary byte-identical at 2,493/3,173. Three previous refusal tests moved the newly admitted spellings to legacy ordering and forward refusal controls. All 636 focused and 2,997 runnable workspace tests, repository and WASM passed. Verified 589 sources and both reports. B36 21/30 (+50), streak zero.
[Selected](evidence/b36-s21-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s21-baseline-report-2026-12-14.txt), [identity](evidence/b36-s21-run-identity-2026-12-14.json).

### B36 C03 investigation before S22, 2026-12-14

Lotus match30–32 contain mixed child and descendant patterns. Shared relative path fallback ascends a fixed number of edges even for descendant separators. Reproduce first on ordinary source trees. If confirmed, repair predicate-free relative three-name patterns with one or two descendant separators under standing authority. Preserve effective owner, charge visited parents, test adjacency, variable gaps, repeated ancestors, name discrimination, control and recovery. No predicates, temporary paths, default changes or selected expansion. Stop after direct tests, repository, WASM and both full reports.

### B36 C03 closed, 2026-12-14

The ordinary regression for a/b//c produced NNNNNNN instead of YYYNNNN. The source matcher now walks effective parents once for unfiltered relative three-name paths with descendant gaps, charging each visit. It retains only a middle-match flag and can retry farther matching ancestors. Direct, deep, repeated, namespaced and PI controls, exact and one-less limits, cancellation and reuse passed. Both reports and refusal traces unchanged at 1,672 selected and 2,493 ordinary. Verified 589 sources, both reports, 636 selected and 2,998 runnable workspace tests, repository and WASM. No breadth credit. [Selected](evidence/b36-c03-selected-report-2026-12-14.txt), [ordinary](evidence/b36-c03-baseline-report-2026-12-14.txt), [identity](evidence/b36-c03-run-identity-2026-12-14.json).

### B36 S22 declared, 2026-12-14

Lotus match30, match31 and match32 fail at doc/l1//v3. Admit standalone selected legacy relative match patterns with exactly three unqualified ASCII names, child or descendant separators, optional explicit child:: on steps two and three and at most 4096 bytes. Preserve prior plain paths. No new unions, predicates, wildcards, qualified names, roots or other axes. Use the shared matcher after C03. Stop after depth, axis, default priority, refusal, control, both full reports, repository and WASM checks.

### B36 S22 complete, 2026-12-14

Only Lotus match30, match31 and match32 became exact. Selected legacy/strict 1,675/3,173 (+3), 1,762 initialized, 1,747 successful, 1,242 FXAR0031 refusals. No changes to failures, mismatches or credits. Ordinary byte-identical at 2,493/3,173. Explicit child axes, variable gaps, priority, exclusions and controls passed with 637 focused and 2,999 runnable workspace tests, repository, WASM, 589 source and two report hashes. B36 22/30 (+53), streak zero.
[Selected](evidence/b36-s22-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s22-baseline-report-2026-12-14.txt), [identity](evidence/b36-s22-run-identity-2026-12-14.json).

### B36 S23 declared, 2026-12-14

Lotus numbering11, 80, 81, 94 and 95 stop at grouping attributes. Allow static grouping on any-level implicit count with a single unqualified from name and explicit unpadded decimal 1 token, optional ASCII space/punctuation affixes, single-digit 1–9 size and/or one ASCII punctuation/space separator. No braces, padding, dynamic values, lang, explicit counts or other levels. Pin complete and ignored incomplete pairs, resets, limits, cancellation and reuse before both corpus, repository and WASM gates.

ADR-0004 review. The 2,937-line matched integration file mixes instruction routing and number eligibility. Extract the latter into a private sibling alongside selected sorting. Leave the integer proof also used by selection with its parent, and keep format compilation and execution shared. Isolate the new format tests from the 1,894-line conversion and numbering test file.

### B36 S23 scope check, 2026-12-14

Independent review found that the inherited is_ascii_ncname helper delegates to XML NCName validation, which includes Unicode. Pin ASCII explicitly for the new S22 three-name guard and the S23 grouped from name. Keep existing name acceptance elsewhere unchanged. Test both refusals and verify the corrected source through all gates before closing S23. No new breadth credit.

### B36 S23 complete, 2026-12-14

Only Lotus numbering11, 80, 81, 94 and 95 became exact. Selected legacy/strict 1,680/3,173 (+5), 1,767 initialized, 1,752 successful, 1,237 FXAR0031 refusals. Ordinary byte-identical at 2,493/3,173. No other disposition changes. Explicit ASCII exclusions preserved both report hashes. Number eligibility now has one private entry, shared compilation and execution unchanged. Complete and lone grouping attributes, chapter resets, exclusions, cancellation, limits and reuse passed. Verified 591 sources and two reports, 638 focused and 3,000 runnable workspace tests, repository and WASM. B36 23/30 (+58), streak zero.
[Selected](evidence/b36-s23-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s23-baseline-report-2026-12-14.txt), [identity](evidence/b36-s23-run-identity-2026-12-14.json).

### B36 S24 declared, 2026-12-14

Lotus numbering12 and 13 refuse (A) and (I) with trailing spaces at 871..925 and 874..928. Admit one static uppercase A or I token with optional ASCII punctuation/space affixes up to 64 bytes only for level any, implicit count and a single unqualified ASCII from name. Exclude other levels, braces, lowercase, multi-token formats, grouping, explicit count, lang and letter-value. Reuse shared format compilation and execution. Stop after alphabetic rollover, Roman subtraction, reset, empty list, refusal, controls and full dual corpus, repository and WASM gates.

### B36 S24 complete, 2026-12-14

Only Lotus numbering12 and 13 became exact. Selected legacy/strict 1,682/3,173 (+2), 1,769 initialized, 1,754 successful and 1,235 FXAR0031 refusals. Execution failures 15, XML mismatches 16 and expected-error credits 138 unchanged. Ordinary byte-identical at 2,493/3,173. Alphabetic rollover, Roman subtraction, reset, empty-list punctuation, exclusions and controls passed. Verified 591 sources and two reports, 639 focused and 3,001 runnable workspace tests, repository and WASM. B36 24/30 (+60), streak zero. Re-rank S24 before S25, including Lotus numbering57 and its two-step count pattern.
[Selected](evidence/b36-s24-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s24-baseline-report-2026-12-14.txt), [identity](evidence/b36-s24-run-identity-2026-12-14.json).

### B36 S25 declared, 2026-12-14

Lotus numbering57 (810..872) refuses count="chapter/note". Admit only level multiple, no from, omitted format or plain 1, and two ASCII unqualified names separated by a single child edge within 4096 bytes. Reuse shared ChildOf lowering and parent visits. No other levels, descendants, unions, predicates, affixes, namespaced patterns or grouping. Stop after parent, sibling and nested lineage, exclusions, controls, full dual replay, repository and WASM gates.

### B36 S25 complete, 2026-12-14

Lotus numbering57 alone became exact. Selected legacy/strict 1,683/3,173 (+1), 1,770 initialized, 1,755 successful, 1,234 FXAR0031 refusals. No changes to failures, mismatches or credits. Ordinary byte-identical at 2,493/3,173. Parent, sibling, nested lineage, namespaces, PI, guard and control tests passed. Verified 591 sources and both reports, 640 focused and 3,002 runnable workspace tests, repository and WASM. B36 25/30 (+61), streak zero.
[Selected](evidence/b36-s25-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s25-baseline-report-2026-12-14.txt), [identity](evidence/b36-s25-run-identity-2026-12-14.json).

### B36 S26 declared, 2026-12-14

Microsoft ConflictResolution 77847/77870 and 77871/84476 refuse //my:* and //@dt:*. Admit only document-rooted namespace wildcards with one bound ASCII prefix within 4096 bytes, as the sole attribute of an empty selected legacy apply-templates. Use shared qualified selection. No new modes, arguments, axes, relative paths, predicates, unions or unbound names. Stop after alias, rebinding, source order, wrong namespace, node kind, root from nested focus, exclusions and control tests, both full reports, repository and WASM.

### B36 S26 complete, 2026-12-14

Microsoft ConflictResolution 77847, 77871 and 84476 became exact. 77870 progressed to another FXAR0031 at 1455..1496. Selected legacy/strict 1,686/3,173 (+3), 1,773 initialized, 1,758 successful, 1,231 FXAR0031 refusals. Ordinary byte-identical at 2,493/3,173. No changes to failures, mismatches or credits. Alias, local rebinding, root and nested selection, node kind, source order, refusals and control tests passed. Verified 591 sources and both reports, 641 focused and 3,003 runnable workspace tests, repository and WASM. B36 26/30 (+64), streak zero.
[Selected](evidence/b36-s26-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s26-baseline-report-2026-12-14.txt), [identity](evidence/b36-s26-run-identity-2026-12-14.json).

### B36 S27 declared, 2026-12-14

Lotus modes06/07/16, Microsoft bvt053 and Modes 78341 stop on prefixed modes. Admit one bound ASCII QName within 4096 bytes under selected legacy on matched-only rules and childless apply-templates with omitted select, dot or one/two unqualified ASCII child steps. No new root dispatch, named templates, mode lists, special names, arguments, sorting, selector grammar or unbound prefixes. Keep shared expanded mode identity. Stop after alias, rebinding, unprefixed collision, priority, built-in traversal, exclusions, controls and both full reports, repository and WASM.

### B36 S27 complete, 2026-12-14

All five targeted modes cases became exact. Selected legacy/strict 1,691/3,173 (+5), 1,778 initialized, 1,763 successful, 1,226 FXAR0031 refusals. Ordinary byte-identical at 2,493/3,173. No other disposition changes. The earlier refusal test bound p and q to the same namespace. It now proves alias dispatch and separately refuses an absent prefix. Rebinding, priority, built-in traversal, exclusions and controls passed. Verified 591 sources and both reports, 642 focused and 3,004 runnable workspace tests, repository and WASM. B36 27/30 (+69), streak zero.
[Selected](evidence/b36-s27-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s27-baseline-report-2026-12-14.txt), [identity](evidence/b36-s27-run-identity-2026-12-14.json).

### B36 S28 declared, 2026-12-14

Lotus numbering52 and 58 (794..868 and 796..872) stop at sibling position modulo counts. Admit explicit single or multiple, no from, format omitted or plain 1, one ASCII NCName with a single position() mod D = R predicate within 4096 bytes. Require whitespace-separated tokens, one nonzero divisor digit and one remainder digit. Keep exact positions, any level, implicit level, variables, unions and further predicates guarded. Reuse shared pattern lowering and sibling visits. Stop after namespace and node-kind noise, odd/even and zero remainder, reset, exclusions, limit/cancel/reuse tests and dual corpus, repository and WASM.

### B36 S28 complete, 2026-12-14

Only Lotus numbering52 and 58 became exact. Selected legacy/strict 1,693/3,173 (+2), 1,780 initialized, 1,765 successful and 1,224 FXAR0031 refusals. Ordinary byte-identical at 2,493/3,173. No other disposition changes. Single and multiple modulo counts, sibling noise, reset, exclusions and controls passed. Verified 591 sources and two reports, 643 focused and 3,005 runnable workspace tests, repository and WASM. B36 28/30 (+71), streak zero.
[Selected](evidence/b36-s28-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s28-baseline-report-2026-12-14.txt), [identity](evidence/b36-s28-run-identity-2026-12-14.json).

### B36 C04 investigation before S29, 2026-12-14

Lotus numbering79 needs an unquoted child name as the number value. The shared number compiler tries Rust floating-point parsing before legacy child selection. Test bare NaN, inf and Infinity against quoted literals, numeric content, first-node order and absent nodes. If reproduced, repair only bare NCName handling in the existing XPath 1.0 number-value path. Keep quoted values, modern behavior, E24 recovery, arithmetic, control and profile admission unchanged. Stop after focused before/after evidence, both full replays, repository and WASM. No breadth credit.

### B36 C04 closed, 2026-12-14

[XPath 1.0 abbreviated syntax](https://www.w3.org/TR/1999/REC-xpath-19991116/#path-abbrev) and [lexical rules](https://www.w3.org/TR/1999/REC-xpath-19991116/#exprlex) distinguish child names from numeric literals. The ordinary test returned five NaNs before repair. Bare NaN, inf and Infinity now read the first matching child's numeric content and produce (03), 4 and 5. Quoted Infinity and absent NAN still recover to NaN. Rust float spellings no longer supersede legacy NCNames in this instruction. Modern handling unchanged. Both reports and refusal traces identical, 1,693 selected and 2,493 ordinary. Verified 591 sources, two reports, focused regression, 643 selected and 3,006 runnable workspace tests, repository and WASM. [Selected](evidence/b36-c04-selected-report-2026-12-14.txt), [ordinary](evidence/b36-c04-baseline-report-2026-12-14.txt), [identity](evidence/b36-c04-run-identity-2026-12-14.json).

### B36 S29 declared, 2026-12-14

Lotus numbering79 (1188..1232) refuses the child value wiseguy. Admit one unqualified ASCII child NCName within 4096 bytes in selected LegacyNormal with the shared XPath 1.0 reader and no effective XPath default namespace. Keep existing optional static decimal format only. No new forward, variable, multi-step, attribute, predicate, level or count forms. Preserve the discretionary comparator classification. Stop after first-node order, string-value, E24 recovery, C04, refusal, control and dual replay, repository and WASM checks.

### B36 S29 complete, 2026-12-14

Lotus numbering79 now executes and reaches the existing discretionary numbering exclusion. No exact credit. Selected legacy/strict 1,693/3,173 (+0), 1,781 initialized, 1,766 successful and 1,223 FXAR0031 refusals. Ordinary byte-identical at 2,493/3,173. No other disposition changes. First-node order, descendant text, E24, C04, exclusions, exact/one-less work, cancellation and reuse passed. The dispatcher uses a private import to keep the version-qualified call within Clippy limits. Verified 591 sources and two reports, 644 focused and 3,007 runnable workspace tests, repository and WASM. B36 29/30 (+71), streak zero because the named child-value blocker closed.
[Selected](evidence/b36-s29-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s29-baseline-report-2026-12-14.txt), [identity](evidence/b36-s29-run-identity-2026-12-14.json).

### B36 S30 declared, 2026-12-14

Lotus numbering07 (1095..1149) refuses the two-token format A-1 followed by a space. In the existing ungrouped any-level implicit-count single-name from branch, admit exactly two static tokens drawn from A, I and 1 separated by one ASCII punctuation or space, with existing affix and 64-byte restrictions. Exclude braces, padding, longer token lists, lowercase, grouping and all other levels. Shared formatting owns first-token and empty-list semantics. Stop after ordering, separator omission, punctuation, reset, exclusions, controls, both full reports, repository, WASM and batch review.

### B36 S30 complete, 2026-12-14

Lotus numbering07 alone became exact. Selected legacy/strict 1,694/3,173 (+1), 1,782 initialized, 1,767 successful and 1,222 FXAR0031 refusals. Ordinary byte-identical at 2,493/3,173. No other disposition changes. First-token selection, affix retention, reset, empty-list, refusal and control tests passed. Verified 591 sources and two reports, 645 focused and 3,008 runnable workspace tests, repository and WASM. B36 30/30 (+72), streak zero.
[Selected](evidence/b36-s30-selected-report-2026-12-14.txt), [ordinary](evidence/b36-s30-baseline-report-2026-12-14.txt), [identity](evidence/b36-s30-run-identity-2026-12-14.json).

## Live B37 register, 2026-12-14

Closed at 30/30 with zero consecutive unproductive slices. [B37 review](evidence/b37-completion-review-2026-12-15.md) recorded Continue under standing maintainer authorization. [B36 review](evidence/b36-completion-review-2026-12-14.md) recorded Continue under standing maintainer authorization. Opening [selected 1,694](evidence/b36-s30-selected-report-2026-12-14.txt) and [ordinary 2,493](evidence/b36-s30-baseline-report-2026-12-14.txt) exact matches out of 3,173 from the [closing identity](evidence/b36-s30-run-identity-2026-12-14.json).

### B37 S1 declared, 2026-12-14

Lotus numbering32 (1261..1324) refuses format A.a+a. Admit two to five alphabetic A or a tokens separated by single dots, pluses or minuses for multiple-level numbering with an existing named count or name union, no from and no outer affixes. No implicit count, mixed token classes, child counts, grouping, language, new separators or dynamic formats. Stop after first and final token order, separator reuse, empty lineage, exclusions, cancellation, exact and one-less controls, both corpus reports, repository and WASM.

### B37 S1 complete, 2026-12-14

Lotus numbering32 alone became exact. Selected legacy/strict 1,695/3,173 (+1), 1,783 initialized, 1,768 successful, 1,221 FXAR0031 refusals. Ordinary byte-identical at 2,493/3,173. No other disposition changes. Token case and order, separator reuse, empty lineage, exclusions, cancellation, limits and reuse passed. Verified 591 source and two report hashes, 646 focused and 3,009 runnable workspace tests, repository and official WASM. B37 1/30 (+1), streak zero. Re-rank before S2. Check empty-lineage punctuation behavior against the selected edition before considering outer affixes for multiple numbering.
[Selected](evidence/b37-s01-selected-report-2026-12-14.txt), [ordinary](evidence/b37-s01-baseline-report-2026-12-14.txt), [identity](evidence/b37-s01-run-identity-2026-12-14.json).

### B37 C01 investigation before S2, 2026-12-14

Lotus numbering31 and related multiple-level formats start with an empty lineage. Compare the September empty-list decision against the corrected Recommendation and measure a scratch-only alternative that retains outer punctuation for empty single and multiple lists in XSLT 1.0 compatibility mode. Keep value recovery, any-level behavior, modern behavior, admission, fixtures, exclusions and comparison rules fixed. Stop at an identified disposition delta for each profile and a compatibility recommendation. No breadth credit or production change.

### B37 C01 compatibility review, 2026-12-14

[Isolated comparison and standards assessment](evidence/b37-c01-empty-list-affixes-2026-12-14.md). Recommend superseding the September empty-list decision under ADR-0025. The trial changed only Lotus exact outputs to mismatches, selected 1,695 → 1,693 and ordinary 2,493 → 2,472. Both selected cases are also in the ordinary set. The live engine and S1 reports remain unchanged. Disposition needed before S2. Keep both Microsoft exclusions uncredited pending separate review.

### B37 C01 authorized, 2026-12-14

Maintainer accepted the measured losses and superseded September's empty-list suppression under ADR-0025. Route empty positional lists to the common formatter across levels, including dynamic formats. Keep selection, pattern matching, E24, comparison and fixture dispositions unchanged. Verify the approved deltas before S2.

### B37 C01 closed, 2026-12-14

[Verification and intentional divergences](evidence/b37-c01-empty-list-affixes-2026-12-14.md). Selected 1,693/3,173 (−2), ordinary 2,472/3,173 (−21). Both reports match the approved experiment. No other disposition changes. Repair only, 1/30, streak zero.

### B37 S2 declared, 2026-12-14

Microsoft Keys__91858 (1308..1353) and Lotus idkey29 (347..395) refuse direct text indexing. Admit only literal text() use on an existing simple unqualified element match and unqualified key name. Reuse shared indexing. No unions with text(), descendant paths, predicates, attribute tails on lookup, new names or new cache ownership. Stop after direct versus descendant, coalescing, deduplication, document order, effective whitespace, uncached parity, controls, both replays, workspace and WASM.

### B37 S2 complete, 2026-12-14

Microsoft Keys__91858 alone became exact, including its existing bounded internal-subset source path. Selected 1,694/3,173 (+1), 1,784 initialized, 1,769 successful, 1,220 unsupported FXAR0031. Lotus idkey29 advanced to 437..497. Ordinary byte-identical at 2,472. Direct text, coalescing, repeated values, order, whitespace, exclusions, uncached parity, cancellation, limits and reuse passed. Verified 591 sources, two reports, 648 focused and 3,012 runnable workspace tests, repository and WASM. 2/30, zero streak.
[Selected](evidence/b37-s02-selected-report-2026-12-14.txt), [ordinary](evidence/b37-s02-baseline-report-2026-12-14.txt), [identity](evidence/b37-s02-run-identity-2026-12-14.json).

### B37 S3 declared, 2026-12-14

Lotus idkey29 (437..497) now refuses a literal key lookup followed by /@title. Admit one terminal unqualified ASCII attribute in the existing literal key value path only. No positioned calls, wildcards, qualified names, computed arguments, extra steps, dispatch, construction or index changes. Stop after missing-first-attribute and document-order tests, cached and uncached parity, no match, exclusions, controls, both replays, workspace and WASM.

### B37 S3 complete, 2026-12-14

Lotus idkey29 alone became exact. Selected legacy/strict 1,695/3,173 (+1), 1,785 initialized, 1,770 successful, 1,219 unsupported FXAR0031. Ordinary byte-identical at 2,472. No other disposition changes. First present attribute, document order, missing attributes, no match, exclusions, uncached parity, cancellation, limits and reuse passed. Verified 591 sources, two reports, 649 focused and 3,013 runnable workspace tests, repository and WASM. 3/30, zero streak. B37 breadth +3, C01 −2 selected and −21 ordinary. The selected total equals S1 with two different exact cases.
[Selected](evidence/b37-s03-selected-report-2026-12-14.txt), [ordinary](evidence/b37-s03-baseline-report-2026-12-14.txt), [identity](evidence/b37-s03-run-identity-2026-12-14.json).

### B37 S4 declared, 2026-12-14

Re-ranked S3 refusals. Of 95 non-error xsl:element starts, Lotus namespace39 (438..489), 55 (766..874), 98 (449..531) and peers use a static prefixed name with explicit nonempty namespace. Admit only legacy-selected ASCII prefix:local up to 4,096 bytes with an explicit static nonempty nonreserved namespace. No dynamic URI or name expansion, reserved prefixes, missing override, attribute sets, direct attribute construction, changes to namespace ownership or modern admission. Reuse shared computed element lowering. Stop after bound/rebound/unbound lexical prefix tests across declared versions, parity, controls, refusals, both reports, repository and WASM.

### B37 S4 complete, 2026-12-14

Selected legacy/strict 1,720/3,173 (+25), 1,811 initialized, 1,796 successful, 1,193 unsupported FXAR0031. Lotus namespace39, 55, 56, 58, 59, 63, 65, 66, 74, 81–84, 86, 87, 90, 96, 98–100 and 120–124 became exact. Microsoft Elements__78362 reached its existing unusable-reference exclusion (18 → 19), no credit. Ordinary byte-identical at 2,472. No new mismatches or losses. Eight computed-name tests, 649 focused and 3,014 runnable workspace tests passed, including controls, legacy version parity, exclusions, repository and WASM. Verified 591 source and two report hashes. 4/30, zero streak.
[Selected](evidence/b37-s04-selected-report-2026-12-14.txt), [ordinary](evidence/b37-s04-baseline-report-2026-12-14.txt), [identity](evidence/b37-s04-run-identity-2026-12-14.json).

### B37 S5 declared, 2026-12-14

Lotus namespace64 (473..500), 69 (464..518) and 95 (437..491) omit the namespace attribute on a statically prefixed element. Extend S4 only to existing in-scope nonempty nonreserved bindings when the override is absent. No unbound prefix recovery, implicit default namespace inference, changes to explicit empty namespace, dynamic formats, attribute sets, direct computed attributes, modern admission or new namespace owner. Stop at local/inherited/shadowed scope tests, isolation, exclusions, limits and reuse, both full reports, repository and WASM.

### B37 S5 complete, 2026-12-14

Lotus namespace64, 67, 69, 80, 95, 97 and 110 became exact. Selected legacy/strict 1,727/3,173 (+7), 1,818 initialized, 1,803 successful and 1,186 unsupported FXAR0031. Ordinary byte-identical at 2,472/3,173. No other disposition changes. Nine computed-name tests and 649 focused tests passed, including local versus inherited binding, shadowing, source isolation, cancellation, result limits, reuse and refusal controls. Verified 591 source and two report hashes, 3,015 runnable workspace tests, repository and official WASM. 5/30, zero streak. S4–S5 combined +32 selected exact, one additional existing exclusion reached, no losses. B37 breadth +35, C01 −2 selected and −21 ordinary.
[Selected](evidence/b37-s05-selected-report-2026-12-14.txt), [ordinary](evidence/b37-s05-baseline-report-2026-12-14.txt), [identity](evidence/b37-s05-run-identity-2026-12-14.json).

### B37 S6 declared, 2026-12-14

Lotus idkey19 (405..456) and idkey53 (575..626) refuse qualified key names. Admit bound ASCII prefixed key names only on simple named match/use declarations and literal, unpositioned key calls followed by one named child in value-of. Resolve each site's names through existing shared lowering. No qualified match/use paths, positioned lookup, count, attributes, dispatch, patterns, variable arguments or new index ownership. Stop after alias, rebinding, malformed/unbound, cache parity and control tests, both conserved replays, repository gates and WASM.

### B37 S6 complete, 2026-12-14

Lotus idkey19 and 53 became exact. Selected 1,729/3,173 (+2), 1,820 initialized, 1,805 successful, 1,184 unsupported FXAR0031. Ordinary byte-identical at 2,472. No other disposition changes. Alias and rebinding, cache differential, cancellation, limits, reuse and adjacent refusals passed. Verified 591 source and two report hashes, 650 focused and 3,016 runnable workspace tests, repository and WASM. 6/30, streak zero.
[Selected](evidence/b37-s06-selected-report-2026-12-14.txt), [ordinary](evidence/b37-s06-baseline-report-2026-12-14.txt), [identity](evidence/b37-s06-run-identity-2026-12-14.json).

### B37 S7 declared, 2026-12-14

Lotus attribset01 (522..559), 02 (416..458), 11 (705..759) refuse xsl:use-attribute-sets on literal result elements. Admit nonempty static XML-whitespace-separated ASCII NCNames up to 4,096 bytes on legacy literal elements through existing set compilation. Keep direct computed attributes, qualified or dynamic set names, declaration composition, copy, modern admission and precedence policy unchanged. Stop after order, literal override, whitespace, missing sets, exclusions, controls, both reports, repository and WASM.

### B37 S7 paused for C02, 2026-12-14

[Intermediate selected](evidence/b37-s07-selected-report-2026-12-14.txt), [ordinary](evidence/b37-s07-baseline-report-2026-12-14.txt), [identity](evidence/b37-s07-run-identity-2026-12-14.json). Seven new exact results, two new XTSE0710 failures (Lotus attribset45 and 46) and two mismatches (Microsoft ImportAttributeSetOfSameName and IncludeAttributeSetOfSamePrecedence). Ordinary traces include the medium attribute, selected results omit it. The selected module lowerer links attribute sets before the shared linker can see the complete graph. This also affects previously admitted computed elements. No slice credit pending repair.

### B37 C02 declared under standing repair authority, 2026-12-14

Defer selected attribute-set linking to the complete graph. Reuse the existing linker and loader completion signal. No new admission, name, precedence, authority, module shape, other finalization policy or public contract. Verify pairs, nested imports/includes, mixed graphs, same-name merge, unresolved diagnostics, controls and both reports before resuming S7.

### B37 C02 closed and S7 complete, 2026-12-14

The shared attribute-set linker consumes use sites. Invoking it during individual selected module lowering could discard a later declaration or reject a reference provided by another module. Selected compilation now defers that operation until graph completion, including recursive include and mixed import/include paths. The existing linker still owns precedence, lookup and missing-set diagnostics. No resource, qualification, default or public change.

Relative to the S7 intermediate run, C02 converted four incorrect XTSE0710 failures (Lotus attribset37, 38, 45, 46) and both Microsoft same-name import/include mismatches to exact matches (+6). A repeat trace confirmed the restored medium attributes. The focused graph test covers references in both directions, nested graphs, mixed siblings and true missing-set diagnostic provenance.

Relative to S6, the combined gain was +13. Eleven previously refused cases now match exactly (Lotus attribset01, 02, 11, 39, 45, 46, Microsoft AttributeSets ImportAttributeSetOfSameName, IncludeAttributeSetOfSamePrecedence, 91045, 91078 and Attributes Attribute_WhitespaceInUseAttributeSets). Two pre-existing failures (Lotus attribset37 and 38) also became exact. Microsoft 91080 remains unsupported at its next instruction. Count S7 once and C02 separately as a repair. Do not add +6 to +13.

Selected legacy/strict 1,742/3,173 exact, 1,833 initialized, 1,818 successful, 1,173 unsupported FXAR0031. Unchanged from S6 for mismatches (18), execution failures (15), expected-error credits (138), unsupported comparisons (1) and unusable references (19). Ordinary byte-identical at 2,472/3,173. S7 and C02 each passed repository and WASM gates and conserved both profiles. C02 verified 591 source and two report hashes, 651 selected-entry and 3,018 runnable workspace tests. Set ordering, literal overrides, XML whitespace, refusals, controls and reuse passed. 7/30, streak zero, no open repair.
[Final selected](evidence/b37-c02-selected-report-2026-12-14.txt), [ordinary](evidence/b37-c02-baseline-report-2026-12-14.txt), [identity](evidence/b37-c02-run-identity-2026-12-14.json).

### B37 S8 declared, 2026-12-14

Lotus numbering85 (722..758) refuses positive fractional literals. Admit only value and explicit format 1, 01, A, a, I or i, with a positive 1–3 digit ASCII whole and 1–12 fractional digits. Use shared literal lowering and rounding. No signs, zero whole, exponent, grouping, extra attributes, new integer formats or dynamic grammar. Stop after rounding boundaries, Roman/alpha and padding, refusals, controls, both reports and repository/WASM gates. Keep nested attribute-set admission deferred because declaration fan-out and depth are not bounded by checking a single name.

### B37 S8 complete, 2026-12-14

Only Lotus numbering85 became exact. Selected 1,743/3,173 (+1), 1,834 initialized, 1,819 successful, 1,172 unsupported FXAR0031. Ordinary byte-identical at 2,472. Rounding, token case, padding, controls and refusals passed. Verified 591 sources, two reports, 652 focused and 3,019 runnable workspace tests, repository and WASM. 8/30, streak zero.
[Selected](evidence/b37-s08-selected-report-2026-12-14.txt), [ordinary](evidence/b37-s08-baseline-report-2026-12-14.txt), [identity](evidence/b37-s08-run-identity-2026-12-14.json).

### B37 S9 declared, 2026-12-14

Lotus attribset05 (497..554), 33 (546..603) and Microsoft AttributeSets 91077 (541..603) refuse a static declaration reference. Admit only standalone selected legacy modules with at most eight attribute-set declarations when any declaration references another, at most two referencing declarations total and one trimmed ASCII NCName per reference (4,096 bytes maximum). This bounds recursion and repeated paths even with duplicate declarations. Preserve reference-free admission. No multi-module references on declarations, multiple names on one declaration, new constructors, new precedence or resource-accounting policy. Stop at chain/override, duplicate declaration, cycle, missing-set, threshold, module guard and control tests, both reports, repository and WASM.

### B37 S9 complete, 2026-12-14

Selected 1,749/3,173 (+6), 1,840 initialized, 1,825 successful, 1,164 unsupported FXAR0031. Lotus attribset05, 07, 33, 34, Microsoft EmptyAttribSet and 91077 became exact. A separate XTSE0710 trace confirmed expected errors on Microsoft RefToUndefinedAttributeSet and err011 (138 → 140 expected-error credits). Thirteen cases reached later guards, no additional mismatches or lost matches. Ordinary byte-identical at 2,472. Verified 591 sources and two reports, 653 focused and 3,020 runnable workspace tests, repository and WASM. 9/30, zero streak. Reference bounds are private admission restrictions, not a change to the shared linker.
[Selected](evidence/b37-s09-selected-report-2026-12-14.txt), [ordinary](evidence/b37-s09-baseline-report-2026-12-14.txt), [identity](evidence/b37-s09-run-identity-2026-12-14.json).

### B37 S10 declared, 2026-12-14

Lotus idkey05 (365..413) and 08 (358..409) need scalar key declarations and numeric lookup values. Admit bounded ASCII quoted constant or number(simple child) use on simple unqualified ASCII declaration and match, plus unpositioned literal-name key()/child reads with unsigned integer, digits.digits or single integer addition (up to 15 digits total). Use existing constant folding, conversion and index. No other arithmetic, variables, dynamic reads, qualified numeric lookup, new predicates, dispatch, count or patterns. Stop at first-child, missing/invalid values, normalization, addition, document order, exclusions, cached/uncached controls, both profiles and repository/WASM.

### B37 S10 complete, 2026-12-14

Only Lotus idkey05 and 08 became exact. Selected legacy/strict 1,751/3,173 (+2), 1,842 initialized, 1,827 successful and 1,162 unsupported FXAR0031. Ordinary byte-identical at 2,472. No other disposition changes. First child, missing or invalid numbers, constant and numeric values, decimal normalization, integer addition, order, cached/uncached execution, controls and exclusions passed. Verified 591 source and two report hashes, 654 focused and 3,021 runnable workspace tests, repository and official WASM. 10/30, zero streak. S8–S10 combined +9 exact, +2 expected-error credits separately. No open repair.
[Selected](evidence/b37-s10-selected-report-2026-12-14.txt), [ordinary](evidence/b37-s10-baseline-report-2026-12-14.txt), [identity](evidence/b37-s10-run-identity-2026-12-14.json).

### B37 C03 declared under standing repair authority, 2026-12-14

Preflight for the Lotus attribset22 and namespace125 refusals found an unchecked static string clone in shared result attribute materialization. Probe ordinary and selected literal retention with UTF-8 and empty strings. If reproduced, charge existing ResultTextByte before the clone only for result attributes. Keep PI targets, dynamic values, compiler admission and accounting policy unchanged. Stop after zero, one-less, exact, cancellation and reuse controls, both reports and repository/WASM checks. No breadth credit.

### B37 C03 closed, 2026-12-14

Before repair the ordinary zero-byte probe returned all nine bytes of é中😀. After repair both profiles reject zero and eight with FXCT0002, observe FXCT0001 cancellation and reuse successfully at nine, with empty values accepted at zero. The charge precedes the static result value clone in materialize_attribute. Verified 654 focused, 3,021 runnable workspace tests, repository and WASM, 591 source and two report hashes. Both full reports byte-identical to S10 (selected 1,751 and ordinary 2,472 of 3,173), no changed refusals, 10/30, zero streak.
[Selected](evidence/b37-c03-selected-report-2026-12-14.txt), [ordinary](evidence/b37-c03-baseline-report-2026-12-14.txt), [identity](evidence/b37-c03-run-identity-2026-12-14.json).

### B37 S11 declared, 2026-12-14

Re-ranking identified Microsoft Sorting 91689, 91691, 91697–91700 (294..340) and TurkishISortingTest (255..330) with an existing shared compatibility collation. Admit literal es, fr, sv and tr only for one context text key in non-union for-each with explicit upper-first or lower-first. Exclude dispatch, additional keys, other selectors, regional or dynamic hints, new collation rules and construction. Stop on language-sensitive output, order, stability, exclusion and control tests, both reports and repository/WASM.

### B37 S11 complete, 2026-12-14

Only the seven named Microsoft sorts became exact. Selected 1,758/3,173 (+7), 1,849 initialized, 1,834 successful, 1,155 FXAR0031 refusals. No other disposition changes or regressions. Ordinary byte-identical at 2,472. Verified 592 sources and two reports, 656 focused and 3,023 runnable workspace tests, repository and WASM. 11/30, zero streak.
[Selected](evidence/b37-s11-selected-report-2026-12-14.txt), [ordinary](evidence/b37-s11-baseline-report-2026-12-14.txt), [identity](evidence/b37-s11-run-identity-2026-12-14.json).

### B37 S12 declared, 2026-12-14

Lotus attribset22 (470..475), attribset31 (535..590) and namespace125 (502..528) remain guarded on literal and static computed parents. Admit only selected legacy leading groups of one to eight distinct unqualified ASCII NCName xsl:attribute instructions with absent or empty namespace and empty or text-only content. Reuse shared attribute lowering, exclusion list, attribute-set precedence and C03 retention. Exclude xmlns, direct literal collisions, late or duplicate attributes, preserved space, dynamic parents, other constructors and expressions. Stop at both parent forms, empty and Unicode payload, override, controls, negative tests, both reports, repository and WASM.

### B37 S12 complete, 2026-12-14

Selected legacy/strict 1,788/3,173 (+30), 1,880 initialized, 1,865 successful and 1,124 FXAR0031 refusals. Lotus attribset06, 08, 10, 22, 31, 41–43, message10, namespace116, 119, 125–126 and output33 became exact. Microsoft gains were AttributeSets 91084, Attributes 78366, 78370, 81486, 81497, 81550, 89440, Elements 89070, 89111, 89177, 89205, 89285 and Miscellaneous 83607, 83610, 84229, 84232. Output EntityRefInAttribHtml reached the existing serialization layout exclusion (12 → 13), uncredited. AttributeSets 91091 now stops in 91091a.xsl at 164..192, still unsupported and uncredited.

An initial guard masked shared literal-element diagnostics, costing four expected-error credits. Restored existing diagnostic precedence, then checked the original children independently of any late/duplicate recovery. Pinned reserved xmlns failure XTDE0855. Final replay preserves 140 expected-error credits, 18 mismatches and 15 execution failures. Ordinary byte-identical at 2,472/3,173. No unresolved regression. Verified 593 sources and two report hashes, 13 computed-name, 656 focused and 3,026 runnable workspace tests, repository and official WASM. 12/30, zero streak. S11–S12 combined +37 selected exact, no ordinary change.
[Selected](evidence/b37-s12-selected-report-2026-12-14.txt), [ordinary](evidence/b37-s12-baseline-report-2026-12-14.txt), [identity](evidence/b37-s12-run-identity-2026-12-14.json).

### B37 C04 declared under standing repair authority, 2026-12-15

S12 review of Microsoft Output 84452–84462 found unusable reference results in the ordinary replay and an unchecked shared ContextStringValue retention path. Defer this admission. Probe already admitted literal context AVTs and ordinary computed attributes. Charge each retained copy before cloning, preserving evaluation scratch, PI target, absent focus and namespace evaluation behavior. Stop on Unicode, empty, repeated attributes, exact and short budgets, cancellation, reuse, repository, WASM and both replays. No breadth credit.

### B37 C04 closed, 2026-12-15

A zero-byte limit retained two nine-byte source context strings before repair. Static and computed result attributes now charge each context copy before retention. The initial candidate charged namespace scratch plus retention (11 instead of 6 bytes in the dynamic-name test). Borrowing the namespace URI during attribute evaluation removed that temporary copy while keeping the existing traversal and six-byte result checks. Other focus scratch and PI processing are unchanged. This is a result retention bound, not a peak-memory claim. Verified zero, single-copy, one-less, exact, empty, cancellation and reuse, 20 namespace tests, 657 focused, 3,027 runnable workspace tests, repository, WASM, 593 sources and two reports. Both reports byte-identical to S12, selected 1,788 and ordinary 2,472 of 3,173. 12/30, zero streak.
[Selected](evidence/b37-c04-selected-report-2026-12-15.txt), [ordinary](evidence/b37-c04-baseline-report-2026-12-15.txt), [identity](evidence/b37-c04-run-identity-2026-12-15.json).

### B37 S13 declared, 2026-12-15

Lotus numberformat14 (352..399), 15 (356..396), 40 (418..456) and Microsoft DecimalFormatInfinityTest and DecimalFormatNaNTest (both starting at 106) refuse a single default decimal-format property. Admit one standalone legacy normal declaration with exactly one literal infinity or NaN property up to 4,096 UTF-8 bytes, no meaningful content. Exclude names, multiple declarations, other properties, graphs and new expressions. Stop on signed infinity, NaN, finite and Unicode control tests, negative scope, both profiles, repository and WASM.

### B37 S13 complete, 2026-12-15

Only the five named decimal-format cases became exact. Selected 1,793/3,173 (+5), 1,885 initialized, 1,870 successful and 1,119 FXAR0031 refusals. No other disposition changes. Ordinary byte-identical at 2,472. The focused run caught a test-helper encoding error during editing. Verified the restored file against C04 before the UTF-8 helper rename and full rerun. Verified 659 focused tests, 3,029 runnable workspace tests, repository, WASM, 593 sources and both reports. 13/30, zero streak.
[Selected](evidence/b37-s13-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s13-baseline-report-2026-12-15.txt), [identity](evidence/b37-s13-run-identity-2026-12-15.json).

### B37 S14 declared, 2026-12-15

Microsoft Miscellaneous 83603/4 (195..205) and 84235/6 (226..236) still refuse shallow copy with one static attribute. Admit only selected legacy xsl:copy with a sole meaningful xsl:attribute child meeting S12 static checks. No further body, attribute sets, multiple attributes, AVTs, value expressions or namespace expansion. Reuse shared copy and result owners. Stop on element, document attachment and non-element behavior, UTF-8, limits, cancellation, reuse, exclusions, repository, WASM and both full reports.

### B37 S14 complete, 2026-12-15

All four Microsoft Miscellaneous cases and Namespace 77660 became exact. Selected legacy/strict 1,798/3,173 (+5), 1,890 initialized, 1,875 successful, 1,114 FXAR0031 refusals. No other disposition changes. Ordinary byte-identical at 2,472. Verified element, document, source attribute, text, comment and PI behavior, negative boundaries and controls. Four copy tests, 660 focused and 3,030 runnable workspace tests, repository, WASM, 593 source and two report hashes passed. 14/30, zero streak, no open repair. S13–S14 combined +10 selected and no ordinary movement.
[Selected](evidence/b37-s14-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s14-baseline-report-2026-12-15.txt), [identity](evidence/b37-s14-run-identity-2026-12-15.json).

### B37 S15 declared, 2026-12-15

Lotus namespace35 (167..235), Microsoft 91768 (191..259), 91788 (508..575), 91789 and 91793–91797 refuse one namespace-alias. Admit only standalone LegacyNormal with a single named root-bound source prefix mapped to the actual XSLT namespace, one root-match template with direct text or flat literal elements, static unqualified attributes, optional output and existing root exclusions. Require one binding for the source URI. No defaults, shadowing, duplicate aliases, local declarations, computed content, AVTs, named templates, dependencies or new rewriting. Stop after shared rewrite and serialization, declaration order, isolation, refusal and work controls, full reports, repository and WASM.

### B37 S15 paused for C05, 2026-12-15

The shared alias resolver maps the spelling xsl directly to the XSLT URI, bypassing the actual declaration context. Under standing repair authority probe rebound and unbound xsl as source and result prefixes, then use the existing namespace lookup for named prefixes. Preserve default handling, diagnostics, alias precedence and rewriting. No change to the selected admission surface until full verification of the repair. Multiple bindings of one source URI remain outside S15.

### B37 C05 closed and S15 resumed, 2026-12-15

The ordinary regression returned the XSLT URI instead of urn:local. All named prefixes now use the shared lookup at the declaration. Both alias positions honor local xsl rebinding and reject an unbound xsl with XTSE0812. Six namespace-alias tests, 660 focused, 3,031 runnable workspace tests, repository, WASM and 593 source and two report hashes verified. Both reports byte-identical to S14. 14/30, zero streak. Resume S15 as declared.
[Selected](evidence/b37-c05-selected-report-2026-12-15.txt), [ordinary](evidence/b37-c05-baseline-report-2026-12-15.txt), [identity](evidence/b37-c05-run-identity-2026-12-15.json).

### B37 S15 complete, 2026-12-15

Lotus namespace35 and Microsoft 91768, 91788, 91789, 91793–91797 became exact. Selected legacy/strict 1,807/3,173 (+9), 1,899 initialized, 1,884 successful, 1,105 FXAR0031 refusals. No other disposition changes or lost matches. Ordinary byte-identical at 2,472. Verified nine namespace-alias tests, 661 focused, 3,034 runnable workspace tests, repository, WASM, 594 source and two report hashes. 15/30, zero streak.
[Selected](evidence/b37-s15-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s15-baseline-report-2026-12-15.txt), [identity](evidence/b37-s15-run-identity-2026-12-15.json).

### B37 S16 declared, 2026-12-15

Lotus numberformat17 (371..408), 18 (372..409), 29 (371..408) and 31 (380..417) refuse a custom minus sign. Extend S13 single unnamed standalone legacy normal decimal format to one punctuation or symbol scalar excluding whitespace, controls, alphanumerics and existing picture symbols. No additional properties, graphs or changes to picture grammar, including the underscore subpicture in 29. Reuse shared formatter. Stop at implicit and explicit signs, equal subpictures, Unicode, unchanged positive/default results, controls and exclusions, both reports and repository/WASM.

### B37 S16 complete, 2026-12-15

Lotus numberformat17, 18 and 31 became exact. Numberformat29 advanced to the separately guarded picture expression and remains uncredited. Selected 1,810/3,173 (+3), 1,902 initialized, 1,887 successful, 1,102 FXAR0031 refusals. Ordinary byte-identical at 2,472. No other disposition changes. Verified 16 format-number tests, 662 focused, 3,035 runnable workspace tests, repository, WASM, 594 sources and both report hashes. 16/30, zero streak.
[Selected](evidence/b37-s16-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s16-baseline-report-2026-12-15.txt), [identity](evidence/b37-s16-run-identity-2026-12-15.json).

### B37 S17 declared, 2026-12-15

Microsoft Namespace-alias 91798, 91799, 91800 and 91801 stop at alias declarations (550..617, 578..645, 582..649, 581..648) because direct literal elements carry local xsl:exclude-result-prefixes. Admit one bound unreserved ASCII NCName up to 4,096 bytes on a selected legacy empty or text-only literal, with or without the existing S15 alias shape. No lists, special tokens, unqualified collisions, AVT controls, nested element bodies, new alias forms or changes to shared namespace selection. Stop on sibling isolation, required bindings, alias parity, refusals, controls, both reports and repository/WASM.

### B37 S17 complete, 2026-12-15

Microsoft Namespace-alias 91798–91801 and Stylesheet_Stylsheet_ExcludeResultPrefixesOnStylesheet became exact. Lotus lre04 advanced to 800..872 and remains unsupported. Selected legacy/strict 1,815/3,173 (+5), 1,907 initialized, 1,892 successful and 1,097 FXAR0031 refusals. Ordinary byte-identical at 2,472. Verified sibling scope, required bindings, alias parity, controls and exclusions. 17 computed-name tests, 662 focused, 3,037 runnable workspace tests, repository, official WASM, 594 source and two report hashes passed. S15–S17 combined +17 exact with 140 expected-error credits, 18 mismatches and 15 execution failures unchanged. C05 counted separately. 17/30, zero streak and no open repair.
[Selected](evidence/b37-s17-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s17-baseline-report-2026-12-15.txt), [identity](evidence/b37-s17-run-identity-2026-12-15.json).

### B37 S18 declared, 2026-12-15

Re-ranking S17 found Lotus numberformat16 (378..414) and 32 (375..409) at standalone decimal-format declarations. Admit a single ASCII letter for percent or per-mille under S13's existing standalone legacy normal limits. Reuse shared marker recognition and scaling. No picture expansion, other properties, names, multiple declarations, graphs or output changes. Stop at prefix/suffix scaling, default isolation, repeated-marker error timing, byte limits, cancellation and reuse, both full reports, repository and WASM.

### B37 S18 complete, 2026-12-15

Lotus numberformat16 and 32 became exact. Selected legacy/strict 1,817/3,173 (+2), 1,909 initialized, 1,894 successful, 1,095 FXAR0031 refusals. Ordinary byte-identical at 2,472. No other disposition changes. Verified 18 formatting, 664 focused and 3,039 runnable workspace tests, repository, official WASM, 594 sources and both reports. 18/30, zero streak.
[Selected](evidence/b37-s18-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s18-baseline-report-2026-12-15.txt), [identity](evidence/b37-s18-run-identity-2026-12-15.json).

### B37 S19 declared, 2026-12-15

Lotus attribset04 (400..442), 09 (441..477), 21, 26–29 and Microsoft Comment_Test3 (418..455) stop on xsl:copy use-attribute-sets. Admit one to three whitespace-separated ASCII NCNames in a single unqualified control up to 4,096 bytes, with empty body or one existing S14 static attribute. Preserve copy without sets. No extension to declaration linking, qualified names, other copy content with sets, AVTs or new recovery. Stop at ordering, inheritance, explicit override, document attachment, missing-set diagnostics, negative boundaries, result limits, cancellation/reuse, repository/WASM and both reports.

### B37 S19 complete, 2026-12-15

All eight named copy cases became exact. Selected legacy/strict 1,825/3,173 (+8), 1,917 initialized, 1,902 successful and 1,087 FXAR0031 refusals. The example for that refusal moved to attribset12. No other disposition changes. Ordinary byte-identical at 2,472. Verified six copy tests, 666 focused, 3,041 runnable workspace tests, repository, WASM, 594 sources and two reports. 19/30, zero streak.
[Selected](evidence/b37-s19-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s19-baseline-report-2026-12-15.txt), [identity](evidence/b37-s19-run-identity-2026-12-15.json).

### B37 S20 declared, 2026-12-15

Lotus numberformat29 (453..529) is blocked by the explicit underscore prefix in a negative subpicture. Permit one passive ASCII punctuation prefix on an otherwise numeric negative subpicture only, within existing literal picture and operand bounds. Keep positive grammar, quote/parenthesis syntax, additional prefixes, named formats, suffixes, scaling and separator rules unchanged. Stop at explicit versus implicit sign, positive/negative/zero, non-default sign and alternate prefix parity, guarded forms, cancellation and byte controls, full replays, repository and WASM.

### B37 S20 complete, 2026-12-15

Only Lotus numberformat29 became exact. Selected legacy/strict 1,826/3,173 (+1), 1,918 initialized, 1,903 successful and 1,086 FXAR0031 refusals. Ordinary byte-identical at 2,472. No other disposition changes. Verified 19 formatting, 667 focused and 3,042 runnable workspace tests, repository, WASM, 594 sources and two reports. 20/30, zero streak.
[Selected](evidence/b37-s20-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s20-baseline-report-2026-12-15.txt), [identity](evidence/b37-s20-run-identity-2026-12-15.json).

### B37 S21 declared, 2026-12-15

Lotus output17 (105..187), 35 (107..191) and 39 (105..223) refuse an HTML public identifier. Admit LegacyNormal explicit html with one nonblank doctype-public up to 4,096 bytes and optional yes/no indentation or UTF-8 encoding. Preserve shared identifier validation and serializer. Require effective HTML, UTF-8, no system identifier or HTML version after merging. No input DTD processing, system identifiers, new serialization rules, acquisition, other methods or HTML5 handling. Stop at placement, absent element, controls, invalid identifiers, graph overrides, repository, WASM and both full reports. Keep unusable references uncredited.

### B37 S21 complete, 2026-12-15

Lotus output17, 35, 37 and 39 became exact. Lotus output36 reached the layout exclusion. Lotus output40, 48, 59 and Microsoft Output_DoctypePublicAttribute reached unusable-reference exclusions. Lotus output60 advanced to xsl:attribute at 1264..1292 and remains unsupported. Selected legacy/strict 1,830/3,173 (+4), 1,927 initialized, 1,912 successful and 1,077 FXAR0031 refusals. Ordinary byte-identical at 2,472. No new failures or lost exact cases.

Verified first-element emission, text-only omission, diagnostics, graph overrides, cancellation, output limits and reuse. Four filtered tests, 670 focused and 3,045 runnable workspace tests, repository, official WASM, 595 source hashes and both reports passed. S18–S21 combined +15 exact, with 140 expected-error credits, 18 mismatches and 15 execution failures unchanged. 21/30, zero streak and no open repair.
[Selected](evidence/b37-s21-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s21-baseline-report-2026-12-15.txt), [identity](evidence/b37-s21-run-identity-2026-12-15.json).

### B37 S22 declared, 2026-12-15

Lotus output16 (106..159), output34 (107..168) and Microsoft Output_DoctypeSystemAttribute (107..177) refuse a system-only HTML declaration. Admit one nonblank doctype-system under the S21 LegacyNormal explicit HTML, UTF-8, optional indentation and 4,096-byte bounds. Keep both identifiers together unsupported even across modules. Reuse shared quoting and serialization failure timing. No XML output expansion, DTD acquisition, HTML versions or resource access. Stop at byte parity, cancellation and reuse, quote handling, graph controls, repository, WASM and both replays. Keep unusable references uncredited.

### B37 S22 complete, 2026-12-15

Lotus output16 and 34 became exact. Microsoft Output_DoctypeSystemAttribute reached the unusable-reference exclusion. Selected legacy/strict 1,832/3,173 (+2), 1,930 initialized, 1,915 successful, 1,074 FXAR0031 refusals. Ordinary byte-identical at 2,472. No other disposition changes. Five HTML identifier tests, 672 focused, 3,047 runnable workspace tests, repository, official WASM, 595 sources and both reports verified. 22/30, zero streak.
[Selected](evidence/b37-s22-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s22-baseline-report-2026-12-15.txt), [identity](evidence/b37-s22-run-identity-2026-12-15.json).

### B37 C06 declared, 2026-12-15

The variable scout identified a clone of compiled global text before the XdmNode charge. Inspection confirms the same order for conditional text and parentless attribute, comment and processing-instruction defaults. Defer these copies through the shared parentless materializer until admission and identity allocation succeed. Preserve one node charge, existing ownership, diagnostics, publication and all admission gates. Verify constructor calls on rejection, cancellation and exact allowance, existing initializer tests, both reports, repository and WASM before S23. No breadth credit.

### B37 C06 closed, 2026-12-15

The shared parentless constructor now calls a deferred payload builder after charging XdmNode and allocating tree identity. A 1 MiB text probe counted zero builder calls on zero allowance and cancellation, exactly one on a one-node allowance, and verified the retained text. This counts builder calls only. Both reports byte-identical to S22. Verified 115 initializer tests, 672 focused, 3,048 runnable workspace tests, repository, official WASM, 595 sources and both reports. 22/30, zero streak.
[Selected](evidence/b37-c06-selected-report-2026-12-15.txt), [ordinary](evidence/b37-c06-baseline-report-2026-12-15.txt), [identity](evidence/b37-c06-run-identity-2026-12-15.json).

### B37 S23 declared, 2026-12-15

Lotus variable44 (521..558) refuses a local select="$a" after a string binding. Admit direct LegacyNormal aliases to visible local ASCII NCNames with at most 4,096 select bytes. Reuse compile_select_variable and VariableAlias. No global source fallback, forward or self references, qualified source names, paths, new constructors or frame changes. Stop at string, attribute, temporary and lexical scope checks, duplicate and unbound diagnostics, controls and reuse, both reports, repository and WASM.

### B37 S23 complete, 2026-12-15

Only Lotus variable44 became exact. Selected legacy/strict 1,833/3,173 (+1), 1,931 initialized, 1,916 successful and 1,073 FXAR0031 refusals. Ordinary byte-identical at 2,472. Verified alias chains for strings, attributes and temporary text, scope and failure controls, 673 focused and 3,049 runnable workspace tests, repository, official WASM, 595 sources and both reports. 23/30, zero streak.
[Selected](evidence/b37-s23-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s23-baseline-report-2026-12-15.txt), [identity](evidence/b37-s23-run-identity-2026-12-15.json).

### B37 S24 declared, 2026-12-15

Lotus numberformat11 and 12 (381..435) and 13 (397..451) refuse a paired digit and pattern-separator declaration. Extend the single standalone LegacyNormal default declaration to two distinct passive ASCII punctuation characters for these roles. Add direct numeric literal format-number calls with literal pictures up to 128 bytes, one or two optionally signed numeric subpictures, using the declared marks. Bound the declaration lookup and preserve shared picture validation at evaluation. No named formats, other property pairs, new conversions, source operands, quote syntax, graph support or formatter changes. Stop at program isolation, dynamic error timing, bounds, controls, both full reports, repository and WASM.

### B37 S24 complete, 2026-12-15

Lotus numberformat11, 12 and 13 became exact. Selected legacy/strict 1,836/3,173 (+3), 1,934 initialized, 1,919 successful and 1,070 FXAR0031 refusals. Ordinary byte-identical at 2,472. No other disposition changes. Custom picture eligibility checks the first 32 document children and first 32 stylesheet children for the declaration. Tested independent punctuation pairs, signs, picture width, invalid declarations and dynamic picture errors, skipped evaluation, result limits, cancellation and reuse. Two custom digit tests, 675 focused and 3,051 runnable workspace tests, repository, official WASM, 596 source hashes and both reports verified.

S22–S24 gained six exact cases. The only other new terminal disposition was one unusable reference. Expected-error credits (140), mismatches (18) and execution failures (15) stayed unchanged. C06 counted separately. 24/30, zero streak and no open repair.
[Selected](evidence/b37-s24-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s24-baseline-report-2026-12-15.txt), [identity](evidence/b37-s24-run-identity-2026-12-15.json).

### B37 S25 declared, 2026-12-15

Lotus numberformat09 (376..443), 26 (353..420) and 25 (359..426) stop at decimal-separator and grouping-separator declarations. Admit this pair in the standalone LegacyNormal default format with single passive ASCII punctuation, dot or comma and U+0020 additionally for grouping. Use the S24 bounded lookup for single numeric pictures of 0, # and the declared separators. Preserve shared duplicate-symbol validation (25 should reach XTSE0020 without credit). No named formats, graphs, other properties, new operands, affixes or formatting changes. Stop at parity, whitespace, diagnostics, dynamic picture timing, controls, repository, WASM and both replays.

### B37 S25 paused for C07, 2026-12-15

S23 specified ASCII local alias references. Inspection found is_ascii_ncname delegates to Unicode NCName validation and trim accepts non-XML whitespace. Isolate S25 edits and enforce ASCII plus XML whitespace for this alias source only. Pin a Unicode name and a leading nonbreaking space, preserve the shared QName implementation and compare both complete reports against S24. No alias expansion or breadth credit.

### B37 C07 closed and S25 resumed, 2026-12-15

Verified the isolated starting sources against S24 before applying the guard. The direct alias now checks ASCII before trimming XML whitespace. The Unicode source and nonbreaking-space regressions return Unsupported. Existing valid aliases still execute. Both reports byte-identical to S24. Verified the alias test, 675 focused tests, 3,051 runnable workspace tests, repository, official WASM, 596 sources and both reports. 24/30, zero streak. Resume S25 as declared.
[Selected](evidence/b37-c07-selected-report-2026-12-15.txt), [ordinary](evidence/b37-c07-baseline-report-2026-12-15.txt), [identity](evidence/b37-c07-run-identity-2026-12-15.json).

### B37 S25 complete, 2026-12-15

Lotus numberformat09 and 26 became exact. Lotus numberformat25 and Microsoft FormatNumber_DecimalFormatSameCharForDecimalAndGrpSep reached XTSE0020. Only the Microsoft case expects failure, raising expected-error credits from 140 to 141. Microsoft sameDecimalFormats and wrongPositionDecimalFormat reached later guards and remain unsupported. Selected legacy/strict 1,838/3,173 (+2), 1,936 initialized, 1,921 successful, 1,066 FXAR0031 refusals. Ordinary byte-identical at 2,472. Four custom-format tests, 676 focused, 3,052 runnable workspace tests, repository, official WASM, 596 sources and both reports verified. 25/30, zero streak.
[Selected](evidence/b37-s25-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s25-baseline-report-2026-12-15.txt), [identity](evidence/b37-s25-run-identity-2026-12-15.json).

### B37 S26 declared, 2026-12-15

Lotus numbering19 (899..958) refuses level="multiple" with from="chapter", implicit count and format="(1) ". Admit LegacyNormal multiple numbering with one ASCII NCName from (up to 4,096 bytes), no count and the existing static decimal token with padding and punctuation up to 64 bytes. Preserve namespace and attribute guards. No new union, pattern, count, AVT, formatting or selection rules. Stop at nested, matched and absent boundaries, preserved spaces, guarded forms, controls, both replays, repository and WASM.

### B37 S26 complete, 2026-12-15

Only Lotus numbering19 became exact. Selected legacy/strict 1,839/3,173 (+1), 1,937 initialized, 1,922 successful, 1,065 FXAR0031 refusals. Ordinary byte-identical at 2,472. Verified implicit numbering boundaries, padding, spaces, controls and exclusions, 677 focused and 3,053 runnable workspace tests, repository, official WASM, 596 sources and both reports. 26/30, zero streak.
[Selected](evidence/b37-s26-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s26-baseline-report-2026-12-15.txt), [identity](evidence/b37-s26-run-identity-2026-12-15.json).

### B37 S27 declared, 2026-12-15

Microsoft BVTs_bvt013 (copyof-mult.xsl 212..245) refuses xsl:copy-of select=".//author". Admit a LegacyNormal relative descendant path with one ASCII NCName, up to 4,096 raw select bytes. Retain the shared path compiler, copy lowering and recovery policy. No attributes, predicates, wildcards, prefixes, new path tails or forward-mode additions. Stop after document versus nested context, order, whitespace views, refusal and control tests, both reports, repository and WASM.

### B37 S27 complete, 2026-12-15

Only Microsoft BVTs_bvt013 became exact. Selected legacy/strict 1,840/3,173 (+1), 1,938 initialized, 1,923 successful, 1,064 FXAR0031 refusals. Ordinary byte-identical at 2,472. The new test uses the shared serializer's expanded empty element spelling. Verified root and nested contexts, order, stripped and preserved views, controls and exclusions, 678 focused and 3,054 runnable workspace tests, repository, official WASM, 596 sources and both reports. 27/30, zero streak.
[Selected](evidence/b37-s27-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s27-baseline-report-2026-12-15.txt), [identity](evidence/b37-s27-run-identity-2026-12-15.json).

### B37 S28 declared, 2026-12-15

Microsoft Sorting_Sort_NumbersWithLanguageNotEnglish (333..428) combines static lang and case-order on a single numeric context sort. Compose the existing independent selected legacy for-each guards, including implicit and explicit dot in the same declared versions as either individual hint. Move the prior English combined-refusal probe into the positive controls. No dynamic hints, new sort keys, dispatch, multi-key, comparison or collation changes. Stop at both orders, stable ties, non-numbers, signed zero, exclusions and controls, both replays, repository and WASM.

### B37 S28 complete, 2026-12-15

Only Microsoft Sorting_Sort_NumbersWithLanguageNotEnglish became exact. Selected legacy/strict 1,841/3,173 (+1), 1,939 initialized, 1,924 successful, 1,063 FXAR0031 refusals. Ordinary byte-identical at 2,472. Updated both historical combination refusals to assert numeric stability, including all-NaN keys. Dynamic and multi-key guards stay in place. Verified 51 sort tests, 678 focused, 3,054 runnable workspace tests, repository, official WASM, 596 sources and both reports. 28/30, zero streak.
[Selected](evidence/b37-s28-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s28-baseline-report-2026-12-15.txt), [identity](evidence/b37-s28-run-identity-2026-12-15.json).

### B37 S29 declared, 2026-12-15

Microsoft Number__91021 (578..617) refuses a multiple-level number with from="/". Admit only LegacyNormal level="multiple" and literal document boundary with implicit count and default format. No additional attributes, namespace defaults, root paths, pattern unions, explicit counts, other levels or selection changes. Stop after document focus, nested lineage, controls, exclusions, both reports, repository and WASM.

### B37 S29 complete, 2026-12-15

Only Microsoft Number__91021 became exact. Selected legacy/strict 1,842/3,173 (+1), 1,940 initialized, 1,925 successful and 1,062 FXAR0031 refusals. Ordinary byte-identical at 2,472. Document boundary regression, 679 focused and 3,055 runnable workspace tests, repository, official WASM, 596 sources and both reports verified. 29/30, zero streak.
[Selected](evidence/b37-s29-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s29-baseline-report-2026-12-15.txt), [identity](evidence/b37-s29-run-identity-2026-12-15.json).

### B37 S30 declared, 2026-12-15

Microsoft Number_TestFormat1 (185..249) refuses explicit single level with value="position()" and format="(01)". Admit this LegacyNormal pair with absent or existing bounded static decimal format. Preserve shared focus and number-value lowering. No other levels, values, grouping, count/from, dynamic format or forward-mode changes. Turn the old single-level position refusal into a positive sorted and nested focus check. Stop at exclusions, controls, both replays, repository, WASM and the batch review.

### B37 S30 complete, 2026-12-15

Only Microsoft Number_TestFormat1 became exact. Selected legacy/strict 1,843/3,173 (+1), 1,941 initialized, 1,926 successful and 1,061 FXAR0031 refusals. Ordinary byte-identical at 2,472. Verified position formatting and adjacent refusals, 679 focused and 3,055 runnable workspace tests, repository, official WASM, 596 sources and both reports after extracting number-value eligibility. 30/30, zero streak, no unresolved blocker.
[Selected](evidence/b37-s30-selected-report-2026-12-15.txt), [ordinary](evidence/b37-s30-baseline-report-2026-12-15.txt), [identity](evidence/b37-s30-run-identity-2026-12-15.json).

## Live B38 register, 2026-12-15

Closed at 30/30 with zero consecutive unproductive slices. [B38 review](evidence/b38-completion-review-2026-12-16.md) recorded Continue under standing maintainer authorization. [B37 review](evidence/b37-completion-review-2026-12-15.md) recorded Continue under standing maintainer authorization. Opening [selected 1,843](evidence/b37-s30-selected-report-2026-12-15.txt) and [ordinary 2,472](evidence/b37-s30-baseline-report-2026-12-15.txt) exact matches out of 3,173 from the [closing identity](evidence/b37-s30-run-identity-2026-12-15.json). Closing selected 1,882 and ordinary 2,472.

### B38 S1 declared, 2026-12-15

Lotus copy49 (500..527) refuses copying @* to an empty literal document element. Admit the exact LegacyNormal selector only as the sole meaningful child of an attribute-free literal result element without preserved whitespace. Require the shared location-path instruction. Retain existing attribute attachment and namespace fixup, including xml:lang. No shallow or computed parents, mixed content, named attributes, unions, predicates, attachment recovery changes or additional namespace policy. Stop after byte and node controls, cancellation, reuse, focus and namespace checks, negative tests, repository, official WASM and both full replays.

### B38 S1 complete, 2026-12-15

Only Lotus copy49 became exact. Selected legacy/strict 1,844/3,173 (+1), 1,942 initialized, 1,927 successful and 1,060 FXAR0031 refusals. Ordinary byte-identical at 2,472. Verified xml:lang and generated namespace bindings, four result nodes and seven UTF-8 value bytes, second-charge cancellation, empty focus, reuse and exclusions. The checks cover copied values, without extending accounting to duplicate scans or namespace fixup. One direct test, 680 focused and 3,056 runnable workspace tests, repository, official WASM, 596 source hashes and both reports passed. 1/30, zero streak.
[Selected](evidence/b38-s01-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s01-baseline-report-2026-12-15.txt), [identity](evidence/b38-s01-run-identity-2026-12-15.json).

### B38 S2 declared, 2026-12-15

Microsoft Output__84304 (86..125), 84305 (86..128), 84312/84313 (86..137) and 84626 (84..123) refuse explicit HTML versions. Admit only LegacyNormal explicit HTML 4, 4.0 and 4.01, optional UTF-8 and yes/no indentation. Recheck effective HTML and UTF-8 after graph composition. Keep identifiers, HTML5, html-version, implicit methods, other encodings, XML version rules and serializer changes outside this slice. Verify escaping, void elements, controls, version and graph refusals, full reports, repository and WASM. Track normalized non-XML comparisons separately.

### B38 S2 complete, 2026-12-15

Microsoft Output__84304, 84305, 84312, 84313, 84626 and Output_AmpersandWithinHtmlAttribute became exact. The last case is also tagged as an exact normalized non-XML comparison (15 to 16), a subset of xml-comparison-pass. Selected legacy/strict 1,850/3,173 (+6), 1,948 initialized, 1,933 successful and 1,054 FXAR0031 refusals. Ordinary byte-identical at 2,472. Six HTML tests, 681 focused and 3,057 runnable workspace tests, repository, official WASM, 596 sources and both reports verified. 2/30, zero streak.
[Selected](evidence/b38-s02-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s02-baseline-report-2026-12-15.txt), [identity](evidence/b38-s02-run-identity-2026-12-15.json).

### B38 S3 declared, 2026-12-15

Lotus output18 (107..215) and Microsoft Output_DoctypePublicAndSystemAttribute (107..234) refuse paired HTML output identifiers. Compose the existing single-identifier rules within one explicit LegacyNormal HTML declaration or across qualified declarations, including imports and includes. Keep both independent 4,096-byte limits and the effective UTF-8 and version guards. No change to identifier syntax, serializer, XML output or resource access. Stop after exact quoting, validation timing, graph precedence, byte controls, cancellation and reuse, both reports, repository and WASM. Keep unusable references uncredited.

### B38 S3 complete, 2026-12-15

Lotus output18 became exact. Microsoft Output_DoctypePublicAndSystemAttribute reached an unusable-reference exclusion (24 to 25). Selected legacy/strict 1,851/3,173 (+1), 1,950 initialized, 1,935 successful and 1,052 FXAR0031 refusals. Ordinary byte-identical at 2,472. Includes compose separately specified identifiers. Imports still require complete shadowing, verified with the shared FXST1024 refusal and a successful principal override. Seven HTML tests, 682 focused and 3,058 runnable workspace tests, repository, official WASM, 596 sources and both reports passed. 3/30, zero streak.

[Selected](evidence/b38-s03-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s03-baseline-report-2026-12-15.txt), [identity](evidence/b38-s03-run-identity-2026-12-15.json).

### B38 S4 declared, 2026-12-15

Lotus output64 (106..215) and output82 (433..638) refuse explicit XML output with both public and system identifiers. Admit both together in one LegacyNormal XML declaration with the same individual bounds, optional UTF-8 and yes/no indentation. Recheck merged settings for paired identifiers and exclude version, standalone, CDATA, omitted declaration and non-UTF-8 combinations. No implicit method, single XML identifier, input DTD changes, authority or new serializer behavior. Verify document element naming, exactly one root, control limits and reuse, graph refusals, repository, official WASM and both full replays. Preserve bounded DOCTYPE comparison tags.

### B38 S4 complete, 2026-12-15

Lotus output64 became exact under the bounded DOCTYPE comparison (one tagged pass within the total). Lotus output82 advanced to its literal `<html>` refusal and remains uncredited. Selected legacy/strict 1,852/3,173 (+1), 1,951 initialized, 1,936 successful and 1,051 FXAR0031 refusals. Ordinary byte-identical at 2,472. The first test run caught same-module method replacement inheriting HTML identifiers into XML. The selected lowerer now guards that transition and its reverse. Include conflicts remain guarded. Nine identifier tests cover document-element naming, SEPM0004 for zero or multiple roots, exact and one-less limits, cancellation, reuse and composition. All 684 runnable focused and 3,060 runnable workspace tests passed, as did repository checks, official WASM, both replays and verification of 596 source and two report hashes.

B38 S1–S4 gained nine selected matches with no ordinary movement. Selected expected-error credits (141), mismatches (18) and execution failures (15) stayed fixed. One additional unusable reference is excluded (25 total). No open blocker or unexplained regression. 4/30, zero streak.

[Selected](evidence/b38-s04-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s04-baseline-report-2026-12-15.txt), [identity](evidence/b38-s04-run-identity-2026-12-15.json).

### B38 C01 declared, 2026-12-15

Lotus boolean84 requires comparing a local node-set with a number. The shared variable numeric predicate converts source strings with expression-token trimming, accepting non-XML whitespace. Reproduce with an ordinary stylesheet, correct equality and relational comparisons using the existing XPath 1.0 numeric string conversion, and verify XML S, NBSP, mixed and empty node-sets, controls, repository, WASM and both reports. No admission, token parser, ownership or profile change. This repair is outside the slice count.

### B38 C01 complete, 2026-12-15

An ordinary 1.0 template using a local group/* variable returned true, false, true for equality to 34, inequality and greater than 33 on NBSP-wrapped 34. Using parse_xpath10_numeric_string for both predicate paths restores false, true, false. XML S, mixed values, empty sets, exact and one-less budgets, cancellation and reuse passed. Both reports byte-identical to S4. 685 focused, 3,061 runnable workspace tests, official WASM, repository checks and 596 source hashes passed. Still 4/30.

[Selected](evidence/b38-c01-selected-report-2026-12-15.txt), [ordinary](evidence/b38-c01-baseline-report-2026-12-15.txt), [identity](evidence/b38-c01-run-identity-2026-12-15.json).

### B38 S5 declared, 2026-12-15

Lotus boolean85 (443..487) and boolean86 (449..491) refuse local relative child selections used for Boolean comparisons. Admit LegacyNormal local variable select with two unprefixed ASCII child names and optional terminal /*, plus value-of comparisons between a visible variable and true() or false() in either direction with = or != and optional not(). Bound each expression at 4,096 bytes. Reuse shared node binding, comparison parser and effective Boolean value. Exclude numeric operands, predicates, descendant paths, global initializer changes, qualified steps and forward-mode extensions. Stop at scope, truth, controls, refusal, workspace, WASM and dual replay evidence.

### B38 S5 complete, 2026-12-15

Lotus boolean85 and boolean86 became exact. boolean84 and sort40 moved to later refusals. Selected legacy/strict 1,854/3,173 (+2), 1,953 initialized, 1,938 successful, 1,049 FXAR0031 refusals. Ordinary unchanged at 2,472, byte-identical. Two existing tests caught unseen Boolean variable reads becoming Invalid. Restricting admission to visible bindings preserved Unsupported. Confirmed ordinary parity, namespace exclusion, scope, exact and one-less budgets, cancellation and reuse. 686 focused, 3,062 runnable workspace tests, repository checks, official WASM, both full reports and 596 source hashes passed. 5/30, zero streak.

[Selected](evidence/b38-s05-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s05-baseline-report-2026-12-15.txt), [identity](evidence/b38-s05-run-identity-2026-12-15.json).

### B38 S6 declared, 2026-12-15

Lotus variable09 (1196..1231) refuses a numeric local binding for item[$n]. Reuse the shared static atomic compiler and existing positive integer ceiling for a LegacyNormal local select with 1–15 ASCII digits and positive value. No signs, zero, decimal, expressions, forward mode or changes to global parameters, sorting, fragment construction or predicate evaluation. Verify positional selection versus a text fragment, boundaries, duplicate and content checks, controls, repository, official WASM and both complete replays.

### B38 S6 complete, 2026-12-15

Lotus variable09 and Microsoft Variables_SelectAttributeAndWhitespaceBetweenElement and Variables__78306 became exact. Lotus sort29/30 reached later refusals. Selected legacy/strict 1,857/3,173 (+3), 1,956 initialized, 1,941 successful, 1,046 FXAR0031 refusals. Ordinary byte-identical at 2,472. Numeric 2 selects item two while fragment 2 selects item one. Confirmed leading zeros, 15-digit boundary, duplicate/content rejection, budgets, cancellation and reuse. 687 focused, 3,063 runnable workspace tests, repository, official WASM, both full reports and 596 source hashes passed. 6/30, zero streak.

[Selected](evidence/b38-s06-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s06-baseline-report-2026-12-15.txt), [identity](evidence/b38-s06-run-identity-2026-12-15.json).

### B38 S7 declared, 2026-12-15

Lotus match27 (749..779) and match28 (751..781) refuse @level as the sole copy in a literal wrapper. Allow @ followed by an unprefixed ASCII NCName within 4,096 bytes under S1's LegacyNormal sole-child, attribute-free literal and whitespace guards. Reuse shared copy lowering, attachment and charging. No changes to matching, modes, qualified attributes, compound selectors, computed elements or construction. Verify missing and namespaced homonyms, unrelated attributes, value budgets, cancellation, reuse, full gates, WASM and both replays.

### B38 S7 complete, 2026-12-15

Lotus match27 and match28 became exact. Selected legacy/strict 1,859/3,173 (+2), 1,958 initialized, 1,943 successful and 1,044 FXAR0031 refusals. Ordinary byte-identical at 2,472. Named attribute copying excluded prefixed homonyms and unrelated values, charged two UTF-8 bytes for é, rejected one less and recovered after cancellation on its only value charge. Compound selectors, prefixed names and non-sole placement remain guarded. 688 focused, 3,064 runnable workspace tests, repository checks, official WASM, both full reports and 596 source hashes passed.

S5–S7 gained seven selected matches. C01 had no archival movement. No change in expected-error credits (141), mismatches (18), execution failures (15) or unusable references (25). 7/30, zero streak, no provisional blocker.

[Selected](evidence/b38-s07-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s07-baseline-report-2026-12-15.txt), [identity](evidence/b38-s07-run-identity-2026-12-15.json).

### B38 C02 declared, 2026-12-15

Lotus boolean84 reaches variable-to-number comparison at 495..525. Selected bindings carry names, so admitting this operation also reaches scalar bindings. Check shared 1.0 numeric literal comparisons for Boolean precedence, numeric ordering and preservation of typed numbers. Check the adjacent variable-to-variable numeric equality paths for C01's XML S rule. Reuse typed operands and XPath string conversion. Keep existential node-set behavior, initializer restrictions, charges, parser and profile admission unchanged. Verify ordinary regressions, controls, both replays, repository and WASM before S8. Outside the breadth count.

### B38 C02 complete, 2026-12-15

Both ordinary regressions failed before the repair. A Boolean true compared unequal to 34 and failed > 0, and an NBSP-prefixed node compared equal to a numeric peer. Reusing the existing typed operand lookup restores Boolean equality precedence and numeric ordering outside global initialization. Peer comparisons now use XML S for dynamic string conversion. Checks include false versus zero, the string 'true', typed integers, node and string whitespace, result budgets, cancellation and reuse. Both reports byte-identical to S7. 690 focused, 3,066 runnable workspace tests, repository checks, official WASM, both reports and 596 source hashes passed. Still 7/30.

[Selected](evidence/b38-c02-selected-report-2026-12-15.txt), [ordinary](evidence/b38-c02-baseline-report-2026-12-15.txt), [identity](evidence/b38-c02-run-identity-2026-12-15.json).

### B38 S8 declared, 2026-12-15

Lotus boolean84 (495..525) refuses $x=34. Admit LegacyNormal value-of comparing a visible ASCII variable with an unsigned decimal integer in the existing i32 range, either operand order, equality or inequality and optional outer not(), within 4,096 ASCII bytes. Reuse the shared parser, IR and corrected comparison. Exclude quoted operands, signed and fractional literals, new tests in conditional instructions, forward mode and any binding changes. Verify existential semantics, negation, empty sets, scalar and fragment conversions, refusals, controls, repository, official WASM and both replays.

### B38 S8 complete, 2026-12-15

Lotus boolean84 alone became exact. Selected legacy/strict 1,860/3,173 (+1), 1,959 initialized, 1,944 successful and 1,043 FXAR0031 refusals. Ordinary byte-identical at 2,472. Shared operand parsing and integer lowering preserve mixed and empty node-set comparison, reversed operands, outer negation, XML S, scalar and fragment handling. Signed, fractional, overflow, string and unseen operands remain guarded. 691 focused, 3,067 runnable workspace tests, controls, repository, official WASM, both reports and 596 source hashes passed. 8/30, zero streak.

[Selected](evidence/b38-s08-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s08-baseline-report-2026-12-15.txt), [identity](evidence/b38-s08-run-identity-2026-12-15.json).

### B38 S9 declared, 2026-12-15

Lotus sort29 (586..634), sort30 (542..590) and sort31 (543..591) refuse a sole *[$index] text sort key. Admit only LegacyNormal with one named child for iteration or two named steps for dispatch, no mode, explicit text, a visible local or global ASCII name, and a 4,096-byte key ceiling. Keep all sort semantics in the ordinary compiler and evaluator. Exclude additional keys, dynamic controls, language, case, order, unions and alternate predicates. Verify ordering, ties, missing children, variable visibility, budgets, cancellation, reuse, full gates, WASM and both replays.

### B38 S9 complete, 2026-12-15

Lotus sort29–31 became exact. Selected legacy/strict 1,863/3,173 (+3), 1,962 initialized, 1,947 successful and 1,040 FXAR0031 refusals. Ordinary byte-identical at 2,472. Exercised numeric position two with missing children, stable ties, both binding scopes and both parent instructions. Scoped negative tests, exact and one-less limits, cancellation and reuse passed. 693 focused, 3,069 runnable workspace tests, repository checks, official WASM, both reports and 597 source hashes passed. 9/30, zero streak.

[Selected](evidence/b38-s09-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s09-baseline-report-2026-12-15.txt), [identity](evidence/b38-s09-run-identity-2026-12-15.json).

### B38 S10 declared, 2026-12-15

Lotus variable37 (430..489) refuses local select="contains('foo','o')". Admit LegacyNormal local contains with two simple quoted literals, a 4,096-byte ceiling and XML whitespace. Reuse shared literal eligibility, static atomic variable lowering and conditional execution. No dynamic operands, other calls, global initializer changes, forward mode or conditional grammar changes. Verify true/false, typed numeric comparison after C02, empty needle, limits, refusals, controls, both reports, repository and WASM.

### B38 S10 complete, 2026-12-15

Lotus variable37 became exact. Selected legacy/strict 1,864/3,173 (+1), 1,963 initialized, 1,948 successful and 1,039 FXAR0031 refusals. Ordinary byte-identical at 2,472. Verified true and false branch behavior, numeric equality precedence, Unicode, empty needle, 4,096 and 4,097 bytes, budgets, cancellation and reuse. Non-XML whitespace anywhere in the call remains conservatively excluded. 694 focused, 3,070 runnable workspace tests, repository checks, official WASM, both reports and 597 source hashes passed. 10/30, zero streak.

[Selected](evidence/b38-s10-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s10-baseline-report-2026-12-15.txt), [identity](evidence/b38-s10-run-identity-2026-12-15.json).

### B38 S11 declared, 2026-12-15

Lotus sort32 (485..517), sort33 (484..529) and sort34 (467..511) refuse a single dynamic sort control. Admit LegacyNormal iteration over a single named child with a sole implicit-context key and one visible bare variable AVT (ASCII NCName, 4,096 bytes maximum). Limit combinations to data-type alone, order with numeric data-type, or case-order with en-US. Keep shared control evaluation, provenance and error timing. No dispatch, additional keys, dynamic language, multiple AVTs or collation changes. Verify numeric/text, ordering, ties, case, runtime FXST1044 versus XTDE0030, shape and scope guards, budgets, reuse, both reports and full gates.

### B38 S11 complete, 2026-12-15

Lotus sort32–34 became exact. Selected legacy/strict 1,867/3,173 (+3), 1,966 initialized, 1,951 successful and 1,036 FXAR0031 refusals. Ordinary byte-identical at 2,472. Verified stable ties, numeric and text order, case order, control budgets, cancellation and reuse. Bad data types produce Unsupported FXST1044 at execution. Invalid order and case-order values produce Invalid XTDE0030 at execution with stylesheet provenance. 697 focused, 3,073 runnable workspace tests, repository checks, official WASM, both reports and 598 source hashes passed.

S8–S11 gained eight selected matches. C02 changed neither report. Expected-error credits (141), mismatches (18), execution failures (15) and unusable reference exclusions (25) stayed fixed. No unexplained regression or provisional blocker. 11/30, zero streak.

[Selected](evidence/b38-s11-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s11-baseline-report-2026-12-15.txt), [identity](evidence/b38-s11-run-identity-2026-12-15.json).

### B38 C03 declared, 2026-12-15

Lotus sort35 reaches a variable child-name predicate. The shared key evaluator converts the variable to a single string before comparing it with name(.). Under [XPath 1.0 §3.4](https://www.w3.org/TR/1999/REC-xpath-19991116/#booleans), string against node-set equality is existential and scalar Boolean equality converts both operands to Boolean. Verify and repair this existing sort operation through the shared typed comparison operand. Preserve lexical QName matching, first matching element, stable ties, effective navigation, and charge each node-set comparison. No compilation or profile expansion. Verify ordinary regressions, existing traversal controls, repository, both reports and WASM.

### B38 C03 complete, 2026-12-15

The ordinary regression returned ABC instead of CBA when the second candidate name matched. The shared sort now preserves typed operands, uses charged candidate strings for node-sets, visits retained nodes through their effective owner and compares lexical prefixes without per-child QName formatting. Mixed, empty, Boolean, numeric, prefixed, repeated-name and control tests passed. The candidate list is retained for the current key evaluation and subject to existing node and text limits. 698 focused and 3,074 runnable workspace tests, repository checks, official WASM and 599 source hashes passed. Both reports byte-identical to S11. Still 11/30.

[Selected](evidence/b38-c03-selected-report-2026-12-15.txt), [ordinary](evidence/b38-c03-baseline-report-2026-12-15.txt), [identity](evidence/b38-c03-run-identity-2026-12-15.json).

### B38 S12 declared, 2026-12-15

Lotus sort35 (621..683) refuses ./*[name(.) = $sortcol]. Admit LegacyNormal for-each over two unprefixed named child steps, one explicit text key, shared child-name equality grammar in either direction and a visible ASCII variable. Bound the path and key to 4,096 bytes each. Exclude literal comparisons, dispatch, additional controls, other path shapes and forward mode. Verify lexical names, binding scope, typed keys, limits, cancellation, reuse, repository, official WASM and both full reports.

### B38 S12 complete, 2026-12-15

Lotus sort35 became exact. Selected legacy/strict 1,868/3,173 (+1), 1,967 initialized, 1,952 successful and 1,035 FXAR0031 refusals. Ordinary byte-identical at 2,472. Reused the shared variable predicate parser by borrowing the parsed name until lowering. Local/global, typed and reversed comparisons, first matching element, prefix distinction, out-of-scope and shape guards passed, including exact and one-less work limits, cancellation and reuse. 699 focused, 3,075 runnable workspace tests, repository checks, official WASM, both reports and 599 source hashes passed. 12/30, zero streak.

[Selected](evidence/b38-s12-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s12-baseline-report-2026-12-15.txt), [identity](evidence/b38-s12-run-identity-2026-12-15.json).

### B38 S13 declared, 2026-12-15

Lotus sort37 (479..540) refuses ./*[name(.) = 'never']. Within S12's LegacyNormal two-step iteration and sole explicit text key, allow a quoted ASCII NCName in place of the variable. Preserve the ordinary location-path predicate and sort-key evaluation. Exclude prefixed literals, extra predicates, inequality, other methods and scope expansion. Verify first match, prefixed homonyms, missing-key stability, both directions, bounds and controls, repository, WASM and full replays.

### B38 S13 complete, 2026-12-15

Lotus sort37 became exact. Selected legacy/strict 1,869/3,173 (+1), 1,968 initialized, 1,953 successful and 1,034 FXAR0031 refusals. Ordinary byte-identical at 2,472. The existing path evaluator passes lexical name, first matching child, reversed and double-quoted operands and stable all-empty key tests. Shape exclusions, exact and one-less controls, cancellation, reuse, 700 focused, 3,076 runnable workspace tests, repository checks, official WASM, both full reports and 599 source hashes passed. 13/30, zero streak.

[Selected](evidence/b38-s13-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s13-baseline-report-2026-12-15.txt), [identity](evidence/b38-s13-run-identity-2026-12-15.json).

### B38 S14 declared, 2026-12-15

Lotus idkey37 (520..584), idkey38 (516..576) and idkey39 (536..587) refuse literal ID template patterns with a single direct child and numeric attribute predicate. Admit only standalone LegacyNormal id('tokens')/child[@attr > N] or wildcard child within 4,096 ASCII bytes. Require one or more unprefixed ASCII name tokens, unqualified attribute and unsigned i32 threshold. Reuse compiled ID lookup, shared predicate and typed source. No union, descendant, extra filter, external acquisition, version change or separate non-ID pattern expansion. Check typed versus untyped, exact depth, wildcard, XML S and namespaces, bounds, cancellation, reuse, both replays, repository and WASM.

### B38 S14 complete, 2026-12-15

Lotus idkey37 and idkey39 became exact. The ID pattern in idkey38 cleared, leaving standalone r[@size > 17] at 675..714 unsupported. No added refusals. Selected legacy/strict XML exact 1,869 to 1,871 of 3,173, initialized 1,968 to 1,970, successful 1,953 to 1,955, FXAR0031 1,034 to 1,032. Two more source internal subsets reached the typed-ID path. Unchanged 141 expected-error credits, 18 XML mismatches, 15 execution failures and 25 unusable references. Ordinary report byte-identical at 2,472. S12 through S14 gained four selected exact cases in total.

Typed and untyped IDs, direct depth, wildcard and named tests, namespaces, XML whitespace, control boundaries, cancellation and reuse passed. Verified 701 focused tests, 3,077 runnable workspace tests, repository checks, official WASM, both full replays, 599 source hashes and two report hashes. 14/30, zero streak, no provisional blocker.

[Selected](evidence/b38-s14-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s14-baseline-report-2026-12-15.txt), [identity](evidence/b38-s14-run-identity-2026-12-15.json).

### B38 C04 declared, 2026-12-15

Before S15, check the shared Boolean attribute-number match used by Lotus idkey38 (675..714). Both source and temporary paths trim Unicode whitespace as expression syntax. Source also copies the attribute outside the existing controlled accessor. Pin XPath 1.0 numeric conversion with XML S and nonbreaking spaces, borrow through the controlled source accessor and use the existing numeric string parser on both paths. No grammar or priority change. Verify both reports and repository gates separately.

### B38 C04 complete, 2026-12-15

The source and temporary tests both produced YYYNNN before repair and YNNNNN after. XPath 1.0 section 4.4 numeric conversion now accepts XML S around 17.5 and rejects leading and trailing NBSP around 18 on both trees. The source borrows via attribute_string_value_controlled with the existing XDM string-value charge. Both 3,173-case reports byte-identical at selected 1,871 and ordinary 2,472. Regression, 701 focused, 3,078 runnable workspace tests, repository gates, WASM and 599 source hashes passed. Repair outside the counter, still 14/30.

[Selected](evidence/b38-c04-selected-report-2026-12-15.txt), [ordinary](evidence/b38-c04-baseline-report-2026-12-15.txt), [identity](evidence/b38-c04-run-identity-2026-12-15.json).

### B38 S15 declared, 2026-12-15

Lotus idkey38 now refuses r[@size > 17] at 675..714. Admit one standalone LegacyNormal named element with one unqualified numeric attribute greater than an unsigned i32 literal. Limit to 4,096 ASCII bytes. Require the shared typed predicate, preserve shared priority and C04 conversion. Exclude unions, wildcard, other relations, signs, additional filters and version changes. Stop after priority, numeric, namespace, exact and one-less budgets, cancellation, reuse, repository and WASM checks and both full replays.

### B38 S15 complete, 2026-12-15

Lotus idkey38 alone cleared, now exact. Selected legacy/strict XML exact 1,871 to 1,872 of 3,173, initialized 1,970 to 1,971, successful 1,955 to 1,956, FXAR0031 1,032 to 1,031. One additional typed-ID source reached parsing. No new refusal or regression. Ordinary byte-identical at 2,472. Explicit priority 2, predicate versus bare name, namespaces, XML S, NBSP, charged attribute reads and cancellation/reuse passed. 702 focused, 3,079 runnable workspace tests, repository checks, official WASM, both replays and 599 source hashes passed. 15/30, zero streak.

[Selected](evidence/b38-s15-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s15-baseline-report-2026-12-15.txt), [identity](evidence/b38-s15-run-identity-2026-12-15.json).

### B38 S16 declared, 2026-12-15

Microsoft Sorting__91753 (510..532) refuses the second of four bare English language spellings. Admit ASCII En, eN and EN only on a sole for-each default text sort with lang as its only attribute. Preserve existing en and en-US admission and reuse the shared static language compiler. Exclude other locales, AVTs, dispatch, unions, multiple keys and explicit key controls from this increment. Stop after stable tie, refusal, budget, cancellation/reuse, repository, WASM and both full replay checks.

### B38 S16 complete, 2026-12-15

Microsoft Sorting__91753 alone moved from unsupported to XML mismatch. Both profiles produced identical comparison traces with the same four ordered lists as the archive. Only the expected trace has CRLF after the declaration and inside the first br. No serializer or comparator change. Selected legacy/strict XML exact unchanged at 1,872 of 3,173, initialized 1,971 to 1,972, successful 1,956 to 1,957, mismatches 18 to 19, FXAR0031 1,031 to 1,030. Ordinary byte-identical at 2,472. No lost matches. The named language blocker is closed. Stable ties, scope refusals, controls, 703 focused, 3,080 runnable workspace tests, repository checks, official WASM, both replays and 599 source hashes passed. 16/30, zero streak.

[Selected](evidence/b38-s16-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s16-baseline-report-2026-12-15.txt), [identity](evidence/b38-s16-run-identity-2026-12-15.json).

### B38 S17 declared, 2026-12-15

Microsoft Template_Bug85313 (324..360) and Template_Bug85313_1 (215..251) refuse //foo[true()] on opposite sides of a named template. Admit standalone LegacyNormal //name[true()] only within 4,096 ASCII bytes using the shared normalized single-step descendant path and existing priority. No other predicates, unions, prefixed names, wildcard, extra steps or local binding expansion. Stop after direct, nested, namespace, priority, negative and control tests, both full replays and repository/WASM gates.

### B38 S17 complete, 2026-12-15

Both reports byte-identical at selected 1,872 and ordinary 2,472 of 3,173. The two named Microsoft cases cleared //foo[true()] and moved to the local variable at 260..301 and 335..376 respectively. No other moved or new refusals. Direct, nested and document-element matches, namespace, default and explicit priority, exclusions, budget, cancellation/reuse, 704 focused tests, 3,081 runnable workspace tests, repository gates, official WASM, both replays and 599 source hashes passed. 17/30, named blocker closed, zero streak.

[Selected](evidence/b38-s17-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s17-baseline-report-2026-12-15.txt), [identity](evidence/b38-s17-run-identity-2026-12-15.json).

### B38 S18 declared, 2026-12-15

Microsoft Template_Bug85313 and Template_Bug85313_1 both now refuse the local *[1] selection in a dormant template. Admit only that exact LegacyNormal local variable selector via compile_select_variable. No other positions, axes, global bindings, parameter changes or template reachability shortcuts. Prove live selection of the first element including namespace, text siblings and empty focus children, control limits, cancellation and reuse. Stop after both full reports, workspace and WASM verification.

### B38 S18 complete, 2026-12-15

Microsoft Template_Bug85313 and Template_Bug85313_1 both became exact. Selected legacy/strict XML exact 1,872 to 1,874 of 3,173, initialized 1,972 to 1,974, successful 1,957 to 1,959, FXAR0031 1,030 to 1,028. No added refusals or lost matches. Ordinary byte-identical at 2,472. Live variable reads and existential equality verified first-element selection separately from the dormant templates, including empty children, namespaces and text siblings. Variable copy-of remains guarded. Negative shapes, exact and one-less limits, cancellation/reuse, 705 focused tests, 3,082 runnable workspace tests, repository gates, official WASM, both replays and 599 source hashes passed.

S15 through S18 gained three selected matches. One newly executable sorting mismatch is documented under S16. Expected-error credits (141), execution failures (15) and unusable references (25) stayed fixed. C04 closed separately. 18/30, zero streak, no provisional blocker.

[Selected](evidence/b38-s18-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s18-baseline-report-2026-12-15.txt), [identity](evidence/b38-s18-run-identity-2026-12-15.json).

### B38 C05 declared, 2026-12-15

Lotus boolean58/59 need variable versus string equality. Before selected admission, verify shared XPath 1.0 section 3.4 scalar precedence on direct Boolean and numeric variables compared with string literals. Reuse typed operands and existing numeric conversion. Preserve global initialization guards, string values, node-set traversal, error timing and outer negation. No grammar change. Test ordinary value-of and if, both profiles, repository and WASM gates.

### B38 C05 complete, 2026-12-15

Reproduced on an ordinary Boolean contains result versus the nonempty string 'false'. Both value-of and if treated the variable as text. Reused typed_numeric_operand and number_equals after existing node-set handling outside global initialization. Boolean truth, empty text, numeric '02', XML S versus NBSP, nonnumeric text, lexical strings and negation passed. Both 3,173-case reports byte-identical at selected 1,874 and ordinary 2,472. 706 focused, 3,083 runnable workspace tests, repository checks, WASM, both replays and 599 source hashes passed. Outside the counter at 18/30.

[Selected](evidence/b38-c05-selected-report-2026-12-15.txt), [ordinary](evidence/b38-c05-baseline-report-2026-12-15.txt), [identity](evidence/b38-c05-run-identity-2026-12-15.json).

### B38 S19 declared, 2026-12-15

Lotus boolean58 (624..663), boolean59 (437..477) and math84 (416..457) refuse local selections av//*, avj//k and av//h. Admit only LegacyNormal local name//name and name//* with unprefixed ASCII names within 4,096 bytes via compile_select_variable. No predicates, additional steps, globals, string comparisons or new ownership. Stop after direct, nested, namespace, absent, isolation, budget, cancellation/reuse, both profiles and repository/WASM checks.

### B38 S19 complete, 2026-12-15

Both aggregate reports byte-identical at selected 1,874 and ordinary 2,472 of 3,173. Only the three named refusals moved. Lotus boolean58 and boolean59 reached variable string comparison at 668..701 and 497..530. Lotus math84 reached variable copy-of at 460..488. Direct, nested, multiple branches, namespaces, missing paths, exact and one-less budgets, cancellation/reuse, 707 focused and 3,084 runnable workspace tests, repository gates, WASM and 599 source hashes passed. Named blocker closed, 19/30, zero streak.

[Selected](evidence/b38-s19-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s19-baseline-report-2026-12-15.txt), [identity](evidence/b38-s19-run-identity-2026-12-15.json).

### B38 S20 declared, 2026-12-15

Lotus boolean58 and boolean59 now refuse $x='foo'. Admit direct visible variables in LegacyNormal value-of equality and inequality against empty or ASCII alphanumeric quoted strings, either operand order, with one optional outer not(). Use the shared atomic comparison parser and lowering under the existing 4,096 ASCII byte bound. Keep unseen names, operators inside literals, additional expressions, conditional admission and copy-of excluded. Verify independently existential mixed/empty node sets, typed precedence, lexical comparisons, negation, controls, both replays and workspace/WASM checks.

### B38 S20 complete, 2026-12-15

Lotus boolean58 and boolean59 became exact. Selected legacy/strict XML exact 1,874 to 1,876 of 3,173, initialized 1,974 to 1,976, successful 1,959 to 1,961, FXAR0031 1,028 to 1,026. No new refusals. Ordinary byte-identical at 2,472. Mixed and empty sets, typed scalars, lexical '034' versus '34', reversed operands, negation, guards and controls passed. Verified 708 focused and 3,085 runnable workspace tests, repository gates, official WASM, both reports and 599 source hashes. 20/30, zero streak.

[Selected](evidence/b38-s20-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s20-baseline-report-2026-12-15.txt), [identity](evidence/b38-s20-run-identity-2026-12-15.json).

### B38 S21 declared, 2026-12-15

Lotus conflictres32 (657..695) refuses @*[name()='x1']. Admit standalone LegacyNormal shared AttributeNameEquals over an unprefixed ASCII NCName literal via name() or name(.) within 4,096 ASCII bytes. No union, computed names, namespace lookup, additional predicates or priority changes. Stop after priority, namespace, mode, negative, budget, cancellation and reuse tests, both replays, workspace and WASM.

### B38 S21 complete, 2026-12-15

Lotus conflictres32 alone became exact. Selected legacy/strict XML exact 1,876 to 1,877 of 3,173, initialized 1,976 to 1,977, successful 1,961 to 1,962, FXAR0031 1,026 to 1,025. Ordinary byte-identical at 2,472. No added refusal. Confirmed priority, mode, namespace, both name spellings, unsupported combinations and the existing invalid classification for a variable reference in a legacy pattern. Controls, 709 focused, 3,086 runnable workspace tests, repository gates, WASM, both reports and 599 source hashes passed. 21/30, zero streak.

[Selected](evidence/b38-s21-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s21-baseline-report-2026-12-15.txt), [identity](evidence/b38-s21-run-identity-2026-12-15.json).

### B38 S22 declared, 2026-12-15

Lotus conflictres33 (556..591) refuses node()[@x1]. Admit standalone LegacyNormal node()[@name] within 4,096 ASCII bytes through shared AnyElementWithAttribute. Only unqualified attribute presence. Keep other versions, unions, extra filters and namespace expansion guarded. Stop after priority, mode, empty attribute, namespace, non-element, controls, both full reports and workspace/WASM gates.

### B38 S22 complete, 2026-12-15

Lotus conflictres33 alone became exact. Selected legacy/strict XML exact 1,877 to 1,878 of 3,173, initialized 1,977 to 1,978, successful 1,962 to 1,963, FXAR0031 1,025 to 1,024. No new refusals. Ordinary byte-identical at 2,472. Mode, empty attributes, namespace, text, comment, PI, priority overrides, exclusions, controls, 710 focused and 3,087 runnable workspace tests, repository gates, official WASM, both full reports and 599 source hashes passed.

S19 through S22 gained four selected matches. Expected-error credits (141), XML mismatches (19), execution failures (15) and unusable references (25) remained fixed. Shared C05 closed separately. 22/30, zero streak, no provisional blocker.

[Selected](evidence/b38-s22-selected-report-2026-12-15.txt), [ordinary](evidence/b38-s22-baseline-report-2026-12-15.txt), [identity](evidence/b38-s22-run-identity-2026-12-15.json).

### B38 S23 declared, 2026-12-16

Lotus match29 (812..857) refuses //B//X. Admit standalone LegacyNormal //name//name with two unprefixed ASCII names within 4,096 bytes using the shared document-rooted match path. No predicates, unions, extra steps, wildcard, priority or membership changes. Stop after mode, priority, direct and nested descendants, namespace, unrelated branches, controls, full replays and repository/WASM gates.

### B38 S23 complete, 2026-12-16

Lotus match29 alone became exact. Selected legacy/strict XML exact 1,878 to 1,879 of 3,173, initialized 1,978 to 1,979, successful 1,963 to 1,964, FXAR0031 1,024 to 1,023. Ordinary byte-identical at 2,472. Direct and nested cases, namespaces, version guards, ties, explicit priority, mode and controls passed. Verified 710 focused and 3,087 runnable workspace tests, repository gates, WASM, both reports and 599 source hashes. 23/30, zero streak.

[Selected](evidence/b38-s23-selected-report-2026-12-16.txt), [ordinary](evidence/b38-s23-baseline-report-2026-12-16.txt), [identity](evidence/b38-s23-run-identity-2026-12-16.json).

### B38 S24 declared, 2026-12-16

Lotus conditional20 (369..417), Microsoft 84423 (242..288) and 84425 (161..207) refuse local position(). Admit that exact LegacyNormal select only through compile_select_variable. Exclude offsets, last(), globals, predicates and conditional extensions. Stop after nested focus, numeric typing, saved outer reads, guards, controls, both replays and repository/WASM checks.

### B38 S24 complete, 2026-12-16

Both reports byte-identical at selected 1,879 and ordinary 2,472 of 3,173. Only the three named refusals moved. Lotus conditional20 reached its when test at 451..477. Microsoft 84423 and 84425 reached later predicates at 292..376 and 258..333. Nested focus, numeric equality, scope, budget, cancellation and reuse passed in both profiles. 711 focused and 3,088 runnable workspace tests, repository gates, official WASM, both reports and 599 source hashes passed. Named blocker closed. 24/30, zero streak.

[Selected](evidence/b38-s24-selected-report-2026-12-16.txt), [ordinary](evidence/b38-s24-baseline-report-2026-12-16.txt), [identity](evidence/b38-s24-run-identity-2026-12-16.json).

### B38 S25 declared, 2026-12-16

Lotus conditional20 (451..477) refuses $level=1. Admit a standalone LegacyNormal xsl:when comparison of a visible unprefixed local variable on the left to an unsigned i32 literal, 4,096 ASCII bytes maximum. Use shared Boolean compilation and execution. Exclude if, globals, offsets, inequalities, reversed or compound comparisons. Stop after branch selection, typed equality, guards, controls, both corpus profiles, repository and WASM checks.

### B38 S25 complete, 2026-12-16

Lotus conditional20 alone became exact. Selected legacy/strict XML exact 1,879 to 1,880 of 3,173, initialized 1,979 to 1,980, successful 1,964 to 1,965, FXAR0031 1,023 to 1,022. Ordinary byte-identical at 2,472. Typed Boolean, integer, quoted numeric string, first branch and otherwise controls passed. Verified 712 focused and 3,089 runnable workspace tests, repository checks, WASM, both reports and 599 source hashes. 25/30, zero streak.

[Selected](evidence/b38-s25-selected-report-2026-12-16.txt), [ordinary](evidence/b38-s25-baseline-report-2026-12-16.txt), [identity](evidence/b38-s25-run-identity-2026-12-16.json).

### B38 S26 declared, 2026-12-16

Lotus copy30 (446..487) refuses literal key selection in copy-of. Admit LegacyNormal select-only copy with the existing bounded unqualified literal key grammar, shared compilation and XSLT 1.0 recovery. No dynamic arguments, tails, predicates, expanded declaration matching, authority or ownership change. Stop after document order, namespaces, missing value/key, guards, controls, both full profiles and workspace/WASM checks.

### B38 S26 complete, 2026-12-16

Lotus copy30 alone became exact. Selected legacy/strict XML exact 1,880 to 1,881 of 3,173, initialized 1,980 to 1,981, successful 1,965 to 1,966, FXAR0031 1,022 to 1,021. Ordinary byte-identical at 2,472. Document order, descendant namespace, empty value, unknown key XTDE1260 with provenance, guards and controls passed. Verified 713 focused and 3,090 runnable workspace tests, repository gates, WASM, both reports and 599 source hashes. 26/30, zero streak.

[Selected](evidence/b38-s26-selected-report-2026-12-16.txt), [ordinary](evidence/b38-s26-baseline-report-2026-12-16.txt), [identity](evidence/b38-s26-run-identity-2026-12-16.json).

### B38 S27 declared, 2026-12-16

Lotus select11 (399..442), select68 (473..523), string56 (423..463), string121 (366..401) and Microsoft LastFuncAppliedToNodesetBoundToVariable (262..313) refuse bare child names in local variables. Admit a single unprefixed ASCII NCName within 4,096 bytes in LegacyNormal locals via shared select lowering. No global, wildcard, qualified, variable path, iteration or function extension. Stop after scope, document order, cardinality, direct depth, namespace, negative, control, both replay and workspace/WASM checks.

### B38 S27 complete, 2026-12-16

Both reports byte-identical at selected 1,881 and ordinary 2,472 of 3,173. The five named cases plus Microsoft Keys__10050 and Variables__78164 moved to subsequent refusals. Direct depth, namespace, missing children, sibling order, cardinality, exclusions and controls passed. Verified 714 focused and 3,091 runnable workspace tests, repository gates, WASM, both reports and 599 source hashes. Named blocker closed. 27/30, zero streak.

[Selected](evidence/b38-s27-selected-report-2026-12-16.txt), [ordinary](evidence/b38-s27-baseline-report-2026-12-16.txt), [identity](evidence/b38-s27-run-identity-2026-12-16.json).

### B38 S28 declared, 2026-12-16

Microsoft Number__84683 (358..415) and Number__84694 (393..487) refuse apply-templates unions with explicit ./chapter/section arms. Allow a single ./ prefix per named child path under the existing edition-independent 2 to 8 arm and 1 to 8 named step limits. Keep absolute and plain arms unchanged. No .//, repeated prefixes, wildcards, predicates, attributes, numbering or comparison changes. Verify document order, duplicates, position and size, controls, both full profiles and repository/WASM gates. The ordinary 84683 reference is unusable.

### B38 S28 complete, 2026-12-16

Both aggregate reports byte-identical at selected 1,881 and ordinary 2,472 of 3,173. Only Microsoft 84683 and 84694 moved, to number instructions at 497..540 and 580..637. Explicit relative, mixed rooted, duplicate arms, document order, focus position and size, cancellation/reuse and exclusions passed. 714 focused, 3,091 runnable workspace tests, repository checks, official WASM, both reports and 599 source hashes passed. Named blocker closed. 28/30, zero streak.

[Selected](evidence/b38-s28-selected-report-2026-12-16.txt), [ordinary](evidence/b38-s28-baseline-report-2026-12-16.txt), [identity](evidence/b38-s28-run-identity-2026-12-16.json).

### B38 S29 declared, 2026-12-16

Microsoft Number__84683 (497..540) refuses count="section" format="A.". Admit LegacyNormal default single level with one plain named count, no from and a single upper or lower alphabetic token with period suffix. No pattern, selection, multiple, Roman, dynamic format or recovery changes. Test rollover, punctuation on an empty list, namespace, controls, exclusions, both profiles and workspace/WASM. Preserve unusable references.

### B38 S29 complete, 2026-12-16

Microsoft 84683 alone cleared initialization, executed and reached its unusable-reference exclusion (25 to 26). No exact credit. Selected legacy/strict 1,881 of 3,173, initialized 1,981 to 1,982, successful 1,966 to 1,967, FXAR0031 1,021 to 1,020. Ordinary byte-identical at 2,472. Empty-list suffix, namespace, alphabetic cases through Z and AA, guards and controls passed. Verified 715 focused and 3,092 runnable workspace tests, repository gates, WASM, both reports and 599 source hashes. Named blocker closed. 29/30, zero streak.

[Selected](evidence/b38-s29-selected-report-2026-12-16.txt), [ordinary](evidence/b38-s29-baseline-report-2026-12-16.txt), [identity](evidence/b38-s29-run-identity-2026-12-16.json).

### B38 S30 declared, 2026-12-16

Microsoft Number__84694 (580..637) refuses level="any" count="section" format="i.". Admit only LegacyNormal any level with one plain named count, no from and one Roman token plus period. Keep shared counting and existing Roman fallback outside 1 to 3,999. No selection, recovery, value, dynamic attribute or pattern changes. Test empty and prior counts, case, subtractive forms, range, exclusions, controls, both replays, repository and WASM. Complete the 30-slice review.

### B38 S30 complete, 2026-12-16

Microsoft 84694 alone became exact. Selected legacy/strict XML exact 1,881 to 1,882 of 3,173, initialized 1,982 to 1,983, successful 1,967 to 1,968, FXAR0031 1,020 to 1,019. Ordinary byte-identical at 2,472. Empty and prior counts, subtractive forms, range boundary at 3,999 and 4,000, guards and controls passed. The range fixture needed its own bounded event allowance. Production limits are unchanged. Verified 716 focused and 3,093 runnable workspace tests, repository gates, WASM, both reports and 599 source hashes. 30/30, zero streak.

[Selected](evidence/b38-s30-selected-report-2026-12-16.txt), [ordinary](evidence/b38-s30-baseline-report-2026-12-16.txt), [identity](evidence/b38-s30-run-identity-2026-12-16.json).

## Live B39 register, 2026-12-16

Complete at 30/30 with zero consecutive unproductive slices. Selected 1,915/3,173 (+33) and 142 expected-error credits (+1), ordinary 2,472/3,173 unchanged. [B38 review](evidence/b38-completion-review-2026-12-16.md) recorded Continue under standing maintainer authorization. Opening [selected 1,882](evidence/b38-s30-selected-report-2026-12-16.txt) and [ordinary 2,472](evidence/b38-s30-baseline-report-2026-12-16.txt) exact matches out of 3,173 from the [closing identity](evidence/b38-s30-run-identity-2026-12-16.json). Review at 30/30 or the first earlier trigger.

[B39 completion review](evidence/b39-completion-review-2026-12-16.md) recorded Continue. Seven shared repairs closed.

### B39 C01 declared, 2026-12-16

Lotus string56 (478..524) uses contains with a local node set and global literal. Shared conversion currently forces both operands into owned strings even when immutable scalar text is available. Retain the existing borrowed-or-owned values through the search. Preserve first-node conversion, order, charges, diagnostics and cancellation. No admission or algorithm change. Stop after ordinary mixed scalar/source checks, both 3,173-case replays and repository/WASM gates.

### B39 C01 complete, 2026-12-16

The shared search keeps the two conversion results borrowed where available. Ordinary tests cover reversed operands, descendant text, multiple and empty nodes, exact and short operation/instruction/result limits, cancellation and reuse. Empty selections need not visit nodes, so the common control matrix checks domains consumed for every input. 717 focused and 3,094 workspace tests passed, as did repository checks and WASM. Both reports byte-identical, 599 source and two report hashes verified. No change to 0/30 or the zero streak.

[Selected](evidence/b39-c01-selected-report-2026-12-16.txt), [ordinary](evidence/b39-c01-baseline-report-2026-12-16.txt), [identity](evidence/b39-c01-run-identity-2026-12-16.json).

### B39 S1 declared, 2026-12-16

Lotus string56 (478..524). Admit value-of contains with two visible simple variable names under the existing LegacyNormal ASCII and 4,096-byte limit. Share the ordinary recognition and lowering. No literal, nested, path, prefixed, unknown binding or general Boolean grammar expansion. Stop at both-profile conversion/control and negative checks, both full replays, repository checks and WASM.

### B39 S1 complete, 2026-12-16

The shared parser now takes an operand visibility check. Both profiles use the same conversion and search. Lotus string56 alone moved from FXAR0031 to exact. Selected 1,882 → 1,883, initialized 1,984, successful 1,969, FXAR0031 1,018. No other disposition changes or regressions. Ordinary byte-identical at 2,472. 717 focused and 3,094 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 1/30, zero streak.

[Selected](evidence/b39-s01-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s01-baseline-report-2026-12-16.txt), [identity](evidence/b39-s01-run-identity-2026-12-16.json).

### B39 S2 declared, 2026-12-16

Microsoft Whitespaces 91024 (170..205) refuses the standalone //SECTION[2] match. Admit LegacyNormal //name[N] in the existing bounded rooted match guard for one unqualified ASCII child and a positive decimal u32 position. Require shared compiled path proof. No unions, wildcards, multi-step or additional predicates, select grammar, cache or evaluator changes. Stop after per-parent, priority, namespace, control and refusal checks, both full replays, repository checks and WASM.

### B39 S2 complete, 2026-12-16

The compiled bounded path and one literal position now pass the standalone match guard. Microsoft 91024 became exact, 91025 reached FXST0008 for value-of without select, a separate expected-error credit (141 → 142). Selected 1,883 → 1,884, initialized 1,985, successful 1,970, FXAR0031 1,016. No other disposition changes or regressions. Ordinary byte-identical at 2,472. 718 focused and 3,095 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 2/30, zero streak.

[Selected](evidence/b39-s02-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s02-baseline-report-2026-12-16.txt), [identity](evidence/b39-s02-run-identity-2026-12-16.json).

### B39 S3 declared, 2026-12-16

Microsoft XSLTFunctions 84170–84173 (205..265, 205..263, 205..264, 205..263). Direct LegacyNormal value-of element-available with one compact literal QName in the XSLT namespace only. Reuse shared QName expansion and legacy template recognition. Confirm text and value-of true, names outside legacy template vocabulary false, and leave all other recognized facilities unsupported. Exclude conditions, variable/parameter bindings, forward versions, dynamic arguments, extensions, malformed names and function availability. Stop after capability and six-owner controls, both full replays, repository checks and WASM.

### B39 S3 complete, 2026-12-16

Direct selected value-of uses the shared literal QName expander with legacy recognition and explicit positive capabilities. Microsoft 84170–84173 and ElementAvailFunctionFalseTest became exact. The six-owner matrices retain refusals outside the newly admitted direct value case. Selected 1,884 → 1,889, initialized 1,990, successful 1,975, FXAR0031 1,011. Ordinary byte-identical at 2,472. No new mismatches or regressions. 719 focused and 3,096 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 3/30, zero streak.

[Selected](evidence/b39-s03-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s03-baseline-report-2026-12-16.txt), [identity](evidence/b39-s03-run-identity-2026-12-16.json).

### B39 C02 declared, 2026-12-16

Lotus string121 (405..470) leads to the shared normalized-variable translation path. Reproduce incorrect ordinary scalar/fragment rejection and retained-owner conversion. Preserve incremental node traversal, precedence, first-node semantics, XML whitespace, mapping order and charges. Bound translated-result construction before allocation and preserve cancellation. No selected admission, unrelated translation routes, grammar, new quotas or change to binding ownership. Stop after ordinary conversion and retained-view tests, exact/short controls, both full replays and repository/WASM gates.

### B39 C02 complete, 2026-12-16

Two ordinary tests reproduced XPTY0004 on a string and FXRT1017 on a selection from another document. Both now pass. Source traversal uses the effective owner and first node, other conversions use the shared legacy string reader. The translator reuses the XPath mapping function, counts output bytes with cancellation polls, then fills the charged result directly. The normalized input and mapping tables remain temporary storage. Tests include fragments, numbers, Booleans, XML whitespace versus NBSP, Unicode expansion, deletion, duplicate search characters, both whitespace representations, short/exact limits, cancellation and reuse. 721 focused and 3,099 workspace tests passed, repository and WASM green. Both reports byte-identical, 599 source and two report hashes verified. 3/30, zero streak.

[Selected](evidence/b39-c02-selected-report-2026-12-16.txt), [ordinary](evidence/b39-c02-baseline-report-2026-12-16.txt), [identity](evidence/b39-c02-run-identity-2026-12-16.json).

### B39 S4 declared, 2026-12-16

Lotus string121 (405..470). Admit direct LegacyNormal value-of translate(normalize-space($name), literal, literal) with one visible simple variable and two single ASCII character mappings in the existing 4,096-byte ASCII guard. Reuse shared compiler and C02. No mapping variables, extra arguments, wider nested forms, binding changes or forward-mode expansion. Stop after selected conversion/control and negative tests, both full replays, repository and WASM.

### B39 S4 complete, 2026-12-16

Lotus string121 alone moved from FXAR0031 to exact. Selected 1,889 → 1,890, initialized 1,991, successful 1,976, FXAR0031 1,010. Other dispositions unchanged. Ordinary byte-identical at 2,472. 722 focused and 3,100 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 4/30, zero streak.

[Selected](evidence/b39-s04-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s04-baseline-report-2026-12-16.txt), [identity](evidence/b39-s04-run-identity-2026-12-16.json).

### B39 S5 declared, 2026-12-16

Microsoft XSLTFunctions ElementAvailFunctionTrueTest (318..424) queries apply-templates through the default namespace. Add only apply-templates to S3 positive capabilities, requiring demonstration of actual selected dispatch and QName expansion including prefix alias, foreign and missing default bindings. Preserve restrictions on other capabilities, functions, call sites and versions. Stop after controls, both full replays, repository and WASM.

### B39 S5 complete, 2026-12-16

Microsoft ElementAvailFunctionTrueTest alone moved from FXAR0031 to exact. Selected 1,890 → 1,891, initialized 1,992, successful 1,977, FXAR0031 1,009. Other dispositions unchanged. Ordinary byte-identical at 2,472. 723 focused and 3,101 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 5/30, zero streak.

[Selected](evidence/b39-s05-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s05-baseline-report-2026-12-16.txt), [identity](evidence/b39-s05-run-identity-2026-12-16.json).

### B39 S6 declared, 2026-12-16

Microsoft 84053, 84054, 84056, 84058 and 84111. Direct LegacyNormal value-of function-available with one compact ASCII literal unqualified QName only. Reuse shared QName expansion and distinguish the 27 [XPath 1.0 §4](https://www.w3.org/TR/1999/REC-xpath-19991116/#corelib) functions and nine [XSLT 1.0 §§12,15](https://www.w3.org/TR/1999/REC-xslt-19991116/#fallback) functions from actual capabilities. Checked [XPath errata](https://www.w3.org/1999/11/REC-xpath-19991116-errata/) and [XSLT errata](https://www.w3.org/1999/11/REC-xslt-19991116-errata/) for applicable library changes. The ordinary table excludes unparsed-entity-uri, which remains recognized. Pin current, format-number and function-available against actual execution, false only outside the standard function set and unsupported for all other standard functions. No changes to ordinary answers, conditional or binding owners, forward versions, arity, dynamic or extension calls. Stop after focused controls, both full replays, repository and WASM.

### B39 S6 complete, 2026-12-16

All five named Microsoft cases moved from FXAR0031 to exact. The shared name set now distinguishes standard recognition from each policy's answers. Independent guard review found no new refusal leak. Selected 1,891 → 1,896, initialized 1,997, successful 1,982, FXAR0031 1,004. Other dispositions unchanged. Ordinary byte-identical at 2,472. 724 focused and 3,102 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 6/30, zero streak.

[Selected](evidence/b39-s06-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s06-baseline-report-2026-12-16.txt), [identity](evidence/b39-s06-run-identity-2026-12-16.json).

### B39 C03 declared, 2026-12-16

Independent C02 review found that the new destination starts empty despite already knowing its charged UTF-8 byte count. Reserve that count for new nodes only after both charges succeed. No change to existing nodes, limits, accounting order, translation or admission. Pin short-limit rejection before creation and preallocated capacity before filling. Stop after focused controls, unchanged full replays, repository and WASM.

### B39 C03 complete, 2026-12-16

The new destination reserves the charged byte length. The focused capacity check confirms no published node with zero node budget or one byte short, and sufficient capacity on exact admission before any writes. Both reports byte-identical to S6. From S3 through C03 seven named FXAR0031 refusals became exact with no new refusals, no ordinary report change and no unexplained regressions. Selected expected-error credits 142, XML mismatches 19, unusable references 26 and execution failures 15 unchanged. 724 focused selected and 3,103 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 6/30, zero streak.

[Selected](evidence/b39-c03-selected-report-2026-12-16.txt), [ordinary](evidence/b39-c03-baseline-report-2026-12-16.txt), [identity](evidence/b39-c03-run-identity-2026-12-16.json).

### B39 S7 declared, 2026-12-16

Lotus numberformat19 (353..405). Admit a single standalone LegacyNormal named minus-sign declaration and direct literal format-number using the identical unqualified ASCII name (1–128 bytes), numeric literal and 1–128 byte 0#., picture. Preserve shared QName resolution, sign validation and separate default format. Exclude alternate properties, dynamic or unmatched names, prefixes, duplicates, composed graphs and forward mode. Stop after named/default, scope, refusal and control tests, both full replays, repository checks and WASM.

### B39 S7 paused, C04 investigation declared, 2026-12-16

A shared finalization audit found no traversal of Xslt10ValueOfTreeVariable or Xslt10Message. Treat the first S7 run as exploratory only. Restore the S6 source hashes before reproducing ordinary and selected unnamed minus-sign behavior inside these two owners. If confirmed, apply the existing finalizer to those operands only. No new graph, symbol, binding or message semantics. Require focused controls, both full replays, repository and WASM before resuming S7.

### B39 C04 complete, S7 resumed, 2026-12-16

Verified all 599 C03 input hashes before adding the reproducer. Ordinary execution returned -2 and message -3 where the declared sign required _2 and _3. The existing decimal finalizer now visits Xslt10ValueOfTreeVariable and Xslt10Message. Both profiles passed output, message, limit, cancellation and reuse checks. 725 focused and 3,104 workspace tests passed, repository and WASM green, both full reports byte-identical to C03, 599 source and two report hashes verified. 6/30, zero streak. Resume the original S7 scope with a named nested regression. Replace exploratory S7 reports with the verified post-repair run.

[Selected](evidence/b39-c04-selected-report-2026-12-16.txt), [ordinary](evidence/b39-c04-baseline-report-2026-12-16.txt), [identity](evidence/b39-c04-run-identity-2026-12-16.json).

### B39 S7 complete, 2026-12-16

Lotus numberformat19 moved from FXAR0031 to exact. Numberformat27 and 30 remain unsupported at their product and prefix calls (516..596 and 502..565). Selected 1,896 → 1,897, initialized 1,998, successful 1,983, FXAR0031 1,003. Other dispositions unchanged. Ordinary byte-identical at 2,472. 728 focused and 3,107 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 7/30, zero streak.

[Selected](evidence/b39-s07-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s07-baseline-report-2026-12-16.txt), [identity](evidence/b39-s07-run-identity-2026-12-16.json).

### B39 S8 declared, 2026-12-16

Lotus numberformat27 (516..596). In S7's named minus-sign call only, admit the existing default-format literal product subset with a simple numeric picture or two plain numeric subpictures. Reuse product and numeric picture checks. Exclude other arithmetic, variable operands, bare negative right operands, multiple separators, affixes, scaling, and changes to standalone, visibility or name restrictions. Stop after product, picture and control tests, both full replays, repository and WASM.

### B39 S8 complete, 2026-12-16

Lotus numberformat27 alone moved from FXAR0031 to exact. Selected 1,897 → 1,898, initialized 1,999, successful 1,984, FXAR0031 1,002. Other dispositions unchanged. Ordinary byte-identical at 2,472. 729 focused and 3,108 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 8/30, zero streak.

[Selected](evidence/b39-s08-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s08-baseline-report-2026-12-16.txt), [identity](evidence/b39-s08-run-identity-2026-12-16.json).

### B39 S9 declared, 2026-12-16

Lotus numberformat30 (502..565). Admit one literal minus prefix on LegacyNormal numeric literal calls with a plain 0#., body. The two-argument form permits a hyphen, and S7 named calls permit a hyphen or the named minus symbol. Preserve the formatter's implicit sign before the literal prefix. Keep products, multiple prefixes, suffixes, paired pictures, scaling, other symbols and graph expansion outside this increment. Stop after sign-order, default/named, boundary and resource controls, both full replays, repository and WASM.

### B39 S9 complete, 2026-12-16

Lotus numberformat30 alone moved from FXAR0031 to exact. Selected 1,898 → 1,899, initialized 2,000, successful 1,985, FXAR0031 1,001. Other dispositions unchanged. Ordinary byte-identical at 2,472. 730 focused and 3,109 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 9/30, zero streak.

[Selected](evidence/b39-s09-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s09-baseline-report-2026-12-16.txt), [identity](evidence/b39-s09-run-identity-2026-12-16.json).

### B39 C05 declared, 2026-12-16

Lotus select11 and sort40 led to a shared for-each variable audit. Same-owner iteration clones every node ID before the shared sorter even when it returns the input unchanged. Remove the input vector copies for variable iteration with borrowed slices, preserving owned selections, existing cross-document transfer charges, sort control evaluation before singleton return, stable order, context and frame lifetime. No change to quotas, selected admission, temporary tree iteration or cross-document authority. Stop after sorted and unsorted reuse, size and cancellation controls, both full replays, repository and WASM.

### B39 C05 complete, 2026-12-16

Variable iteration borrows the node-ID slice through the shared sort key reader. Empty, singleton and unsorted selections keep their input storage. Existing owned callers retain their owned fast path, and cross-document transfer retains its original charge. Stable ties, focus order after sorting, exact/short visit limits, cancellation and reuse passed. No speed or allocation measurement claimed. 730 focused and 3,110 workspace tests passed, repository and WASM green, both reports byte-identical to S9, 599 source and two report hashes verified. 9/30, zero streak. Selected variable iteration remains guarded pending a proof of binding kind.

[Selected](evidence/b39-c05-selected-report-2026-12-16.txt), [ordinary](evidence/b39-c05-baseline-report-2026-12-16.txt), [identity](evidence/b39-c05-run-identity-2026-12-16.json).

### B39 S10 declared, 2026-12-16

Lotus match16 (632..675). Admit only standalone LegacyNormal ancestor//leaf[N] and ancestor//leaf[position() != N] matches with unqualified ASCII names and positive decimal u32 positions, within 4,096 bytes. Use existing shared compiled path and sibling-boundary forms. No leading slash, unions, other predicates, forward-mode extension, select, cache or evaluator changes. Preserve the former forward refusal and test per-parent child positions, intervening names, namespaces, priority, limits and cancellation. Stop after focused gates, both full replays, repository and WASM.

### B39 S10 complete, 2026-12-16

Lotus match16 alone moved from FXAR0031 to exact. Selected 1,899 → 1,900, initialized 2,001, successful 1,986, unsupported FXAR0031 1,000. Other dispositions unchanged. Ordinary byte-identical at 2,472. 731 focused and 3,111 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 10/30, zero streak.

[Selected](evidence/b39-s10-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s10-baseline-report-2026-12-16.txt), [identity](evidence/b39-s10-run-identity-2026-12-16.json).

### B39 S11 declared, 2026-12-16

Lotus copy46 (628..674). Admit LegacyNormal direct child wildcard copy-of filtered by local-name() equality to a quoted ASCII NCName, raw ASCII up to 4,096 bytes. Require shared location-path lowering and preserve legacy recovery. No descendant, attribute, namespace axis, union, extra predicate, explicit argument, dynamic comparison or forward-version extension. Stop after namespace and effective-view checks, exact/short controls, cancellation and reuse, both full replays, repository and WASM.

### B39 S11 complete, 2026-12-16

Lotus copy46 alone moved from FXAR0031 to exact. Selected 1,900 → 1,901, initialized 2,002, successful 1,987, unsupported FXAR0031 999. Other dispositions unchanged. Ordinary byte-identical at 2,472. 733 focused and 3,113 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 11/30, zero streak. Inherited namespace copying retains the existing shared scope traversal and charges. No per-binding quota or allocation measurement inferred.

[Selected](evidence/b39-s11-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s11-baseline-report-2026-12-16.txt), [identity](evidence/b39-s11-run-identity-2026-12-16.json).

### B39 C06 declared, 2026-12-16

Lotus math104 (428..471) and Microsoft Number 84431 (212..252) lead to the shared XSLT 1.0 context-number NaN test. Reproduce non-XML whitespace being trimmed by the expression-literal parser. Use the existing XPath 1.0 numeric string parser if confirmed, preserving conversion order, charges, controlled XDM traversal and all other forms. No selected admission. Stop at ordinary lexical and control tests, both full replays and repository/WASM verification.

### B39 C06 complete, 2026-12-16

Ordinary execution initially reported a number for 42 surrounded by U+00A0. The existing XPath 1.0 numeric string conversion now preserves non-XML spaces while allowing XML whitespace. Tests cover both NaN tests, mirrored equality, split text, signs, decimals, exponent refusal, empty values, short/exact limits, cancellation and reuse. Both reports byte-identical. 734 focused and 3,114 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 11/30, zero streak.

[Selected](evidence/b39-c06-selected-report-2026-12-16.txt), [ordinary](evidence/b39-c06-baseline-report-2026-12-16.txt), [identity](evidence/b39-c06-run-identity-2026-12-16.json).

### B39 S12 declared, 2026-12-16

Lotus math104 (428..471) and Microsoft Number 84431 (212..252). Admit direct LegacyNormal if/when tests for contains(number(.),'NaN') and string(number(.))='NaN' including mirrored equality. Use the shared Boolean compiler with 4,096-byte ASCII guard. No additional operands, literals, Boolean composition, forward mode or value-of grammar. Stop after both-profile C06 controls and refusal tests, both full replays, repository and WASM.

### B39 S12 complete, 2026-12-16

Lotus math104 and Microsoft Number 84431 moved from FXAR0031 to exact. Selected 1,901 → 1,903, initialized 2,004, successful 1,989, unsupported FXAR0031 997. No other disposition changes. Ordinary byte-identical at 2,472. Direct condition eligibility now has a private helper. 734 focused and 3,114 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 12/30, zero streak.

[Selected](evidence/b39-s12-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s12-baseline-report-2026-12-16.txt), [identity](evidence/b39-s12-run-identity-2026-12-16.json).

### B39 C07 declared, 2026-12-16

Microsoft Miscellaneous 84430 (306..380) leads to a full translated temporary used only for starts-with. Preserve controlled complete source conversion and the existing two-operation charge. Compare translated scalars only until the prefix is decided using the shared mapping function and polling cancellation through deletions. No selected admission, change to translation semantics, quota or parser expansion. Stop after complete-translation differential controls, both full replays, repository and WASM.

### B39 C07 complete, 2026-12-16

The shared predicate now stops comparing once the prefix is decided. It still converts the complete source string and retains the existing mapping tables, but no complete translated output. The ordinary differential checks 56 combinations including deletion, duplicate search characters, empty values and Unicode with control limits, cancellation and reuse. Both reports byte-identical. 735 focused and 3,115 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 12/30, zero streak.

[Selected](evidence/b39-c07-selected-report-2026-12-16.txt), [ordinary](evidence/b39-c07-baseline-report-2026-12-16.txt), [identity](evidence/b39-c07-run-identity-2026-12-16.json).

### B39 S13 declared, 2026-12-16

Microsoft Miscellaneous 84430 (306..380). Only direct LegacyNormal xsl:if starts-with(translate(., search, replacement), prefix) through the shared compiler. Require three compact literal arguments (up to 128 UTF-8 bytes each, no embedded quotes), expression at most 4,096 bytes. No extension to choose, other input paths, variables, composition, malformed literals or forward versions. Stop after differential controls, negative checks, both full replays, repository and WASM.

### B39 S13 complete, 2026-12-16

Microsoft Miscellaneous 84430 alone moved from FXAR0031 to exact. Selected 1,903 → 1,904, initialized 2,005, successful 1,990, unsupported FXAR0031 996. Other dispositions unchanged. Ordinary byte-identical at 2,472. 736 focused and 3,116 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 13/30, zero streak.

[Selected](evidence/b39-s13-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s13-baseline-report-2026-12-16.txt), [identity](evidence/b39-s13-run-identity-2026-12-16.json).

### B39 S14 declared, 2026-12-16

Lotus select11 (457..487). Admit unsorted LegacyNormal for-each over a bare ASCII local variable only when its compiled declaration selects a single relative named child step. Carry that evidence by lexical slot within the selected compiler and use shared ForEachVariable execution. Exclude globals and collisions with them, parameters, aliases, temporary trees, other paths, sorting and forward versions. Stop after lexical visibility, focus, reuse, limits and refusal tests, both full reports, repository and WASM checks.

### B39 S14 complete, 2026-12-16

Only Lotus select11 moved from FXAR0031 to exact. Selected 1,904 → 1,905, initialized 2,006, successful 1,991. Ordinary byte-identical at 2,472. The compiler propagates positions in the existing lexical prefix, with no new runtime state. Empty, singleton and multiple selections passed exact and one-less visit budgets, cancellation and reuse. The empty input finishes before a fixed third cancellation signal, so the test now schedules it within the measured work. 738 focused and 3,118 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 14/30, zero streak.

[Selected](evidence/b39-s14-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s14-baseline-report-2026-12-16.txt), [identity](evidence/b39-s14-run-identity-2026-12-16.json).

### B39 S15 declared, 2026-12-16

Lotus sort40 still refuses the variable iteration at 469..502. Admit one static numeric context sort (implicit or explicit dot, ascending or descending) over a proven local selection of one or two named child steps in LegacyNormal. Preserve the one-step unsorted limit. No aliases, globals, temporary trees, predicates, sort expressions, multiple keys, language, case-order or dynamic controls. Reuse the shared sort compiler and variable executor. Stop after numeric conversion, stable ties, sorted focus, limits, reuse and refusal checks, both profiles, repository and WASM.

### B39 S15 complete, 2026-12-16

Only Lotus sort40 moved from FXAR0031 to exact. Selected 1,905 → 1,906, initialized 2,007, successful 1,992. Ordinary byte-identical at 2,472. Numeric order in both directions, NaN, stable equal keys, sorted positions, caller focus, limits, cancellation, reuse and exclusions passed. 740 focused and 3,120 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 15/30, zero streak.

[Selected](evidence/b39-s15-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s15-baseline-report-2026-12-16.txt), [identity](evidence/b39-s15-run-identity-2026-12-16.json).

### B39 S16 declared, 2026-12-16

Lotus position78 (519..580), position79 (551..612) and Microsoft TestOfPrecedingAxis (343..404) first refuse the same local count. Admit only LegacyNormal local select="count(preceding::text())" through the shared ContextCountPathVariable compiler and controlled evaluator. No general count grammar, variable position predicates, reverse-axis dispatch, parameter changes or forward-compatible declarations. Stop after effective whitespace, axis membership, controls and exclusions, both replays, repository and WASM. Trace subsequent failures independently.

### B39 S16 complete, 2026-12-16

Both reports byte-identical, selected 1,906 and ordinary 2,472. Three traced FXAR0031 failures moved past the local count. Lotus position78 and Microsoft TestOfPrecedingAxis reached a bound reverse-axis predicate, Lotus position79 reached apply-templates. This closes the named count blocker without exact credit. 742 focused and 3,122 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 16/30, zero streak.

[Selected](evidence/b39-s16-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s16-baseline-report-2026-12-16.txt), [identity](evidence/b39-s16-run-identity-2026-12-16.json).

### B39 S17 declared, 2026-12-16

Lotus position78 (1072..1121) and Microsoft TestOfPrecedingAxis (896..945). Admit only the LegacyNormal value expression preceding::text()[$name] with a bare visible ASCII variable through the shared variable predicate compiler. Keep explicit comparisons, other axes, dispatch, arithmetic, parameter passing and forward versions unchanged. Stop after reverse numeric proximity, Boolean coercion, empty selections, visibility diagnostics, control limits, both reports, repository and WASM.

### B39 S17 complete, 2026-12-16

Both reports byte-identical. Selected 1,906, ordinary 2,472. Lotus position78 and Microsoft TestOfPrecedingAxis moved past their variable predicates to with-param arithmetic (1211..1259 and 1035..1083). Shared numeric reverse proximity, string truth, missing binding diagnostics, limits and exclusions passed. A computed count supplies zero without widening the positive local integer grammar. 744 focused and 3,124 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 17/30, zero streak with the named predicate blocker closed.

[Selected](evidence/b39-s17-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s17-baseline-report-2026-12-16.txt), [identity](evidence/b39-s17-run-identity-2026-12-16.json).

### B39 S18 declared, 2026-12-16

Lotus position79 (732..781). Admit only an empty LegacyNormal apply-templates with sole select="preceding::text()" using the shared dispatch compiler. No mode, predicates, sorting, parameters, other kinds, forward versions or arithmetic. Stop after document-order positions and size, effective whitespace, empty selection, focus restoration, refusal and control tests, both full replays, repository and WASM.

### B39 S18 complete, 2026-12-16

Lotus position79 alone moved from FXAR0031 to exact. Selected 1,906 → 1,907, initialized 2,008, successful 1,993, FXAR0031 unsupported 993. Document-order dispatch, positions and size, effective whitespace, empty input selection, restored focus, limits and refusals passed. 745 focused and 3,125 workspace tests passed, repository and WASM green, 599 source and two report hashes verified. 18/30, zero streak.

Across S14–S18 the selected report gained select11, sort40 and position79 with no lost matches. The 142 expected-error credits, 19 XML mismatches, 15 execution failures and 26 unusable references remain separate and unchanged. Ordinary reports remained byte-identical at 2,472 throughout. The two remaining recursive cases advanced to argument arithmetic.

[Selected](evidence/b39-s18-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s18-baseline-report-2026-12-16.txt), [identity](evidence/b39-s18-run-identity-2026-12-16.json).

### B39 S19 declared, 2026-12-16

Lotus position78 (1211..1259) and Microsoft TestOfPrecedingAxis (1035..1083) both stop at the recursive named argument $this + 1. Pin the ordinary numeric argument first. B24 C02 deliberately retained exact-decimal variable lexical eligibility, including unsupported nonnumeric strings. Keep it and modern semantics intact. Admit only LegacyNormal named calls with compatible shared lowering, a visible local ASCII variable plus literal 1 and bounded XML whitespace. No apply-templates, global-only arguments, other operators, content constructors or forward versions. Stop after recursion, numeric proximity, lexical limits, binding diagnostics, budgets, cancellation, reuse, full reports, repository and WASM.

### B39 S19 complete, 2026-12-16

Lotus position78 and Microsoft TestOfPrecedingAxis alone moved from FXAR0031 to exact. Selected 1,907 → 1,909, initialized 2,010, successful 1,995. Ordinary byte-identical at 2,472. Ordinary first, then both paths verified binary64 rounding, XPath whitespace and sign handling and FXRT1022 for out-of-domain operands. Recursive numeric proximity, dormant missing binding, global refusal, exact/short work, cancellation and reuse passed. 748 focused and 3,128 workspace tests passed, repository and WASM green, 600 source and two report hashes verified. 19/30, zero streak.

[Selected](evidence/b39-s19-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s19-baseline-report-2026-12-16.txt), [identity](evidence/b39-s19-run-identity-2026-12-16.json).

### B39 S20 declared, 2026-12-16

Lotus axes81 (519..611). Admit only empty LegacyNormal select-only template dispatch along indexed preceding wildcard, parent abbreviation, indexed descendant wildcard and following sibling with a named ASCII test. Bound the path to 4,096 bytes and positive u32 positions. Reuse shared XPath navigation and dispatch. No mode, extra axes, predicates, sorting, arguments or forward versions. Stop after proximity, document order, focus, empty selection, controls and exclusions, both profiles, repository and WASM.

### B39 S20 complete, 2026-12-16

Only Lotus axes81 moved from FXAR0031 to exact. Selected 1,909 → 1,910, initialized 2,011, successful 1,996. Ordinary byte-identical at 2,472. Reverse and forward positions, sibling order, focus restoration, limits, reuse and exclusions passed. 749 focused and 3,129 workspace tests passed, repository and WASM green, 600 source and two report hashes verified. 20/30, zero streak.

[Selected](evidence/b39-s20-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s20-baseline-report-2026-12-16.txt), [identity](evidence/b39-s20-run-identity-2026-12-16.json).

### B39 S21 declared, 2026-12-16

Lotus output25 (477..530) selects Spr/State[. = 'Open']. Admit only LegacyNormal empty select-only apply-templates with two ASCII child names and a terminal context-string equality to a plain literal (letters, digits, simple spaces, hyphen or underscore, including empty). Bound the expression to 4,096 bytes. Exclude extra predicates, operators, axes, modes, parameters, sort, forward versions and sibling reads. Reuse shared selection and comparison. Stop after mixed text, namespaces, whitespace, order, controls, exclusion checks, both reports, repository and WASM.

### B39 S21 complete, 2026-12-16

Both reports byte-identical at selected 1,910 and ordinary 2,472. Only the Lotus output25 trace moved, from the filter to preceding-sibling::*[2] at 627..675. This closes the named filter blocker. Mixed content, exact whitespace, empty and Unicode literals, order, limits, reuse and exclusions passed. 750 focused and 3,130 workspace tests passed, repository and WASM green, 600 source and two report hashes verified. 21/30, zero streak.

[Selected](evidence/b39-s21-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s21-baseline-report-2026-12-16.txt), [identity](evidence/b39-s21-run-identity-2026-12-16.json).

### B39 S22 declared, 2026-12-16

Lotus output25 (627..675 and its following sibling reads). Admit only LegacyNormal value reads of a single preceding-sibling or following-sibling wildcard step with a positive u32 index and 4,096-byte ceiling. Share the positive index check with S20. No grouped positions, named tests, multiple predicates, other axes, forward modes or changes to order, comparison or serialization. Stop after proximity, empty positions, mixed text, focus, refusal and control tests, both profiles, repository and WASM.

### B39 S22 complete, 2026-12-16

Only Lotus output25 moved from FXAR0031 to exact. Selected 1,910 → 1,911, initialized 2,012, successful 1,997. Ordinary byte-identical at 2,472. Shared positive index checks, reverse and forward proximity, mixed content, absent siblings, focus, limits and refusals passed. 751 focused and 3,131 workspace tests passed, repository and WASM green, 600 source and two report hashes verified. 22/30, zero streak.

[Selected](evidence/b39-s22-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s22-baseline-report-2026-12-16.txt), [identity](evidence/b39-s22-run-identity-2026-12-16.json).

### B39 S23 declared, 2026-12-16

Lotus copy09 (529..557) and copy50 (535..563) first refuse *|@*. Admit only a sole direct copy-of in a LegacyNormal matched template, selecting element children and attributes by two wildcard arms in either order. Require the shared CopyOfPathUnion and existing legacy unattached attribute recovery. Do not alter attachment, namespace fixup, ownership, result construction, serialization or other selectors. Exclude named templates, other content, preserved stylesheet whitespace, forward versions and other unions. Stop after caller-attached, late and top-level attributes, namespace and ordering checks, limits, cancellation, both profiles, repository and WASM.

### B39 S23 complete, 2026-12-16

Lotus copy09 and copy50 alone moved from FXAR0031 to exact. Selected 1,911 → 1,913, initialized 2,014, successful 1,999. Ordinary byte-identical at 2,472. Both union spellings, caller attachment, namespace fixup, top-level and late recovery, exact and short node and byte limits, cancellation, reuse and exclusions passed. 753 focused and 3,133 workspace tests passed, repository and WASM green, 601 source and two report hashes verified. 23/30, zero streak.

Across S19–S23 six selected refusals became exact. No lost cases, new refusals or other trace changes. Selected FXAR0031 refusals fell from 993 to 987. The 142 expected-error credits, 19 XML mismatches, 15 execution failures and 26 unusable references stayed unchanged. Each full replay used 3,173 original cases per profile.

[Selected](evidence/b39-s23-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s23-baseline-report-2026-12-16.txt), [identity](evidence/b39-s23-run-identity-2026-12-16.json).

### B39 S24 declared, 2026-12-16

Microsoft NamedTemplates 84047 (493..523) and 84437 (494..524) first refuse not($test = 1). Admit only LegacyNormal xsl:if with one negated equality between a visible local ASCII variable and unsigned digits fitting i32, bounded to 4,096 bytes and XML whitespace. Reuse the existing Boolean compiler and XPath 1.0 equality. Preserve the existing compact when spelling. No general composition, global-only arguments, forward versions or recursive decrement admission. Stop after fragment, string, Boolean, node-set, binding, work and exclusion tests, both replays, repository and WASM.

### B39 S24 complete, 2026-12-16

Both full reports byte-identical. Selected 1,913 and ordinary 2,472. The only trace changes were Microsoft 84047 and 84437 advancing to their recursive with-param constructors. Independently checked numeric conversion of result tree fragments, Boolean precedence, existential node-set comparison under negation, visibility, controls and exclusions. 756 focused and 3,136 workspace tests passed, repository and WASM green, 602 source and two report hashes verified. 24/30, zero streak with the named comparison blocker closed.

[Selected](evidence/b39-s24-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s24-baseline-report-2026-12-16.txt), [identity](evidence/b39-s24-run-identity-2026-12-16.json).

### B39 S25 declared, 2026-12-16

Microsoft 84047 (563..591) and 84437 (564..592). Admit only a LegacyNormal named call passing a single constructed value-of with $local - 1. Require XML whitespace separating all three tokens, a visible ASCII local and at most 4,096 bytes. Keep shared value lowering and temporary-tree materialization. Preserve hyphenated variable names, lexical exclusions, XPST0008 and global-only refusals. Exclude direct select arguments, other operators, multiple instructions, dispatch, forward versions and any whitespace or comparator changes. Stop after recursion, fragment identity, controls, diagnostics, both full reports, repository and WASM.

### B39 S25 complete, 2026-12-16

Microsoft NamedTemplates 84047 and 84437 alone moved from FXAR0031 to exact. Selected 1,913 → 1,915, initialized 2,016, successful 2,001. Ordinary byte-identical at 2,472. The temporary-tree predicate witness distinguishes text 2 from numeric 2. Recursive calls, budgets, nonnumeric refusal, binding diagnostics, cancellation and reuse passed. No change to the September fixtures, whitespace or comparison. 759 focused and 3,139 workspace tests passed, repository and WASM green, 602 source and two report hashes verified. 25/30, zero streak.

[Selected](evidence/b39-s25-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s25-baseline-report-2026-12-16.txt), [identity](evidence/b39-s25-run-identity-2026-12-16.json).

### B39 S26 declared, 2026-12-16

Microsoft Elements 89723 (188..236) refuses //item[photo]/*. Admit only empty LegacyNormal apply-templates with sole select of rooted descendant name, direct child name presence and one element wildcard suffix, ASCII names and at most 4,096 bytes overall. Reuse the shared presence guard and path evaluator. Replace the previous rejection of precisely this shape with a positive test. Keep extra steps, predicates, modes, sorting, arguments, namespaces and forward versions guarded. Stop after direct-child filtering, mixed content, order and scope, controls, both full reports, repository and WASM.

### B39 S26 complete, 2026-12-16

Both reports byte-identical at selected 1,915 and ordinary 2,472. Only the Microsoft 89723 trace changed, advancing from the dispatch to computed element construction at 289..318, outside this slice. Direct child filtering, duplicate matches, namespaces, empty selection, order, focus and controls passed. 760 focused and 3,140 workspace tests passed, repository and WASM green, 602 source and two report hashes verified. 26/30, zero streak with the dispatch blocker closed.

[Selected](evidence/b39-s26-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s26-baseline-report-2026-12-16.txt), [identity](evidence/b39-s26-run-identity-2026-12-16.json).

### B39 S27 declared, 2026-12-16

Microsoft bvt008 (973..1040) and 77809 (388..475) refuse rooted apply-templates selections with first-child positions. Admit empty LegacyNormal dispatch with 2–8 ASCII named child steps, at least one [1] on a nonroot step and up to 4,096 bytes, with default or plain named mode. Replace the old /r/n[1] refusal in this scope only. Exclude grouping, other positions, attributes, sort, parameters, prefixed names, forward versions and additional axes. Stop after per-parent focus, chained positions, order, modes, bounds, controls, both profiles, repository and WASM.

### B39 S27 complete, 2026-12-16

Both 3,173-case reports identical to S26 (selected 1,915, ordinary 2,472). Only two selected traces moved. Microsoft bvt008 reaches parameter concat at 1515..1573 and 77809 reaches descendant-or-self::*/p at 917..971. Chained and per-parent first-child selection, mode, focus, boundaries and controls passed. 761 focused and 3,141 workspace tests passed, repository and WASM green, 602 source and two report hashes verified. 27/30, zero streak with both indexed dispatch blockers closed.

[Selected](evidence/b39-s27-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s27-baseline-report-2026-12-16.txt), [identity](evidence/b39-s27-run-identity-2026-12-16.json).

### B39 S28 declared, 2026-12-16

S27 reranking still puts document lookup and current-node unions behind broader dependencies. Lotus position97 at 831..880 refuses base//description. Reuse the existing 4,096-byte named_child_descendants guard for select-only empty LegacyNormal apply-templates, two bare ASCII names separated by //. No modes, arguments, predicates, wildcards, longer paths, prefixed names, forward versions or changes to later variable predicates. Stop after order, focus, empty and nested selections, exclusions, controls, replays, repository and WASM.

### B39 S28 complete, 2026-12-16

Both conserved reports identical to S27 (selected 1,915/3,173, ordinary 2,472/3,173). Only Lotus position97 moved, to copy-of @side at 1080..1109. Nested, direct, empty and namespace-sensitive selection, position, size, restored focus and controls passed. The initial test mistakenly expected existing a//* support to fail. Replaced that exclusion with a//b/@k and left wildcard behavior unchanged. 762 focused and 3,142 workspace tests passed, repository and WASM green, 602 source and two report hashes verified. 28/30, zero streak with the named descendant dispatch blocker closed.

[Selected](evidence/b39-s28-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s28-baseline-report-2026-12-16.txt), [identity](evidence/b39-s28-run-identity-2026-12-16.json).

### B39 S29 declared, 2026-12-16

Microsoft bvt008 at 1515..1573 rejects concat('param1: ', $param1, ', ') after S27. Admit only direct LegacyNormal value-of concat with quoted prefix and suffix around one lexically bound ASCII unqualified variable, up to 4,096 bytes. Use shared argument splitting, lexical diagnostics and existing XPath 1.0 concat lowering. Exclude computed arguments, extra operands, AVTs, translate, initializers, forward versions and later recursive tests or arithmetic. Stop after parameter defaults and overrides, quoted commas, conversion, binding failures, boundaries and control tests, both conserved profiles, repository and WASM.

### B39 S29 complete, 2026-12-16

Both reports byte-identical to S28 across 3,173 cases each. Selected 1,915 and ordinary 2,472. Only Microsoft bvt008 moved, to the numeric parameter default at 1718..1752. Supplied integer and default string conversion, quoted punctuation, unbound diagnostics, exclusions and controls passed. 763 focused and 3,143 workspace tests passed, repository and WASM green, 602 source and two report hashes verified. 29/30, zero streak with the parameter concat blocker closed.

[Selected](evidence/b39-s29-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s29-baseline-report-2026-12-16.txt), [identity](evidence/b39-s29-run-identity-2026-12-16.json).

### B39 S30 declared, 2026-12-16

Microsoft 77809 now refuses descendant-or-self::*/p at 917..971. Its four related empty dispatch expressions apply one wildcard element axis (self, child, descendant or descendant-or-self) followed by one named child. Admit just that shape in LegacyNormal select-only apply-templates with a bare ASCII NCName and at most 4,096 bytes through shared location paths. Exclude other axes, modes, parameters, sorting, prefixes, filters, extra steps and forward versions. Stop after testing direct and deeper descendants, namespace sensitivity, focus, order, controls, both profiles, repository and WASM, then review B39.

### B39 S30 complete, 2026-12-16

Both 3,173-case reports byte-identical, selected 1,915 and ordinary 2,472. Only Microsoft 77809 advanced, from the first wildcard axis to value-of .. at 2020..2046. Both profiles passed direct and nested ordering, namespaced parent and unqualified child tests, empty selections, restored focus and limits. 764 focused and 3,144 workspace tests passed, repository and WASM green, 602 source and two report hashes verified. 30/30, zero streak with the four related dispatch blockers closed.

[Selected](evidence/b39-s30-selected-report-2026-12-16.txt), [ordinary](evidence/b39-s30-baseline-report-2026-12-16.txt), [identity](evidence/b39-s30-run-identity-2026-12-16.json).

## Live B40 register, 2026-12-16

Active at 3/30 with zero consecutive unproductive slices. Selected 1,917/3,173 (+2), 144 expected-error credits (+2), ordinary 2,472/3,173 unchanged. [B39 review](evidence/b39-completion-review-2026-12-16.md) recorded Continue under standing maintainer authorization. Opening [selected 1,915](evidence/b39-s30-selected-report-2026-12-16.txt) and [ordinary 2,472](evidence/b39-s30-baseline-report-2026-12-16.txt) exact matches out of 3,173 from the [closing identity](evidence/b39-s30-run-identity-2026-12-16.json). Review at 30/30 or the first earlier trigger.

Next investigate Microsoft ConflictResolution 77874 at 209..255, //book | //@*. Check shared union ordering, owner and attribute focus, dispatch priorities and controls before admission. Keep document lookup and current-node unions separate.

### B40 S1 declared, 2026-12-16

Microsoft Miscellaneous 77809 at 2020..2046 refuses value-of select="..". Admit just the bare parent abbreviation as a LegacyNormal value-of expression with the shared XPath path and first-node string semantics. Keep explicit axes, longer paths, predicates, parameter or variable select expressions, forward versions and other instructions outside the increment. Stop after document, element and attribute focus, effective whitespace, controls, both full replays, repository and WASM.

### B40 S1 complete, 2026-12-16

Only Microsoft 77809 moved from unsupported FXAR0031 to exact. Selected 1,915 to 1,916, initialized 2,017, successful 2,002, FXAR0031 refusals 984. Other dispositions unchanged. Ordinary byte-identical at 2,472. Both profiles passed effective whitespace, empty document parent, document and element string values, attribute focus and controls after restoring two missing opening delimiters in the new test. 765 focused and 3,145 workspace tests passed, repository and WASM green. The initial comparison command referenced B39 S1 by mistake. Rerunning against B40 S1 verified all 602 source and two report hashes against the correct run. 1/30, zero streak.

[Selected](evidence/b40-s01-selected-report-2026-12-16.txt), [ordinary](evidence/b40-s01-baseline-report-2026-12-16.txt), [identity](evidence/b40-s01-run-identity-2026-12-16.json).

### B40 S2 declared, 2026-12-16

Microsoft bvt008 still refuses the named-template parameter default select="1" at 1718..1752. Admit only childless parameters on named-only LegacyNormal templates using the existing positive decimal integer guard (1–15 ASCII digits, nonzero) and shared template default compilation. Exclude matched or mixed templates, forward versions, signed and fractional numbers, expression defaults and any extension to conditions or call arguments. Stop after type-sensitive predicates, supplied override and reuse, limits, rejected scope, both conserved replays, repository and WASM.

### B40 S2 complete, 2026-12-16

Microsoft 84634 and 84710 both redeclare a parameter as a local variable. Both now reach FXST0017 instead of FXAR0031. Expected-error credits rose from 142 to 144, uncredited nonsemantic errors fell from 283 to 281, initialization error observations rose from 127 to 129 and FXAR0031 refusals fell from 984 to 982. Microsoft bvt008 advanced to the recursive condition at 1869..1896. Exact comparisons unchanged at 1,916, ordinary byte-identical at 2,472. Both profiles distinguished numeric from quoted positional predicates and preserved caller overrides and reuse. Replaced an ambiguous test substitution with isolated declarations and positive string controls, then reran all gates. 766 focused and 3,146 workspace tests passed, repository and WASM green. Verified 602 source and two report hashes using explicit B40 stems after correcting a stale B39 comparison alias. 2/30, zero streak.

[Selected](evidence/b40-s02-selected-report-2026-12-16.txt), [ordinary](evidence/b40-s02-baseline-report-2026-12-16.txt), [identity](evidence/b40-s02-run-identity-2026-12-16.json).

### B40 S3 declared, 2026-12-16

Microsoft bvt008 refuses $foo &lt; 2 in the recursive xsl:if at 1869..1896. Admit only a direct LegacyNormal if with a visible local ASCII variable left of strict less-than and unsigned i32-range decimal integer on the right. Preserve XML spacing and 4,096-byte limit, existing binding diagnostics and shared numeric comparison. Exclude globals, reversed operands, other comparisons, when, compound expressions, forward versions and argument changes. Stop after exercising numeric and Boolean conversion, existential node sets, fragments, invalid numbers, recursion, binding and controls, both replays, repository and WASM.

### B40 S3 complete, 2026-12-16

Only Microsoft bvt008 moved from FXAR0031 to exact through the existing recursive call and increment. Selected 1,916 to 1,917, initialized 2,018, successful 2,003 and 981 unsupported FXAR0031. No other disposition movement. Ordinary byte-identical at 2,472. Numeric and Boolean comparisons, existential node-set behavior, fragment conversion including NaN, recursive focus and scope, unbound diagnostic, exclusions and controls passed. 768 focused and 3,148 workspace tests passed, repository and WASM green. Verified 602 source and two report hashes and checked all six B40 report hashes and replay totals. 3/30, zero streak.

[Selected](evidence/b40-s03-selected-report-2026-12-16.txt), [ordinary](evidence/b40-s03-baseline-report-2026-12-16.txt), [identity](evidence/b40-s03-run-identity-2026-12-16.json).
