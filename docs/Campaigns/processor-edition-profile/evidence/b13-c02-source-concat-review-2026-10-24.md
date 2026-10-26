# B13-C02 — source-dependent concatenation numeric literal review

Historical stop: **closed by [approved repair](b13-c02-repair-2026-10-25.md)**.
The observations below preserve the original B13 6/10 checkpoint.
C01's approved static-folder repair is closed with unchanged dual replay.
S6 then earned four exact cases. This is a separate typed concat compiler path,
not a reopening of the repaired folder or permission to widen S6.

## Witness

Fresh S6 frontier still contains Lotus string98/99/103 source-dependent concat
refusals. Inspection of `compile/instruction_compiler/concat_expression_compiler.rs`
found an i64 literal branch that stores original spelling in `Xslt10ConcatPart::Literal`.

```text
cargo test -p fastxslt --all-features b13_c02_source_concat_numeric_preflight -- --ignored --nocapture
```

The ordinary shared compiler/runtime witness uses a 1.0 stylesheet and a source
whose first `r/group/a` string-value is `one`. The static C01 control succeeds;
the source-dependent path fails against the same expected values:

| Literal | Static `concat('one', literal)` | Source `concat(r/group/a, literal)` | Required |
| --- | --- | --- | --- |
| `-0` | `one0` | `one-0` | `one0` |
| `0002` | `one2` | `one0002` | `one2` |
| `9007199254740993` | `one9007199254740992` | `one9007199254740993` | `one9007199254740992` |

[Raw output](b13-c02-preflight-2026-10-24.txt). This manual test asserts correct
outputs and remains explicitly ignored pending repair disposition. Its failure
is not hidden by normal passing gates. It establishes an existing shared defect;
source-dependent concat was not admitted to the selected profile.

## Recommended bounded repair

Approve normalization of the typed legacy concat compiler's existing numeric
literal branch through the shared numeric formatter reused by C01. Preserve the
existing lexical admission boundary; do not expand integer range, decimal,
exponent, arithmetic or selected concat grammar. Pin static/source parity,
signed/leading zeros, i64/double precision boundaries, negative values, quoted
numeric-looking strings, control failures and same-program reuse. Audit callers
of this typed compiler for the same literal-part behavior.

Run repository/WASM gates and both full conserved replays before a separately
declared breadth slice. No new owner, evaluator, public API, authority or ADR
change is currently needed. If that changes, return before implementation.
Repair does not count as a slice; resume at 6/10 afterward.

## Batch review

| Completed slice | Gain | Selected total |
| --- | ---: | ---: |
| S1 source delimiters | 4 | 645 |
| S2 source translate | 4 | 649 |
| S3 source substring | 3 | 652 |
| S4 source string conversion | 2 | 654 |
| S5 terminal named-attribute string operands | 17 | 671 |
| S6 atomic string conversion | 4 | 675 |

Selected **641 → 675/3,173 (+34)**; ordinary **2,504 → 2,504/3,173**.
All six slices replayed both profiles and passed repository/WASM gates.
No unexplained regressions, no new frontier refusals, no-gain streak 0.
Successful selected executions 674 → 708, initialized 685 → 719,
initialization failures 2,485 → 2,451; other counters unchanged.
Detailed cases, scopes and report identities: [progress](b13-progress-2026-10-24.md).
R0 remains 9/9; C02 is the only unresolved provisional blocker.

Final stop-state verification passed: fmt, Clippy, **2,383 workspace tests**,
docs/links, conformance inventories, unsafe checks and official WASM build.
Separately **230 processor-edition probes** and **24 selected-policy controls**
passed. Both final reports are byte-for-byte unchanged from S6:
[selected](b13-c02-stop-selected-report-2026-10-24.txt),
[ordinary](b13-c02-stop-baseline-report-2026-10-24.txt),
[source/toolchain identity](b13-c02-stop-run-identity-2026-10-24.json).
Do not interpret normal gates as closure of the deliberately failing manual
witness. Changes remain uncommitted; no push was requested or performed.
