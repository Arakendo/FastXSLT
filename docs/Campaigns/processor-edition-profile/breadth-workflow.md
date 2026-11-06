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

Work in batches of **at most thirty completed semantic breadth slices**. A slice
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
- thirty semantic slices have completed in the current batch.

An interrupted or blocked slice remains visible and does not count as completed.
Record provisional blockers with witnesses, affected owner and why work must
stop; do not silently change R0's obligation denominator. If evidence invalidates
an existing closure, follow ADR-0026's reopening rule. A known defect cannot be
worked around by quietly choosing a new case.

## Review report

At the thirty-slice boundary (or earlier trigger), stop before starting another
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
