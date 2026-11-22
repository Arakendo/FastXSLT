# B29-C01: parent-name comparison correctness stop

Status: **closed after authorized shared repair; S19 resumed and completed**.
The original stop and withdrawn candidate below are retained as historical evidence.

## Observation

The unchanged conditional18 fixture advances after S18 to
`name(..)='letters'`. S19 initially proposed parent-name string equality;
preflight narrowed it to the existing shared lowerer's right-hand unqualified
literal surface after prefixed/empty literals and reversed operands reported
Unsupported. The narrowed semantic probe then exposed a real mismatch:

- Source: `<r xmlns="urn:r"><a xmlns=""/></r>`.
- Focus selection: `//a`.
- Condition: `name(..)='r'`.
- Expected result from `!` plus conditional `yes`: `!yes`.
- Observed: `!`.

The parent has no lexical prefix, so its name is `r` even though it has a
namespace URI. No expected-output or comparison-rule change is justified.
The probe also covers unnamespaced parents, prefixed parents, nested parent
focus, document parents, limits and cancellation. It stops at this failing
case; later assertions are not claimed as verified.

## Located implementation boundary

Shared Boolean compilation lowers `name(path)='NCName'` to
`UnqualifiedNodeNameEquals`. The runtime's `node_name_path_equals` requires
`name.namespace.is_none()` before comparing the local name. That tests namespace
absence rather than the lexical name returned by `name()`. The existing
context-name comparison uses the stored prefix/local spelling instead.

The shared helper also uses an any-node scan. Before a repair is extended to
general paths, review first-node conversion and work accounting rather than
assuming the parent-only witness establishes general path-name parity.
This is a correctness question in existing shared semantics, not justification
for a selected-only evaluator or a fixture-specific exception.

## Withdrawal and reproduction

The [withdrawn candidate patch](b29-c01-withdrawn-candidate-2026-11-12.patch)
preserves the narrowed admission and failing test. The
[raw failed probe](b29-c01-probe-2026-11-12.txt) records the mismatch.
On the S18 source state recorded in the
[identity capture](b29-s18-run-identity-2026-11-12.json), apply the patch in an
isolated checkout and run:

```text
cargo test -p fastxslt --all-features selected_b29_parent_name_equality_condition
```

The candidate was removed from the working tree. After formatting, all493
source/script/catalog hashes exactly match the successful S18 capture. Thus the
restored state retains S18's full verification, both conserved replays and WASM
result; no S19 corpus gain or completion is credited.

## Requested review

Authorize a bounded shared parent/path-name correctness repair, including lexical
prefix behavior, default namespaces, empty selections and the relevant conversion
and accounting rules, before retrying S19. No AR/ADR or public/default change is
proposed by this stop. Keep selected admission guarded until the shared repair
has focused controls and both profile replays. This follows the campaign's
early correctness-stop rule, not its routine slice approval process.

## Authorized repair and closure

The maintainer authorized continuation after the bounded repair recommendation.
`node_name_path_equals` now uses only the first selected node and requires absence
of a lexical prefix, not absence of a namespace URI, before comparing the NCName
literal. The compiler still limits this carrier to NCName literals. Full charged
path selection remains unchanged; no temporary name string or retained allocation
is added. Tests cover default/prefixed element names, attributes, empty/document
parents, first-node versus later-node matching, whitespace views, exact/one-less
budgets, active cancellation and reuse.

The isolated repair passed383 focused tests (1 ignored),2711 workspace tests
(105 ignored), full repository gates and WASM. Both conserved reports were
unchanged: selected1199, ordinary2504.
[Repair selected report](b29-c01-selected-report-2026-11-12.txt),
[ordinary report](b29-c01-baseline-report-2026-11-12.txt),
[identity](b29-c01-run-identity-2026-11-12.json).

Narrowed S19 then passed across selected versions1/2/3 and produced conditional18
exactly: selected1200, ordinary2504 unchanged. No reversed operand, prefixed/empty
literal, other function or public/default behavior was admitted. Full gates and
WASM pass;493 final identities match.
[S19 selected report](b29-s19-selected-report-2026-11-12.txt),
[ordinary report](b29-s19-baseline-report-2026-11-12.txt),
[identity](b29-s19-run-identity-2026-11-12.json).
