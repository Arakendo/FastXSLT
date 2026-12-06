# B33 C01 — Temporary allocation before the CDATA payload limit check

Repair approved by the maintainer, 2026-12-05. Identified during candidate triage after declaring S3. The affected owner is the shared XML serializer. S4 admission follows separate verification.

## Witness and finding

Lotus output91 requests XML output, UTF-8 and a single unprefixed CDATA element name. On the S2 first-refusal trace, output91–97 and output99 have that declaration shape. Output41 and output43 use implicit UTF-8. These counts describe first refusals. Corpus XML comparison can accept equivalent text written using CDATA or ordinary escaping.

The shared writer first charges and appends the opening delimiter. It then calls `normalize_to_string`, which copies the whole value even for `NormalizationForm::None`. It calls `replace` on that string to split embedded CDATA closing delimiters. Only after those operations does `BudgetedString::push_str` charge the payload's serialized bytes, check the configured byte limit and append the payload. Consequently the final output remains limited, while temporary allocation and work for this payload can precede the next limit or cancellation check. This finding comes from the source call order. Peak allocation and cancellation latency have not been measured. [Shared serializer](../../../../crates/fastxslt/src/runtime/golden_runtime_experiment/serialization.rs)

## Approved scope

Repair the shared writer before widening selected output admission. Start with the UTF-8, no-normalization path needed by the witnesses. Emit borrowed text runs and delimiter splits through the budgeted writer, with bounded intervals between control checks. Preserve output bytes and diagnostic precedence. Account explicitly for any remaining normalized paths and their admission boundaries. Verify ordinary text, embedded closing delimiters, multibyte text, exact and short limits, cancellation and reuse. Include direct byte assertions and an allocation observation for the temporary-copy issue. Rerun the repository, WASM and both full profile gates. Reassess CDATA admission as a separate slice afterward.

## Implementation and observations

The unnormalized writer borrows the input in UTF-8 runs of at most 4,096 bytes. Two bytes of lookahead detect a terminator starting at the end of a run. The writer charges each borrowed run and each constant delimiter replacement before appending it. An error drops the private output buffer. The NFC/NFD normalization paths still buffer normalized text and remain outside the selected admission.

The differential test compares successful bytes with whole-buffer replacement, including empty strings, adjacent and overlapping bracket sequences, multibyte scalars and terminators spanning the run boundary. Additional tests cover every output cap through a short delimiter expansion, exact and one-less total output, cancellation on both sides of a split in a long value, and successful serialization of the same result after failure.

Under a 64-byte output cap, 1,048,576 bytes of plain pre-owned input produced a peak of 2,097,274 additional requested bytes with the complete-buffer reference and 122 with the bounded writer. Repeated delimiters raised the reference to 7,340,032 bytes and the bounded writer again measured 122. The probe excluded the already-owned input and destination capacity, included error construction, and observed zero live allocation delta after failure. These measurements describe the writer call under a short output limit.

## Closure

Closed 2026-12-05. All 2,832 workspace tests, both full corpus replays, repository gates and the official WASM build passed. The selected and ordinary reports are byte-identical to S3 at 1,451 and 2,504 exact cases respectively. B33 remains at 3/30 after the repair.

[Allocation observations and reproduction command](b33-c01-cdata-allocation-2026-12-05.txt), [selected replay](b33-c01-selected-report-2026-12-05.txt), [ordinary replay](b33-c01-baseline-report-2026-12-05.txt), [run identity](b33-c01-run-identity-2026-12-05.json).
