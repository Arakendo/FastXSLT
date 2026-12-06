# B33 C04 — Child-axis candidate allocation

The S11 replay placed Lotus numbering23 and both Microsoft Number_TestFormatPattern cases at an absolute path with three named child steps. The shared evaluator previously converted the entire visible child slice to an owned vector before checking the first candidate visit. The repaired evaluator borrows that slice. Matching, predicate application, result ordering and visit accounting use the same loop.

## Measured peak requested bytes

The release-build probe constructs the XML, prepared tree, compiled paths and controls before measuring the evaluation thread. The first two rows evaluate a relative child step on the wide parent. The last row evaluates the three-step absolute path, with sufficient budget to reach that parent. These are peak allocator-requested bytes in the failure path.

| Operation | Parent width | Before | After |
| --- | ---: | ---: | ---: |
| First child visit refused or pre-cancelled | 64 | 520 | 8 |
| First child visit refused or pre-cancelled | 65,536 | 524,296 | 8 |
| Third step refused after two visits | 64 | 544 | 72 |
| Third step refused after two visits | 65,536 | 524,320 | 72 |

The permanent test failed before the repair on width dependence, then passed on the same inputs. In every run the failure kind, work domain and consumed visits matched the expected controls. Reproduce with `cargo test --locked --release -p fastxslt --all-features named_child_refusal_allocation_is_independent_of_parent_width -- --nocapture`.

### Before

```text
child-axis-allocation width=64 steps=1 precancelled=false expected=BudgetExhausted { domain: XPathNodeVisit, limit: 0, consumed: 0, attempted: 1 } consumed=0 peak=520 total=520 count=2
child-axis-allocation width=64 steps=1 precancelled=true expected=Cancelled { domain: XPathNodeVisit } consumed=0 peak=520 total=520 count=2
child-axis-allocation width=64 steps=3 precancelled=false expected=BudgetExhausted { domain: XPathNodeVisit, limit: 2, consumed: 2, attempted: 1 } consumed=2 peak=544 total=680 count=10
child-axis-allocation width=65536 steps=1 precancelled=false expected=BudgetExhausted { domain: XPathNodeVisit, limit: 0, consumed: 0, attempted: 1 } consumed=0 peak=524296 total=524296 count=2
child-axis-allocation width=65536 steps=1 precancelled=true expected=Cancelled { domain: XPathNodeVisit } consumed=0 peak=524296 total=524296 count=2
child-axis-allocation width=65536 steps=3 precancelled=false expected=BudgetExhausted { domain: XPathNodeVisit, limit: 2, consumed: 2, attempted: 1 } consumed=2 peak=524320 total=524456 count=10
```

### After

```text
child-axis-allocation width=64 steps=1 precancelled=false expected=BudgetExhausted { domain: XPathNodeVisit, limit: 0, consumed: 0, attempted: 1 } consumed=0 peak=8 total=8 count=1
child-axis-allocation width=64 steps=1 precancelled=true expected=Cancelled { domain: XPathNodeVisit } consumed=0 peak=8 total=8 count=1
child-axis-allocation width=64 steps=3 precancelled=false expected=BudgetExhausted { domain: XPathNodeVisit, limit: 2, consumed: 2, attempted: 1 } consumed=2 peak=72 total=152 count=7
child-axis-allocation width=65536 steps=1 precancelled=false expected=BudgetExhausted { domain: XPathNodeVisit, limit: 0, consumed: 0, attempted: 1 } consumed=0 peak=8 total=8 count=1
child-axis-allocation width=65536 steps=1 precancelled=true expected=Cancelled { domain: XPathNodeVisit } consumed=0 peak=8 total=8 count=1
child-axis-allocation width=65536 steps=3 precancelled=false expected=BudgetExhausted { domain: XPathNodeVisit, limit: 2, consumed: 2, attempted: 1 } consumed=2 peak=72 total=152 count=7
```
