# C2 — finite numeric literal admission and lowering

Status: C2 complete; behavior conserved, narrow retention recommended. C1 accepted by maintainer.
Authority: [C1](compiler-consolidation-checkpoint-2026-12-02.md),
[ADR-0023](../../../ADR/ADR-0023-compilation-scoped-stylesheet-preprocessing-profiles.md),
[ADR-0025](../../../ADR/ADR-0025-compilation-graph-scoped-processor-edition-policy.md).

Scope: standalone finite numeric value-of literals in the selected profile.
Current admission parses the lexical number and performs canonical folding, drops
the result, then shared lowering folds it again. Retain the exact 4096-byte,
finite-value and lexical admission conditions, but carry the canonical result into
shared value-of construction. Reuse the canonical numeric owner; no second
formatter/evaluator. Keep number(...) argument admission equivalent as an existing
consumer of the same finite-literal check.

Exclusions: arithmetic, functions, variable initialization, public types, new
numeric syntax, changed rounding/string conversion, profile/default changes.
Exit: differential admission/output tests including boundary refusals; full gates,
both conserved reports byte-identical and WASM. Measure production function/line
changes and avoided folding work; retain only with an explicit tradeoff account.
Baseline C1: selected1347, ordinary2504 over3173; no breadth intended.

## Candidate measurements

Against the saved C1 source snapshot (production code only; tests excluded):
35 lines added,18 removed, **net +17**. One production function removed
(`finite_numeric_value`); two added (`fold_finite_xpath_literal` in the canonical
numeric owner and `selected_constant_value` for routing existing introspection
and numeric literals). Net function count +1. This is not a code-size reduction.

The standalone selected literal's canonical-fold call count falls **2 -> 1**:
admission's retained canonical text becomes the LiteralString payload consumed
by shared value-of construction, using mem::take rather than a string clone.
This is a source-path count, not a timing benchmark or allocator measurement.
The canonical folder still performs its own numeric validation/normalization;
C2 does not claim that all lexical scanning has become one pass. No compilation
latency, total allocation, runtime throughput or RSS improvement is claimed.

The number(...) argument guard continues to ask the same finite canonical owner
for eligibility under its unchanged outer4096-byte limit; its entire lowering
pipeline is outside the standalone-literal optimization claim. Broad string-based
value admission remains. C2 removes duplicate standalone folding and its separate
Boolean-only admission implementation; it does not remove that larger grammar.

Retention rationale, conditional on passing gates: canonical semantics produce
one reusable result, so admission cannot approve one fold then discard it and
repeat another. Small routing growth buys a concrete reduction in repeated work.
If the campaign requires net source subtraction as a hard gate, this candidate
does not meet that metric and should be reviewed on that basis rather than
being presented as a source-size win.

## Validation and disposition

Both complete3173-case reports are **byte-identical to C1**, including diagnostics,
dispositions and expected-error accounting: selected1347, ordinary2504.
Focused suite459 passed/1 ignored; workspace2792 passed/105 ignored. Formatting,
Clippy, documentation, local links, unsafe/corpus checks and official WASM build
pass. All497 captured source/script/catalog hashes match the tested source.

A 33-input differential checks old admission against canonical retained output,
including malformed syntax, exponents/plus, signed zero, leading-dot fractions,
large integers, overflow and4096/4097-byte cases. Execution checks 21 version/input
combinations plus existing exact/one-less, cancellation and recovery controls.
No corpus case or feature was added; no runtime semantics changed.

- [Selected report](compiler-consolidation-c2-selected-report-2026-12-02.txt)
- [Ordinary report](compiler-consolidation-c2-baseline-report-2026-12-02.txt)
- [Source identity](compiler-consolidation-c2-run-identity-2026-12-02.json)
- [Production-only delta from C1](compiler-consolidation-c2-production-delta-2026-12-02.patch)

Recommend retaining this narrow result: the selected admission layer now consumes
a canonical value rather than throwing its proof away and repeating lowering.
The net +17 lines and +1 function are explicit tradeoffs. This does not establish
substantial front-end code removal. The next checkpoint should target duplicated
recognition itself, with the same preservation gates, rather than expanding this
literal fast path to arithmetic or other initializer owners.

C1 and C2 changes remain uncommitted. No push performed; B32 has not started.
