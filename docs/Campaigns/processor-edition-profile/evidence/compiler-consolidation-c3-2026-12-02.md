# C3 -- shared unescaped string-literal recognition

Status: complete; bounded consolidation retained.

Authority: maintainer continuation after [C2](compiler-consolidation-c2-2026-12-02.md).
Objective: remove equivalent unescaped single/double quoted literal recognition
from instruction compilation (including selected admission) and numeric folding.
The existing static-string owner becomes the one implementation for these callers.
Preserve borrowed payloads, no trimming, embedded delimiter rejection, empty
literals, Unicode and malformed-input behavior. No allocation or syntax expansion.

Exclusions: attribute compiler's differently permissive/trimmed recognizer,
other path/fixture recognizers, escaped quote support, broader admission, policy,
public contracts, runtime changes and corpus gains. Do not merge superficially
similar recognizers with different contracts.

Exit: frozen previous implementations compared with the canonical recognizer;
full repository gates, WASM, both 3173-case reports byte-identical to C2.
Record production subtraction; no performance claim without measurements.

## Subtraction and differential evidence

Two production recognition functions removed, none added: ordinary/selected
instruction compilation and constant numeric folding now import the existing
static-string recognizer. Production-only delta is +3/-25, **net -22 lines**.
The old implementations remain only as frozen test references.
[Production delta](compiler-consolidation-c3-production-delta-2026-12-02.patch).

The exhaustive six-symbol alphabet through length six produces 55,987 inputs;
12 additional long-input checks give **55,999 inputs / 111,998 comparisons**
against the two previous recognizers. Accepted payload pointer checks confirm
borrowing from the original input. Whitespace, Unicode, empty literals, unmatched
quotes and internal delimiter rejection are covered. Focused differential passed.

No allocation or timing benchmark was performed. The helper still returns a
borrowed slice and callers may still recognize an expression more than once;
this removes duplicate implementations, not all repeated compilation work.
The larger value-admission grammar and differently contracted recognizers remain.

## Verification and disposition

Selected focused suite: 459 passed, 1 ignored. Workspace: 2,793 passed,
105 ignored. Formatting, Clippy, documentation, links, unsafe/corpus checks and
WASM passed. All 497 recorded source hashes verified. Both complete 3,173-case
reports are byte-identical to C2: selected 1,347, ordinary 2,504, including
all dispositions and diagnostic examples. No breadth or profile/default change.

- [Selected report](compiler-consolidation-c3-selected-report-2026-12-02.txt)
- [Ordinary report](compiler-consolidation-c3-baseline-report-2026-12-02.txt)
- [Run identity](compiler-consolidation-c3-run-identity-2026-12-02.json)

Retain C3: two redundant production implementations removed, no new function,
net -22 production lines. Broader value-admission recognition remains. Future
consolidation must compare contracts first, especially the differently permissive
attribute recognizer. C1-C3 remain uncommitted. B32 has not started.
