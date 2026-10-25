# B12-C02: numeric comparison precision stop

Status: [closed after approved repair](b12-c02-repair-2026-10-24.md).
The remainder preserves the historical stop and approved scope.
B12 is **7/10**, selected **630/3,173**, ordinary **2,504/3,173**.
S8 has no admission changes. S9/S10 have not begun. R0 remains 9/9 closed.

## Trigger and executable witness

Fresh S7 replay has 394 mapped value-of refusals and 128 for-each refusals.
Unchanged Lotus boolean12/62 and boolean77–80 motivate decimal comparisons.
The declared S8 preflight checks shared numeric precision before widening.

In ordinary declared-1.0 compilation, these expressions return false:

- `9007199254740993 = 9007199254740992`
- `1.00000000000000001 = 1`

Both must return true in XPath 1.0: the operands in each pair represent the
same double. Ordinary controls `1 = 1.00` and `1.9999999 < 2.0` return true.
The current selected guard rejects the large-integer witness under declared
versions 1.0, 2.0 and 3.0; it has a narrower integer ceiling. The wrong result
is already reachable in the ordinary shared path, not an S8 regression.

[Captured manual failure](b12-c02-witness-2026-10-24.txt) is retained. Test
`selected_b12_numeric_comparison_preflight` is explicitly ignored by normal
gates as a known failing witness; run it with `--ignored`. Normal gate success
does not close this blocker.

## Owner and rule

[XPath 1.0 §3.5](https://www.w3.org/TR/1999/REC-xpath-19991116/#numbers)
defines its numeric type as IEEE 754 double precision; §3.4 defines numeric
comparison. This is not a new processor-edition policy choice.

`compile_value_expression` uses `fold_xslt10_finite_comparison` for legacy
compatibility. That helper parses rational operands and
`compare_xslt10_numbers` compares cross-multiplied exact numerators. No double
conversion occurs at that comparison boundary. Modern exact-decimal meaning
must remain separate from legacy double semantics.

## Recommended bounded repair

Maintainer approved this scope on 2026-10-24. The implemented candidate limits
double conversion to two finite numeric lexical operands in the existing
legacy folder. The folder's two production consumers (value and Boolean
compilation) already gate it on legacy compatibility; the shared rational
comparator's composite and non-finite callers are unchanged. The normal witness
now includes modern declared-3.0 exact-decimal controls. S8 remains unadmitted
until full repair replay closes this blocker.

Authorize correction of shared legacy **literal numeric comparison** precision,
preserving the existing compiler/runtime owner and explicit processor policy.
Pin all six operators, integer precision boundaries, decimal midpoint neighbours,
signed zero, modern exact-decimal controls, selected admission/declaration
controls and existing cancellation/budget/recovery behavior. Audit the helper's
other consumers before editing; if a correct fix requires broader arithmetic,
non-finite rules, ownership or policy changes, return with that scope rather
than silently widening the repair. Do not fix this by converting modern decimal
semantics to doubles, rejecting the witness, or special-casing fixtures.

Restore the witness to normal passing tests and replay both full profiles
before resuming the original S8 scope. The repair is not a slice. C01 remains
closed; retain the seven earned slices and original corpus expectations.
