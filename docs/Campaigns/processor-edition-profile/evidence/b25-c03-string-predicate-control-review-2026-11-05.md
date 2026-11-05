# B25-C03: sibling/descendant string comparison bypasses string-work control

Status: **closed after maintainer-approved bounded control repair**.
Original stop: 2026-11-05, B25 **29/30 complete**, S30 not started/admitted.
Selected **1,038 / 3,173**; ordinary **2,504 / 3,173**. R0 stays9/9.
C01 and approved C02 are closed. C03 is outside R0's closed denominator.

## Trigger and bounded witness

Unchanged Lotus predicate11 still refuses this selected-profile expression:

```xpath
a[following-sibling::*=descendant::*]
```

Before admitting it, the shared helper was audited with:

```xml
<r><a><d>target</d></a><b>target</b></r>
```

Direct shared XPath evaluation selects one node, but consumes **zero
XdmStringValueNode units**. A zero limit returns `Ok([NodeId(2)])`, and
cancellation armed at the first string-value charge also returns that result.
The explicit budget-failure assertion fails. This is not a claim that ordinary
pre-cancellation or XPathNodeVisit limits fail: those remain separately charged.
The defect is that this consumer's string traversal never reaches its caller's
string-work limit/cancellation boundary.

The probe lists reverse operands too, but the first assertion stops execution;
only the first direction is dynamically evidenced here. Do not count the second
as a passing or independently measured control.

- [Raw witness](b25-c03-control-witness.txt)
- [Reproduction patch](b25-c03-control-witness.patch)
- [Restoration identity](b25-c03-restoration-2026-11-05.json)

From the restored checkpoint, in a disposable checkout:

```text
git apply --ignore-space-change docs/Campaigns/processor-edition-profile/evidence/b25-c03-control-witness.patch
cargo test -p fastxslt --all-features b25_c03_sibling_descendant_string_control_witness -- --nocapture
```

## Owner and boundary

`xpath/path_boolean_predicate.rs::sibling_descendant_string_equals` calls
`Document::string_value` for each sibling and candidate descendant. That accessor
creates a fresh unbounded control. The caller's traversal/operation charges do
not replace controlled string-value traversal through descendant content.
`Document::string_value_controlled` already supplies the appropriate shared owner.

C02 repaired three numeric consumers. This is a separate string-comparison
consumer, not an excuse to silently enlarge that approved repair or admit S30.
Other unbounded string-access idioms in this module are audit leads, not proof
that every consumer is defective and not authorization for a module-wide rewrite.

## Recommended bounded disposition

Approve a control-only repair of this existing sibling/descendant equality owner:

1. Route both string-value traversals through the invocation control, preserving
   existential string equality, first/later-pair behavior and empty-set semantics.
2. Pin both operand orders, nested text, empty strings, namespace wildcard and
   numeric-looking unequal strings; exact/one-less string-work budgets and
   cancellation before/during traversal; no partial result and post-failure reuse.
3. Verify diagnostic provenance and existing traversal/operation charges through
   the shared runtime. Do not widen the parser, selected admission, ownership,
   authority or public/default contract as part of the repair.
4. Replay both conserved profiles and run full repository/WASM gates. Only then
   declare the separate bounded S30 admission slice for unchanged predicate11.

If the audit requires a materially broader repair, return for scope review.
No AR/ADR is proposed: the existing resource-control owner is sufficient.

## Stop and restoration

The witness is preserved as a patch and raw log, not a retained failing test or
selected-profile admission. All474 source/script/catalog hashes match the
verified S29 identity, with zero mismatches. Formatting passes after restoration; restored selected tests pass271/1ignored.
The reproduction patch context check passes, and local links pass across2207
Markdown files.
S29's full gates, dual replay and WASM remain the last completed checkpoint.
No C03 full-replay, repair or WASM result is claimed.

The [campaign early-stop rule](../breadth-workflow.md#batch-persistence-and-early-stops)
requires maintainer review when a resource-control blocker appears. B25 therefore
stops at29/30, rather than treating the thirty-slice allowance as permission to
continue through this defect.

## Approved repair closure

Maintainer approved the bounded repair on2026-11-05. Both shared string reads
now use invocation control. Independent repair gates/dual replay/WASM pass with
no corpus movement; subsequent S30 adds predicate11.
[Repair, control/diagnostic evidence and completed S30](b25-s30-progress-2026-11-05.md).
C03 is closed; the original witness/restoration above remains historical evidence.
