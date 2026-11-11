# B27-C01: legacy format-number string conversion

Status at the 2026-11-06 checkpoint: **provisional correctness blocker**.
Maintainer approved repair on 2026-11-08; see the [repair record](b27-c01-repair-2026-11-08.md).
The findings and verification below preserve the original pre-repair observations.
B27 is15/30; this finding is outside that denominator. No runtime repair or new
AR/ADR is introduced. [Live register](../breadth-workflow.md).

## Confirmed finding

The ordinary XSLT1.0 path calls `format-number(quoted-string,'0')` with:

| Input string | Expected | Observed |
| --- | --- | --- |
| `+1` | NaN | 1 |
| NBSP + `1` + NBSP | NaN | 1 |
| `1e2` | NaN | 100 |
| `Infinity` | NaN | Infinity |
| space + `1` + space | 1 | 1 |
| `foo` | NaN | NaN |

[XPath1.0 number conversion](https://www.w3.org/TR/1999/REC-xpath-19991116/#function-number)
requires the XPath numeric spelling with an optional minus and XML whitespace;
the other string forms convert toNaN. This agrees with the existing shared
XPath1 numeric-string conversion regressions. The format-number owner instead
uses generic Rust whitespace trimming and floating-point parsing in its quoted
source-free-number branch. Its non-expression value branch has analogous code;
that branch is not claimed as independently tested by this witness.

[Raw failing preflight](b27-c01-preflight-2026-11-06.txt) records four mismatches
and two controls. The test is intentionally ignored in the normal gate set and
was explicitly run; its failure is not counted as passing evidence.

```text
cargo test -p fastxslt --all-features b27_c01_format_number_string_conversion_preflight -- --ignored --nocapture
```

## Boundary and recommendation

S15 admits unquoted signed32-bit integers and bounded literal default pictures.
Quoted inputs remain Unsupported there. Its five exact gains and two semantic
expected-error classifications remain valid; the new probe finds a pre-existing
ordinary-path defect while assessing a possible follow-up, not an S15 regression.
No fixtures, expectations, comparison rules, defaults or policies changed.

Recommend authorizing a bounded shared legacy formatter conversion repair using
the existing XPath1 numeric-string semantics. Preserve modern behavior, real
numeric infinity/NaN outcomes, operand-kind distinctions, picture error timing,
controls and formatting. Inspect quoted/number()/variable/path ingress before
choosing the exact repair; do not confuse an already numeric expression result
with a string requiring legacy conversion. Return if ownership/policy must change.
Quoted selected-profile breadth remains a separate future scope.

The campaign workflow requires early review for a correctness blocker, so no
further breadth or runtime repair proceeds without disposition. Final checkpoint
verification and both conserved replays are recorded below with the witness retained.

## Verified checkpoint

Normal verification passes: focused318/2 ignored; workspace2643/106 ignored;
formatting, Clippy, docs/links, conformance checks and WASM. The explicitly run
ignored C01 preflight fails as documented; it is not counted as passing evidence.
Both reports match completed S15 byte-for-byte: selected1107/3173; ordinary2504/3173.
All481 source/script/catalog hashes match capture. No processes remain active.
[Selected](b27-c01-selected-report-2026-11-06.txt),
[ordinary](b27-c01-baseline-report-2026-11-06.txt),
[identity](b27-c01-run-identity-2026-11-06.json).

This turn completed S14-S15: selected1100->1107 (+7 exact) and two additional
semantic expected-error credits, reported separately. S15's error witnesses are
Microsoft Errors_err036/037: pictures `#.#0` and `0#.#` respectively, now rejected
with XTDE1310 during execution, as their unchanged catalog scenarios request.
No old exact result regressed. Changes remain uncommitted; no push performed.
