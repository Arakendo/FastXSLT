# C4 - path predicate literal recognition

Status: complete; bounded consolidation retained.
Authority: maintainer continuation after C3.

Scope: replace the path-predicate unescaped quoted-literal recognizer with the
canonical static-string helper established in C3. The old implementation is
identical modulo variable names: delimiter iteration, prefix/suffix stripping,
internal delimiter rejection, borrowed result and no trimming. Existing canonical
differential tests and path-predicate tests remain validation oracles.

Exclusions: stylesheet and attribute recognizers (different contracts), grammar
expansion, policy/default changes, runtime changes, public surfaces and B32 breadth.
Exit: full gates, WASM and both full corpus reports byte-identical to C3.

One production function removed, none added. This reduces implementation
multiplicity, not repeated calls. No compilation timing or allocation claim.
[Production delta](compiler-consolidation-c4-production-delta-2026-12-02.patch).

## Results

Production +1/-13 = **net -12 lines**; one recognizer removed, none added.
Focused selected tests459 passed/1 ignored. Workspace2793 passed/105 ignored.
Formatting, Clippy, documentation, links, unsafe/corpus checks and official WASM
build passed. All497 source hashes match the tested source.
Both complete3173-case reports are byte-identical to C3: selected1347 and
ordinary2504, including dispositions, expected-error accounting and diagnostics.

- [Selected report](compiler-consolidation-c4-selected-report-2026-12-02.txt)
- [Ordinary report](compiler-consolidation-c4-baseline-report-2026-12-02.txt)
- [Run identity](compiler-consolidation-c4-run-identity-2026-12-02.json)

C3 and C4 together remove three duplicate recognizers and34 production lines.
This completes the identified equivalent literal-recognition family. Broader
value-admission grammar remains; differently permissive stylesheet/attribute
recognition is intentionally untouched. The next substantial consolidation
should target structured value recognition and policy admission after comparing
contracts, not continue deleting functions merely because names match.
C1-C4 remain uncommitted; B32 breadth has not started.
