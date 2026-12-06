# B32 completion review

**30/30 breadth slices complete, accepted by the maintainer on 2026-12-05.** The selected XSLT 1.0 processor with strict preprocessing moved from 1,347 to **1,440/3,173 exact (+93)** on the pinned OASIS XSLT 1.0 archive. All 30 ordinary baseline reports are byte-identical to the batch entry report at **2,504/3,173 exact**. Both profiles used the full catalog and original expectations.

## Movement by slice

| Slice | Semantic family | Exact gain | Selected exact |
| --- | --- | ---: | ---: |
| S1 | Named-parent wildcard attribute match | +0 | 1,347 |
| S2 | Context lexical-name AVT | +0 | 1,347 |
| S3 | Namespace-count AVT qualification | +1 | 1,348 |
| S4 | exact context-string AVT | +1 | 1,349 |
| S5 | named source-attribute AVT | +1 | 1,350 |
| S6 | static escaped AVT braces | +5 | 1,355 |
| S7 | named ancestor/descendant match | +2 | 1,357 |
| S8 | exact integral decimal priority spelling | +1 | 1,358 |
| S9 | one wildcard in a relative child match path | +4 | 1,362 |
| S10 | attribute node-test match spelling | +2 | 1,364 |
| S11 | descendant-rooted two-name match path | +0 | 1,364 |
| S12 | namespace-wildcard match tests | +1 | 1,365 |
| S13 | qualified named-attribute match | +1 | 1,366 |
| S14 | two wildcard child steps after a name | +1 | 1,367 |
| S15 | wildcard element with unqualified attribute presence | +2 | 1,369 |
| S16 | exactly representable quarter-step template priorities | +1 | 1,370 |
| S17 | wildcard element attribute equals literal string | +1 | 1,371 |
| S18 | omitted-zero exact-quarter priority spelling | +3 | 1,374 |
| S19 | text/comment literal string match predicates | +2 | 1,376 |
| S20 | bounded PI target/content match family | +1 | 1,377 |
| S21 | explicit relative PI target dispatch | +0 | 1,377 |
| S22 | empty shallow copy | +20 | 1,397 |
| S23 | selected-policy copy bodies | +11 | 1,408 |
| S24 | Single root-descendant name in dispatch | +22 | 1,430 |
| S25 | Wildcard child dispatch with attribute equality | +0 | 1,430 |
| S26 | Current lexical-name and attribute equality in value-of | +3 | 1,433 |
| S27 | Relative descendant comment and text dispatch | +2 | 1,435 |
| S28 | Existential equality between child paths in xsl:if | +0 | 1,435 |
| S29 | Named child of a root-descendant element in value-of | +0 | 1,435 |
| S30 | Child text of a root-descendant element in value-of | +5 | 1,440 |

## Dispositions and controls

Successful executions rose from 1,391 to 1,497. Initialization failures fell from 1,765 to 1,658. Expected-error credits rose from 127 to 131 and are accounted separately. S22 exposed an expected terminating message, taking execution failures from 14 to 15. S23 exposed the existing ordinary indentation difference in Microsoft 84358, taking mismatches from five to six. The archival expectation was preserved.

All five provisional blockers closed. C01 and C02 charged copied attribute content. C03 corrected lexical name equality across namespace rebinding. C04 preserved function-name token boundaries. C05 charged string-value traversal in both operands of child-path equality, including nested text and cancellation. Each repair is recorded in the [live register](../breadth-workflow.md).

S30 made five Microsoft cases exact: Miscellaneous 84427 and Namespace 77701, 77702, 77703 and 84474. Case 84427 uses the existing normalized non-XML comparison. Across B32, direct DTD frontier cases rose from 110 to 112 and host-parser exclusions from eight to 17 as more stylesheets reached source preparation.

The final 488 focused tests, 2,825 workspace tests and official WASM build passed, and the recorded source and report hashes verified. Case-level details are in the [opening slices](b32-progress-2026-12-02.md) and [continuation](b32-progress-2026-12-04.md). [Selected replay](b32-s30-selected-report-2026-12-05.txt), [ordinary replay](b32-s30-baseline-report-2026-12-05.txt), [run identity](b32-s30-run-identity-2026-12-05.json).

## Recommended disposition

Accept B32 and authorize a fresh frontier ranking before another batch. Inspect the repeated sorted-dispatch and iteration refusals first, with an unchanged-case witness for each proposed slice. The selected profile remains crate-private and incomplete.

Maintainer disposition: B32 accepted. B33 is authorized under the existing thirty-slice interval and early-stop rules.
