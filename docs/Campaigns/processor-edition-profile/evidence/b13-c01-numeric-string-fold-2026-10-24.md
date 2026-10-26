# B13-C01 — numeric string constant folding preserves lexical spelling

Status: **closed by the [approved repair](b13-c01-repair-2026-10-24.md)**.
Maintainer approved the proposed repair and continuation. B13 remains 5/10;
repair does not count as a slice. The original observations below are preserved.
B13 stops at **5/10 completed**, selected **671/3,173 (+30)**, ordinary
**2,504/3,173 unchanged**. No S6 admission, repair, default or promotion change.

## Trigger and witness

After S5, unchanged Lotus string38/39 still refuse numeric `string()` calls.
Inspection before selecting S6 found that `static_atom_string` copies an integer
literal's spelling. `fold_string_function` uses it before edition-sensitive value
lowering. The same helper is used by static concatenation; that call site needs
repair impact review, not an assumed new admission.

Reproduce the deliberately manual failing witness:

```text
cargo test -p fastxslt --all-features b13_c01_numeric_string_conversion_preflight -- --ignored --nocapture
```

The test compiles and executes through the ordinary shared compiler/runtime,
with declarations 1.0 and 3.0. It asserts correct outputs, rather than blessing
the defect. It is explicitly ignored in ordinary gates pending disposition;
the manual run failed (0 passed, 1 failed).
[Raw manual output](b13-c01-preflight-2026-10-24.txt) preserves the failure.
Actual observations:

| Declaration | Expression | Actual | Required witness output |
| --- | --- | --- | --- |
| 1.0 | `string(-0)` | `-0` | `0` |
| 1.0 | `string(0002)` | `0002` | `2` |
| 1.0 | `string(9007199254740993)` | `9007199254740993` | `9007199254740992` |
| 3.0 | `string(-0)` | `-0` | `0` |
| 3.0 | `string(0002)` | `0002` | `2` |
| 3.0 | `string(9007199254740993)` | `9007199254740993` | `9007199254740993` |

[XPath 1.0 sections 3.5 and 4.2](https://www.w3.org/TR/1999/REC-xpath-19991116/#function-string)
define double-valued numbers and numeric string conversion: zero loses its sign,
integer output has no leading zeros, and conversion represents the numeric value.
Modern integer precision must remain distinct from legacy double precision.
This is an existing shared folding defect, not a regression caused by the five
source-string admissions. Selected numeric conversion remains explicitly guarded.

## Recommended bounded disposition

Approve a repair of numeric constant-to-string folding under the existing
edition/compatibility owner. Normalize integer spelling for modern integer
values while honoring legacy double conversion before formatting. Audit the
shared static-concatenation caller so it cannot retain the same wrong shortcut.
Reuse existing numeric/formatting semantics; do not add a second formatter.

Pin signed zero, leading zeros, negative values, the double precision boundary,
large values, quoted numeric-looking strings, Boolean strings, nested already
supported folding and modern-versus-legacy isolation. Preserve limits,
diagnostics and existing literal/source behavior. Promote the failing witness
to an ordinary passing test only after repair. Run repository/WASM gates and
both conserved corpus replays before any separate S6 admission.

This repair is not a semantic breadth slice and must not reset B13's count.
No new numeric grammar, selected conversion admission, public selector,
resource authority or ADR change is proposed. Return earlier if implementation
reveals a new owner or policy question.

## Evidence boundaries

The five completed slices' reports and identities remain preserved in
[B13 progress](b13-progress-2026-10-24.md). Their passing gates do not close this
manual witness. Final stop-state gates and dual replays are recorded in the
[batch review](b13-review-2026-10-24.md). R0 remains 9/9; C01 is a visible new
provisional blocker outside that historical denominator.
