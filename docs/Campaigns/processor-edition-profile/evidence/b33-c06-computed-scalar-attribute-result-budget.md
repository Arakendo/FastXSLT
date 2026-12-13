# B33 C06 — Result-text accounting for computed scalar attributes

An ordinary XSLT 1.0 transform constructed one element with an `id` attribute and no result children. The source was `<r><a>  abc  </a><a/></r>`. The probe varied the invocation's result-text limit and inspected the owned attribute and the consumed byte counter before serialization.

| Attribute content | Retained value at a zero-byte limit before repair | Result text bytes charged |
| --- | --- | ---: |
| Number 12 formatted with 001 | `012` | 0 |
| Number with no matching ancestor | Empty string | 0 |
| Count of a path or path union | `2` | 0 |
| Count of nodes in an attribute-local or enclosing variable | `2` | 0 |
| Length of normalized context text | `3` | 0 |

The formatted number also succeeded at a limit of two bytes. The empty value is the valid zero-byte control. The defect concerns transfer of an evaluated string into a semantic result attribute. Evaluation work and final serialization have separate accounting.

The shared builder now charges decimal digit count before allocating the count or length string. For formatted numbering it charges the evaluated UTF-8 byte length before transferring that string to the result. The [regression test](../../../../crates/fastxslt/src/runtime/golden_runtime_tests/result_construction/attribute_strings.rs) checks zero and one-less failures, exact-limit success, empty values, UTF-8 punctuation, cancellation and reuse. All nine rows passed. Both 3,173-case reports and the selected refusal trace matched S19. The workspace and official WASM gates passed. [Selected replay](b33-c06-selected-report-2026-12-11.txt), [ordinary replay](b33-c06-baseline-report-2026-12-11.txt), [run identity](b33-c06-run-identity-2026-12-11.json).
