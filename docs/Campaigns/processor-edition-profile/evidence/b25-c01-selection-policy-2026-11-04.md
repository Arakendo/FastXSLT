# B25-C01: selected iteration lowering uses local compatibility

Status: closed after maintainer-approved repair, 2026-11-04.
Historical witness and withdrawal below are preserved.
B25 remains0/30. Selected986/3173 and ordinary2504/3173 are the last verified
B24 baselines, not new replay measurements. No promotion or authority changes.

## Witness

Unchanged idkey24 and idkey55 first refuse literal id() for-each selections.
The candidate admitted only literal id() under selected legacy policy. Existing
shared `parse_apply_selection` recognizes ID lookup only inside
`uses_xslt10_compatibility(document, element)`. Thus a selected-legacy compilation
with local version2.0 reaches the location-path parser and returns FXXP1001
Unsupported instead of the same ID selection as declared1.0.

[Candidate patch](b25-c01-candidate.patch) and [raw failure](b25-c01-witness.txt)
preserve the exact experiment. Apply the patch to this checkpoint and run:

```text
cargo test -p fastxslt --all-features selected_b25_literal_id_iteration
```

The test completes declared1.0 preserve/strip views, document-order and duplicate
ID handling, missing/untyped IDs, position/last, exact and one-less work/result
budgets, cancellation and reuse before failing compilation at declared2.0.
Declared3.0 is present but not reached; do not claim its behavior was measured.

## Boundary and recommendation

ADR-0025 assigns processor semantics to selected graph policy, independently of
local declared versions. Shared selection lowering currently lacks that explicit
policy at this branch. Do not restrict this slice to local1.0, relabel artifacts,
or add a separate ID evaluator to make the two corpus cases pass.

Recommend approving a narrow policy-aware literal-ID selection lowering repair:
pass explicit selected compatibility to the existing shared selection compiler,
retain ordinary declaration-driven behavior, and pin selected1/2/3, ordinary
controls, artifact qualification, typed-ID semantics and resource controls.
No broader key/document/union selection admission is proposed. Audit call sites
before choosing the smallest shared entry; stop if that reveals wider ownership
work. Then resume S1 and run full dual replays/repository/WASM gates.

The candidate and test were withdrawn from Rust sources. No full replay or WASM
run is claimed for this unsuccessful candidate. No other B25 slice started.

## Closure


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

