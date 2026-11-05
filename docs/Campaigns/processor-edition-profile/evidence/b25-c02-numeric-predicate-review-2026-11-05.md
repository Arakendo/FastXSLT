# B25-C02: numeric sibling comparison discards NaN

Status: **closed after maintainer-approved bounded repair**.
Original stop: 2026-11-05, **28/30 complete**, S29 blocked/incomplete;
S30 has not started. Last verified selected **1,037 / 3,173**, ordinary
**2,504 / 3,173**. R0 remains9/9; this is outside its closed denominator.

## Reproducible witness

S29 targeted unchanged Lotus predicate05. Its bounded candidate admitted named
child predicates comparing following-sibling::* with signed i32 literals using
= or !=. The focused control test discovered this failure:

```xml
<r><a>first</a><b>invalid</b><c>3</c></r>
```

```xpath
r/a[3 != following-sibling::*]
```

Expected selected element string: `first`. Candidate actual: empty string.
The same set contains numeric3 and NaN, so equality and inequality may both be
true. This is existential comparison, not negation of aggregate equality.

[XPath1.0 section3.4](https://www.w3.org/TR/1999/REC-xpath-19991116/#booleans)
requires node-set/number comparison to test the converted string value of each
candidate node. [Section4.4](https://www.w3.org/TR/1999/REC-xpath-19991116/#function-number)
converts invalid numeric strings to NaN. IEEE numeric inequality with NaN is
true. These rules establish the expected result; no archival expectation changed.

The candidate reaches this failure at declared1.0/preserve view. Earlier positive
equality cases pass. Later versions/views/cases in the test were not reached;
do not claim they were validated. An independent XslCompiledTransform check on
.NET10.0.14 returns `first` for the identical source/expression.

- [Candidate admission and failing test patch](b25-c02-candidate.patch)
- [Raw selected failure](b25-c02-selected-witness.txt)
- [Microsoft witness](b25-c02-microsoft-witness.txt)

From this withdrawn checkpoint, reproduce in a disposable checkout with:

```text
git apply --ignore-space-change docs/Campaigns/processor-edition-profile/evidence/b25-c02-candidate.patch
cargo test -p fastxslt --all-features selected_b25_following_numeric_comparison
```

The patch's context check passes with --ignore-space-change for Windows newline
normalization. Applying it reintroduces the candidate; it is not applied now.

## Owner and cause

`xpath/path_boolean_predicate.rs::following_sibling_element_number_compare`
uses `parse_xpath_number_literal(...).is_some_and(...)`. Invalid text therefore
becomes false before reaching `NumberComparison::NotEqual`. The comparator itself
already handles NaN inequality correctly. The defect is in numeric-string
conversion at the shared predicate consumer, not a reason to invent another
selected-profile evaluator or change the fixture.

This helper is shared engine code. The selected integration failure and helper
cause are verified; a full ordinary-profile impact campaign has not been run.
The ordinary full-corpus baseline remains unchanged and does not prove this
edge case correct. Withdrawal restores selected unsupported admission; it does
not repair the pre-existing shared helper.

An adjacent attribute-number helper contains a similar conversion idiom. That
is an audit lead, not a separately measured finding or authorization for broad
arithmetic expansion.

## Recommendation for disposition

Approve a bounded shared numeric-predicate conversion repair:

1. Preserve invalid numeric strings as NaN using the existing XPath numeric-string
   conversion contract, including its XML whitespace rules. Keep missing nodes
   and empty node sets distinct from an existing node with invalid text.
2. Preserve all comparison directions and existential semantics; test =, != and
   relational controls with valid, invalid, empty and whitespace-bearing strings.
3. Audit analogous numeric-predicate call sites for this same conversion defect;
   report any materially wider owner/security issue rather than expanding scope.
4. Preserve/verify traversal, string-value and result accounting, cancellation,
   diagnostic provenance, views and post-failure reuse. Do not add a second evaluator.
5. Validate ordinary/shared behavior and selected declared1/2/3, then resume the
   unchanged S29 scope and run both full corpus profiles, repository gates and WASM.

No new AR/ADR, API, default, authority, promotion, or automatic expansion into S30
is proposed. The behavioral standard is clear; maintainer review is required by
the campaign's correctness-blocker stop rule.

## Withdrawal and verification

The S29 admission helper and test were removed from Rust sources after preserving
the patch and raw failure. [Restoration identity](b25-c02-restoration-2026-11-05.json)
checks all473 source/script/catalog hashes against the verified S28 run: zero
mismatches. Formatting and restored focused tests pass (270 passed/1 ignored).
No S29 full replay/WASM result is claimed. S28's full repository, dual-corpus and
WASM gates remain the last completed checkpoint. Nothing was silently narrowed
to equality-only to bypass the failing inequality semantics.

The workflow requires stopping when a correctness blocker appears, even before
30 slices. The maintainer approved the bounded repair on 2026-11-05; S29 does not
count as a completed slice.

## Approved repair closure

Maintainer approved the repair on 2026-11-05. It passed focused/shared controls,
full repository gates, both full corpus replays and WASM without corpus movement.
S29 then passed and gained predicate05. [Repair and S29 evidence](b25-s29-progress-2026-11-05.md).
C02 is closed; the original failure/withdrawal above remains historical evidence.
