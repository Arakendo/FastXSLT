# B12-C01: substring rounding at the predecessor of one half

Status: **closed by [approved repair](b12-c01-repair-2026-10-24.md)**.
Historical stop: B12 was at 6/10; S7 had not been admitted.
R0 remains 9/9 closed; no obligation denominator change. The six
completed slices retain selected 621/3,173 and ordinary 2,504/3,173.

## Reproduction

S7's unchanged substring witnesses include string16's fractional start and
length. Before admission, its precision preflight exercises ordinary compiled
stylesheets through the existing shared evaluator:

| Declared version | Expression | Expected | Observed |
| --- | --- | --- | --- |
| 1.0 | `substring('12345', 1.5, 2.6)` | `234` | `234` |
| 1.0 | `round(0.49999999999999994)` | `0` | `0` |
| 1.0 | `substring('12345', 0.49999999999999994, 1)` | empty | `1` |
| 3.0 | same substring call | empty | `1` |

These are ordinary modern-processor compilations with different declared
versions, not per-case selected-profile choices. The failing vector is
`["234", "0", "1", "1"]`; expected `["234", "0", "", ""]`.

Manual regression: `selected_b12_substring_rounding_preflight` in
`crates/fastxslt/src/runtime/resource_compiler/selected_literal_string_tests.rs`.
Run:

```text
cargo test -p fastxslt --all-features selected_b12_substring_rounding_preflight -- --ignored
```

[Captured failure](b12-c01-witness-2026-10-24.txt) preserves the executed result.
It was marked as a known failing manual regression while awaiting repair
disposition. The approved repair restored it to the normal passing suite.

## Owner and standards evidence

[XPath 1.0 section 4.2](https://www.w3.org/TR/1999/REC-xpath-19991116/#section-String-Functions)
defines substring using separately rounded start and length. Its round rule
chooses the nearest integer, with ties toward positive infinity. The represented
value immediately below 0.5 therefore rounds to zero; length one selects no
1-based character positions in this example.

The shared `xpath_round` in `xpath/static_string_experiment.rs` uses
`(value + 0.5).floor()`. The intermediate floating-point addition rounds this
boundary to 1.0, producing the wrong substring. Both ordinary declaration
controls fail; this is not an edition-selection ambiguity or a fixture issue.

`evaluate_substring` serves constant compilation and runtime source-path,
variable and composed-string callers. The runtime callers retain their source
string access and XPath work charges; a repair must preserve those controls.
No new ownership model or AR appears necessary to correct this private helper.

## Proposed bounded repair

Maintainer approved this bounded repair on 2026-10-24. The original failing
capture below remains historical evidence; the witness is now restored to the
normal test suite. Closure requires the repair gates and both complete replays
before S7 admission. This repair does not consume a breadth slice.

Authorize a shared substring-rounding correction, with reference tests around
positive/negative half-integers and adjacent representable values, signed zero,
existing non-finite behavior, large magnitudes, start/length interaction,
Unicode positions and affected caller controls. Restore this witness to normal
passing tests, replay both full profiles before S7 admission, then resume S7's
original scope. Do not change general arithmetic, fixtures, public/default
behavior, resource authority or the selected grammar to avoid the witness.

The repair is not a semantic breadth slice. Carry B12 6/10 and the open C01
across commits/handoffs; the ten-slice approval retains the correctness early
stop and does not authorize proceeding through this defect.
