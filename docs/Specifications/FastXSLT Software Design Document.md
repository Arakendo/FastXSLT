# FastXSLT Software Design Document

| Field | Value |
| --- | --- |
| Status | Draft, pre-stability |
| Last updated | 2026-09-24 |
| Applies to | FastXSLT workspace |

## 1. Product intent

FastXSLT is a Rust-native engine for compiling and executing XSLT transforms
inside other applications. A motivating consumer is a performance-sensitive
ASP.NET application that needs to compile stylesheets once and execute them many
times. The product should be embeddable, observable, secure by explicit policy,
and capable of measuring standards conformance without substituting host-library
behavior for FastXSLT semantics.

The engine is distributed under the MIT License so consuming applications can
embed and redistribute it with minimal licensing friction. Dependency and corpus
admission must preserve that distribution model and retain all required notices.

ADR-0007 selects XSLT 3.0, XPath/XDM 3.1, Serialization 3.1, XML 1.0 Fifth
Edition, and Namespaces 1.0 Third Edition as reference semantics for a staged
modern profile. Support remains feature-enumerated and incomplete; the decision
does not imply general XSLT 1.0, 2.0, or 3.0 conformance.

### Goals

- Correct, testable XSLT and XPath semantics for an explicitly selected profile.
- Reusable compiled stylesheets separated from per-transform dynamic context.
- Structured, source-located diagnostics through all engine phases.
- Explicit host resource and security policy suitable for library embedding.
- A layered verification model spanning unit, golden, conformance, differential,
  integration, and benchmark evidence.
- Performance work driven by profiles and representative transforms.
- Low-overhead host integration whose end-to-end latency and throughput can be
  measured from real consumers, including ASP.NET.

### Non-goals for the scaffold

- Selecting an XML parser or tree representation.
- Claiming a broad standards version or conformance level beyond implemented,
  ledger-accounted features.
- Streaming, schema-aware processing, packages, or extension functions.
- A command-line interface, service, browser binding, or alternate backend.
- Stable public APIs before an end-to-end transform exercises them.

A CLI is not the primary product boundary. Host adapters are expected later,
but their concrete mechanisms are not selected by the scaffold.

## 2. Initial logical layers

FastXSLT begins as one library crate with private logical layers:

```text
Host application
      |
      v
Public facade and explicit host policies
      |
      +--------------------------+
      v                          v
Stylesheet compilation       Transformation runtime
      |                          |
      +------------+-------------+
                   v
              XSLT semantics
                   v
              XPath semantics
                   v
               XDM meaning
                   v
        Replaceable XML boundary
```

The diagram describes ownership, not one-way runtime calls in every case. XML
mechanics may be supplied by a dependency, but engine-visible node identity,
sequences, XPath, template selection, and transformation meaning belong to
FastXSLT.

Host-specific adapters, including a future ASP.NET/.NET adapter, sit above the
public facade. They translate host values, lifetime, cancellation, diagnostics,
and output without reimplementing engine semantics.

ADR-0020 accepts `wasm32-unknown-unknown` as an official build target for the
same safe semantic engine and a private presealed adapter. This is a maintained
target constraint, not a stable browser or JavaScript binding: concrete exports,
packaging, runtime integration, concurrency, and operational guarantees remain
unstabilized.

### Architectural invariants

These constraints apply even while their concrete Rust representations remain
open:

- XML dependencies provide parsing or serialization mechanics, never
  FastXSLT-visible XPath or XSLT semantics.
- A compiled stylesheet contains stylesheet-derived static state only. Source
  documents, invocation parameters, messages, clocks, resolver state, budgets,
  and other per-transform mutable state belong to a runtime invocation.
- Statically compiled element namespace bindings are immutable stylesheet state.
  Semantic result elements may own a reference-counted slice of those bindings
  under ADR-0018; dynamic/source namespaces remain result-owned, and no result
  borrows from the compiled generation.
- A compiled global variable or parameter declaration may retain its
  stylesheet-defined default expression or value, but each invocation owns the
  resulting binding value and any host-supplied parameter override. Compilation
  must not turn an invocation parameter value into shared mutable state.
- Global variable, global parameter, and local variable QNames are resolved to
  expanded names during compilation. Direct variable value expressions use the
  same canonical key, so prefix aliases do not create distinct runtime bindings
  or require runtime namespace lookup. In XSLT 1.0 compatibility, the same key
  may root an admitted typed relative child path or identify a directly
  selected invocation-owned source-node sequence. Template parameter and
  supplied-argument QNames use the same key. Content-built arguments for
  admitted template invocations reuse the bounded typed constructor plans and
  invocation-owned parameter frame; they do not establish a separate XSLT 1.0
  binding model. An admitted XSLT 1.0 argument instruction sequence executes
  through the ordinary instruction engine with the caller's complete dynamic
  context, then materializes its result as invocation-owned temporary content.
  It remains bounded by compiled child count, ordinary recursion/work limits,
  and temporary-node accounting. Broader expressions admit qualified variable
  references only through their own typed compiler support.
- Source-derived global values retain identities only within the prepared input
  and invocation that produced them. A compiled stylesheet must not retain node
  identities from one principal source for reuse by another invocation.
- Runtime variable frames may share immutable binding maps only within one
  invocation. Frame mutation uses safe copy-on-write isolation by value kind,
  and no runtime binding map crosses an invocation, prepared-input, worker,
  snapshot, or generation boundary. Complete-clone frames remain private test
  oracles under ADR-0014 and ADR-0017.
- For the exact admitted `xsl:strip-space elements="*"` policy, runtime composes
  compiled stylesheet policy with immutable prepared XDM through a private
  invocation-owned visibility view. Every source-semantic consumer observes
  the effective relationships, visible nodes retain prepared identity and
  provenance, and the view is never retained across invocations or
  generations. ADR-0012 does not admit broader whitespace declarations or a
  public source-view abstraction.
- The invocation explicitly selects its standards-defined entry, such as a
  principal source in the default or a named initial mode, or a named initial
  template. A source-free initial-template
  invocation must not acquire a fabricated source document or context item;
  the selected entry remains invocation state while template definitions remain
  immutable compiled state.
- The private initial-mode evidence supports both admitted-document focus and
  one explicitly supplied expanded-name document-element focus. Element
  resolution occurs after bounded source preparation and remains invocation
  state. This exact corpus-driven seam does not select a public context-node,
  selector-expression, borrowing, or prepared-input contract.
- Engine-visible nodes provide stable identity and document order for the
  lifetime required by the accepted standards profile. Neither property may be
  inferred accidentally from Rust object identity or allocation order.
- Engine layers depend on the semantic navigation and retention capabilities
  they require, not on a permanent assumption that every source is a fully
  materialized random-access tree. A concrete tree implementation remains valid
  for the first evaluator; this rule does not require speculative provider
  traits or a streaming backend.
- Resource access occurs only through explicitly supplied host capabilities.
- A sealed resource snapshot has stable identity and content for the lifetime
  of compilation and transformations that use it; host files changing beneath
  the snapshot do not mutate engine-visible inputs.
- After a host adapter admits bytes and closes its source handle, core
  compilation and execution are memory-resident by default and never reopen a
  provenance path or create implicit disk artifacts.
- Resource authority and execution budgets remain explicit even when a host
  chooses permissive policies.
- Structured diagnostics and sufficient source provenance survive parsing,
  semantic normalization, lowering, and optimization until a presentation
  boundary deliberately formats them.
- A transformation result model remains conceptually distinct from
  serialization into text, bytes, or an output sink.
- Optimization preserves every observable behavior required by the accepted
  standards profile and reference semantic tests.
- Instrumentation does not change transformation semantics or introduce ambient
  global state.

### Conceptual dependency rules

The starting dependency direction is:

```text
facade
  |---> compilation ----+
  `---> runtime --------+---> XSLT ---> XPath ---> XDM
                                                ^
XML parsing mechanics --------------------------+

diagnostics <--- emitted by every phase
host policy ---> consumed only where authority or budgets are required
```

This is an ownership rule rather than a commitment to exact Rust modules or
traits. Lower semantic layers do not invoke higher ones: XDM does not select
templates, XPath does not own stylesheet compilation, and XML parser convenience
APIs do not become query semantics. XSLT may use XPath semantics; shared helpers
must not become an unnamed alternate owner of either language. Compilation and
runtime may coordinate the layers through private representations until an
accepted ADR establishes a stable boundary.

### XML boundary

The XML layer adapts parser events or nodes and serialization mechanics. Parser
selection, DOM wrapping versus an owned arena, DTD support, and entity behavior
remain open. External entities and ambient network/filesystem access default to
unavailable until explicit policy exists.

The private parser adapter may transcode BOM-selected UTF-16 input before XML
event parsing, but that transcode must preserve locations in the immutable
admitted byte resource. Once transcoded, the parser consumes the private buffer
as explicit UTF-8; a retained source declaration must not cause the buffer to
be decoded a second time. Invalid surrogates and incomplete code units remain
input errors rather than receiving replacement characters.

### XDM

The XDM layer will own the engine-visible data model: node identity and order,
atomic values, sequences, names, namespaces, and conversions required by the
selected standards profile. Without knowing the physical representation, XPath
and XSLT may rely only on the semantic operations admitted by that profile,
expected to include node kind, identity, expanded name, string value,
relationships, root/document membership, and document order. Attributes,
namespaces, and typed values depend on the selected profile.

Expanded-name identity remains independent of lexical prefix spelling. The
owned XML/XDM boundary nevertheless retains an element's authored prefix when
result namespace fixup or serialization must preserve a selected qualified
name; two prefixes bound to one namespace therefore compare as one expanded
name without becoming indistinguishable serialization choices.

ADR-0022 selects explicit immutable effective-owner retention for admitted
runtime ordinary source-node values, not an invocation owner-table/token layer.
Node identity is engine-assigned document origin plus local node identity;
navigation and visible relationships come from the retained effective owner.
Views preserve visible node identity without making their different navigation
owners additional identity components. Separately prepared documents do not
alias merely because resource identity or bytes coincide. Resource resolution,
cache membership, URI spelling and allocation address are not document origin.
Frames remain invocation-local under ADR-0017, and document switches preserve
fresh source-context key/match caches. Physical layout, general cross-document
ranking and compiled support remain separately gated. The first compiled slice
now supports principal-source globals and owner-preserving lexical aliases
during secondary-document template dispatch, including the unchanged `mdocs14`
case. This does not imply broader cross-document consumer support.

The current private document storage freezes source-derived typed-ID lookup
metadata behind immutable shared ownership. Effective whitespace relationship
overrides are likewise immutable once built and may be retained by owners of
that same invocation's effective document. Source preparation alone may mutate
its ID map before publication; no mutable metadata surface is exposed to
execution. Sharing these buffers neither merges document origins nor reuses
semantic key/match caches. The complete-copy adaptation remains a test oracle;
retained-owner dispatch remains an incrementally gated runtime migration.
Principal globals share one retained effective owner per invocation; lexical
aliases group that owner with their local IDs in a lazily allocated COW map.
An ordinary local-ID consumer must prove the retained selection has the current
effective storage before navigation, or report explicit unsupported behavior.
This conservative storage-eligibility check is not semantic node identity:
equivalent independently stored views can share visible identity while failing
the fast-path check. Owner-aware template dispatch re-enters the ordinary
executor and creates fresh key/match state whenever effective storage changes.
No owner table, public carrier or cross-invocation runtime sharing is introduced.

The bounded XSLT 1.0 variable-path slice retains that effective owner through
ordinary child/attribute paths and grouped first-node selection over named
children with atomic-string attribute filters. Selection uses the shared charged
XPath evaluator; first-node selection applies after the complete grouped path,
not separately for each parent. Missing attributes do not equal empty strings.
Retained selections support XSLT 1.0 string conversion and owner-aware dispatch.
An XSLT 1.0 scalar read of a single parenthesized variable, `($variable)`,
uses the same conversion as its ungrouped spelling. Existing sealed document-root
bindings and aliases convert through an invocation-owned effective whitespace
view and the shared charged document string traversal; local atomic shadowing
still takes precedence. No new document acquisition, mixed-owner ranking,
general grouped expression or modern expression support follows from this slice.
Single-owner variable selections also support ordinary sequential `xsl:for-each`
against the retained effective owner, including existing sort semantics and
position/size focus. A foreign-owner switch establishes fresh source caches,
charges selected-ID retention before copying, and preserves the lexical frame.
The source-selected XSLT 1.0 `document(path)` iteration slice admits zero or one
resolved effective document. Before a nonempty switch, bare lexical selections
are qualified with their current effective owner in an isolated frame, with
retention charged before copying. Key arguments convert selected values through
their retained owner while key indexes remain confined to the focus document.
An empty selection executes no body and acquires no unselected resource.
Multiple resolved documents remain explicitly unsupported, without selecting
cross-document ordering. Bound document-root variables and arbitrary document
expressions are not admitted. Other foreign-owner switches still reject
unqualified bare lexical selections. The ordinary same-source path uses the
same shared iteration loop.
This does not admit arbitrary predicates, foreign-node copying or all node
consumers. New selection retention is charged before growth.

A literal document-path branch in a mixed source union is admitted only when
normal sealed resolution, parsing and effective-view evaluation produce an empty
selection. Resolution failures and work exhaustion remain observable. Nonempty
document branches remain explicitly unsupported; empty branches do not select
general cross-document ranking or permit foreign local IDs into source ordering.
The same private selection plan is used by the bounded XSLT 1.0 `xsl:copy-of`
mixed-union slice. Selection and all empty-document guards finish before result
construction; the existing source-node copier then owns the copied payload.
Result values safely outlive their source, snapshot and compiled generation.
Missing or denied document branches remain observable even when their requested
path would be empty. This admits no nonempty foreign-node union or general
cross-document copy/order behavior, and retains ordinary path-only copying.

ADR-0021 selects bounded derived, element-relative namespace occurrences carried
by private qualified semantic-node values rather than eagerly materialized
prepared arena nodes. Source identity retains prepared origin across whitespace
views; temporary identity must remain invocation/tree/element/prefix qualified.
Existing tree IDs remain local, and feature admission still requires executable
parity, accounting, and corpus evidence. This is not a public node API or general
namespace-axis support claim. The first runtime integration uses derived source
occurrences through a compiled qualified XPath plan for the already-admitted
namespace-count AVT. The private plan delegates owner selection to the existing
tree evaluator and returns bounded terminal namespace occurrences. A bounded
`xsl:for-each` now carries actual source namespace focus through the existing
sequence executor for text and scalar `name()`, `local-name()`,
`namespace-uri()`, bare current-item/string value, `position()`, and `last()`.
The namespace node's prefix supplies its name, its binding URI supplies string
value, and its node-name namespace URI is empty. Variable bodies, nested
iteration, broader navigation, temporary namespace focus, frames,
and broader copying remain explicitly unsupported in this slice; the qualified carrier
does not imply those consumers have migrated.

The admitted body may nest literal result elements and
computed elements whose name is the namespace current-item name, with an absent
or static namespace override. These use the existing QName resolver and result
builder, retain namespace focus in their bodies, and produce result-owned names
and text. Empty prefix names fail with the existing construction diagnostic;
they do not become fabricated element names. Bounded ordinary computed attributes
admit static or current-item names (`{name()}` / `{name(.)}`), absent or static
namespace overrides, and text, name/local-name, string-value, position/size, or scalar text/value
constructor bodies. The shared QName resolver and attribute builder preserve
ordinary attribute semantics: an unprefixed name does not acquire the namespace
node's binding URI. Copied prefixes and URI values are byte-charged before
allocation; late attachment and invalid names retain shared diagnostics.
Literal result attributes admit static values and the narrow current-item
name/local-name, string-value, position, and size AVTs through that same builder.
Default namespace occurrences yield empty name values, not owning-element names;
shadowed bindings supply the effective occurrence's URI. Returned attributes
remain result-owned after source and compiled owners are released.
Attribute sets, broader attribute AVTs, dynamic namespace overrides, and other
constructors remain unsupported in namespace focus.

An empty `xsl:copy` in source namespace focus produces a distinct private
result-owned namespace attachment item, not an attribute or child node.
The existing element-content loop attaches it before nonempty child content,
collapses identical prefix/URI bindings, and rejects conflicts (`XTDE0430`),
late attachment (`XTDE0410`), a default binding on an unnamespaced element
(`XTDE0440`), or an unattached top-level item (`XTDE0420`). Failures retain the
copy construction site. This bounded slice reports those errors under both
profiles; it does not select broader legacy recovery. Mandatory `xml` stays
implicit. Copying charges one result item and prefix/URI bytes before ownership;
attachment charges timing/conflict scans and any existing binding payload copied
when rebuilding the immutable namespace slice. Ordinary content uses the same
loop without an extra scan, and serializers do not silently discard escaped
attachments even for text output. A direct terminal source namespace-axis
`xsl:copy-of` lowers privately through this same qualified selector and empty
copy constructor, retaining the original instruction location. Namespace nodes
have no children or attributes; this lowering does not admit shallow copies of
ordinary tree nodes or mixed/document selections. Temporary namespace focus,
namespace variables, nonempty copy bodies, and general
namespace constructors remain outside this slice.

Source `xsl:for-each` may select a bounded union of existing tree paths and
terminal namespace paths from one effective document. Qualified identity removes
duplicates before assigning focus position/size. Private same-origin order is
element, its namespaces in lexical-prefix order (empty prefix first), its
attributes in existing order, then descendants. Cross-document ranking is not
selected. Selection capacity includes duplicate intermediate products; each
retained product, normalization work, and deduplication scan is charged. Both
whitespace representations preserve qualified identity. Mixed sorting remains
explicitly unsupported; this carrier does not imply universal node support.

Conditional `if`/`choose` bodies admit codepoint `contains(., literal)`, existing
focus-number comparisons, constants, and short-circuit `and`/`or`/`not` when
their bodies are also admitted. The shared boolean evaluator carries actual
namespace focus recursively; it never substitutes owning-element text. Namespace
values are borrowed, while ordinary tree values use the existing controlled
string-value construction. Contains charges one XPath operation, namespace
string-value access where applicable, and abstract scan work equal to the UTF-8
lengths of the value and literal before searching. Unicode and empty literals
retain codepoint behavior. Other namespace boolean consumers and temporary or
atomic `contains(.)` focus remain explicitly unsupported.

Template arguments may pass `count(terminal-namespace-path)` from an ordinary
source focus as an atomic integer under both profiles. Argument evaluation and
scalar output reuse the same qualified selector and count charge points. Only
the integer enters the callee frame; borrowed namespace occurrences do not.
Named-template invocation from namespace focus and namespace-valued arguments
remain unsupported. Compiled retention accounts for the owned selection plan.

From ordinary source focus, XSLT 1.0 conditional `contains()` may combine
literal strings, unqualified variables, and the existing typed `concat()`
operands. Conditional evaluation reuses the scalar concatenation/conversion
and containment helper; it does not serialize a boolean result and parse it
back. Existing operation charges and short-circuit behavior are preserved,
and compiled retention includes both operand plans. This compatibility slice
also admits ordinary source-path `generate-id()` parts through the existing
controlled location-path selector and source identity formatter. Empty
selections yield an empty string; the 1.0 part selects the first node in
document order. The zero-argument form uses the current source node. Each
identity part charges an XPath operation in addition to path selection, and
compiled retention accounts for the owned path. This does not admit modern
general string conversion, nested concatenations,
temporary identity parts, or new namespace-focus consumers. Global and key-use
concatenations retain their narrower existing eligibility checks.

From ordinary source focus, the bounded XSLT 1.0 typed-ID lookup may also
compose with `name()`, `local-name()`, and `namespace-uri()`. Literal, path,
and unqualified variable ID arguments and the existing bounded relative
continuation reuse the same charged selector. The first selected node in
document order supplies its ordinary name components; an empty selection
supplies an empty string. Effective source navigation, typed-ID metadata,
variable errors, budgets, cancellation, and compiled retention remain shared
with existing consumers. This does not admit modern general expression
composition, temporary-tree ID lookup, namespace focus, or runtime DTD
acquisition. Private source and temporary-root generated-ID strings use only
ASCII alphanumeric characters with an alphabetic first character; their
concrete spelling is not a public identity representation.

Inline `generate-id(path)` equality
or inequality involving terminal namespace paths uses qualified node identity
directly, not generated strings or fabricated arena IDs. Source origin, owning
element, and prefix determine equality; equal binding URIs do not. Empty
selections compare as empty generated-ID strings. Legacy mode uses the first
selected node; modern mode requires zero or one. Each operand and comparison
is charged. From ordinary principal-source focus, scalar `generate-id()` on
an admitted qualified path also returns an ASCII alphanumeric string with an
alphabetic first character. Mixed selections reuse qualified normalization;
tree nodes retain the existing source-ID spelling, while namespace strings
use a disjoint owner-element and injectively encoded prefix spelling. The
spelling is private, not a public node identifier or wire representation.
XSLT 1.0 concatenation and composed containment may retain this qualified
identity operand; compiled retention includes its path. Namespace encoding
charges `64 + 2 * prefix UTF-8 bytes` XPath operations before string retention,
in addition to the function and existing selector charges. Each cached dynamic
document origin examined by the secondary-source rejection guard charges a
node visit. Temporary, atomic, namespace-current, and secondary-document
identity-string consumers remain unsupported; no cross-document ranking or
identity representation is selected. Global and key-use concatenation remain
subject to their narrower eligibility checks.

XSLT 1.0 principal-source `generate-id((path | path)[position() = $variable])`
uses the shared charged tree-union normalization before whole-set filtering.
The reversed equality spelling is also admitted. Scalar output and local
string-variable binding share the same private typed plan. Atomic numeric,
string/untyped, and boolean position comparisons retain their respective
XPath 1.0 conversion rules; non-atomic position values remain explicitly
unsupported. Empty selections produce an empty atomic string, not a temporary
tree. Existing invocation-local COW binding, source provenance, visibility
views, work control, and compiled retention apply. A terminal namespace selection
inside the grouped positional identity expression also uses the shared charged
qualified-node selector, then the same atomic position conversion and existing
principal namespace-string encoding. Whole-selection order precedes filtering;
inherited bindings remain element-relative identities. The private typed plan
distinguishes ordinary path unions from terminal namespace selection and counts
the qualified path's boxed allocation in compiled retention. Only the resulting
atomic string is bound, not namespace node values. Namespace positional unions,
temporary/secondary source focus, and modern general expression composition
are not inferred from this consumer.

Namespace selections also admit scalar sort keys for name/local-name, string
value, original position/size, and literals. Existing sort controls, numeric
conversion, multi-key comparison, and stable ordering apply; body focus is
renumbered after sorting. Controls and key collections are charged before
retention, each key has a charged scalar visit, and comparison uses the existing
conservative work charge. Arbitrary paths and variable sort keys remain closed.

Scalar bodies also admit the bare parent step `..` or `parent::node()`, including
`string`, `name`, `local-name`, and `namespace-uri` queries. The charged qualified
handoff returns the actual owning element in the same effective source view;
existing element scalar consumers evaluate its names and string value without
changing the enclosing namespace focus or its position/size. Longer paths,
parent predicates, nested execution, and temporary namespace navigation remain
unsupported.

The terminal namespace plan also admits one scalar-to-literal `=` or `!=`
predicate using name/local-name, string value, or node-name namespace URI.
Predicate evaluation is charged and propagates cancellation/exhaustion rather
than treating control failure as a false match. Selected namespace paths may
feed `count()`, `name()`, `local-name()`, and `namespace-uri()` value-of queries;
XSLT 1.0 uses the first selected node, while modern node-name functions require
zero or one. One nonnegative integer predicate is also admitted: its one-based
position is counted after the namespace name test, separately for each owner.
Zero and positions beyond the selected bindings produce no match. Evaluation
charges one XPath operation per tested candidate; retained selection still uses
the existing bounded, charged path. General position expressions, repeated,
compound, and variable predicates remain unsupported. This does not admit
namespace values into variable frames or
extend temporary focus, broader navigation, or copying.

Other physical representation choices remain private and undecided. In particular:

```text
node identity  != Rust object identity
node equality  != value equality
document order != allocation order
```

### XPath

The XPath layer will own lexing, parsing, static context, dynamic context,
evaluation, type behavior, and the supported function library. It must not
delegate semantics to a host query engine whose behavior cannot be inspected or
tested against the chosen profile.

### XSLT and compilation

Compilation is conceptually a pipeline:

```text
XML stylesheet
    -> stylesheet syntax and structure
    -> static resolution and validation
    -> semantic normalization
    -> executable and optionally optimized representation
```

These stages need not become separate public types or multiple IRs. The
distinction prevents parsed syntax, semantic meaning, and a current execution
strategy from becoming architecturally identical. The reusable compiled result
must retain sufficient source provenance for diagnostics and must not capture
per-transform source documents, parameters, messages, clocks, resolver state,
budgets, or host resources as hidden global state.

Compiled template rules retain stylesheet-module import precedence separately
from template priority and declaration order. Ordinary dispatch ranks all three;
`xsl:next-match` continues to a lower-ranked applicable rule, while
`xsl:apply-imports` considers only applicable rules at lower import precedence
within the current stylesheet level's imported descendants before using the
built-in rule; it does not cross into a sibling import. Equal-ranked ordinary dispatch uses the later
declaration in the admitted recovery path. The private transform-set path may
instead request error-on-multiple-match; it reports concrete dynamic error
`XTDE0540` when ordinary or `xsl:next-match` selection encounters more than one
applicable rule at the highest eligible import precedence and priority. A tie
below a unique higher-ranked rule is not an error unless continuation reaches
that tied rank. Corpus harnesses verify each upstream recover/error dependency
before selecting the path, but this does not select a general legacy
compatibility profile or expose a public or host-configurable policy. The
current executable slice proves only the bounded module topologies below; it
does not define a public module graph representation.

A root rule that can delegate with `xsl:apply-imports` or `xsl:next-match`,
including through reachable named calls, must enter ordinary matched-rule
dispatch. The private direct-root fast path is eligible only when it can omit
current-rule identity safely; unresolved calls into another module cannot prove
that eligibility locally. Named calls preserve the current template rule.
`xsl:for-each` clears it for the iteration body without erasing the enclosing
rule after return. Continuation failures preserve the invoking instruction's
location when no more specific location is available. This does not select a
public rule carrier or admit unsupported namespace/atomic iteration bodies.

[ADR-0025](../ADR/ADR-0025-compilation-graph-scoped-processor-edition-policy.md)
selects one immutable compilation-graph processor-edition policy, independent
of preprocessing and locally declared stylesheet versions. The selected
processor interprets declarations and governs recognition, compatibility, error
timing, availability/introspection and processor-version reporting through the
shared compiler/runtime. Implementation knowledge, edition recognition and
actual capability remain distinct; missing implementation does not manufacture
fallback eligibility. Compiled artifacts retain processor and preprocessing
qualification and reject incompatible composition rather than relabeling.
Production integration remains gated by the ADR's executable requirements;
acceptance selects no public profile API, default or conformance claim.

The R0 measured profile was promoted by the maintainer on 2026-10-23 with
[9/9 obligations closed](../Campaigns/processor-edition-profile/promotion-ledger.md).
It has a crate-private non-test selected-legacy
resource compiler entry. It uses the existing sealed resolver and graph limits,
applies strict preprocessing in the selected lowerer, and refuses unsupported
entry/grammar shapes without falling back to baseline lowering. Modern selected
entry points remain test-only. Admission is limited to the frozen, incomplete R0
slice: selected XSLT 1.0 processor semantics plus strict-1.0 preprocessing. Its
preserved full-corpus promotion baseline is 358/3,173 exact, separately from the
ordinary 2,504/3,173 baseline. This is not XSLT 1.0 conformance, public profile
selection or permission to widen R0. Ordinary facade/adapter defaults and native,
WASM and .NET selector surfaces remain unchanged.

Separately approved post-R0 breadth now admits attribute-free `xsl:comment`
through selected-policy body lowering and the existing shared legacy comment
runtime. Existing expression/version guards remain intact. The
[comment integration report](../Campaigns/processor-edition-profile/evidence/post-r0-selected-comments-2026-10-23.md)
records 393/3,173 selected exact matches without replacing the R0 baseline or
changing the ordinary profile.

A subsequent approved slice admits relative/rooted nonempty ASCII named-child
paths for selected `xsl:copy-of`, using the same shared path and copy runtime.
Other selection families remain guarded. Its [full replay](../Campaigns/processor-edition-profile/evidence/post-r0-selected-copy-paths-2026-10-23.md)
records 449/3,173 selected exact matches; original promotion/checkpoint reports
and ordinary defaults remain unchanged.

Post-promotion B01-S1 additionally admits static ASCII NCName processing-instruction
targets other than case-insensitive `xml`, with only the `name` attribute and
selected-policy bodies, through the existing shared legacy PI runtime. Dynamic
or qualified targets and additional attributes remain guarded. Its
[conserved replay](../Campaigns/processor-edition-profile/evidence/b01-s1-selected-processing-instructions-2026-10-23.md)
records 466/3,173 selected exact; ordinary defaults and baseline remain unchanged.

B01-S2 adds standalone `*` child-element copying through the existing shared
copy runtime; B01-S3 adds exactly `//` plus one ASCII NCName for `for-each`
through shared path selection and selected body compilation. Wildcard path
steps, broader descendant grammar, predicates and sorting remain guarded.
The [completed batch replay](../Campaigns/processor-edition-profile/evidence/b01-review-2026-10-23.md)
records 482/3,173 selected exact and 2,504/3,173 ordinary exact. These are
bounded admission increments, not a new profile promotion or public/default change.

B02-S1 admits standalone `*` for selected `for-each` through the same shared
child-element selection and selected body lowering. Other wildcard path shapes
remain guarded. The [full replay](../Campaigns/processor-edition-profile/evidence/b02-s1-wildcard-iteration-2026-10-23.md)
records 483 selected exact and the unchanged ordinary baseline.

B02-S2 adds XPath 1.0 quoted string literals to selected copying through shared
static text lowering; numeric, boolean, variable and expression copying remain
guarded. B02-S3 adds rooted ASCII named-child paths to selected iteration,
excluding root-only, wildcard/predicate/qualified steps and mixed descendant
paths. The [batch replay](../Campaigns/processor-edition-profile/evidence/b02-review-2026-10-23.md)
records 487 selected exact, ordinary 2,504 unchanged. No new runtime owner,
public profile surface, default or conformance claim follows.

B03-S1 admits the exact case-insensitive ISO-8859-1 output label through shared
output compilation and bounded byte serialization. Aliases, other previously
guarded encodings and the string-result lane are unchanged. Both intermediate
UTF-8 and final encoded bounds remain in force. Its
[full replay](../Campaigns/processor-edition-profile/evidence/b03-s1-latin1-output-2026-10-23.md)
records 491 selected exact and the unchanged 2,504 ordinary baseline.

B03-S2 additionally admits the UTF-16 label, still only through byte output.
The shared UTF-16 encoder bounds UTF-8 staging by the maximum UTF-8 length that
can fit the caller's UTF-16 ceiling, checks exact encoded capacity before final
allocation, and polls cancellation during sizing/encoding. This is not an RSS
guarantee. [Repair evidence](../Campaigns/processor-edition-profile/evidence/b03-utf16-ceiling-repair-2026-10-23.md)
and [admission replay](../Campaigns/processor-edition-profile/evidence/b03-s2-utf16-output-2026-10-23.md)
leave both exact numerators unchanged; aliases and public/default behavior remain
outside the slice.

B03-S3 admits exact zero-argument `true()`/`false()` in selected `xsl:copy-of`
through shared static atomic text copying. Numeric/general expressions remain
guarded. Its [conserved replay](../Campaigns/processor-edition-profile/evidence/b03-s3-boolean-copy-2026-10-23.md)
records 492 selected exact and 2,504 ordinary exact, with no profile/default claim.

B04-S1 admits a final child-element wildcard after unprefixed named child steps
in selected `xsl:copy-of`, optionally rooted, through the shared copy evaluator.
Intermediate wildcards and other axes remain guarded. Its
[conserved replay](../Campaigns/processor-edition-profile/evidence/b04-s1-final-wildcard-copy-2026-10-23.md)
records 493 selected exact and 2,504 ordinary exact.

B04-S2 admits final child-wildcard iteration after named steps; B04-S3 admits
rooted `//` named child paths in copying. Both reuse shared selection/runtime
semantics. Intermediate wildcards, predicates and adjacent selector families
remain guarded. The [B04 review](../Campaigns/processor-edition-profile/evidence/b04-review-2026-10-23.md)
records 501 selected exact and 2,504 ordinary exact, without a public/default or
conformance change.

B05 admits relative `.//name` iteration, complete `.` and `/` copy selectors,
and child `comment()` copy paths optionally preceded by named child steps and
rooted. All use existing shared selection, effective navigation and result
copying. Adjacent axes, predicates and general functions remain guarded. The
[B05 review](../Campaigns/processor-edition-profile/evidence/b05-review-2026-10-23.md)
records 509 selected exact and 2,504 ordinary exact; no default/public change.

B06 admits one interior descendant separator between unprefixed named copy
paths, complete direct `current()` copying, and integer constant copying in the
existing selected signed-i32 argument domain. Shared navigation and copying
remain authoritative; composed `current()` paths, repeated descendant separators
and general numeric expressions remain guarded. The
[B06 review](../Campaigns/processor-edition-profile/evidence/b06-review-2026-10-23.md)
records 513 selected exact and 2,504 ordinary exact, with all gates/WASM passing.

B07 admits bounded constant Boolean trees in selected value-of through shared
Boolean parsing/IR and text construction, explicit `./` before admitted child/
text value paths, and terminal unprefixed named-attribute reads after named child
paths (relative, explicit-relative or rooted). Shared legacy first-node string
conversion remains authoritative. No attribute construction or owner change.
Dynamic Boolean grammar and neighboring path families remain guarded. The
[B07 review](../Campaigns/processor-edition-profile/evidence/b07-review-2026-10-23.md)
records 527 selected exact and 2,504 ordinary exact, with all gates/WASM passing.

B08 admits selected value-of Boolean conversion over named relative child paths,
literal string/signed-i32 Boolean conversions, and finite numeric literals
accepted by the existing shared XSLT 1.0 formatter. Shared selection, scalar
evaluation and numeric formatting remain authoritative; broader conversion,
arithmetic and path grammar remain guarded. The
[B08 review](../Campaigns/processor-edition-profile/evidence/b08-review-2026-10-23.md)
records 542 selected exact and 2,504 ordinary exact, with all gates/WASM passing.

B09 adds signed-i32 comparisons, plain string equality/inequality and Boolean
literal equality/inequality (optionally one not()) through shared scalar lowering.
C01's shared folding repair preserves string operand types for equality before
numeric coercion; ordinary numeric/mixed/ordered behavior remains unchanged.
Selected exact is 569/3,173; ordinary remains 2,504. Wider selected expression
grammar stays guarded. [B09 completion review](../Campaigns/processor-edition-profile/evidence/b09-completion-review-2026-10-23.md)
records the repair, full dual replay and passing gates without changing defaults.

B10 adds bounded Boolean-versus-plain-string/signed-i32 equality, numeric/string
equality with signed-i32 numeric operands, and ordering between two plain strings
through shared scalar lowering. The approved C01 repair makes numeric-string
conversion trim XML S only, separately from expression-token handling; its original
witness now passes normally. Selected **578/3,173**, ordinary **2,504 unchanged**.
[B10 completion](../Campaigns/processor-edition-profile/evidence/b10-completion-review-2026-10-23.md)
records full dual replays and passing gates/WASM. Mixed numeric/string ordering,
compound expressions and wider selected grammar remain guarded.

B11-S1 admits one literal string/signed-i32 `and`/`or` pair through shared
short-circuit scalar evaluation. B11-S2 admits literal-only `number()` and S3
admits two-literal `starts-with()` through shared qualified lowering. Selected
**593/3,173**, ordinary **2,504 unchanged**. Source-dependent/nested calls,
adjacent functions and public selection remain excluded. The approved
[B11-C01 repair](../Campaigns/processor-edition-profile/evidence/b11-c01-repair-2026-10-24.md)
restricts conversion whitespace to XML S without changing corpus totals.
[B11-C02 repair](../Campaigns/processor-edition-profile/evidence/b11-c02-repair-2026-10-24.md)
rounds finite number conversion through double and preserves explicit processor
qualification before arithmetic folding. Ordinary declared-version controls
do not select strict legacy semantics. B11 is complete and accepted.

B12 extends the incomplete selected profile through shared semantics for literal
contains, substring-before/after, concatenation, string-length and translate,
plus normalize-space on literals and relative named-child paths, and positional
substring with a quoted string and finite numeric literal positions, and
two-finite-literal numeric comparisons, named-child string-length and
named-child/literal contains and starts-with. Selected **641/3,173**, ordinary
**2,504 unchanged**. No public/default selection changes.
The campaign's approved review interval is ten slices with existing early stops.
[B12 stopped at 6/10](../Campaigns/processor-edition-profile/evidence/b12-review-2026-10-24.md)
when positional substring preflight exposed an existing shared rounding defect.
The [approved repair](../Campaigns/processor-edition-profile/evidence/b12-c01-repair-2026-10-24.md)
passed unchanged dual replays before the bounded substring slice resumed.
S7 earned nine cases; [B12-C02](../Campaigns/processor-edition-profile/evidence/b12-c02-numeric-comparison-2026-10-24.md)
then stopped S8 preflight on legacy numeric comparison precision. Its
[approved repair](../Campaigns/processor-edition-profile/evidence/b12-c02-repair-2026-10-24.md)
passed unchanged dual replays before S8 earned six cases. C03's approved
[wiring repair](../Campaigns/processor-edition-profile/evidence/b12-c03-repair-2026-10-24.md)
passed unchanged dual replay before S9/S10 earned +1/+4 cases. Modern cardinality
rules remain unchanged. B12 is complete at 10/10 with all blockers closed;
the maintainer approved B13 ordinary breadth under the same finite workflow.
B13's completed ten slices admit relative named-child source operands for
substring-before/after and translate with literal delimiter/mapping operands,
substring with finite literal positions and explicit string conversion.
Terminal named-attribute operands are also admitted for contains, starts-with,
substring-before/after, translate and substring. It also admits explicit string
conversion and static concat over the bounded quoted/integer/Boolean atom forms,
flat named-child/literal concat, context-default string length/normalization,
and terminal text-node normalization. Other function/selector and mixed
source/atomic concat extensions stay guarded. They reuse shared controlled
legacy semantics. Selected **684/3,173**,
ordinary **2,504 unchanged**; no public/default selection change.
[B13 progress](../Campaigns/processor-edition-profile/evidence/b13-progress-2026-10-24.md)
records the remaining exclusions and per-slice evidence.
B13's [approved C01 repair](../Campaigns/processor-edition-profile/evidence/b13-c01-repair-2026-10-24.md)
qualifies numeric static string/concat folding by compatibility, reusing numeric
canonicalization and the existing runtime double formatter. All gates and
unchanged dual replays pass; further selected breadth is measured separately.
[C02's approved repair](../Campaigns/processor-edition-profile/evidence/b13-c02-repair-2026-10-25.md)
likewise normalizes existing i64 literal parts in typed legacy concat through
the shared double formatter, preserving lexical/range admission. Both repairs
passed unchanged dual replays. B13 is [complete at 10/10](../Campaigns/processor-edition-profile/evidence/b13-completion-review-2026-10-25.md),
with no unresolved blocker and no public/default/profile-promotion change.

B14's bounded selected conditional integration admits focus equality, finite
numeric literal equality/greater-than, unsigned-u32 literal EBV, literal string
EBV/equality, and quoted-string equality against the context node, named
attributes, relative named-child paths and their terminal named attributes.
A terminal named-child [.='literal'] predicate is also admitted as a Boolean
condition. Existing bounded Boolean composition and shared compiler/runtime
semantics remain authoritative; the precise guards/exclusions remain recorded
in the [B14 review](../Campaigns/processor-edition-profile/evidence/b14-completion-review-2026-10-25.md).
The approved C01 repair corrects plain finite-literal legacy equality intercepted
by a nested conversion folder: double comparison replaces canonical decimal
string equality. Modern semantics remain unchanged. Full replays measure
695 selected exact and 2,504 ordinary exact; no defaults, public selectors or
conformance claims follow from these private capability increments.
B15 extends the selected value-expression eligibility with context translate
and contains using literal mappings/needles, contains of two relative named-child
paths, count(*), bounded focus equality, single named/text/wildcard child steps
with unsigned numeric position predicates, literal lang(), and bare qualified
attribute reads. Existing shared lowering and runtime own all these semantics;
there is no general predicate or path-grammar expansion. The
[B15 review](../Campaigns/processor-edition-profile/evidence/b15-completion-review-2026-10-26.md)
pins exclusions, namespace/focus/view behavior and controls. Full replay measures
724 selected exact, with ordinary 2,504 unchanged; this changes no supported
profile claim, default or public selector.
B16-S1–S5 additionally admit `number()` of relative ASCII named-child paths,
context `number()`/`number(.)`, finite literal and named-child source
floor/ceiling/round, and bounded integer division by zero with optional Boolean
conversion. Legacy source numeric values use first-node XML-S conversion;
legacy integral functions operate on binary64 through one shared operation.
Modern cardinality and exact-decimal behavior remain unchanged. Ordinary legacy
constant value arithmetic now carries binary64 operands/operations through the
shared bounded parser, while exact range/grammar gates remain. Selected finite
arithmetic admission remains separately guarded. Untyped static arithmetic bindings and composite constant comparisons now use
the same legacy numeric domain under their existing admission gates. Modern exact
values remain unchanged. Legacy Double string conversion preserves stored signed
zero while displaying zero according to XPath1.0.
S6-S10 additionally admit bounded two-integer finite arithmetic, literal
integral-function equality, eight Boolean-number equality forms, and bounded
NaN/infinity constant comparisons through shared lowering. Boolean-number
recognition preserves token boundaries; it does not join whitespace-split
function names. The
[B16 completion review](../Campaigns/processor-edition-profile/evidence/b16-completion-review-2026-10-26.md)
records780 selected exact and2504 ordinary exact cases, with all ten slices
complete and C01-C06 closed. No default or public profile-selector change follows
these private capability increments.
Context-taking helpers that still use declaration-driven lowering accept only
that processor qualification; a selected processor request fails explicitly
before compilation or graph fallback. Preprocessing qualification alone does
not supply processor semantics. Selected callers lower under their own policy
and use shared assembly, which checks retained stamps without rewriting them.
The older empty-dependency-shell reference separately validates that no principal
instruction or expression enters baseline lowering; it is not a general selected
compiler entry. This safeguard does not close the full profile-promotion gate.

[ADR-0023](../ADR/ADR-0023-compilation-scoped-stylesheet-preprocessing-profiles.md)
selects explicit strict-XSLT-1.0 and modern stylesheet-preprocessing profiles
once at the compilation-graph boundary. Include/import modules and embedded or
literal-result stylesheets inherit the selected profile. Principal or local
version declarations do not select preprocessing; legitimate expression/static
compatibility remains separate. Both profiles feed one compiler/runtime.
Strict preprocessing preserves the text-node stripping distinction; modern
preprocessing merges text across removed comments/PIs before stripping, with
the applicable edition-specific rules. Production integration remains open:
a private test-gated strict graph reference derives immutable module text
visibility before compilation, including include/import and embedded ancestry.
Shared text selection serves common global/local/static constructors, comments
and PIs; preserved text disqualifies lossy local `value-of`/`for-each` shortcuts.
Global constructor eligibility and named/matched parameter defaults also consume
that selection. Text-only defaults assemble selected fragments rather than
re-reading the unfiltered subtree string value. Structural validation is not
globally replaced by constructor selection.
The private typed integer-range constructor shortcut also requires eligibility
against selected variable, loop and wrapper content. Preserved text outside its
proven shape produces explicit unsupported behavior, not a silently altered
integer sequence. This does not select broader typed-constructor semantics.
A test-only modern visibility reference exercises edition-specific forced
whitespace stripping under preserved space, including adjacent-instruction
rules. It retains original text fragments and uses merged-run eligibility;
physical text merging, canonical lowering and production graph integration
remain unimplemented gates, not implied by this reference.
The modern candidate can also be selected explicitly by private graph tests;
one chosen profile is applied to loaded modules before lowering. This is not
the default modern compiler behavior, a public selector or a promoted corpus
lane. Canonical merged-text lowering and compiled-profile confinement remain
required before promotion.
That test-only candidate validates retained content for the reviewed subset of
unconditionally empty XSLT elements after whitespace selection, preserving
`XTSE0260`, original element provenance and preprocessing control precedence.
Conditional content models remain instruction-owned; this is not complete
content-model validation or a production behavior change.
Content-built template arguments, like parameter defaults, consume selected
constructor children. Text-only arguments assemble selected fragments rather
than the unfiltered subtree value; preserved dynamic-constructor text remains
visible to shortcut eligibility and the complete shared sequence fallback.
Completed graph programs retain a private preprocessing-stage stamp. Baseline
modern, strict reference and candidate modern are distinct; local version is
not the stamp. Existing retained-program composition checks reject mismatched
stamps before publishing a combined artifact. No cache or public inspection,
ABI, wire or profile-selector contract follows from the marker.
A compiler-owned private context qualifies newly compiled modules of an
already-preprocessed admitted include, import or principal mixed reference graph
before composition. Each module inherits one selected preprocessing identity;
retained dependency artifacts
must match it. The token does not apply whitespace rules, prove an effective
view, infer local version, grant authority or relabel supplied foreign artifacts.
Principal leaves retain principal validation; dependency leaves retain their
unlinked compilation contract. Context-qualified composition reuses existing
precedence and conflict handling, import-order and root dependency-count gates.
Unsupported nested mixed shapes still defer to the existing classification path;
context propagation does not admit broader dependency graphs.
Flat principal imports retain the document-aware child-compilation path:
higher-precedence namespace aliases and visibility declarations participate
before imported-module lowering. A context token cannot recover those semantics
by relabelling already-lowered instructions.
A compiler-owned test-only canonical-content reference groups surviving text
fragments into logical runs while borrowing their original payload and source
locations. It does not mutate XDM, assign replacement text identities or
fabricate merged spans. Canonical graph lowering remains pending; the reference
is not a second compiler.
Its private logical-text position lookup retains the original fragment's node
and source location plus a decoded UTF-8 byte offset. Fragment-boundary positions
belong to the following nonempty fragment; end-of-run belongs to the final
fragment. Interior UTF-8 bytes and out-of-range positions have no anchor.
Decoded offsets must not be added to raw XML spans: entity references and CDATA
can make those coordinate systems differ. Lookup work is charged and cancellable;
this reference does not select a public diagnostic-offset representation.
A private canonical sequence-lowering reference consumes logical children using
the existing element-dispatch owner and lexical bindings. Ordinary literal text
retains fragment-wise instructions and original locations, with unchanged
runtime text charging. Split expanded-text runs can use the existing admitted
whole-expression form through the same expression compiler after a charged
logical-value copy. The first original fragment supplies the diagnostic anchor;
no merged span or decoded-offset-to-raw-span mapping is fabricated. General
text-value templates and partially excluded expanded runs remain explicitly
unsupported in this private reference, not silently compiled as independent
templates. Literal-element body lowering now recurses canonically over that
same effective view, while static validation, namespaces, attributes and
computed-attribute exclusions stay in the existing literal compiler owner.
XSLT instruction bodies and static/temporary paths still use baseline traversal.
This
vertical reference does not promote either graph profile, establish full
canonical lowering, or define a new wire/API surface.
The strict graph reference accepts one aggregate preprocessing phase control,
and the test-only workbench uses its supplied XDM ceiling independently of
source preparation. Control failures retain the original failing module-root
span with no transform request identity; this is phase provenance, not an exact
charge-site span. That control does not meter graph loading or lowering.
Residual constructor/parameter consumers, canonical modern special rules,
broader compilation controls and compiled-profile confinement still need their
promotion gates. Default production compilation remains modern. No public
selector is selected. Source whitespace
views, parser retention and original corpus comparison rules remain unchanged;
reports must distinguish preprocessing profiles rather than combine their passes.

The private common `xsl:message` subset constructs sequence-constructor content
under the current invocation focus and variable frame for XSLT 1.0, 2.0, 3.0,
and forward-compatible future-version stylesheets. Message text is retained on
invocation-local control state and never enters the principal result tree;
static `terminate="yes"` records before structured `XTMM9000` termination.
Construction uses the ordinary instruction/result work charges. This behavior
does not select an ambient logger, a public message sink, adapter delivery,
dynamic message attributes, `select`, `error-code`, or the complete modern
profile message surface.

A bounded XSLT 1.0 global temporary-text constructor may contain a static,
non-terminating `xsl:message` alongside its admitted text and source-value
parts. Compilation retains the message as an invocation-time side effect;
execution charges its instruction, ephemeral result node, and text bytes
before recording it, and contributes no message content to the temporary tree.
General instruction/template execution is admitted only through the bounded
ADR-0024 shared-constructor slice below; it does not extend this specialization
into a second interpreter.

[ADR-0024](../ADR/ADR-0024-invocation-owned-global-resolution-with-shared-execution.md)
selects one invocation-owned authoritative global resolver and shared-executor
constructors, with eager initialization as the initial production schedule.
Compiled initializer plans remain immutable and source-independent; supplied,
active, completed and failed binding state belongs to the invocation. No mutable
binding borrow may span recursive execution. Static analysis is admission or
scheduling only and cannot fabricate executed dependencies or circularity.
Specialized initializer paths must prove the same identity, context, ownership,
parameter, failure/message and control/accounting semantics, falling back to
shared execution when eligibility is unproved. Unadmitted fallback remains
unsupported. Implementation and corpus credit remain separately gated; this
decision does not select lazy omission, a public value type or the test driver's
physical representation.

The current production integration applies that owner to the already admitted
specialized global defaults. Evaluation returns an owned value before publication
into the existing completed-kind maps. Dependency reads resolve before borrowing
those maps; recursive entry uses linked binding ordinals, a private 128-frame
stack-safety ceiling (`FXRT0003` on exhaustion), and `XTDE0640` for active re-entry.
An unresolved recursive entry charges one XPath operation; the existing eager
schedule and completed reads retain their charges. The first initialization
failure aborts the phase and is retained once, with no restart or diagnostic
copy per dependent binding. Unwinding clears active markers and poisons the owner;
it is not an engine panic-recovery API. The compiler's currently admitted static
ordering/validation remains unchanged for previously admitted defaults.

A bounded legacy global content initializer now compiles through the ordinary
sequence compiler and executes through the shared template executor. It enters
at the principal effective-document root with singleton focus and fresh lexical
state. Legacy string reads resolve through the same initialization owner before
borrowing completed values; constructor results become owned temporary trees
only after charged construction and materialization succeed. Named/matched
dispatch, static local atomics, simple source paths, text and message operations
are guarded by explicit eligibility. Caller multiple-match policy is preserved.
Unsorted `for-each` over principal-source location paths now uses the ordinary
selection, focus and lexical-frame machinery. Iteration focus does not become
the entry focus of a recursively initialized global. Sorting, variable-selected
sequences and secondary-document iteration remain outside constructor admission.
Literal result elements may carry constant text-valued or exact variable-valued
attributes through the ordinary result builder and temporary-tree materializer.
Exact `{$variable}` values use the connected legacy string reader, including
forward global resolution and lexical shadowing. Dependency failures retain
their originating location; an otherwise unlocated read failure receives the
attribute location. Literal attributes may also use the ordinary position/size,
lexical/local name, context string and admitted source-attribute projections.
They observe the current principal-source execution focus; recursive global
initialization still enters at its own root/singleton focus. Compiler restrictions
on source-attribute syntax remain unchanged. Other dynamic forms, computed
attributes and attribute sets remain guarded.
Comments and processing instructions with static targets may execute inside
shared global constructors. Legacy dynamic bodies use the ordinary sequence
executor and its existing comment/PI content recovery; each nested instruction
still passes constructor eligibility. Connected reads can resolve forward
globals without retaining a completed-store borrow. Temporary-tree materialization
owns the resulting comment/PI payload, and document string values exclude it.
Dynamic PI targets remain outside this constructor slice.
Principal-source current-node, child-element and location-path `xsl:copy-of`
instructions may use the ordinary effective-document copier during global
construction. Copied names, namespaces, attributes and child payload become
result-owned before temporary-tree publication. Iteration uses its current
source focus; recursively demanded globals still enter at the principal root.
Variable, secondary-document and ancestor-specialized copies remain guarded.
Source-controlled `xsl:if` and `xsl:choose` may use admitted constant, path
existence/string tests and their logical combinations. Their conditions and
short-circuit behavior execute through the ordinary boolean evaluator; only
the taken body can demand a global dependency. This does not enable conditions
that read globals through still-unconnected value consumers. Direct `$variable`
effective-boolean conditions now resolve through the invocation owner and reuse
the ordinary completed-value boolean rules: atomics retain typed conversion,
node-sets test nonemptiness and temporary result trees remain true even with empty
string values. Logical short-circuiting can avoid a dependency read without
changing the eager schedule. String-literal equality and inequality can resolve
global string, principal-source node-set and temporary-tree values. Node sets
reuse the ordinary controlled existential scan: equality and inequality can both
be true, and both are false for an empty set. Local shadowing is preserved.
Numeric-literal relations also resolve forward globals, reusing the ordinary
numeric predicate and controlled existential source scan. Their admitted scalar
forms are strings/untyped values, integers, decimals and temporary-tree strings;
empty node sets and NaN comparisons remain false. Boolean and floating typed
scalars still retain numeric-literal initialization guards. Legacy variable-pair
equality uses the existing typed comparison evaluator: each resolved operand is
owned before the next global can initialize, preserving scalar precedence,
existential node-set equality and the distinction between temporary fragments
and explicit `string()` conversion. This admits pair `=` conditions and their
logical negation, not conditional pair `!=`. Legacy pair relational conditions
also reuse the ordinary evaluator's owned numeric operands. Typed booleans retain
whole-set conversion when paired with node sets, typed numbers retain infinity
and NaN, and strings retain the ordinary string-to-number grammar. The left
numeric operand is owned before right-side recursive resolution starts; source
buffers and pair comparisons keep their existing charges.
Secondary-document comparisons and boolean reads remain unsupported.
Boolean/comparison `value-of` output can use these same demand readers, including
variable-pair equality and inequality through the ordinary typed evaluator.
Inequality remains its own existential comparison, not negated equality.
Legacy variable string normalization, character length, substring functions and
literal/variable `contains` also reuse the connected ordinary string reader.
Operands are owned before another dependency resolves; first-node conversion,
Unicode character counting, empty values and temporary-tree string values retain
ordinary execution semantics. This does not admit multiplication around string
length, numeric conversion or node navigation merely because they read a variable.
Specialized global initializers decline non-bare-variable/non-path selections
so shared expression compilation owns their validity; this does not widen the
guarded scalar kinds or admit other instruction consumers.
String-literal comparison still refuses non-string typed scalars.
Eager evaluation
of remaining globals after the current constructor is unchanged.
Unwired instruction consumers fail as unsupported rather than reading an empty
completed store. Module graphs, template parameters, unproved match patterns,
namespace-alias/attribute-set rewriting and broader modern contexts remain
outside this initial admission. Originating instruction diagnostics survive;
shared-constructor circularity identifies the declaration. General read-edge
and bounded secondary dependency context remain separate integration work.

Named-template declarations and `xsl:call-template` instructions use the same
expanded QName identity. Unprefixed names remain in no namespace; prefixed
names are resolved from the owning stylesheet instruction and stored in
`Q{namespace}local` form. EQNames use the same canonical identity, including
`Q{}local` normalization to an unqualified name. The reserved XSLT namespace
admits only the standard initial-template name. This private canonical spelling
is not a public QName API, and initial-template catalog/host QName resolution
remains a separate host boundary concern.

Named-template parameters currently admit literal-text defaults and literal
string or integer `select` defaults. Required template parameters are retained
separately from defaults and report `XTDE0700` when a matching non-tunnel or
tunnel argument is absent.
Named calls may supply literal content, integer `select` values, or references
to one caller-visible atomic variable. They may also evaluate a relative
location path against a source context and retain the resulting source-node
sequence in the invocation-local frame; variable forwarding preserves that
node sequence without stringification. Defaults and supplied arguments are
bound through the same invocation-local copy-on-write frame machinery used by
matched templates. This does not admit node-sequence arguments, general XPath
construction, general XPath argument expressions, typed parameters, or host-supplied
initial-template parameters. An initial-template invocation may still bind
host-supplied stylesheet parameters into the global frame and independently
apply its declared template-parameter defaults.

The private value constructor also admits the exact two-argument
`concat('literal', $atomic)` shape. It retains the literal and variable name in
the compiled plan and requires a caller-visible singleton atomic at execution;
this does not select general function-call or sequence-conversion semantics.

For the selected XSLT 3.0 profile, `xsl:import` is not required to precede
other top-level declarations. Imported named templates with the same expanded
name are retained only when no higher-precedence declaration already supplies
that name. The current atomic-focus slice admits a static integer range and
integer-threshold match patterns through one principal level with two sibling
leaf imports. Atomic position/size and current-rule identity survive template
entry and `xsl:apply-imports`; broader atomic patterns, mixed sequences, and a
general import-ancestry representation remain outside this slice.

The same policy seam has native mode-suite evidence for document-rooted match
paths. An admitted absolute path is compiled through the existing typed
location-path representation and evaluated from the source document node;
relative patterns retain their candidate-relative matching behavior. This does
not admit leading descendant patterns such as `//name`, warning delivery, or a
general pattern grammar.

The private compiler admits named `xsl:mode` declarations only when
`warning-on-multiple-match` is absent or uses a warning-disabled lexical. The
declaration is validated but adds no runtime state because the property is
semantically inert in that form. Invalid boolean lexicals report `XTSE0020`;
warning-enabled values remain explicitly unsupported until warnings have an
owned, bounded delivery channel. This does not admit other mode properties or
define a public diagnostic event representation.

Each source-node template invocation retains its position and size within the
sequence selected by the applying instruction, including non-element child
nodes. The bounded positional-pattern slice evaluates `position()` against the
matching named-element sibling sequence, while the exact `{position()}` and
`{last()}` literal-result AVTs observe the invocation focus. This does not admit
general focus functions, positional expressions, or arbitrary AVTs.

Static literal-result attributes recognize doubled AVT braces: `{{` and `}}`
compile to literal `{` and `}` characters in the retained attribute value.
Unpaired, nested, or empty expression delimiters report static `XTSE0370` as
invalid; delimiter scanning ignores braces inside quoted XPath string literals.
Well-formed dynamic expressions outside the admitted evaluator remain explicit
unsupported behavior.
Dynamic AVTs must eventually obtain their context through typed XDM value
evaluation; the runtime's optional atomic context value is not a substitute for
an element or document node's string value.

The private conditional slice executes `xsl:if` and ordered `xsl:choose`
branches from one compiled representation. It admits a bare unprefixed child
name as a relative existence test, constant numeric and string equality,
effective boolean values for the admitted numeric/string literals, and an exact
context-item string comparison optionally wrapped in `not()`. It also admits a
relative child or attribute location path compared with one string literal
using XPath general comparison semantics over the selected node string values.
Present nonmatching and absent attributes therefore both evaluate false. Node selection and
string values are evaluated through controlled traversal so cancellation and
work accounting remain active. This is not a general XPath boolean grammar;
compound expressions, arbitrary comparisons, functions, namespaces, and
collations require separate admission.
Under XSLT 1.0 static context, the exact boolean predicate
`starts-with(translate(., string-literal, string-literal), string-literal)`
compiles to a private typed plan. Runtime obtains the current source node's
controlled string value, applies the shared codepoint-correct translation, and
tests the translated prefix under XPath work accounting. This does not admit a
general nested-function grammar, alternate translation operands, implicit
modern compatibility, or a second string-function evaluator.
The exact `xml:space="preserve"` declaration is admitted on `xsl:choose` and
inherited by its selected branch sequence constructors. Whitespace-only
stylesheet text in those constructors becomes explicit result text; the
`default` lexical restores ordinary stripping and other lexicals report
`XTSE0020`. This is stylesheet sequence-constructor whitespace behavior, not
the source-document whitespace visibility policy, and does not admit
`xml:space` on every instruction or literal result element.
The private conditional/value slice also admits `xpath-default-namespace` on
`xsl:if`, `xsl:choose`, `xsl:when`, `xsl:otherwise`, and `xsl:value-of` for the
exact `count(location-path)` value form, including the standard predeclared
`fn:count` spelling. Unprefixed element steps use the
nearest effective namespace, an empty declaration resets it, and attribute
name tests remain outside default element namespace application. Counting
reuses controlled path traversal and does not admit general aggregate
functions, arbitrary default-namespace expressions, or namespace-sensitive
condition operands.
The shared location-path owner validates unqualified name tests and qualified
path components against the XML 1.0 Fifth Edition NCName character repertoire,
including non-ASCII names. It performs no Unicode normalization: lexical names
continue into the existing namespace resolution and exact expanded-name
matching rules. Unicode name admission does not broaden the supported path
grammar or create a separate XSLT 1.0 evaluator.
The standard predeclared `xml:lang` attribute name is admitted as the expanded
name `Q{http://www.w3.org/XML/1998/namespace}lang` in attribute-presence
predicates and attribute path steps. Runtime compares expanded identity rather
than prefix spelling and retains charged traversal and document-order
normalization. This exact predeclared name does not imply general lexical QName
resolution inside the otherwise unqualified path grammar.
An empty-sequence path origin followed by an admitted location step remains an
empty node sequence; selected `empty(()/step)` expressions compile to a typed
form and perform no node visits. Statically atomic path operands report
`XPTY0019`, and an axis applied with a statically atomic context reports
`XPTY0020`. A context-dependent expression invoked without a context item
reports `XPDY0002`; bounded context-required forms outside the general evaluator
remain explicitly unsupported when a context is present.
The exact `relative-path < integer` conditional form parses selected node string
values as `i64` and uses existential comparison. It preserves ordered branch
short-circuiting but does not admit decimal, floating-point, promotion, or
general ordering semantics.
Under XSLT 1.0 static context, the exact numeric conditional
`position() mod $variable` converts the bound variable with the shared XPath
1.0 number rules and applies effective boolean value to the floating-point
remainder. Missing focus remains `XPDY0002`; NaN, zero divisors, and zero
remainders evaluate false. The divisor name and source location are retained
in the typed plan, and modern static context does not inherit this specialized
composition.
An exact final `[. = string-literal]` predicate may filter a relative child path
for conditional effective boolean value. Explicit context-child paths beginning
with `./` share ordinary relative-child navigation. These forms do not admit a
general predicate grammar or arbitrary comparison operands.
Top-level XPath `or` composes admitted boolean operands and evaluates them
left-to-right with short-circuiting. This does not imply support for `and`, a
general operator grammar, or operands beyond the individually admitted forms.
The exact `name(relative-path) = unqualified-string-literal` conditional form
compares only a selected node whose expanded name has no namespace. It does not
fabricate lexical QNames for namespaced nodes or admit general `fn:name`, QName,
prefix, or computed-operand comparison semantics. On `xsl:choose`, an explicit
`default-collation` list may select the first available codepoint or W3C HTML
ASCII case-insensitive member. That comparison policy is retained in compiled
semantics and applied only to the admitted name/string comparison; a list with
no available member reports `XTSE0125`. This does not admit UCA, arbitrary
collation URIs, locale-sensitive comparison, or a general static-context API.
The exact zero-argument `default-collation()` function and its admitted
equality, `count()`, and `boolean()` compositions compile to typed production
expressions and return the codepoint collation URI through the ordinary XSLT
value and host-workbench paths. Nonzero arity reports `XPST0017`. This remains a
fixed private static-context slice; it does not expose host-defined collation
configuration or a general function-call grammar.
The selected source-free `lower-case()` and `upper-case()` expressions compile
to an owned, validated private production form and execute one shared typed
evaluator through the ordinary runtime and host-workbench paths. The admitted
composition includes literals, optional strings, nested case conversion,
bounded literal codepoint conversion, string construction, count, boolean/not,
two-argument concatenation, equality, and boolean conjunction. Literal
codepoint ranges may contain at most 4,096 valid Unicode scalar values. Case
mapping uses Rust's toolchain-supplied Unicode tables; Unicode-version-pinned
cases outside that profile remain excluded. This does not admit
context-dependent case conversion, general function parsing, or a stable
Unicode data-source contract.
The same owned source-free production string form admits selected
`normalize-space()` and `codepoint-equal()` compositions. Normalization trims
and collapses only XML space, tab, carriage return, and line feed; codepoint
equality compares optional strings by Unicode scalar sequence and propagates
an empty operand as an empty result. Invalid arity and non-string operands keep
their standard diagnostic identities. This does not admit zero-argument
normalization with a supplied focus, Unicode normalization, invocation clocks,
schema-aware atomization, or a public collation API.
Selected source-free `empty()` and `exists()` expressions compile to one owned
private cardinality form. It computes cardinality over the bounded atomic
literal sequence grammar shared with deep equality, supports nested sequence
flattening, exact admitted atomic constructors, literal `reverse()`, and
`not()` composition, and distinguishes invalid arity as `XPST0017`. Runtime
evaluation remains charged and reaches the host-workbench path. This does not
admit general node-sequence cardinality, dynamic sequence construction,
invocation clocks, range predicates, or arbitrary higher-order expressions.
Selected source-free `true()`, `false()`, `not()`, and `boolean()` compositions
compile into an owned scalar AST and execute under invocation work control.
The admitted form preserves short-circuiting, boolean comparisons, effective
boolean values for bounded literal atomic sequences, and the selected string
projection compositions. Invalid arity remains `XPST0017` and undefined atomic
effective boolean value remains `FORG0006`. This source-free form does not admit
document focus, arbitrary sequences, general scalar expressions, or a public
XPath AST.
The selected document-aware `not()` and `boolean()` expressions compile root or
descendant paths and ordered literal/path sequences into a separate owned form.
Runtime EBV observes whether a node or atomic value occurs first, preserves
empty node-sequence behavior, and reports `FORG0006` for an atomic-first
multi-item sequence. This does not admit general sequence construction,
atomization, or arbitrary document-aware scalar composition.
The selected `string-length()` expressions compile to a private production form
that distinguishes source-free compositions from one document-path argument.
The shared typed evaluator counts Unicode scalar values, preserves lazy
conditional behavior, and admits the selected string construction, integer
addition/equality, boolean/not/conjunction, type test, and bounded integer-focus
forms. The document form evaluates its compiled location path against the
invocation source and reports `XPTY0004` when optional-string conversion receives
multiple nodes. This does not admit general atomization, context-dependent
zero-argument evaluation, schema-aware values, function items, or predicate
focus.
The selected `years-from-duration()`, `months-from-duration()`,
`days-from-duration()`, `hours-from-duration()`, and `minutes-from-duration()`
expressions compile to one owned private production form and execute through
the ordinary runtime and host-workbench paths. Its constructors distinguish
general, year-month, and day-time duration lexical spaces; reject subtype
contamination, incomplete forms, trailing content, malformed fractional
seconds, and leftover components; and retain signed total months and signed
whole seconds for normalized integer extraction. This does not admit a public
duration representation, exact fractional-second component extraction,
arbitrary-precision duration storage, general duration arithmetic, or a
general function-call grammar.
The `.//` abbreviation expands descendant-or-self contexts from the supplied
context node, unlike leading `//`, which expands them from the document node.
The following typed step is evaluated independently for each expanded context,
so its axis and positional predicates retain XPath semantics before ordinary
document-order normalization and identity deduplication. Context expansion and
step evaluation are work charged. This does not admit arbitrary primary
expressions before `//`.
The `ancestor` and `ancestor-or-self` axes admit unqualified named-element,
any-element, and any-node tests. They construct candidates from the context
toward the document root, apply positional predicates in reverse-axis order,
charge candidate visits, and then participate in ordinary document-order path
normalization. Namespace-qualified ancestor tests and non-node principal kinds
remain unsupported.
The XSLT 1.0 compatibility path additionally admits the exact conditional
forms `ancestor::*[@attribute='literal'][not(text())]` and
`ancestor::*[positive-integer][@attribute]`. The first applies both predicates
to each ancestor candidate; the second selects by reverse-axis proximity before
testing attribute presence. Ancestor, attribute, and child inspection is work
charged against the invocation's effective source document. This does not
rewrite sequential predicates as conjunctions, admit arbitrary predicate
composition, or broaden the modern expression grammar.
An axis-step predicate may also test the effective boolean value of a bounded
relative child path ending in one unqualified attribute step, such as
`ancestor::*[fruit/@name]`. The path is true exactly when its node selection is
non-empty; child and attribute visits remain invocation-local and work charged.
This does not admit descendant abbreviations, qualified relative steps,
cross-document nodes, or a general predicate-expression tree.
The compatibility path also admits three exact same-lexical-name forms whose
predicates compare `name()` with `name(current())`: descendant-or-following
existence, a rooted descendant count, and selection of element children from
all rooted same-named elements. The expression-entry source node remains the
`current()` node while predicate candidates establish their own focus. QName
comparison preserves both expanded name and retained source prefix; all
traversal is invocation-local and work charged. This does not admit general
composed `current()` expressions, alternate `name()` operands, or the forms in
modern static context.
An XSLT 1.0 value expression may additionally use `current()/` as the root of
an otherwise admitted relative location path. The suffix compiles through the
ordinary compatibility path parser and executes from the instruction's source
focus with existing first-node string conversion, charging, cancellation,
identity, and provenance behavior. This does not admit `current()` inside
arbitrary composed expressions or in modern static context.
Private compatibility-predicate normalization recognizes `current()` only
outside quoted string literals and as an unqualified function name, not a
suffix of a longer or qualified name. Quoted text remains ordinary predicate
data. Shared predicate operator scanning uses UTF-8 character boundaries;
unsupported Unicode expressions must not panic merely during scanning.
This lexical distinction does not admit cross-document outer focus or general
`current()` composition.
The XSLT 1.0 compatibility path may compose an intermediate
`count(child::*)` numeric predicate with a later general comparison between
the candidate string value and the outer `current()/ancestor-or-self::*`
element set. The explicit child axis shares the existing child-element count
plan; the outer set remains invocation-local and every visited node and
comparison is charged. This is XPath 1.0 string-value general comparison, not
node identity, and does not admit general primary-expression paths or ambient
current-node state.
The `self` axis additionally admits explicit `text()`, `comment()`, and
`processing-instruction()` tests alongside its named-element, any-element, and
any-node forms. The single context candidate is work charged and retained only
when its XDM kind matches. Named processing-instruction tests on `self` remain
unsupported.
The `following`, `following-sibling`, `preceding-sibling`, and `preceding` axes
admit unqualified named-element, any-element, and any-node tests. Sibling axes
inspect only children on the requested side of the context node under the same
parent. `following` excludes context descendants; `preceding` excludes
ancestors. Both exclude attributes and the document node. Reverse axes filter
and apply positional predicates in reverse axis order, while forward axes use
document order; surviving nodes then participate in ordinary path
document-order normalization. Candidate traversal is work charged. This does
not admit namespace-qualified forward or reverse-axis tests. The `following`
and `preceding` additionally admit explicit `text()`, `comment()`,
and `processing-instruction()` tests while retaining their respective forward-
and reverse-axis positional behavior. `following-sibling` additionally admits
`text()` and preserves its forward-axis order. Comment and
processing-instruction kind tests remain unsupported on sibling axes, and
non-node principal kinds remain unsupported on `preceding-sibling`.
A supported reverse-axis named step followed by one positive integer predicate
and a path suffix may retain redundant grouping parentheses. A predicate inside
the reverse-axis step uses reverse-axis proximity order; a predicate outside a
grouped reverse-axis result uses document order. Compilation records that
distinction before normalizing the typed path, so grouping is not erased into a
different result. This does not admit arbitrary grouped filters, dynamic
positions, or a general parenthesized XPath grammar.
The typed path may also retain the exact complete-sequence filter
`(location-path)[last()]`. Execution completes ordinary step evaluation,
document-order normalization, and identity deduplication before applying the
position filter, rather than incorrectly attaching it to the final step. A
non-union parenthesized location path may compose with a following ordinary `/`
step through the same evaluator. These forms do not admit arbitrary filter
expressions, parenthesized unions, completion-order semantics, or a general
primary-expression grammar.
The exact `string-length(.) = nonnegative-integer` conditional form counts
Unicode codepoints in the controlled context string value and charges the scan
to XPath work. It does not admit general string functions, alternate operands,
Unicode grapheme counting, or arbitrary numeric comparisons.
The XSLT 1.0 compatibility plan also admits `string-length($variable)` as a
numeric effective-boolean-value conditional, plus `contains()`,
`starts-with()`, `substring-before()`, and `substring-after()` with one
variable value and one string-literal operand. Runtime converts the variable
once through the shared XSLT 1.0 string rules, charges the function operation,
and emits the typed boolean or string result. This does not admit dynamic
second operands, general nested calls, or the equivalent modern expression
grammar.
The same compatibility conversion may supply the first argument to
`substring()` when its start and optional length are finite static numbers.
This form composes the invocation-owned variable value with the shared
codepoint-aware substring evaluator; it does not retain temporary trees in
compiled state or admit dynamic position operands.
An ordered XSLT 1.0 boolean comparison may likewise combine one direct
unqualified variable with one finite static decimal literal. Compilation
retains the variable, literal bits, and normalized operator; execution applies
the existing XSLT 1.0 variable-number conversion and shared XPath numeric
comparison. This does not admit exponent notation, non-finite literals,
arbitrary numeric operands, or modern implicit conversion.
An XSLT 1.0 `xsl:value-of` may compile a top-level union when every alternative
is an admitted location path. Execution evaluates the alternatives through the
controlled path owner, normalizes selected source-node identities in document
order, and applies first-node string conversion only after normalization.
Qualified alternatives use the instruction's static namespace context. This
does not admit function or variable union alternatives, namespace nodes,
general sequence expressions, or a public node-set representation.
The legacy value-of slice also admits a parenthesized owner union with an
ordinary `/` suffix. Compilation distributes the suffix into typed path
alternatives. A final whole-union `[last()]` selects after shared identity/order
normalization, unlike a suffix-axis `[last()]`, which keeps its per-step focus.
Empty union alternatives are invalid before suffix composition. Namespace
unions, descendant grouping boundaries, arbitrary post-union filters, and
grouped template match patterns are outside this slice.
An XSLT 1.0 apply selection may also compose a parenthesized union of at most
eight admitted location paths with one common ordinary `/` suffix. Compilation
distributes the suffix into typed alternatives; execution uses the controlled
path-union owner and restores document order while removing duplicate node
identities before dispatch. This does not admit variable or function arms,
`//` at the grouping boundary, general primary expressions, or a public
scheduling/order contract.
The exact XSLT 1.0 effective-boolean path
`child[@attribute=string($variable)]`, with an optional leading `./`, converts
the variable once through those same string rules and performs a charged scan
of matching unqualified child elements and attributes. It does not admit
qualified names, deeper paths, alternate comparison operators, general
predicate composition, or modern compatibility behavior.
An admitted location-path predicate may also compare the node-set selected by
one direct unqualified child-element test, or `*`, with one signed integer
literal using `=`. The parser preserves NCNames such as `div` as node tests in
this syntactic position rather than treating their spelling as an arithmetic
operator. Runtime applies existential node-set-to-number equality over direct
element children and charges both child visits and numeric conversions. This
does not admit arithmetic `div` or `*`, qualified child tests, deeper relative
paths, alternate comparison operators, or general numeric predicates.
An admitted location-path predicate may compare the count of a bounded
relative child-element path with one nonnegative integer literal. The typed
path contains at most eight wildcard or unqualified NCName steps, optionally
starts with `./`, and admits `=`, `!=`, `<`, `<=`, `>`, or `>=`. Runtime
charges every inspected child and the final exact integer comparison. This
does not admit axes, attributes, qualified names, nested predicates, dynamic
operands, arithmetic, or a general aggregate-function grammar.
The shared path representation may retain that private typed boolean-predicate
family on an intermediate step, applying it before positional filtering and
subsequent path navigation. The exact `count(ancestor::*)` operand counts
element ancestors through charged parent traversal. It does not admit named
ancestor tests, alternate axes, dynamic operands, or a public predicate AST.
The exact nested predicate `(relative-child-path)[relative-child-path]`
compiles to two private typed child paths. Runtime evaluates the inner path
from each outer selection and returns true on the first nonempty result while
preserving charged traversal and cancellation. This does not admit general
filter expressions, axes, qualified names, positional predicates, or dynamic
operands.
An admitted typed boolean path predicate may use `position()` or `last()` as
an operand of `not`, `and`, or `or`. The evaluator supplies the original
path-step candidate position and size to every operand and preserves ordered
short-circuiting; it does not filter and renumber candidates between operands.
This does not alter the separate semantics of sequential predicates or admit
general focus-dependent arithmetic.
A final path predicate may compare one immediate-parent unqualified attribute
with one string literal using `=` or `!=`. Runtime charges the parent visit and
attribute scan, preserves XPath node-set comparison behavior when the parent or
attribute is absent, and retains candidate focus at the selected child. This
does not admit general parent-relative paths, qualified attributes, dynamic
operands, or composed parent predicates.
Under XSLT 1.0 static context, a path predicate containing exactly two chained
ordered comparisons over three source-free literal operands may fold during
compilation. The first comparison's boolean result converts to XPath 1.0 number
`1` or `0` before the second comparison, preserving the edition's
left-associative grammar. The modern parser does not admit this grammar, and
dynamic operands, node sets, or longer chains remain unsupported rather than
acquiring a runtime compatibility branch.
The exact XSLT 1.0 comparison `. = $variable` requires the variable to hold a
source-node sequence and applies XPath 1.0 node-set equality: the result is
true when the controlled string value of the current source node equals that
of any variable node. The current value is computed once; candidate values are
evaluated and charged until a match is found. Atomic, temporary-tree, modern,
and alternate comparison forms remain outside this bounded plan.
An untyped local `xsl:variable` may select the exact expression `position()`.
The binding materializes the current sequence-focus position as an integer in
invocation-local state and charges one XPath operation. It does not establish
general focus-function expressions, `last()` variable bindings, or retention
of focus in compiled or prepared state.
An XSLT 1.0 apply/for-each selection may filter one invocation-owned
source-node variable with one numeric variable using the exact `$path[$pos]`
form. Runtime converts the position through the shared compatibility rules,
charges the candidate predicate work, and selects at most one node without
mutating or cloning the retained binding. Temporary trees, alternate predicate
expressions, and modern sequence filters remain outside this bounded plan.
Global variables may retain exact schema-namespace-resolved `xs:string`,
`xs:untypedAtomic`, `xs:boolean`, `xs:integer`, and `xs:double` values from
admitted literal content, constructor forms, or exact boolean constant
functions. The exact source-dependent
`xs:double(path div path)` form evaluates controlled singleton source paths;
either empty operand yields the empty sequence, while two numeric operands
produce a typed double including `NaN`. Path traversal, string-value access,
and division remain cancellable and work-accounted. The compiled atomic or
path identity is materialized independently for each invocation and included
in prepared-engine retention accounting. Under the compile-selected XSLT 1.0
compatibility mode, an untyped global may also retain one `number(path)` plan.
Each invocation evaluates that path from its own principal source, converts the
first node in document order or an empty selection according to XPath 1.0, and
stores the canonical double lexical as an invocation-owned atomic value. This
does not weaken the modern zero-or-one `number(path)` value operation or retain
source nodes in compiled state. A bare
variable conditional applies effective boolean value to atomic string families,
singleton supported numerics and booleans, source-node sequences, temporary
trees, and bounded atomic sequences; values without a defined effective boolean
value report `FORG0006`. This does not admit arbitrary typed global expressions,
numeric promotion, general arithmetic, constructors, sequence types, or
general variable XPath expressions.
An untyped global whose complete sequence constructor is exact
`xsl:sequence select="()"` retains an empty-sequence binding rather than an
empty string or temporary document. Exact empty-sequence conditional forms and
`boolean($variable)` observe that identity; comparison with `()` is false after
verifying the variable is bound. `xsl:value-of` separately admits a static
XPath string literal. An untyped text-only global sequence constructor instead
materializes an invocation-local temporary document, preserving distinct node
identity between independently evaluated bindings. Exact direct variable and
`string($variable)` equality derive temporary-document string values through
controlled descendant-text traversal and apply the compiled codepoint or HTML
ASCII case-insensitive comparison strategy. Narrow value expressions may use
the same conversion, but only referenced temporary bindings are traversed.
These forms do not imply general sequence constructors, atomization, function
calls, comparisons, or literal-expression evaluation.

Conditional structure is validated before branch expressions or constructors
are compiled. Missing `test`, `xsl:when` after `xsl:otherwise`, repeated
`xsl:otherwise`, absent `xsl:when`, and non-conditional children report the
standard static error `XTSE0010`; an unsupported expression in an earlier branch
cannot mask a structural error elsewhere in the same `xsl:choose`.

An exact XPath conditional-expression slice may compile integer-valued branches
for shared use by a conditional test and `xsl:value-of`. Its admitted conditions
are a constant integer less-than comparison and `contains(location-path,
string-literal)`; a branch may contain one recursively compiled expression of
the same form. Execution evaluates only the selected branch, applies numeric
effective boolean value when used as a test, and accounts for path traversal,
XDM string-value derivation, and containment work. This does not admit a
general conditional-expression grammar, general function calls, or arbitrary
branch sequence types.

A separate exact conditional value form compares two singleton source paths
after schema-namespace-resolved `xs:integer` conversion and selects a path,
integer-division, or recursively nested conditional branch. Equality and
greater-than are the only admitted operators. Only the selected branch is
evaluated; an unselected dynamic error therefore remains unobserved. Selected
division by zero reports `FOAR0001`, while a selected non-integral quotient
remains explicitly unsupported. This form does not admit general casting,
numeric promotion, conditional operands, or branch expressions.

Source-free binary arithmetic may be folded at compilation when the checked
exact-rational evaluator produces an exactly integral result. The retained plan
contains the canonical integer lexical value, so execution performs no numeric
parsing or version dispatch. Fractional results, division by zero, overflow,
NaN/infinity, and path-dependent operands remain explicit boundaries rather
than being approximated through binary floating point.

A separate bounded numeric-path plan admits `+`, `*`, whitespace-delimited
`-`, and token-delimited `div`/`mod` over typed location paths. The compiler
retains a recursive operator tree and selects operand cardinality from
stylesheet static context: XSLT 1.0 uses the first node in document order,
while the modern mode requires zero or one node. Runtime evaluates every leaf
under ordinary work control and performs checked integer arithmetic without a
version branch.
Division is admitted only for a nonzero, exactly integral quotient. Empty
operands, non-integer lexicals, overflow, fractional or zero division, non-path
leaves, numeric promotion, and general atomization remain outside
this initial form. Each operand may retain one explicit unary-negation bit,
including around a parenthesized path; repeated signs and unary general
expressions remain unsupported. Modulo uses the same checked integer domain and
rejects a zero divisor. Supported path operations compose recursively with
ordinary arithmetic precedence and left associativity; this private tree is not
a general public XPath AST.

XSLT 1.0 value production separately recognizes division whose two operands
are direct variables, with or without an outer `string()` conversion. Runtime
uses the shared compatibility variable-number conversion and IEEE division, so
zero divisors produce the required `Infinity`, `-Infinity`, or `NaN` lexical
result. The plan remains restricted to two variable operands and does not
broaden the exact-rational source-path evaluator or modern numeric semantics.

`number()` around one source-free finite decimal literal or quoted finite
decimal lexical value may likewise be folded to its canonical decimal string.
Context conversion, compound arithmetic arguments, infinity, exponent
notation, and general numeric formatting remain outside this narrow static
value-expression form. Quoted ordinary non-convertible values fold to `NaN`;
special numeric lexicals remain explicit.

Recognized `format-number()` calls validate their structurally complete
top-level arity before operand and picture capability selection. The supported
XSLT arities are two and three; another arity reports static `XPST0017`, while
a valid-arity call outside the admitted formatting slice remains explicitly
unsupported. Malformed or unbalanced syntax is not inferred to be an arity
error.

Compiled decimal-format declarations remain immutable stylesheet-derived
state until the admitted include/import graph is composed. The compiler then
binds every retained `format-number()` plan to the effective definition;
principal definitions shadow lower-precedence imports across the whole
program. Execution receives the specialized typed plan and performs no
decimal-format declaration lookup. Same-name declarations contributed by
separate included modules remain an explicit unsupported composition boundary.

A typed `number(location-path)` value operation evaluates the shared path,
requires zero or one selected node, and converts its XDM string value to a
canonical finite decimal. Empty selections and ordinary non-convertible
lexicals produce `NaN`. Exponent and infinity lexicals remain unsupported, and
the operation does not adopt XSLT 1.0's first-node conversion for a multi-node
selection.

The zero-argument `number()` form compiles its implicit context item as the
explicit `.` path and reuses the same typed operation. Missing dynamic context
therefore remains an ordinary context error rather than acquiring a separate
legacy execution path.

Exact source-free equalities between `number(true())` or `number(false())` and
their `1` or `0` numeric values may compile directly to a typed boolean
constant. This does not admit general numeric comparison or runtime coercion.

The exact valid constant short-circuit forms `false() and 1 div 0` and
`true() or 1 div 0` may likewise compile to typed boolean constants. This
preserves the shared lazy boolean result without evaluating the unreachable
operand, but does not admit arbitrary partial expressions or legacy mixed-type
coercion.

Document-aware effective-boolean-value paths execute from the caller's actual
dynamic context. A document-rooted caller supplies the document node
explicitly; a template-scoped relative path must not be silently rebound to
that node. The conservative value-expression recognizer currently admits
unqualified relative name paths in addition to the previously admitted
document-aware path shapes.

Value-expression compilation owns a private typed static context. Its first
edition-sensitive field distinguishes an exact XSLT 1.0 stylesheet root from
the modern semantic mode. XPath 1.0 boolean-dominant equality conversion and
number/string equality conversion for mixed source-free literals are applied
only in that legacy compile mode, after which the plan retains an ordinary
typed boolean constant. Literal finite-number division by literal zero may
likewise compile to the XPath 1.0 `Infinity`, `-Infinity`, or `NaN` lexical
result, including its typed effective boolean value. The equivalent modern
decimal division remains an error. Ordered comparisons between source-free
string and finite-number literals use XPath 1.0 numeric conversion in the
legacy mode while the equivalent modern mixed-type expression stays outside
the admitted slice. The bounded source-free form `string(number(decimal))`
likewise converts the admitted decimal through IEEE double precision at compile
time and retains only its XPath 1.0 lexical string; equality between two such
forms folds to a typed boolean constant. Exponential lexical output remains
outside this narrow form rather than silently inheriting Rust formatting.
Execution performs no version branch. Within an exact-version-1.0 stylesheet,
a numeric `xsl:version` greater than `1.0` on a literal result element selects
the existing private forward-compatible instruction path for its subtree;
version attributes on XSLT instruction elements do not override that literal
ancestor. Invalid optional extension-prefix controls are ignored only within
that selected local mode; strict XSLT 1.0 validation is unchanged. This does
not reinterpret supported XSLT 2.0 or 3.0 stylesheet roots as legacy-profile
inputs. The broader seam does not yet interpret general
backwards-compatible behavior, path operands, or non-literal mixed-type
comparison.

Recognized valid expression families that exceed the admitted evaluator remain
engine-unsupported rather than being forced through the location-path parser.
The global `QName()` constructor is one such boundary: it is classified before
path parsing so punctuation in a valid but unsupported function call does not
produce a misleading invalid-XPath diagnostic.
Conversely, the private location-path boundary reports `XPST0003` for bounded
lexically impossible forms such as an initial enclosed-expression delimiter,
unquoted semicolon or backslash, and adjacent numeric operands without an
operator. Quote-aware scanning must not classify punctuation inside XPath
string literals. XSLT 1.x forward-compatible processing may retain such a
confirmed invalid expression as a deferred failure owned by the containing
instruction; diagnostic classification does not override version-controlled
error timing.

Compiled mode names use expanded QName identity. An unprefixed lexical mode is
in no namespace; a prefixed mode is resolved against the namespace context of
the containing stylesheet instruction and retained in canonical expanded form.
Template declarations and apply-templates instructions therefore do not equate
names merely because their prefixes or local parts match. `#default`, `#all`,
and `#current` retain their separate control meanings. This private identity
model does not yet define a public initial-mode QName type.

The private temporary-tree path distinguishes its document focus from the
principal source document. A bare variable selected by `xsl:apply-templates`
may resolve an invocation-local or global temporary tree, with local lexical
state taking precedence. Nested apply-templates with no explicit selection
continues from that temporary document or node focus and does not silently fall
back to the principal source. Each materialized temporary tree also receives a
first-class identity from its invocation control. Copies of the private tree
handle preserve that identity, independently materialized trees within the
same invocation receive distinct identities, and the identity domain is not
shared across invocations, workers, snapshots, or generations. The identifier
spelling remains private and opaque; allocation addresses and variable names
are not semantic identity. The XSLT 1.0 local-content-variable path first
retains compact typed forms for static text, one value operation, one admitted
text iteration, and fully static literal trees. When an admitted local
constructor exceeds those forms, it executes the ordinary compiled instruction
sequence into semantic result nodes and then materializes one invocation-owned
temporary tree. Materialization preserves names, namespace slices, attributes,
child order, text, comments, and processing instructions, and charges every
retained node to the XDM-node budget before retention. This is a
compile-selected XSLT 1.0 compatibility path: it does not change modern
content-variable semantics, widen global constructors, or admit
cross-invocation temporary-tree retention. General temporary-tree paths still
require separate evidence.

The bounded XSLT 1.0 global-content path may also retain one typed
`xsl:copy-of select="/"` plan. The compiled generation retains only the
stylesheet-derived path. Each invocation evaluates it against that invocation's
principal source and constructs a fresh temporary tree, preserving copied
names, namespace slices, attributes, child order, text, comments, and
processing instructions under the same XDM-node accounting. A selected
document node contributes its children as roots. This does not retain source
nodes in compiled state, share temporary trees across invocations, or admit
other source-copy paths or mixed global constructors.

A static global temporary tree retains an ordered list of typed constructed
nodes at its temporary-document root, not merely element roots. This permits
literal elements, non-whitespace literal text, and explicit static `xsl:text`
nodes to remain interleaved without turning static content into executable
instructions. Explicit text uses the ordinary text-instruction validator, so
invalid content and `disable-output-escaping="yes"` remain visible rather than
being approximated. Materialization,
namespace-alias rewriting, ownership accounting, and XDM-node charging cover
every root. A declared `element()` type still requires exactly one element
root. This shared representation does not admit dynamic global instruction
sequences or change modern temporary-tree semantics.

Under compile-selected XSLT 1.0 compatibility, a bounded global temporary text
tree may compose literal text with `xsl:value-of` over string literals, direct
global-variable references, and compiled source location paths. Referenced
expanded-name keys participate in global topological ordering and cycle
detection. Each invocation evaluates source paths from its own principal
document and uses first-node XSLT 1.0 string semantics; variable parts use
already-materialized atomic, first source-node, empty-sequence, or
temporary-tree string semantics. The result is one charged temporary text
node. This is not a general global instruction executor, and source or other
dynamic values do not enter compiled state.

The same compatibility boundary admits one conditional global-text shape:
`xsl:choose` containing one `xsl:when` that compares a direct variable to a
string literal, followed by `xsl:otherwise`, with each branch containing one
static `xsl:text`. The referenced expanded-name key participates in global
dependency ordering. Dependency ordering is repeated after stylesheet modules
are merged so included bindings are visible, and cross-module cycles remain a
reported error. Evaluation selects one branch during invocation-owned global
materialization and constructs one charged temporary text node. This does not
admit general global conditionals or instruction execution.

The XSLT 1.0 compatibility compiler may also lower one deliberately bounded
named-template global constructor into that same typed temporary-text plan. The
global content must be exactly one parameter-free `xsl:call-template`; the
resolved same-module named template must contain exactly one `xsl:value-of`
selecting a direct global variable. The referenced expanded name participates
in ordinary global dependency ordering, and invocation materialization retains
the same value conversion and charge points as a directly written global
`xsl:value-of`. This is compile-time semantic specialization, not execution of
a template from compiled global state. Template parameters, mixed or dynamic
bodies, imported/included named-template resolution, source focus, and general
global template execution remain outside this boundary.

A separate compile-selected XSLT 1.0 global-tree specialization admits
sequential local `xsl:variable` bindings whose values are string literals.
Those local values may be consumed later in the same constructor by a
variable-only literal-result attribute value template or a direct-variable
`xsl:value-of` nested in an otherwise static literal tree. The compiler folds
the local values into the existing immutable constructed-node representation;
the declarations themselves produce no result nodes. Lexical declaration
order, duplicate rejection, result namespaces, and ordinary temporary-tree
materialization remain intact. This does not retain mutable local frames in
compiled state or admit dynamic local initializers, global references, source
focus, arbitrary AVTs, or general global sequence execution.

A direct local-variable alias preserves the resolved binding's value kind.
Resolution first considers earlier lexical local bindings and falls back to a
global only while that expanded name has not yet been shadowed locally. The
new binding is installed only after its initializer resolves, so a local
variable may initialize from a same-named global atomic value, sequence,
source-node sequence, empty sequence, or temporary tree. Temporary-tree aliases
retain the originating invocation-local semantic identity; this does not admit
cross-invocation sharing or a second legacy value model.

Under XSLT 1.0 compatibility, a template argument whose complete selected
expression is `string($variable)` uses the shared controlled variable-string
conversion. Atomic values, atomic sequences, source-node sequences, empty
sequences, and temporary trees therefore follow the same first-item or
string-value rules as other admitted XSLT 1.0 expressions. The resulting
argument is an invocation-owned atomic string; the conversion does not alter
the referenced value or create a template-argument-specific value model.

The private temporary selection path also admits an exact child-element path
whose origin is one temporary-tree variable and whose steps are lexical QNames
resolved to expanded names during stylesheet compilation. Execution starts at
the temporary document roots, preserves stored child order, and charges each
inspected node as XPath work. Wildcards, predicates, descendant axes, mixed
node tests, and arbitrary expressions are not implied by this bounded path.

The private pattern slice admits a pipe-separated union of exact
multi-step element paths. Each branch is compiled to expanded-name steps and
matched leaf-to-ancestor using representation-owned parent identity. Source and
temporary trees share the same rule-ranking contract: import precedence and
compiled priority determine the winning semantic rank, with later declaration
order used only for tied recovery where policy permits it. Wildcards,
predicates, axes, and general union operands remain unsupported.

For simple wildcard node-test patterns, `attribute::*` and `child::*` are
canonical spellings of the already-admitted `@*` and `*` forms. They compile to
the same typed pattern and node-test default priority, without runtime version
selection. `attribute::node()` also compiles to the any-attribute pattern
because attribute is the axis's principal node kind, preserving the same
default priority and conflict behavior. Other expanded-axis pattern forms
remain outside this bounded slice.

One bounded wildcard-element match predicate may compile to a private boolean
tree containing `and`, `or`, `not`, integer comparison against the context
node's XPath string value, integer `position()` comparison, and equality
between an unqualified attribute and a string literal. Evaluation
short-circuits, derives position among element siblings, and charges inspected
siblings, attributes, string-value traversal, and predicate operations. Source
and temporary trees share the scalar predicate semantics while retaining their
own navigation. This does not admit general XPath during template selection,
prefixed attribute operands, variables, broader functions, arithmetic, or
named-node boolean predicate patterns.

Template-pattern union decomposition observes string-literal, parenthesis, and
predicate-bracket boundaries; an inner XPath union never becomes a template
alternative. One bounded named-element predicate may compare a union of
unqualified child and attribute node tests to one string literal. It follows
XPath 1.0 node-set/string equality by succeeding when any selected node has the
requested string value. Child names use the effective XPath default namespace,
while unqualified attributes remain in no namespace. This does not admit
arbitrary path operands, prefixed union members, computed values, broader
comparison operators, or general XPath execution during template selection.

The admitted literal-result-attribute AVT subset includes the exact context
item form `{.}`. Compilation records it as a typed operation. Execution obtains
the complete XPath string value from the active source or temporary-tree owner,
charges the traversal, and computes it only for an attribute set that requires
it. Mixed literal/expression AVTs remain outside this narrow subset.

`xsl:next-match` preserves temporary focus, current mode, and matched-template
identity. It selects the highest eligible lower-ranked applicable rule using
the same ranking and ambiguity policy as source-tree continuation; exhaustion
uses the temporary-tree built-in rule and never silently changes focus to the
principal source.

The same private path admits `xsl:for-each` only when its selection is one bare
temporary-tree variable. That form establishes the selected temporary document
as focus for the instruction body without changing the surrounding current
template rule or current mode. This is not a general `xsl:for-each` or sequence
iteration contract.

The admitted `xsl:sort` controls compile literal `text`/`number` data types and
`ascending`/`descending` orders into typed plan values. The exact
one-expression AVT whose expression is a string literal folds to the same plan
at compilation. Variable-valued, path-valued, mixed-text, and other dynamic
sort controls remain explicit unsupported boundaries; execution does not gain
a separate sort-control AVT evaluator.

Private sort compilation owns typed key and collation-control lowering, not
runtime state or host policy. QName fallback and shared path syntax checks
distinguish unquoted colons from colons inside string literals. Unsupported
composed sort expressions containing quoted punctuation must not become
invalid namespace syntax solely because of that literal; actual malformed
QNames and unbound prefixes retain their invalid-input diagnostics.

Principal-source XSLT 1.0 sort keys may compose the existing bounded typed
`concat()` operands through the shared lexical evaluator. Internal keys do
not construct result text or consume result-text budgets; XPath work and
cancellation remain charged before ordinary sort typing and stable comparison.
Secondary-document concat sorting remains explicitly unsupported, as do
unadmitted nested function operands. This does not widen modern sort grammar
or imply a general expression evaluator.

Within XSLT 1.0 concat, `substring(path, start[, length])` reuses the existing
typed path-substring plan with finite numeric literal bounds. Ordinary output
and internal concat values share first-node conversion, effective source
navigation, substring rounding, and charged lexical evaluation. Restricted
key-use and global-initialization concat profiles do not acquire this operand.

A private bounded XSLT 1.0 composition plan additionally admits nested
`substring()` and literal-delimiter `substring-after()` sources over ordinary
paths. Substring bounds may combine finite literals, character lengths of
admitted string sources, boolean-to-number conversion of
`starts-with(path, literal)` or `contains(., literal)` tests with bounded `not()`,
and multiplication.
The plan is shared by ordinary value output and concat operands; it does not
introduce a sort-specific interpreter. The composition parser limits recursive
depth and node count, each operation observes invocation control, and character
scans are charged by UTF-8 byte length before scanning. Character length and
substring positions themselves remain Unicode character semantics.

Path-based XSLT 1.0 `starts-with()` boolean conditions use the same first-node
string conversion and predicate evaluation as ordinary output. Nested
translation retains its existing compiler route, and namespace, temporary and
atomic boolean focus do not acquire this path consumer. Variable bounds,
arbitrary `number()` conversion, broader arithmetic, general recursive function
composition and modern grammar remain outside this slice. Existing secondary
document concat-sort restrictions remain unchanged.

Direct path-substring sort keys use that same lexical owner with their actual
source document and focus. String-value traversal is charged to the invocation's
XDM string-value domain and observes cancellation; an internal key is not result
text. No alternate unbounded string-value traversal is permitted for this path.
The same controlled first-selected-node conversion applies to source path,
union, key-result, positional, child-name and substring-after sort keys. Empty
selection yields an empty key without traversing a fabricated node. Selection
and conversion retain the actual source owner and invocation control; internal
sort keys do not become semantic result text.

When the existing forward-compatible output validator ignores an invalid
optional `indent` or `undeclare-prefixes` value, that property is absent from
semantic settings and specified-property merge metadata. Lexical presence alone
must not create a declaration conflict or replace an earlier valid setting.
This preserves the existing validator's eligibility; it does not broaden
processor profiles or attribute recovery.

ADR-0025's private selected-processor integration supplies declaration validators
and an explicit output-Boolean policy to the same compiler owners. Its bounded
legacy route ignores unknown template/output attributes and invalid optional
output Booleans only in selected forward-compatible contexts. Ignored attributes
are not evaluated or retained as output merge properties. A modern declared
version does not enable modern Boolean aliases under selected legacy semantics.
Known attributes with unpropagated readers remain unsupported. This integration
does not change ordinary entry points, production defaults or the public profile
surface; complete processor-policy propagation remains a validation gate.

The same private integration passes selected legacy text-attribute behavior to
the ordinary text constructor: forward contexts ignore unknown attributes and
invalid optional escaping values, while normal contexts reject them. Valid
escaping flags, character-content validation, original locations and runtime
charges remain shared. Local version scope is interpreted by the selected
processor. The selected `xsl:value-of` reader now uses the same bounded optional
escaping/unknown-attribute policy, then delegates structural validation and
typed expression lowering to its existing shared owner. Literal strings and
admitted Boolean call expressions retain escaping flags and static/deferred
failure timing. Reader-specific guards remain distinct: `separator` is still
unsupported on selected `value-of`, not a newly recognized attribute on `text`.
This does not admit other instruction families, static-context controls or a
broader forward-compatible recovery rule.

The private selected conditional route similarly supplies attribute validation
to shared `if`/`choose` assembly. It ignores unknown unqualified attributes only
in legacy-forward contexts, rejects them in normal contexts, and preserves
static-context guards. Required tests, structural validity, branch compilation
and execution remain shared; ignored attribute values cannot hide static lexical
errors or acquire meaning as expressions. Ordinary entry points retain their
existing validators and behavior.

In the private selected-1.0 scope reader, an edition-unknown XSLT instruction
does not establish local version scope through either version-attribute
spelling. It inherits the surrounding context for shared fallback processing;
literal-result elements inside fallback may still establish their own scope.
Implementation knowledge of a newer instruction does not make it recognized by
the selected 1.0 processor. This rule does not admit unintegrated attributes on
recognized instructions or alter modern scope semantics.

The private selected-1.0 integration resolves the XSLT-namespace `version`
system property to numeric 1.0 independently of the local declared version.
It reuses shared literal-call/QName parsing and admits only direct value-of
stringification, effective-Boolean use and comparisons against numeric literals
inside the bounded shared Boolean route. It does not treat the property as a
string variable or admit general numeric expressions. Modern reporting, other
properties and complete availability/capability reconciliation remain guarded;
this private evidence does not change production reporting or claim complete
XSLT 1.0 support.

The private selected-1.0 message route admits absent or valid literal `terminate`
(`yes`/`no`) and compiles its body through the same selected-policy sequence
owner. Shared message construction/execution retains observation, termination,
provenance and work accounting. Unknown attributes, invalid optional values and
modern message features remain guarded rather than inheriting an unreviewed
recovery rule. Failed message construction publishes no partial message.

The private selected-1.0 dispatch slice admits an empty, attribute-free
`xsl:apply-templates` through the existing invocation compiler and runtime.
It also permits shared unprefixed child-name match paths and direct unprefixed
attribute value reads (`@name` / `./@name`), with stylesheet `id` retained as
non-policy metadata. Modes, explicit selection, sorting, argument constructors
and broader attribute expressions remain guarded. Matched bodies remain
independently scoped; caller locals do not become callee bindings.

Private selected-1.0 named templates and empty `call-template` use an explicit
named-declaration lowerer in shared top-level assembly. Matched and named body
routes retain the selected policy; ordinary callers retain their original named
parameter/body compiler. Expanded-name resolution, duplicate detection, target
validation and invocation remain shared. A further private slice admits literal
text/empty and string-literal select defaults through the respective shared named
and matched declaration owners, NCName bound-variable/string-literal/context-name
supplied arguments, and unqualified child-name/wildcard apply selections.
Bounded absolute child-name and wildcard match patterns also delegate shared
matching. Parameter nodes are excluded by shared sequence
traversal and their bindings enter only their template body. A single selected
value-of can create the existing invocation-owned temporary text-tree value;
deferred instruction-valued constructors remain explicitly guarded rather than
being flattened into value expressions. Single-NCName mode metadata on matched
declarations, signed-32-bit integer priorities and child-path source arguments
also delegate shared owners. The priority bound keeps legacy binary64 and modern
decimal interpretation equivalent; larger/fractional priorities remain guarded.
General expression/instruction defaults, mode lists and sorts are not admitted
by this slice. Imported named declarations use the bounded composition path
described below. Named
calls preserve caller focus, not caller lexical bindings, and deferred failures
remain tied to reached execution under the selected local-version rules.

The private selected lane also admits literal/empty with-param content through
shared argument construction and signed-32-bit integer argument literals without
Rust's leading-plus lexical extension. A shared child-attribute comparison against
`string($variable)` uses explicit legacy semantics and participates in eager
lexical binding validation across Boolean short-circuit operands. Bounded
document-rooted `//NCName` truth tests use the shared charged path evaluator.
`number($variable)` and signed-32-bit literal plus variable value expressions
delegate the explicit legacy value compiler, including temporary value-of
construction. A single argument `for-each` over an unqualified child path with
exactly one `value-of select="."` reuses the shared string-content argument IR.
It evaluates in caller focus, preserves path order and empty supplied content,
and admits no nested local-version, escaping, predicate or general instruction
semantics. Named-call arguments may also contain one value-of over an unqualified
attribute, a bound variable, or addition of two bound variables. The selected
argument owner validates lexical scope and uses explicit legacy value lowering
through a shared named-call content hook. It admits neither deferred instruction
constructors nor escaping/version overrides. Variable-to-variable relational
tests reuse the shared legacy numeric relation evaluator, including existential
node-set comparisons; both operand names are checked statically. Absolute
child-path matches ending in a wildcard and context `name()` output reuse their
shared owners. General argument instructions, wider arithmetic and numeric
literal domains remain separate integration gates.

The private selected lane admits default `xsl:number` counting with a static
format or the existing bound-variable format AVT. Format conversion and the
runtime compatibility flag are supplied explicitly by the selected legacy
policy. The shared entry point enforces format-only attributes; value/count/from,
levels, grouping, language and letter-value do not inherit this admission.
Unbound format variables remain static errors even in dormant bodies. Ordinary
numbering compilation continues deriving its existing compatibility normally.
Selected root namespace-exclusion integration admits lists of bound NCNames;
`#all`, `#default`, nested exclusion controls and extension declarations remain
outside this selected slice. Shared literal-result namespace construction resolves
explicit exclusion and extension prefix lists to URIs at the declaring element.
It applies effective prefix shadowing before filtering, so an excluded or empty
nearer binding cannot resurrect an ancestor's binding. Required result-name
namespace bindings survive exclusion. This repair does not expand the selected
profile's namespace controls or change the existing modern `#all` policy.

The private selected-policy integration can consume a resolved principal/leaf
pair or a two-to-four-module linear chain from the existing sealed dependency
loader. The loader retains relative-base resolution, canonical resource identity,
denial and resource limits; the compiler neither acquires bytes nor relabels
documents to match href spellings. Every module passes through selected legacy
lowering and strict preprocessing before shared include/import composition and
final graph name validation. This test-only bridge does not promote arbitrary
selected-policy graph composition or a public profile API. Selected legacy
`apply-imports` admits no attributes or meaningful children and delegates the
shared invocation compiler/runtime. Single-NCName `apply-templates` mode selection
and context `value-of select="."` likewise reuse shared semantics; special mode
tokens, mode lists and qualified mode names remain guarded in this slice.

OASIS-driven private integration also admits import-only branching modules with
up to three supplied child programs and a principal with up to three positioned
includes over already-lowered import subtrees. Existing sealed-loader limits
bound graph acquisition, and shared assembly preserves import precedence,
apply-imports subtree bounds and include declaration position. Nested import
assembly defers final named-reference validation until the complete graph;
ordinary production composition wrappers retain their previous final validation.
Module qualification is checked before merging. Selected apply-template child
paths may end in `/*`, without admitting predicates, descendant steps or general
XPath through that guard. One leading import followed by one include can also
compose already-lowered import subtrees through the existing mixed owner,
preserving the included import's precedence over the earlier direct import.
Broader selected declarations remain separate gates; these are private integration bounds, not
supported public profile limits.

The private selected legacy lane also admits constant-string global parameters
and variables.
Selected sequence lowering keeps global-name visibility separate from local
duplicate tracking, preserving local shadowing. The resolved-module entries
expose own-module and already-compiled dependency global names to bounded
value reads and variable-only concatenation through the shared expression
compiler/runtime. A complete resolved principal/dependency pair can collect
both modules' static names before lowering either body, so its imported templates
can read principal globals. Shared linking still validates precedence and
duplicates. This does not admit arbitrary graph-wide predeclaration.
One whole literal-plus-variable `concat()` AVT uses the shared attribute parser;
surrounding literal text, other expressions and general AVTs remain guarded.
General global constructors and broader global-dependent expressions remain
integration gates. Production
entry points and defaults are unchanged.

Selected legacy computed elements additionally admit an exact `{@NCName}` name
AVT with no namespace override, attribute-set use or computed-attribute children.
The existing dynamic-name compiler/runtime owns path evaluation, QName resolution,
result construction and controls; the selected entry supplies legacy semantics
explicitly rather than inferring them from a declared version. Body lowering
remains selected-policy-aware. General name AVTs and dynamic namespace expressions
are not admitted by this slice, and the modern selected guard is unchanged.

Selected legacy static NCName computed elements may additionally name nonempty
NCName attribute-set lists and a literal namespace with no AVT braces. Selected
attribute-set declarations admit NCName set/attribute names and text-only
attribute values, including empty values. Shared compilation/finalization owns
set expansion, precedence and missing-set diagnostics. Dynamic attribute names,
attribute-value instructions, referenced sets within declarations and arbitrary
cross-module set composition remain separate integration gates.

The private selected legacy lane admits `xsl:copy-of` selecting one unqualified
NCName child element through the shared path compiler and subtree-copy executor.
Legacy recovery is selected explicitly, not inferred from the local version;
this admitted path cannot select unattached attributes. General copy expressions,
attributes, namespace nodes and document lookup remain guarded. Historical
`file:` aliases in the acquired-corpus measurement are explicit host admissions
of already-loaded stylesheet bytes, not engine filesystem access or URI fallback.

Selected legacy template admission also accepts a document-descendant NCName
pattern, named-element attribute-presence patterns, wildcard numeric equality,
and shared typed wildcard Boolean predicates composed from context-number
equality, position comparisons and attribute-string equality using and/or/not.
These use the existing matcher, priorities and work controls; arbitrary
predicates, numeric-attribute comparisons and named-element Boolean predicates
are not implied. Modern selected admission is unchanged. Module preflight and
validated lowering are private separate responsibilities, not separate compilers.

Selected legacy global variables may bind a single nonempty literal `document()`
reference with no suffix or second argument. A private global-default lowerer
selects this behavior explicitly before calling the shared document-reference
compiler; ordinary compilation retains its local-compatibility gate. The
reference retains the declaring module's logical identity as base. Selected
value-of may read a bound variable followed by unqualified child-element steps
through the shared legacy value compiler. Parameters with document defaults,
empty/dynamic references, document suffixes and general variable paths remain
guarded. Invocation-owned resolution and retained node owners are unchanged;
compilation never acquires or retains the referenced document. The measurement
host supplies XML bytes in its sealed snapshot without eagerly parsing them.

The selected legacy key slice admits NCName key names and element match names
with one unqualified attribute use path. Lookup requires a literal NCName key
name and one attribute path or statically bound variable value. It composes
with bare key truth tests, key counts and unsorted, parameter-free, unnamed-mode
apply-templates. Selection lowering is explicitly supplied to shared invocation
assembly rather than inferred from local declared version. Local attribute
variables retain source nodes through the existing variable compiler. Shared
key indexing and invocation ownership are unchanged; dynamic key names, general
use expressions, predicates, nested lookups and broader dispatch combinations
remain unadmitted by this slice. Modern selected admission remains unchanged.

Selected legacy source-whitespace declarations admit nonempty lists of ordinary
NameTests using ASCII NCNames: unqualified names, qualified names, `*` and prefix wildcards. The
shared policy builder resolves expanded names, validates prefixes and preserves
strip/preserve precedence; the invocation-owned ADR-0012 view still owns source
visibility, inherited `xml:space`, charging and cancellation. Stylesheet-tree
preprocessing remains a separate compilation decision. This admission introduces
no new cross-module whitespace composition, schema-aware behavior, source mutation
or prepared-state retention; existing shared guards remain authoritative.

The private selected legacy sequence route also admits unsorted `xsl:for-each`
over slash-separated ASCII NCName child-element paths, using shared selection
and `ForEachNodes` execution with selected-policy recursive body lowering.
Variable/atomic/namespace/document iteration and sort controls remain guarded.
Zero-argument `position()`/`last()` value output uses shared focus expressions.
Literal `xml:space="preserve"`/`"default"` attributes are retained by result
construction while canonical stylesheet preprocessing owns inheritance/reset;
dynamic or invalid values and other qualified literal attributes are not
admitted by this slice. Production defaults remain unchanged.

Known `system-property()` zero- or multi-argument calls report `XPST0017`
through the static introspection owner. XSLT 1.x forward-compatible processing
defers that known arity error alongside admitted syntax/type errors until
instantiation, preserving dormant-template behavior. Unsupported capability
does not become a deferred error through this rule; broader function arities
and general expression typing are not selected.

Numeric-literal introspection arguments under admitted XPath 1.0 semantics are
converted to strings before QName validation; they are not rejected merely for
being numbers. A complete literal call in `xsl:value-of`, or an admitted Boolean
call leaf, can retain a dynamic QName failure through the shared failure IR.
Short-circuiting skips an unreached Boolean leaf. The diagnostic identifiers
`XTDE1390`, `XTDE1400` and `XTDE1440` distinguish the three introspection
functions; these later-edition identifiers label the failures, not a claim that
XSLT 1.0 defines those codes. Instruction validation remains eager. Dynamic
arguments, successful overflow-derived QName lookup and general composition
remain outside this correction; it does not promote the selected-processor
reference or broaden the compiler's catch-and-defer rule.

The existing static function-availability owner includes the implemented
unprefixed `id`, `key` and `generate-id` functions. Conditional availability
checks and actual calls must agree; namespace-qualified lookalikes do not
inherit these capabilities by local name. This correction does not admit
`msxsl:node-set`, unparsed-entity metadata, or change processor-version reporting.
ADR-0025's selected-profile capability reconciliation remains a separate
integration gate, not an inference from this baseline table.

The same baseline availability owner reports the implemented `xsl:message` and
`xsl:fallback` instructions as available, including namespace-prefix aliases.
Guarding them with `element-available()` must preserve actual message delivery,
termination and fallback behavior. Non-instruction declarations and unsupported
extension names do not acquire availability from a matching local name.

Within XSLT 1.0 compatibility, a binary numeric sort-key expression reuses the
same typed and charged path-arithmetic plan as ordinary value evaluation. The
sort candidate supplies node, position, and size; the resulting lexical value
then flows through the existing numeric-sort conversion and stable ordering.
This does not admit a second arithmetic evaluator, general dynamic sort
expressions, or different modern XPath typing.

The same XSLT 1.0 binary-numeric plan admits `count(location-path)` as a typed
operand. It evaluates the path through ordinary work control, converts the
selected cardinality into the checked exact numeric representation, and
charges the numeric operation before composing it with surrounding arithmetic.
This is not a general function-call operand or a separate count evaluator.

Within XSLT 1.0 compatibility, a sort-key expression may apply one numeric
variable predicate to one child step, including the direct `*[$index]` and
explicit `*[position() = $index]` forms. Compilation uses the same typed
variable-position path plan as value production, and execution evaluates it
per sort candidate through the charged path and XSLT 1.0 variable-conversion
owners before ordinary sort typing. Multi-step predicate focus and general
dynamic sort expressions remain unsupported rather than being flattened into
a semantically different global filter.

The same compatibility ownership composes invocation-owned source-node
variables with numeric position variables in the exact `$series[$pos]` and
`$series[number($pos)]` forms used by apply/for-each selection and `concat()`
value parts. The recursion guard `$pos < count($series)` is a separate typed
boolean plan over the same runtime bindings. These plans share conversion,
work charging, and typed-failure behavior; they do not admit unrestricted
variable predicates or establish a second XSLT 1.0 value model.

A separate value-production plan preserves the filter boundary in the bounded
`(path)[$position]/suffix` form. Execution first evaluates the grouped path in
document order, applies XSLT 1.0 numeric-variable conversion to that completed
node-set, and only then evaluates the suffix from the selected node. The final
value uses ordinary first-node XSLT 1.0 string conversion, and both path phases
retain the existing work charging and cancellation checks. This does not
flatten the filter into the final path step or admit general parenthesized
filters, arbitrary predicates, or sequence expressions.

The exact XSLT 1.0 `.//NCName[$position]` value form has a separate typed plan
because the descendant abbreviation expands to a descendant-or-self step
followed by a child step. Execution therefore counts the numeric predicate
position independently among matching children of each immediate parent; it
must not apply the predicate once to the flattened descendant result. The
invocation-owned per-parent counters are bounded by selected source nodes and
retain ordinary path work charging, cancellation observation, and first-node
document-order string conversion. This does not admit arbitrary multi-step
variable predicates or retain source-derived state in the compiled program.

The bounded include slice also admits one three-module include chain in which a
simple fragment selects exactly one embedded stylesheet by `xml:id`. Resource
bytes are acquired under the fragmentless identity before fragment semantics
are applied, and inherited `xml:base` determines the embedded module's nested
reference base. General XPointer, DTD-typed IDs, and arbitrary nested or mixed
module graphs remain outside the slice.

One additional bounded topology admits a principal module with exactly one
leading import followed by one include. Included declarations share principal
import precedence; imported declarations remain lower. This permits
`xsl:apply-imports` from an included rule to select its imported counterpart
without treating inclusion as a separate precedence level. Other mixed,
repeated, or nested import/include graphs remain outside the executable slice.

The largest admitted private topology contains two principal includes, each
with one leaf import. Included rules share principal precedence and declaration
order provides use-last recovery for the selected same-precedence conflict;
each imported leaf remains lower for `xsl:apply-imports`. This is corpus-bound
evidence, not a general precedence-graph or configurable conflict-policy model.
The private path admits both the suite's explicit recover request for its
XSLT 1.0/2.0 variant and its XSLT 3.0+ positive variant. The same private
policy seam now has corpus evidence for error-on-multiple-match in both the
apply-templates set and the exact five-module `include-0702b` graph, but it is
not exposed as a host-selectable contract.

A second five-module topology admits two leading imports from the principal,
each with one leaf import. The first leaf, first branch, second leaf, second
branch, and principal occupy distinct increasing import-precedence strata.
This preserves declaration-order precedence between sibling import subtrees
and lets `xsl:apply-imports` select the highest applicable lower stratum. The
topology is bounded evidence, not a general recursive precedence-graph model.

Module assembly resolves statically known cross-module declarations before
whole-program validation and runtime materialization. Within the bounded
bounded import slice, a principal global binding shadows an imported binding of
the same supported binding name, and a later sibling import shadows an earlier
one. Shadowed defaults are not retained for runtime evaluation. Imported named
templates are linked before reference validation;
duplicate named-template precedence remains outside the current slice. An
imported simplified stylesheet's implicit template is normalized into an
ordinary lower-precedence document-matching rule. It therefore participates in
normal template selection and `xsl:apply-imports`, rather than acquiring the
principal module's direct root-template execution privilege.

The prepared instruction representation may fold a statically validated result
construction into its owning literal element when the operation cannot be
observed independently. The current bounded example is a leading,
statically-named `xsl:attribute` with a variable value: compilation retains it
as a distinct computed-attribute feature, while execution materializes it before
children without exposing a mutable result-node API.

The private computed-element path additionally admits the exact context-name
AVTs `name="{name()}"` and `name="{name(.)}"`. Compilation retains the
instruction's in-scope namespace bindings and optional static namespace
override; execution resolves the context node's lexical prefix through that
static context before constructing the ordinary semantic result element.
Unbound prefixes and empty names remain structured dynamic errors. This does
not admit arbitrary name expressions, dynamic namespace AVTs, or a public
dynamic-QName representation.

For computed elements under XSLT 1.0 static context, an explicit admitted
namespace determines the expanded name independently of the lexical prefix.
An empty override produces a null namespace even for a prefixed QName.
Ordinary prefixes may be retained; reserved `xml` or `xmlns` prefixes are
discarded when their binding would be invalid, and the XML namespace uses
canonical `xml`. Static, path-derived, variable-derived, and current-node names
feed the same result-element construction. Dynamic instructions retain a
private compatibility flag derived from their local static context; the
principal stylesheet version does not override it. QName validation, reserved
XMLNS URI rejection, absent-override resolution, and modern behavior remain
unchanged. No namespace URI grants resource authority.

Wildcard temporary-tree `for-each` selection remains outside the admitted
slice and reports a located unsupported outcome. Named temporary paths use
the existing shared temporary selector and focus; an unsupported selection
must not fall through to a tree-only source dispatcher.

Under XSLT 1.0 static context, a computed-element name AVT containing exactly
one admitted location path may instead retain that typed path. Execution uses
the ordinary charged XPath evaluator and first-node string conversion, then
validates the resulting lexical `QName` and resolves its prefix against the
instruction's retained static namespace context. The resolved name feeds the
same semantic result-element constructor as static and context-name elements.
This does not admit variable paths, mixed AVT composition, dynamic namespace
AVTs, or a public dynamic-name representation.

The same private dynamic-name representation may compose static text with one
`position()` expression. It reads the already-established sequence focus and
passes the composed lexical value through the same runtime `QName` resolver;
it does not introduce an independent focus or general AVT evaluator.

Under XSLT 1.0 static context, an `xsl:attribute` name AVT containing exactly
one admitted location path uses the same charged navigation and first-node
string-conversion primitive. Attribute-specific runtime `QName` validation
retains the distinct reserved-name and prefix/namespace rules. An optional
static namespace URI and the instruction's static namespace context are
compiled into the private name plan; the containing result element retains any
required static binding before execution. This does not admit variable or
temporary-tree paths, mixed AVT composition, dynamic namespace AVTs, or a
public dynamic-name representation.

The same private attribute-name plan may compile the exact `name()` / `name(.)`
source-context operation or fold one XPath string-literal expression. Both feed
the attribute-specific runtime `QName` validator; they do not widen the plan to
arbitrary functions or AVT composition.

For XSLT 1.0 computed attributes, an explicit admitted namespace override
determines the expanded name independently of the lexical prefix. Static and
dynamic names discard that prefix when necessary, including `xmlns` and
rebound `xml`, and an empty override produces an unnamespaced attribute.
The serializer supplies a safe prefix or canonical `xml` binding. Lexical QName
validation, rejection of the exact name `xmlns`, and denial of the reserved
XMLNS namespace URI remain intact. The instruction's existing per-attribute
compatibility flag selects these rules, including local static version context;
modern-profile rules and absent-override resolution are unchanged.

Under the same XSLT 1.0 compatibility boundary, a computed-attribute name may
be composed solely from static text and unqualified variable references. The
typed private part sequence reads invocation-local or prepared-global atomic
and temporary-tree values through the existing runtime frame before applying
the shared attribute `QName` rules. This does not establish a general AVT
expression plan or a second variable store.

An XSLT 1.0 computed attribute containing exactly one `xsl:copy-of` with an
admitted location path may use a private compatibility plan. Execution reuses
the ordinary charged path evaluator and concatenates, in path order, only the
string values of selected text and attribute nodes; selected document,
element, comment, and processing-instruction nodes contribute no characters
under this bounded XSLT 1.0 recovery behavior. The modern static context still
rejects this constructor shape explicitly. This does not copy source structure
into an attribute or establish a second path evaluator.

After the smaller specialized value plans have been considered, an XSLT 1.0
computed attribute may retain an ordinary compiled instruction sequence of at
most 64 meaningful stylesheet children. It executes with the complete current
dynamic context through the reference instruction engine. Only top-level text
results contribute characters to the attribute value; constructed elements,
attributes, comments, and processing instructions are ignored with their
content under the XSLT 1.0 recovery rule. Direct non-text constructors are
omitted during compilation, so an ignored `xsl:copy` cannot recursively expand
attribute sets. The sequence remains covered by compiled-capacity accounting,
work and cancellation controls, recursion limits, variable-frame isolation,
and decimal-format binding. This compatibility behavior is not admitted for a
modern static context and does not define a public sequence-constructor type.

The XSLT 1.0 compatibility compiler tolerates and ignores exactly the
corpus-declared gray-area spelling `@xsl:use-attribute-sets` on `xsl:element`,
`xsl:attribute-set`, and `xsl:copy`. The standard unqualified instruction
attribute remains the only spelling that applies or references a named
attribute set, including during dependency-graph construction. An empty
standard `use-attribute-sets` value remains invalid because the XSLT 1.0
`QNames` production is non-empty. This compile-selected recovery does not
admit a general rule for XSLT-namespaced instruction attributes, alter modern
static contexts, or classify the prefixed spelling as standards-conforming
syntax.

Result-element assembly has one private ownership rule across literal and
computed elements plus source and temporary-tree `xsl:copy`: attributes
produced by nested instructions are absorbed only before child content,
duplicate expanded names are rejected, and ordinary children retain execution
order. An attribute that escapes its element or follows child content remains
`XTDE0410` in a modern static context. Under compile-selected XSLT 1.0
compatibility, attribute, copy, and copy-of plans instead emit a private
recoverable pending-attribute state: assembly still attaches it normally before
children, while an unattached or late value is omitted. Source-copy ordering
recognizes bounded attribute-only copy-of selections without treating them as
child content. This does not add a runtime stylesheet-version branch, relax
duplicate-attribute errors, or admit a public result-construction state.
Within that XSLT 1.0 source-copy slice, an `xsl:attribute` value may use an
admitted typed location path. It takes the first selected node's string value
through the shared charged evaluator; the empty selection produces an empty
string. Existing direct context and unqualified source-attribute plans remain
specialized, and the modern static context is not widened by this compatibility
rule.

An admitted `xsl:key` declaration is immutable compiled stylesheet state: its
expanded name, bounded match pattern, typed `use` location path, and source
location compile once and compose additively across admitted stylesheet-module
graphs. The safe reference implementation performs a complete charged scan of
the current source document, reuses the compiled match and `use` semantics,
composes same-name declarations additively, and restores document order and
node identity after an optional location-path tail. Production lookup lazily
builds a private source-derived index once per referenced expanded key name and
invocation. The index maps each computed key value to source nodes in document
order, is retired with the invocation, records its known retained string/vector
payload in test observations, and remains differential-testable against the
complete scan. It is never shared across invocations, prepared inputs, workers,
snapshots, or generations. A declaration `use` expression may be a typed location
path, string literal, or `number(location-path)`; numeric paths use XSLT 1.0
first-node conversion under existing work accounting. Its private node-selection result may feed XSLT 1.0
first-node string conversion, `xsl:for-each`, `xsl:apply-templates`, or the
existing `xsl:copy-of` source deep-copy path through ordinary typed execution
plans; those consumers preserve source node identity, document order, focus,
diagnostics, and work accounting. This does not define a public node-set
abstraction or admit the lookup in every expression position. A private typed
filter may select an exact position or the last node from the ordered key
result before an optional location-path tail. It may also retain nodes whose
statically resolved attribute has one exact literal value, charging every
attribute inspected. These forms do not admit general predicate evaluation. A
literal-name lookup may source its value from a runtime
variable: atomic and temporary-tree values use XSLT 1.0 string conversion,
while source-node-set values contribute each node's string value. A lookup
value may also use the existing typed XSLT 1.0 `concat()` plan; its literal,
variable, and location-path parts evaluate against the lookup call's current
focus and produce one string value. This does not admit a dynamic key name or
an arbitrary value expression. The same node-set
conversion may consume an already typed location path evaluated from the
call's current principal-source context; cross-document context switching and
nested key calls remain outside the slice. The typed XSLT 1.0 `count()` value
consumer may count the resulting effective node sequence through the same
selector. A structurally complete typed lookup used directly as an XSLT 1.0
conditional test obtains its effective boolean value from whether that same
charged selector returns any nodes; the equivalent modern expression remains
outside this private compatibility form. This does not admit arbitrary
function-call EBV or a second key evaluator. A literal-result attribute may
also compose optional static text
with the stable identity of the first selected key node through the exact
`generate-id(key(...))` shape. These typed consumers do not admit key lookup or
general function calls into other expression positions. The private
`generate-id()` zero-argument form is normalized at compilation to the current
context-node selection for both value production and identity equality. It
therefore shares the same stable identity, cardinality checks, diagnostics, and
work accounting as explicit `generate-id(.)`; it does not create a separate
ambient-current-node mechanism. The classic XSLT 1.0
`generate-id() = generate-id(key(...)[1])` grouping predicate lowers to the
same typed first-by-key selection and invocation-owned index as the equivalent
count/union form. Within a typed key lookup value, `current()/location-path`
is normalized to the existing context path evaluated from the lookup call's
explicit focus; this does not admit general `current()` expressions or hidden
ambient focus. The private
apply/for-each selection plan may union at most eight already typed key
lookups. It evaluates every alternative through the shared charged selector,
then restores principal-source document order and removes duplicate node
identities. This does not admit mixed key/path unions or general union
expressions. An XSLT 1.0 sort expression may consume the same selector from
each candidate's context and use the first selected node's string value through
the ordinary sort typing path. This does not admit arbitrary function-valued
sort expressions or a sort-specific key index. Any optimized lookup
structure must preserve that oracle and ownership unless a later review admits
another immutable prepared representation; it must not become a global or
cross-snapshot cache. Variable
references and recursive `key()` calls in the declaration's `use` expression
remain static errors. A structurally complete `key()` call with any arity other
than two reports `XPST0017` before supported-operand selection. One lookup may
obtain its values from another complete typed lookup; recursive plan depth is
limited to four and every nested lookup remains charged independently. Dynamic
key names supplied by one unqualified variable reference are converted through
XSLT 1.0 string rules and resolved as lexical QNames against immutable
stylesheet namespaces captured at the call site. Invalid or unbound names
report `XTDE1260`; source namespaces and ambient host state do not participate.
The same resolution path may consume a typed `concat()` name only when every
part is a literal or unqualified variable reference. Other dynamic-name and
value-expression shapes remain outside this lookup slice.

For a computed-element name without AVT delimiters, compilation validates the
lexical QName immediately. A malformed static name reports `XTDE0820`; a valid
prefixed name without a binding reports `XTDE0830`. Values containing
unadmitted AVT expressions remain unsupported rather than being guessed to be
static errors.

Compilation may eventually attach required navigation, retention, buffering,
or evaluation capabilities to normalized expressions and templates. This is a
reserved ownership seam, not an accepted metadata schema or requirement to
implement formal streamability analysis in the first profile. One semantic
compiler should remain authoritative if later tree, streaming, or hybrid
execution strategies are admitted.

The private XSLT 1.0 `xsl:number` compatibility lane retains static numbering
format tokens and uses the standard decimal sequence when a requested token is
not implemented. A valid static `letter-value` does not reinterpret an already
unambiguous implemented token: `i` and `I` retain their fixed lower- and
upper-case Roman sequences. A static `lang` hint may be admitted without locale
data when the selected sequence is provably invariant: decimal tokens accept
any literal language, and the existing Latin alphabetic sequence accepts `da`,
`en`, `fi`, `no`, or `sv`. The XSLT 1.0 lane may retain a bounded typed
whole-expression variable or `concat()` AVT for `lang` and `letter-value`, then
validate its effective value per invocation after resolving the effective
format. Constant quoted `format` AVTs may be folded before token parsing.
Dynamic control values do not admit a locale-sensitive sequence that is not
already implemented, and the normative one-character grouping-separator rule
remains unchanged. Compilation and execution must not consult an ambient host
locale or imply support for a numbering sequence that FastXSLT does not
implement.

### Runtime

The runtime owns per-transformation evaluation context and result production.
Resource resolution, extension behavior, cancellation, limits, and output sinks
are host-supplied capabilities rather than ambient authority.

Result production has two conceptual phases:

```text
transformation result model -> serialization -> bytes, text, or output sink
```

The first slice may implement them together, but tests and future APIs must be
able to distinguish semantic result correctness from serialization correctness.
The private string result remains UTF-8-only. A separate bounded byte lane
admits UTF-8, including an explicitly requested three-byte UTF-8 byte-order
mark, deterministic BOM-prefixed UTF-16BE for the `UTF-16` label, the ASCII
subset of ISO-8859-1, and one bounded US-ASCII XHTML CDATA profile. The
US-ASCII profile closes CDATA around each nonrepresentable
character, emits an uppercase hexadecimal character reference, and reopens the
section; non-ASCII content elsewhere remains unsupported. It charges marks,
declarations, body bytes, and encoding expansion and rejects non-ASCII
ISO-8859-1 output rather than substituting characters or returning a mislabeled
UTF-8 string. This is executable
serialization evidence, not selection of a public byte-result contract or
general encoding support. Compiled output metadata may explicitly retain
`normalization-form="none"`, which preserves result characters byte-for-byte,
or `normalization-form="NFC"`/`"NFD"`, which uses an exact-pinned UAX #15
implementation during private XML, XHTML, HTML, and text serialization.
Character mapping precedes requested normalization and mapped replacement
strings bypass it; CDATA-selected text normalizes before CDATA construction.
NFKC, NFKD, and fully-normalized output remain unsupported.
For an exact-version-1.0 stylesheet, the private byte serializer may use the
XSLT 1.0 section 16.1 recovery choice of UTF-8 when the requested output
encoding is unavailable. The compiled settings retain the requested preference;
only physical serialization selects the fallback, and the emitted declaration
truthfully identifies UTF-8. Modern stylesheet versions retain strict
`SESU0007` behavior. This does not admit an ambient encoding provider, EBCDIC,
or a public encoding-capability registry.
The XML-compatible lane also retains canonical standalone `yes`, `no`, and
`omit` metadata; `yes` and `no` become declaration pseudo-attributes, while
`omit` emits none. Under XSLT 1.0 compatibility, an effective omitted XML
declaration also discards `standalone` during compilation, including after
same-precedence output-declaration merging; modern profiles retain the
combination for the serializer's normal consistency error. An explicit
serialization version is retained separately
from the stylesheet language version; the current bounded lane admits and emits
only XML `1.0`. XHTML-only content-type metadata remains inert for XML output.
An unused, uniquely named output declaration may be validated separately from
the unnamed principal declaration and has no effect on implicit final-result
serialization. Duplicate named-declaration merging, named character-map
resolution, a retained named-format table, and `xsl:result-document` remain
outside the private compiled slice.
An explicit XML, XHTML, or HTML output declaration may carry a valid
`escape-uri-attributes` boolean, which the compiled output settings retain.
The property has no effect on XML output. The currently admitted XHTML/HTML
URI-attribute rule recognizes the standard HTML element/attribute pairs rather
than treating every `href` spelling as URI-valued. When enabled or defaulted,
the complete value first normalizes to NFC, then each non-ASCII character
becomes its uppercase percent-escaped UTF-8 bytes, a double quote becomes
`%22`, `<` remains literal, an ampersand immediately before `{` remains
literal, other ampersands retain HTML escaping, and existing ASCII percent
sequences remain unchanged. When disabled, the owning output method's ordinary
attribute rules apply. Legacy HTML applies these rules only to null-namespace
elements; foreign namespaced elements use XML-compatible attribute escaping.
Element and attribute recognition is ASCII-case-insensitive for the HTML
vocabulary, and URI-valued attributes must be unprefixed. Character maps do not
rewrite an enabled URI-expansion path. The property remains unsupported for an
absent output method. A separate
bounded XPath `escape-html-uri()` semantic path
preserves printable ASCII and percent-escapes every other character's UTF-8
bytes without Unicode normalization. The original leading-computed-attribute
path constant-folds one single-quoted literal. A typed production value
expression additionally admits the selected empty, string-literal,
`codepoints-to-string()` list, and equality forms and reports invalid arity and
argument type as `XPST0017` and `XPTY0004`. The typed expression executes through
the ordinary XSLT runtime, serializer, and workbench boundary. Both forms share
one escape implementation. They remain distinct from serializer-owned URI
attribute escaping and do not admit dynamic arguments or general function
dispatch.
The separate typed `encode-for-uri()` production expression percent-encodes
every UTF-8 byte except the URI unreserved ASCII set. It admits the selected
empty and string literals, harmless outer parentheses, a two-argument
literal-prefix `concat()` composition, and equality against a string literal.
Invalid arity and argument type report `XPST0017` and `XPTY0004`. It executes
through the ordinary XSLT runtime, serializer, and workbench boundary, but does
not admit dynamic operands, general concatenation, or general function dispatch.
The separate typed `iri-to-uri()` production expression admits optional string
literals, literal `xs:anyURI` and `xs:untypedAtomic` constructors, equality
against a string literal, and codepoint construction from a literal ascending
range of at most 4,096 valid Unicode scalar values. It preserves URI-permitted
printable ASCII and existing percent escapes while encoding spaces, controls,
non-ASCII UTF-8 bytes, and excluded ASCII. Invalid arity and argument type report
`XPST0017` and `XPTY0004`. It executes through the ordinary XSLT runtime,
serializer, and workbench boundary, but does not admit general constructors,
range evaluation, dynamic operands, or function dispatch.
Invalid boolean values on admitted `xsl:output` properties are static
stylesheet errors reported as `XTSE0020`, with the structured invalid category
and stylesheet source location preserved. XSLT 2.0 accepts only `yes`/`no`;
XSLT 3.0 additionally accepts the exact lower-case `true`/`false` and numeric
`1`/`0` forms after whitespace normalization.
Requested XML indentation adds newline plus two-space depth prefixes around
non-empty child sequences containing at least one element and otherwise only
elements, comments or processing instructions. Comment-only, PI-only, text-only
and mixed-text content remains inline. Existing text is neither removed nor
rewritten; suppression and inherited indentation restrictions still apply.
HTML/XHTML retain their element-only eligibility rule. These are conservative
private formatting choices, not a promise to reproduce archival indentation;
wider pretty-printing choices remain implementation-defined and unclaimed.
The private HTML serializer accepts general semantic result trees for explicit
`method="html"`. When the output method is absent, an unnamespaced `html` first
significant result element selects legacy HTML serialization; this adaptive
selection does not mutate the semantic result. The explicit HTML 5 path uses
its standard void-element list, emits C1 controls (`#x7F` through `#x9F`) as
hexadecimal numeric character references, and normalizes known XHTML, SVG, and
MathML element prefix bindings to the required default namespace. Qualified
attributes retain the exact prefix binding they consume, and arbitrary foreign
namespaces retain their prefix. URI attributes, raw-text elements, indentation,
content-type injection, character maps, namespace scope, byte limits, and
cancellation use the shared serializer paths. General tree admission is not a
claim that every HTML serialization rule or comparison case conforms; corpus
mismatches and HTML-shaped results that the XML-semantic comparator cannot
assess remain explicit evidence. An environment-supplied default HTML version
is not inferred. An XSLT 1.0 HTML Boolean attribute is minimized only when the
owning null-namespace element and attribute form a Boolean pair defined by the
HTML vocabulary and the value equals the attribute name without ASCII case
sensitivity. Attributes on namespaced foreign elements and all other or
namespaced attributes retain quoted serialization. Script/style raw-text
handling applies to text throughout the result subtree rooted at that HTML
element, including text below an unexpected nested result element. Ordinary HTML
attribute values preserve angle brackets and XML whitespace characters rather
than applying XML attribute escaping; ampersands, double quotes, and C1
controls retain their required escaped forms. On the XSLT 1.0 no-character-map
path, an ampersand immediately followed by `{` remains literal. XHTML and XML
output continue to use XML-compatible attribute escaping. Legacy HTML void
elements omit their end tags even if the semantic result tree supplied child
content; the children are serialized after the start tag without manufacturing
an end tag.
`suppress-indentation` is retained as a list of expanded element names in
compiled output settings and merged by expanded-name identity. When indentation
is enabled, the serializer does not add indentation inside a matching element
or any descendant in that element's subtree. The current unchanged corpus
evidence covers an unnamespaced `p` in bounded HTML 5 and XML-compatible XHTML
results and both unprefixed `p` and namespace-qualified `z:p` in XML output; it
does not claim a general pretty-printing or word-wrapping algorithm.
XML-compatible attribute serialization emits C1 controls as hexadecimal numeric
character references. XHTML evidence covers a bounded non-URI `accesskey`
attribute independently of the inert URI-escaping property; it does not admit
URI attribute escaping.
The predefined XML namespace serializes attributes with the reserved `xml`
prefix without requiring an authored declaration. Other namespaced literal
result attributes remain outside the current private compilation slice.
Static `xsl:comment` content may be literal sequence-constructor text or a
compile-time concatenation of single-quoted strings and single-integer
`codepoints-to-string()` calls. Generated codepoints must be XML 1.0
characters. Under XSLT 1.0 compatibility, dynamic content may retain at most
64 meaningful children as an ordinary instruction sequence; only top-level
text results contribute data and direct non-text constructors are ignored with
their content. Static and dynamic XSLT 1.0 values recover `--` and a trailing
hyphen by inserting a space after the offending hyphen. Modern contexts retain
the explicit computed-content and lexical-recovery boundaries.
For XHTML output, `include-content-type` defaults to enabled. An XHTML `head`
receives one serializer-owned empty `meta` whose content combines the explicit
media type or `text/html` default with UTF-8; an existing Content-Type meta is
replaced for serialization rather than mutating the semantic result tree.
The HTML lane applies the same enabled-by-default content-type policy and emits
the injected `meta` using HTML void-element syntax rather than XHTML empty-
element syntax. Explicit false lexicals suppress injection without altering the
semantic result tree. An existing Content-Type meta is replaced for
serialization, discarding the authored charset or additional content parameters
without mutating the result tree; disabling the property retains authored
metadata. Legacy HTML `script` and `style` text uses raw-text serialization,
and `pre`/`textarea` preserve the existing significant-whitespace behavior.
XHTML `script` and `style` text continues to use XML escaping. Selected XHTML
CDATA elements use the same
expanded-name matching and terminator-splitting behavior as XML output, so a
literal `]]>` becomes adjacent CDATA sections without changing result text.
DOCTYPE system and public identifiers are retained as compiled output metadata.
Legacy HTML serialization emits `html` as the DOCTYPE name independently of
the first result element's name.
The current serializer emits SYSTEM or paired PUBLIC declarations only for an
XHTML `html` document element; a public identifier alone is inert. An emitted
identifier containing both quote forms, or any other result shape, remains
explicitly unsupported. Emitted bytes use the normal serialization budget.
Empty XHTML `area`, `base`, `basefont`, `br`, `col`, `frame`, `hr`, `img`,
`input`, `isindex`, `link`, `meta`, and `param` elements use spaced
empty-element syntax. Other empty XHTML elements retain paired tags, and
attribute values are never minimized merely because their names resemble HTML
boolean attributes.
The private sequence-constructor slice admits `xsl:processing-instruction`
with a static NCName target other than reserved `xml`. Literal content uses the
static constructor. Under XSLT 1.0 compatibility, computed content may instead
retain at most 64 meaningful children as an ordinary instruction sequence.
Execution keeps only top-level text results, ignores direct non-text
constructors with their content, and recovers `?>` as `? >`; the modern static
context retains explicit computed-content and terminator-recovery boundaries.
Both forms produce a distinct semantic result node rather than markup-shaped
text, participate in result-node and retained-text work accounting, serialize
as `<?target data?>`, and contribute no characters to text-method output.
Processing instructions do not select an inferred output method or disqualify
an otherwise valid XHTML document element for bounded DOCTYPE emission.
Computed targets remain explicitly unsupported.
The bounded `xsl:copy-of select="."` slice treats a source document node as a
sequence boundary and recursively copies its children; it does not construct a
nested document node in the result sequence. Element and text descendants use
the same result-node and retained-text accounting as direct source-node copies.
Copying source attributes, comments, and processing instructions through this
specific selection remains outside the private slice.
Under XSLT 1.0 compatibility, `xsl:apply-templates` may select one exact
descendant element name from documents whose relative references are supplied
by one typed principal-source location path. Resolution uses each reference
node's logical identity and the sealed invocation snapshot. Prepared documents
are invocation-owned and deduplicated; selected nodes retain their owning
document while position and size use one aggregate focus. Source-node globals
or parameters remain rejected at this boundary until runtime node values carry
document provenance. The same typed multi-document descendant selection may be
counted, and template dispatch may sort it stably by the bounded XSLT 1.0
`substring-after(path, literal)` form; other cross-document sort expressions
remain unsupported.
XSLT 1.0 `xsl:apply-templates` also admits the bounded two-argument form
`document(reference-path, base-path)/*`. The first node selected by the typed
base path supplies the logical base identity for every typed reference-path
node; execution selects document element children and preserves one aggregate
focus across prepared documents. Both paths are principal-source paths,
acquisition remains sealed-snapshot-only, and arbitrary trailing paths remain
unsupported.
The one-argument source-selected and literal `document()` apply-selection forms
may instead retain a trailing expression from the existing typed location-path
subset. The call prefix remains a typed external-resource plan rather than an
ordinary XPath function call: execution prepares only admitted snapshot bytes,
evaluates the suffix from each prepared document node, preserves owning-document
provenance, and combines source-selected results into one aggregate focus. This
does not admit computed references, live acquisition, or arbitrary function
composition around `document()`.
The exact `xsl:copy-of select="ancestor-or-self::*"` slice walks element nodes
from the context item toward the document root in reverse-axis order, charging
each visit and using the same bounded recursive copy path. When an initial
template enters without a context item, the selection reports `XPDY0002` at the
instruction location. This does not admit general axis expressions for
`xsl:copy-of`.
Within the shared typed location-path grammar, `.` is the context-item origin
when it is the complete expression and the abbreviated `self::node()` step when
composed after another step. The latter uses the ordinary charged self-axis
evaluation and document-order normalization; it does not introduce a separate
compatibility evaluator or admit general filter-expression composition.
The same grammar admits a bounded nested-child predicate form whose child
selection establishes its own ordered position/size focus before evaluating a
typed nested predicate. Positional child filtering may feed XPath 1.0 string
comparison, and these forms compose with the existing attribute comparisons,
`not()`, `and`, and `or` operators. Equality routing recognizes only a
top-level operator after accounting for quotes, parentheses, and predicate
brackets. Navigation remains charged and preserves the original outer context;
this does not admit arbitrary filter expressions or a second XPath evaluator.
XPath tab, line-feed, carriage-return, and space characters may surround the
`::` axis separator. Compilation removes only that token-boundary whitespace
before normal axis-name, node-test, and QName validation; it does not loosen
whitespace handling inside those tokens.
When no output method is declared, an XHTML-namespaced `html` document element
selects the XHTML serializer and its content-type behavior. A null-namespace
`html` selects the still-unsupported HTML method; the two inference rules must
not be conflated.
An explicitly declared non-built-in output method must first be a valid QName
whose expanded name has a non-null namespace URI. Malformed and null-namespace
custom methods are invalid; a namespace-qualified extension method remains
explicitly unsupported until an extension-serializer contract is admitted.
Unnamed output declarations may now merge only when their scalar properties do
not overlap; repeated scalar properties remain explicitly unsupported until
precedence and conflict semantics are implemented. `cdata-section-elements`
is unioned by expanded QName and affects only serialization of selected result
element text. Named output definitions remain outside the private slice.

### Resource snapshots and volume execution

FastXSLT's preferred volume path is conceptually:

```text
host files, buffers, or application resources
                |
                v
      bounded resource loading
                |
                v
       sealed resource snapshot
          |              |
          v              v
 stylesheet compile   source parse/cache
          |              |
          +------+-------+
                 v
    independent transform requests
                 v
         result set / output sink
```

The host or an adapter owns filesystem, network, database, upload, and refresh
mechanisms. The engine owns qualified resource lookup within the admitted
snapshot and the interpretation of XSLT resource references. A display name,
host path, and content fingerprint are not resource identity.

Under ADR-0002, an adapter finishes host I/O before sealing: it copies admitted
bytes into owned/shared memory and releases source streams and file handles. A
path retained for diagnostics is inert provenance, not a lazy loading token.
Core parsing, compilation, execution, intermediate representations, and default
results do not use memory maps, temporary files, spill files, or persistent disk
caches.

Loading and mutation may occur while constructing a resource set. Compilation
and execution consume a sealed snapshot so repeated requests observe stable
bytes and deterministic lookup. The snapshot must enforce caller-selected entry,
per-entry byte, and aggregate-byte budgets. Physical byte sharing, parse caches,
and content fingerprints are provider optimizations and diagnostics; they do not
merge distinct logical resources.

A sealed snapshot owns immutable admitted resources; it does not imply that
every source is parsed into and retained as a complete tree before a batch
begins. The execution strategy may choose tree construction for the initial
engine. Any future forward-only or hybrid strategy must account for selective
materialization through explicit memory budgets and may not spill to disk
silently.

A closed snapshot cannot satisfy an unadmitted resource discovered dynamically
through `document()`, `unparsed-text()`, collections, includes/imports, or future
extensions. The engine reports an explicit missing/denied-resource condition.
An optional live resolver may be studied later, but must be an explicit
capability and cannot become ambient disk or network access.

The current private reference engine admits several bounded runtime forms. A
literal `document()` reference may be resolved against the stylesheet's
absolute logical identity. XSLT 1.0 `xsl:copy-of` may also obtain one or more
references from a typed source location path and resolve each value relative
to that source node's logical identity. One scalar invocation variable may
provide the lexical first argument while retaining the same explicit base and
sealed-snapshot authority rules. Finally, a literal, variable, or source-derived
first argument may use the first node selected by one typed source location
path as its explicit base identity, or may use the document node prepared from
one literal `document()` reference as that explicit base. All forms look up only resources
in the transform set's sealed snapshot. Parsed XDM documents and opaque identities
belong to the invocation; repeated resolved documents reuse and deduplicate by
that identity. XSLT 1.0 `xsl:copy-of` also admits exactly one nested
`document()` layer whose inner reference is literal or source-derived and whose
typed inner result nodes retain their own logical base identities for the outer
resolution. This does not admit general computed expressions, non-atomic
variable arguments, general or
deeper `document()` arguments, fragments, live acquisition, cross-invocation
caching, or a public resolver contract; those remain governed by AR-0014.

Under ADR-0005, a transform set contains only independently executable requests.
Submission, start, execution, and completion order have no semantic meaning;
results correlate by logical request/result identity. One request cannot observe
a sibling result, and producing a result does not mutate or admit a resource.
The host sequences dependent stages and explicitly admits selected prior results
into a later snapshot. Failure collection versus fail-fast behavior,
cancellation, concurrency limits, result retention, and executor mechanics
remain open. Single-transform convenience is semantically a batch of one over
the same resource, compilation, runtime, diagnostic, and result boundaries.

### Diagnostics

Diagnostics cross every layer. They will distinguish phase, stable identity or
standards code where applicable, severity, primary source location, related
locations, and contextual details. Human formatting is an adapter over the
structured form. Lowering and optimization must retain enough provenance to
associate diagnostics with relevant stylesheet, source-document, and
host/resource locations. One event may use one as its primary location and the
others as related locations.

Boundary-facing failures should eventually preserve a stable machine identity,
a small policy category, a human-readable message, structured details, and an
underlying cause where one exists. The concrete vocabulary must be derived from
implemented failure owners rather than declared speculatively. Local modules
may retain focused error types; a single repository-wide mega-enum is not a
goal.

A reportable semantic outcome is not necessarily an operation failure. A
compilation that can reliably report unsupported syntax, or a batch that can
return independently classified request results, should preserve those
findings in its structured result where the public contract permits. Failure to
parse enough input to produce a trustworthy result, denied resource authority,
budget exhaustion, host cancellation, and internal invariant failure remain
distinguishable boundary failures. Presentation adapters must not recover this
meaning by parsing display strings.

Shared source preparation preserves XML structural-limit failures separately
from malformed XML, including their logical resource identity and original-byte
span. The private workbench projects recognized depth/event/DTD structural limits
as `FXRS0006 / limit`, consistent with stylesheet structural-limit projection;
malformed-source XML remains `FXXM0002 / invalid`. Cooperative cancellation and
charged budget exhaustion retain precedence and their existing `FXCT0001` and
`FXCT0002` identities. This classification does not enable DTDs, select a prepared
capacity policy or stabilize the workbench's binding/wire representation.

### Observability

Observability means that a host can understand engine work without parsing
human diagnostic strings or relying on global hooks. Candidate events and
measurements include compilation and evaluation timing, resource resolution,
template invocation, expression evaluation, message/diagnostic emission, and
budget consumption.

The event vocabulary, cost model, and public interface remain open. Any design
must be opt-in or explicitly supplied, bounded where necessary, and unable to
change template selection, evaluation order where observable, results, or error
semantics.

Hosts also need read-only inspection and explainability without depending on
private engine representation. Candidate semantic snapshots include admitted
resource identities and sizes, the selected standards profile, compiled
stylesheet dependencies, static diagnostics, capability requirements, and
bounded execution summaries. Such a surface must describe supported meaning,
not stabilize a parser AST, arena index, optimizer IR, cache layout, or internal
module boundary. Exact fields and compatibility rules remain open until an
implemented slice and a real consumer exercise them.

## 3. Security and resource policy

XML and XSLT process attacker-controlled recursive structures, names, strings,
regular expressions, URIs, and imported resources. Resource exhaustion and
authority escalation are design inputs, not later hardening tasks.

Capabilities and authority determine what a transform may access:

- document, include, import, collection, and unparsed-text resolution;
- external entities and DTD processing;
- extension functions and any host objects they can access;
- diagnostic access to source text, URIs, and host paths.

Budgets and limits determine how much work it may perform:

- maximum bytes, depth, nodes, sequence growth, recursion, output, and elapsed
  work where enforceable;
- cancellation and host termination signals;
- storage retained by diagnostics, messages, tracing, and result construction.

No resolver should be interpreted as permission to use an ambient default.
Authority failures and budget exhaustion are distinct diagnostic conditions.
Whether each limit is a deterministic semantic counter, a best-effort host
safeguard, or both remains an explicit open decision.

Execution supervision cannot substitute for those local checks. An in-process
dispatcher may coordinate cooperative cancellation and bounded work but cannot
safely terminate and repair an arbitrary Rust thread. Any hard-termination
guarantee requires a discardable process or stronger isolation boundary; the
mode and evidence are tracked by AR-0010.

## 4. Public boundary

The public API remains intentionally empty during M0. The first API must be
shaped by an executable vertical slice and should make these phases visible:

1. create or supply explicit host policy;
2. compile a stylesheet and receive structured diagnostics;
3. reuse the compiled stylesheet with source input and parameters;
4. receive a semantic result plus messages or diagnostics without hidden side
   channels;
5. serialize or otherwise consume that result through an explicit boundary.

Sync versus async execution, input/output ownership, and compiled artifact
thread-safety are open decisions. Thread-safety, reentrancy, and concurrent use
must account for both compiled state and supplied host capabilities; a
thread-safe compiled representation does not make a resolver, message sink, or
output sink thread-safe automatically.

The engine boundary must be usable from Rust without an interop tax. Host
adapters may expose a narrower representation appropriate to their runtime, but
must preserve compiled-stylesheet reuse, explicit ownership, cancellation,
structured failures, and bounded resource access. ASP.NET integration must be
validated from managed caller to completed result rather than inferred from a
Rust-only benchmark.

An ASP.NET host should be able to create or replace a resource snapshot and
compiled stylesheet set outside the per-request hot path, then execute isolated
dynamic contexts concurrently when the accepted concurrency contract permits.

## 5. Verification

The normative testing tiers are defined in
[Testing Strategy](../testing-strategy.md). Passing selected corpus cases proves
only those cases under the recorded environment. Conformance reports must expose
selection and exclusion policy rather than collapsing results into an
unqualified percentage.

ADR-0006 requires suite-native case identity, an explainable disposition for
every discovered case, separate selection and execution outcomes, and conserved
denominators across filtering, sharding, interruption, retry, and merging. It
does not select a ledger schema or storage format, or wording for a published
conformance claim. ADR-0007 selects the staged modern reference editions and
widening discipline without claiming broad conformance.

## 6. Performance

The name FastXSLT is an objective, not evidence. Performance claims require a
named workload, baseline, hardware/software environment, measurement method,
and correctness gate. Optimize measured costs only after the semantic reference
path is observable. Unsafe code remains forbidden unless a later ADR supplies
invariants, evidence, and focused verification. ADR-0008 admits only the
workbench-native .NET boundary's export and bounded buffer-copy surface; it does
not admit unsafe engine semantics or hot-path optimization.
ADR-0015 adds only four read-only scalar registry-pressure observations to that
unpublished surface. They expose counts and exact outcome bytes without
exporting handles, maps, layouts, prepared-engine estimates, or mutation.

ADR-0016 establishes the default that FastXSLT owns semantics, accounting, and
enforcement while hosts own environment-dependent operational numbers. Fixed
standard semantics, safety invariants, ABI constraints, and representation
ceilings remain engine-owned and cannot be weakened by configuration.

As its first concrete application, ADR-0016 requires the native adapter to use
one explicit host-configured,
process-wide admission policy before producing handles. Separate engine,
control, and outcome counts compose with exact aggregate outcome bytes, private
known prepared-engine capacity, and aggregate accounted bytes. Configuration is
immutable for the process, admission and charge release are atomic, and no live
handle is silently evicted. Quota exhaustion is a versioned tagged scalar that
requires no outcome slot. These limits bound FastXSLT-accounted retained
ownership; they are not a CLR, allocator, construction-peak, or whole-process
memory guarantee. Hard memory ceilings and abandonment reclamation require an
externally limited isolated worker.

ADR-0003 defines the exception policy: tests are necessary but cannot prove an
unsafe invariant. Any first-party unsafe implementation requires its own narrow
ADR, a measured need that safe Rust cannot reasonably meet, a written safety
contract, minimized and reviewable surface, safe reference behavior whenever
practical, specialized verification appropriate to the risk, and explicit
removal criteria. ADR-0008, as narrowly extended by ADR-0015's scalar-only
observation exports and ADR-0016's scalar-only policy configuration and status
surface, is the only current exception.

For embedded consumers, measurements include parsing or marshaling, interop,
stylesheet lookup/compilation policy, execution, result transfer, diagnostics,
and serialization as applicable. A faster engine core does not establish a
faster application when boundary conversion dominates the request.

Memory-first execution is expected to reduce repeated filesystem and transfer
cost for reusable workloads, but that benefit must be measured separately from
OS page caching, XML parsing, stylesheet compilation, allocation, and output
cost. Reports must include preload time, warm and cold paths, retained and peak
memory, cache hit rates, and workload reuse.

Avoiding retained and repeated file access is also an operational requirement:
hosts must be able to replace or remove imported files without engine-held
handles or later path probes. This reduces exposure to file locking and
security-tool contention after admission, while making no claim that the host's
initial read or explicit output publication escapes operating-system scanning.

As the language surface widens, compilation should discover the semantic
features a stylesheet requires and select a reusable execution plan that avoids
per-node runtime feature branching for unrelated facilities. This preserves one
general semantic owner while allowing safe specialization. Any later unsafe
hot-path specialization remains a separate ADR-0003 exception with a safe
reference and differential evidence; ADR-0008 authorizes only native FFI copies.

## 7. Open decisions

### M0/M1 architectural decisions

- XML parser and XDM physical representation.
- Intermediate representation shape and stability.
- Sync/async execution, input/output ownership, and initial public boundary.
- Transformation result model, serialization ownership, and comparison rules.
- Resource capability, cancellation, and deterministic/best-effort limit model.
  Resource reference/base semantics, catalogs, dependency closure, live
  authority composition, and resolution-budget ownership are tracked by
  AR-0014; the private exact snapshot resolver does not settle them.
- Thread-safety, reentrancy, and concurrent execution semantics for compiled
  artifacts and host capabilities.
- Initial observability events, cost constraints, and host boundary.
- Structured error/outcome categories and the read-only semantic inspection
  boundary, tracked by AR-0004 and AR-0005.
- Compatibility domains, version identifiers, and whether FastXSLT ever admits
  persisted compiled artifacts, tracked by AR-0006.
- ASP.NET/.NET integration, deployment, ownership, cancellation, and artifact
  boundary, tracked by AR-0002.
- ADR-0002 fixes logical memory-resident resource admission and sealed snapshot
  authority. ADR-0005 fixes unordered independent execution and host-owned
  workflow ordering; transformation graphs are deferred. Exact public lifecycle
  shapes remain unstabilized, while prepared-input definition, retention, and
  cache lifecycle are tracked by AR-0009.
- Execution supervision, cooperative cancellation/deadline observation, panic
  containment, worker health, and the process boundary required for hard
  termination, tracked by AR-0010.
- Attempt identity, ambiguous worker-loss provenance, and the bounded
  observations needed for host-owned retry or quarantine, tracked by AR-0018.

### Deferred capability decisions

- `no_std` and CLI requirements.
- ADR-0020 fixes `wasm32-unknown-unknown` as an official build target using the
  shared safe engine and presealed memory-resident boundary. Stable browser,
  JavaScript, WASI, component-model, packaging, concurrency, interruption, and
  operational profiles remain deferred.
- Streaming and incremental execution, including any XSLT streaming-conformance
  claim, tracked as architectural optionality by AR-0007.
- Schema awareness and typed values beyond the initial profile.
- Packages, extension functions, and alternate execution backends.

## 8. Architecture decision policy

Decisions intentionally left open by this document must not be resolved
implicitly through implementation. Material choices affecting semantic
ownership, public boundaries, security authority, concurrency guarantees,
replaceability, or conformance claims require an Architectural Review and an
accepted ADR before they become project contracts.

A private experiment may test an alternative when its scope and reversibility
are explicit. It does not acquire architectural authority merely because it
compiles, performs well, or is convenient to reuse.

The private XSLT 1.0 compatibility implementation may select nodes from an
admitted stylesheet document through one typed path ending in an expanded
attribute-equals-variable predicate. A principal-source node variable is
converted while its owning source is still active; only the scalar comparison
value crosses into stylesheet-document evaluation. This does not admit raw
cross-document node identities, ambient acquisition, or a general public
multi-document expression contract.

Scalar XSLT 1.0 value output may also use a literal `document()` path ending
in the bounded `[@candidate=current()/@outer]` filter. Both attribute names are
resolved in the consuming instruction's static namespace context. The outer
attribute is converted to an optional string while its source owns the focus;
the existing typed path then runs only in the sealed lookup document. Missing
attributes remain empty node sets rather than empty strings, and value output
uses the first matching node in document order. Attribute traversal and string
conversion are charged to the invocation. Temporary focus, broader predicate
composition, general cross-document value identity and live acquisition are
not implied by this private scalar lookup.

A literal-document `xsl:for-each` may similarly derive an invocation-owned
detached view of local principal-source node variables before changing source
documents. The view retains ordered string values and cardinality for bounded
XSLT 1.0 scalar conversion, boolean, count, comparison, and `key()` lookup
semantics; it does not retain portable node identity. Navigation and
identity-sensitive operations still require nodes owned by the active
document. Global source-node bindings and source-node parameters remain
rejected at this boundary.

The private XSLT 1.0 output-declaration recovery path may defer rejection of a
namespace-qualified extension output method only when a later unnamed
declaration in the same stylesheet module selects a supported standard method.
The complete merge must leave a standard effective method. This rule does not
admit extension serialization, local-name aliases for extension methods, or
the same recovery for modern stylesheet versions.
