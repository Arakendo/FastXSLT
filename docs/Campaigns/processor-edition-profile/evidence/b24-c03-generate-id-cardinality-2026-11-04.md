# B24-C03: legacy generate-id cardinality defect

Status: closed after maintainer-approved repair. Historical opening record: B24 stopped
at28/30 completed; S29 candidate withdrawn, S30 not started. No scope/ledger
promotion or ADR change is implied.

## Trigger and reproduction

Unchanged idkey06 first refuses generate-id(a)=generate-id(a). S29 tried only
two single named-child arguments. The focused multiple-child test returned
XPTY0004 instead of true. Candidate admission was removed rather than admitting
only the fixture's convenient source cardinality.

[Candidate failure](b24-c03-selected-candidate-failure-2026-11-04.txt) and
[ordinary legacy witness](b24-c03-ordinary-legacy-failure-2026-11-04.txt) preserve
the raw observations. The ordinary probe compiles version1.0 over
`<r><a/><a/><b/></r>` and evaluates
`generate-id(r/a)=generate-id(r/a)`: expected true, actual XPTY0004.
The version3.0 control retains the expected cardinality failure.

[XSLT1.0 section12.4](https://www.w3.org/TR/1999/REC-xslt-19991116#function-generate-id)
selects the first node in document order from the argument node-set; an empty
set returns an empty string. This is a compatibility defect, not a question
about URI identity, allocation identity, new authority or result ownership.

## Localized implementation seam

`value_expression_compiler.rs` lowers this comparison to `NodeIdentityEqual`
without a selected legacy first-node policy. Shared
`runtime_context::source_node_for_identity_path` rejects more than one selected
node unconditionally. A repair must preserve modern zero-or-one behavior while
making the selected legacy behavior explicit through shared lowering/runtime.
Do not globally relax the helper. Inspect direct generate-id values and existing
identity-comparison consumers for the same policy dependency; do not expand
cross-document/temporary-node breadth as part of the repair.

## Containment and recommended disposition

S29 production admission is withdrawn. A normal selected test pins Unsupported
for the attempted expressions. The ignored manual
`b24_c03_legacy_generate_id_cardinality_preflight` deliberately asserts the correct
legacy result and currently fails when explicitly run; it is a known-defect
witness, not a passing gate or corpus credit. Command:

```text
cargo test -p fastxslt --all-features b24_c03_legacy_generate_id_cardinality_preflight -- --ignored --nocapture
```

Recommend authorizing a bounded C03 repair under accepted processor-policy and
identity decisions, with legacy first-node and modern cardinality controls,
empty/same/different selections, views, provenance, budgets/cancellation/reuse,
then both conserved corpus replays and WASM. Resume S29 only after the defect
is closed; no new AR/ADR is proposed. The campaign's correctness early-stop rule
requires this maintainer return before further implementation.


Post-withdrawal verification complete: C03 replay has no selected counters or
refusals changed from S28 (984/3173); ordinary byte-identical2504/3173.
Focused237/2ignored, workspace2559/106ignored; repository gates, both conserved
replays, WASM and documentation checks pass. The explicit manual C03 witness
still fails and is not represented by these green gates. C03 remains open.

[Selected replay](b24-c03-selected-report-2026-11-04.txt), [ordinary replay](b24-c03-baseline-report-2026-11-04.txt), [identity](b24-c03-run-identity-2026-11-04.json).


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

Repair evidence: [selected](b24-c03-repair-selected-report-2026-11-04.txt), [ordinary](b24-c03-repair-baseline-report-2026-11-04.txt), [identity](b24-c03-repair-run-identity-2026-11-04.json).
