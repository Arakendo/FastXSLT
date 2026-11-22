# B31 C01: Declared global argument misclassified as unbound

Date:2026-11-18. **Closed2026-11-18 after authorized bounded repair and independent replay.**
Authority: [workflow](../breadth-workflow.md#live-b31-register-2026-11-18),
[ADR-0026](../../../ADR/ADR-0026-evidence-gated-profile-promotion-and-frontier-progress.md).
C01 remains outside the slice denominator. The original stop and withdrawal below
are historical; S4 has now resumed and completed.

## Observation

S4 admitted only standalone attribute-wildcard match patterns. The full unchanged
OASIS replay moved Lotus/variable_variable48#1 beyond that guard to
invalid/XPST0008: unbound template argument variable, at530..575 in variable48.xsl.
That span is the root template's with-param p1 select=$request. The principal
stylesheet declares global xsl:param request with a literal default above it.
The diagnostic therefore incorrectly treats an in-scope declaration as absent.

The selected argument validator checks the supplied local bindings list before
calling shared invocation lowering. Its failure text matches this observation.
This is not evidence authorizing global parameter transport or broader constructors.
A declared but unimplemented value path must remain distinguishable from an
actually undeclared variable.

Candidate exact output stayed1295/3173;26 FXAR0031 traces advanced to later guards,
and variable48 left that frontier for Invalid. No expected-error credit or exact
gain was assigned. Ordinary2504 remained byte-identical. The candidate passed
427 focused tests and2755 workspace tests, with1/105 ignored, plus all verification,
WASM and full replays. This demonstrates why full disposition review remains a gate.

## Containment and evidence

- [Candidate selected report](b31-s4-selected-report-2026-11-18.txt)
- [Candidate ordinary report](b31-s4-baseline-report-2026-11-18.txt)
- [Candidate source identity](b31-s4-run-identity-2026-11-18.json)
- [Withdrawn candidate patch](b31-s4-withdrawn-candidate-2026-11-18.patch)

S4 changes were withdrawn. Restored source matches all495 S3 source/script/catalog
hashes. S3 remains the last admitted slice, selected1295/3173 and ordinary2504/3173.
Restored full verification and WASM passed (focused426/1, workspace2754/105).
Both restored reports are byte-identical to S3:
[selected](b31-s4-restored-selected-report-2026-11-18.txt),
[ordinary](b31-s4-restored-baseline-report-2026-11-18.txt),
[identity](b31-s4-restored-run-identity-2026-11-18.json).
No fixture, reference, comparison, policy default or public interface was changed.

The focused investigation also corrected test expectations: plain node() patterns
use the child axis and exclude attributes, as specified in
[XSLT1.0 section5.2](https://www.w3.org/TR/xslt-10/#patterns). Existing shared
builtin dispatch was correct. The candidate explicitly guarded unions containing
@* because existing per-arm validation would otherwise widen S4 beyond its scope.
Neither test issue changes the global-argument blocker.

## Proposed bounded next action

Authorize a classification repair before resuming S4. Determine how selected
compilation already carries graph-qualified global declarations to argument
validation. Preserve XPST0008 for truly missing variables; preserve Unsupported
for declared global argument forms that have not earned selected admission.
Do not silently implement global argument evaluation or broaden parameter/constructor
semantics. Pin declared global parameter, declared global variable, local parameter
and genuinely missing-variable controls across selected declared versions, then
replay both full profiles. Reopen architectural review only if the existing
ownership boundary cannot express the distinction. Resume S4 only after C01 is
resolved and independently verified.

## Resolution — 2026-11-18

Maintainer continuation authorized the bounded repair. The existing immutable
compilation-graph global-name list is now passed to direct template-argument
validation alongside lexical locals. A local binding keeps precedence and its
existing execution path; a global-only reference is explicitly Unsupported;
a name absent from both lists retains Invalid/XPST0008. No global argument
evaluation or new binding owner was added.

Non-test-entry tests cover global parameters and variables, call-template and
apply-templates, declared versions1/2/3, local shadowing, missing names, and
include/import globals with principal diagnostic provenance. Independent repair
gates passed: focused428/1, workspace2756/105, both unchanged full reports and WASM.
[Repair identity](b31-c01-repair-run-identity-2026-11-18.json),
[selected](b31-c01-repair-selected-report-2026-11-18.txt),
[ordinary](b31-c01-repair-baseline-report-2026-11-18.txt).

S4 was then restored and independently verified. variable48 now reaches
Unsupported/FXAR0031 at the declared global argument, not Invalid/XPST0008.
Selected exact1295 and all disposition counters remain unchanged from S3;
27 cases reach later explicit guards. Ordinary2504 remains byte-identical.
Final focused429/1, workspace2757/105, full gates and WASM pass;495 hashes verified.
[Resumed selected](b31-s4-resumed-selected-report-2026-11-18.txt),
[ordinary](b31-s4-resumed-baseline-report-2026-11-18.txt),
[identity](b31-s4-resumed-run-identity-2026-11-18.json).
C01 is closed; ordinary bounded breadth may continue within the existing batch.
