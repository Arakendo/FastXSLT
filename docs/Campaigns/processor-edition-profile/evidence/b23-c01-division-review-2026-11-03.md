# B23-C01: source division capability boundary

Status: **closed after maintainer-approved bounded repair, 2026-11-03**.
[Repair record](b23-c01-repair-2026-11-03.md); B23 remains6/10 and S7 may resume
after passing repair gates. Original review and failing observations below are preserved.
[Workflow](../breadth-workflow.md), [progress](b23-progress-2026-11-03.md).
R0 remains9/9; this provisional issue is outside its denominator.

## Finding

Unchanged math71/72 motivate two-child `div` admission. The first selected test
passed finite division, then failed on `a div zero`: shared runtime returns
Unsupported/FXRT1022, "a zero divisor is outside the admitted source-dependent
numeric slice", instead of the legacy Infinity outcome expected by the scope.
[Original attempted slice log](b23-c01-selected-attempt-2026-11-03.txt).

This is an existing explicit capability exclusion, not a newly wrong successful
result or a security defect. `runtime/value_evaluator.rs` maps ZeroDivisor and
NonIntegral failures from the shared exact-rational evaluator to Unsupported.
The latter also excludes nonterminating decimal results and fractional modulo.
No runtime repair is made here. Arithmetic changes cannot be justified merely
by adding an admission string or by favorable finite corpus examples.

## Confirmed observations

The ordinary legacy probe independently reproduced **four unsupported results**:
positive/zero, negative/zero, zero/zero, and 7/3. Nine controls passed, including
7/2, keyword-name division, signs, negative zero, missing/nonnumeric operands,
XML whitespace and rejected plus/NBSP numeric strings. Successful controls also
passed exact/one-less operation/visit budgets, cancellation and reuse. The
existing source conversion repair remains effective; the next question is the
arithmetic domain for division. The ignored probe is intentionally red and
receives no test or conformance credit.

## Bounded investigation and next decision

The [ignored ordinary XSLT1 preflight](b23-c01-preflight-2026-11-03.txt) records finite, keyword-name, first-node,
zero, sign, missing/invalid string, XML whitespace, and nonterminating quotient
behavior. Successful controls retain exact/one-less visits and operations,
cancellation and reuse. The witness deliberately fails for unfulfilled legacy
outcomes; it is evidence, not a passing test or added corpus credit.

```text
cargo test -p fastxslt --all-features b23_source_division_preflight -- --ignored --nocapture
```

Recommended disposition: authorize a bounded shared legacy division repair
investigation, beginning with existing numeric machinery and preserving modern
exact semantics, conversion, resource charging, diagnostics and first-node rules.
If representation/ownership must change, return with that seam. No AR/ADR is
created or revised by this checkpoint. Alternatively defer division and return
to an independent corpus frontier. The review is required by the workflow's
stop-on-expansion-beyond-declared-slice rule; routine breadth authorization
remains valid once this issue is dispositioned.

S1-S6 complete: selected935->948 (+13), ordinary2504 unchanged. No S7 credit,
no promotion/default/public API change. Final verification passed: **2,516 tests passed, 106 ignored** (one new
ignored review witness), focused199 passed/2ignored, formatting, Clippy,
docs/links, provenance/inventory/conformance and unsafe-surface checks. Official
WASM build passed. The ignored witness was explicitly run and failed as
reported; it is not included among passing tests.

Both final reports are byte-identical to completed S6:
[selected](b23-c01-selected-report-2026-11-03.txt),
[ordinary](b23-c01-baseline-report-2026-11-03.txt),
[source/toolchain identity](b23-c01-run-identity-2026-11-03.json).
Selected report SHA256:
`ccd8f60c23cab51153a57c4932e646acea0136f774cb7599bfc63d08c36440df`.
No changed frontier witness or terminal counter after withdrawal. Changes remain
uncommitted; no push performed. This is an early campaign review, not a new
promotion or a claim that the ordinary profile regressed.
