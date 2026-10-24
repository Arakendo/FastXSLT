# B11-S2: literal number conversion

Completed under the scope recorded before implementation in the
[live register](../breadth-workflow.md). Unchanged math12–15 motivated
unprefixed `number()` with one quoted string or signed-i32 numeric operand.
Source/context arguments, nested functions, arithmetic, comparisons, Boolean
arguments and wider numeric operands remain excluded.

Shared qualified lowering handles conversion. During integration the `+1`
test detected an earlier arithmetic folder intercepting the number call.
Direct conversion now precedes arithmetic recognition, preserving strict
lexical policy and signed precision. This completes the approved C02 repair;
the intermediate failing run is not retained progress.

Focused tests pin legacy selected declarations 1.0/2.0/3.0, ordinary modern
controls, ±2^53 precision, leading plus, exponent/INF/NaN strings, XML S versus
NBSP, invalid strings, signed zero, exclusions, work limits, cancellation and
recovery. The generic shared folder remains the single conversion owner.

Full conserved replay: selected **581 → 585 exact (+4)**; successful execution
**614 → 618**, initialized **625 → 629**, initialization failures
**2,545 → 2,541**. All other counters unchanged. Ordinary **2,504 exact**, all
counters unchanged. The four gains are math12–15; no expected-error credit gain.

Repository verification passes (2,356 workspace tests), official WASM passes,
230 policy probes and 24 selected controls pass. No fixture or comparison change.
[Selected report](b11-s2-final-selected-report-2026-10-24.txt),
[ordinary report](b11-s2-final-baseline-report-2026-10-24.txt),
[identity](b11-s2-final-run-identity-2026-10-24.json).

B11 is **2/3**, selected 585, ordinary 2,504; C01/C02 closed, no-gain streak 0.
Fresh ranking: 439 mapped value-of refusals, 128 for-each refusals. Literal
starts-with has eight concrete witnesses; source variants remain a separate
frontier. Do not widen number conversion merely because that code is warm.
