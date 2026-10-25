# B12-C03: legacy string-length path wiring

Status: [closed after approved repair](b12-c03-repair-2026-10-24.md).
The following preserves the historical stop and approved scope.
B12 stops at **8/10**, selected **636/3,173**, ordinary **2,504/3,173**.
C01/C02 are closed. S9 admission was withdrawn; S10 has not begun.

## Trigger and witness

Unchanged Lotus string02 motivates S9's relative named-child string-length
slice. Its focused multi-node control exposed `XPTY0004` instead of the first
node's length. An independent ordinary compiled stylesheet with declared 1.0
reproduces this on `<r><group><a>one</a><a>two</a></group></r>`:

`string-length(r/group/a)` should produce `3`; execution reports that
`fn:string-length` received more than one item. The declared-3.0 control
correctly reports the cardinality error.

[Manual failure](b12-c03-witness-2026-10-24.txt) preserves the ordinary witness.
`selected_b12_string_length_cardinality_preflight` remains explicitly ignored
by normal gates and was separately executed. Normal gate success does not
close C03. The selected admission guard and its previous exclusion were restored;
no S9 gain or failure is added to the completed slice count.

## Shared owner and bounded repair proposal

Maintainer approved this repair on 2026-10-24. The candidate extracts the
existing bare-path parsing portion into a private helper used by its original
`string(...)` caller and the legacy string-length branch. The nested string
form remains on its existing path. No runtime algorithm, resource control,
namespace acquisition or selected admission guard changes in the repair.

[XPath 1.0 string functions](https://www.w3.org/TR/1999/REC-xpath-19991116/#section-String-Functions)
use first-node string conversion for a node-set. This is existing legacy
semantics, not a new processor policy or node-ownership decision.

The legacy branch in `value_expression_compiler.rs` extracts the bare argument
of `string-length(...)`, then calls `compile_string_path`. That helper expects
a complete `string(...)` or `fn:string(...)` expression, so it returns None for
the bare path. Compilation later chooses the general string-length expression,
which correctly enforces modern cardinality but is wrong for this legacy use.
The existing `Xslt10FirstNodeStringLengthPath` runtime implementation already
performs controlled first-node traversal and counts Unicode characters.

Recommend authorizing a bounded shared compiler wiring repair for legacy
string-length path arguments. Reuse existing qualified path resolution and the
existing controlled runtime variant. Pin empty/single/multiple selections,
Unicode/descendant text, ordinary modern versus legacy and selected policy,
source visits, XPath character work, cancellation and recovery. Audit callers
of any extracted helper; do not broaden context defaults, namespaces, variables,
general conversions or public/default selection as part of this repair.

Restore the witness to normal passing tests and run both conserved profiles
before resuming S9's original scope. Any further ownership/policy/resource seam
returns for review. Repair does not consume a slice or reset the 8/10 counter.
