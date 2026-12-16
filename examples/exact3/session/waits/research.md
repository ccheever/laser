# Session wait findings

## What moved

K owns revision comparison including hostless wording, exact JSON truth
recognition and last-value diagnostics. A successful wait still reports
the presented counter, even when applied is newer. A missed comparison
retains both operands. K constructs the admission probe before it accepts
a Contract syntax projection. A comparison uses the last operator at
minimum depth. Removing one pair of enclosing parentheses at a time
keeps the original byte offsets, including non-ASCII text.

K builds a sorted unique set of observed slots. It validates every root
before visiting dependencies in reverse order. It reads a one-load alias
inline, queues each transitive derive once and refuses resource and
mutation loads with the underlying name. The work list, insertion
indices and visited set use K arenas. Sorted insertion can move a
quadratic number of indices for descending names. No timing claim covers
that path. Unlike a tree this representation needs no node allocator.

K maps each unowned slot to its first matching answer and gives every
derive a fresh unsettled bit. Every read gets a new scope. The K schedule
puts decoding before lowering, lowering before routes and routes before
ordered execution. Missing derived code is reported only when requested.
An error drops the candidate answer. No session checkpoint can change
through this interface.

## Dependencies and remaining Rust

sources.order gives the exact join. Base snapshot 007 supplies UTF-8,
Unicode whitespace, search, byte comparison, number output, JSON and
digest primitives. The vendored num, Contract syntax raw lexer, Plan
reader and instruction helpers, Plan observation codec and schema are
unchanged copies. The join normalizes indentation, removes resolved
imports and hides dependency ABI annotations. Plan, core-route and core-eval
use separate native libraries. The compiler builds all four archives
without a Rust checkout. vendor/image preserves 49 published files
from plan plus a local join order. vendor/route preserves 15 files from
engine/core-route. Both use the same snapshot as the other dependencies.
The Plan join selects transitive declarations needed by the two codec
entries and prefixes five overlapping helper names. The route join uses
the location dependency already present in core-eval. Only scratch
sources change. Private helpers still need joining. The wait snapshot
uses the shared SesRequest, SesCompletion and SesObservation layouts.
Compiler 3214567e lets the adapter lend a single generated SesWaitDraft
row containing two shared SesSpan fields and the number of declarations.
The probe must finish before the application parse. Invalid declarations
in a probe take precedence over a malformed application, while invalid
file bytes take precedence over both.

The caller supplies operator tags and the component line numbers in
source order. K selects the probe operator and the second component
line. It sizes the string table and writes the name bytes and offsets
only after successful text generation. The adapter passes the resulting
table directly to the path walk and the final freeze. K now also looks
up the type kind in the derive projection. This removes intermediate
Rust strings, at the cost of projecting all the type kinds and lines.
This path has no timing measurement.

K retains the emitted SesRequest in one borrowed row. It checks the
operation, session, epoch, serial, resource, payload, byte count,
capacity, status and UTF-8 before using a snapshot. A stale completion leaves the genuine request pending.
A matching failure closes the ticket. The host calls std::fs::read and supplies the operating system
error payload. K checks the raw bytes and emits the same UTF-8 refusal
as Rust read_to_string. The remaining gap in condition.rs is the
Contract frontend. K works with the component and expression metadata
projected from that frontend, and freezes the successful Plan, schema,
paths, names and expression into one byte region. Until retains the
published contents at the public Rust boundary.

K encodes and decodes wait Plans. The original Rust codec remains
available for the control and for other users of exact-plan. K builds
the route index and resolves redirects. Sparse K slot and derive maps
point into dense borrowed carrier pools. Unit needs a single shared
value, and an unavailable executable has no row in the step pool. The
adapter lends typed values, maps statuses to Rust variants and drops
the pools at return. It cannot decide which slots to read or which
derive to execute. The bridge still has appreciable copying and
conversion cost. Only the wait group is covered by this ownership
assessment. See [the blockers](BLOCKERS.md).

## Evidence and limits

The linked harness exposes the original private admission switch in
scratch. It compares 106 recorded cases to both APIs. The 18 presentation
answers also come from the original function. The comparisons include
ordering, failure strings, slot paths, compiled names and kind, schema,
typed rows and cursor counts. All 14 successful admission images are
compared byte for byte with their length prefixes. The native harness
runs the compiler, codec and evaluator. The three K test arms and wasm
exercise the boundary projections. The full compiler and very large
cursor cases require the native tests.

The 124 recorded vectors and 28 private checks passed on native O3,
the ASan and UBSan build, Pilot and wasm32. No test exhausted fuel.
On 3214567e Lean approved 1,565 of 2,519 library sites and 3,871 of
4,842 suite sites. BLOCKERS.md accounts for the change in access checks
after moving the read ticket into a typed record.
The evaluator had 2,445 approvals and 1,554 residual
sites, core-route 3,624 and 591, the codec 1,359 and 657.
All residual checks remain enabled.

The silent-result audit found one dynamic needle in the implementation.
The equal-length guard and checked string offsets precede eq_at. The
needle test distinguishes two equal-sized names in separate slices.
The four joins have no undeclared or duplicated definitions. There is
no Slice[i64] or f32 arithmetic in the five group files. The portable
suite runs with a 1 MiB wasm stack and uses internal arenas for graph
walks. The adapter uses no serde derives to process waits.

Native generator seeds 41–44 and 0x5eed cover expression nesting, quoted operators,
invalid UTF-8, numeric records, list limits, missing or duplicate names,
bad offsets, every instruction tag, truncated bytecode and altered Plan
images. Each comparison runs at least one million inputs. The raw source
check uses Read::read_to_string and the augmentation comparison
uses the original condition.rs insertion code over seven parsed apps.
The generator compares the complete declaration bytes, name offsets
and strings, including collisions, CRLF and non-ASCII text. Eight
filesystem refusals separately exercise the public compile entry.
The bytecode test adds six number instructions with both zero signs,
both infinities, a NaN and a subnormal. A decoded instruction
compares its offset, operation, integer operands and f64 bits, with NaN
compared by class. A failed cursor must stop at the same offset. Plan
damage rotates through four compiled images and an empty builder image.
It exercises byte errors and re-encoding of accepted variants.

A second workload invokes both public observation entries on the
same seeded inputs, including changed Plan bytes, repeated roots,
missing or repeated paths, extra values, malformed JSON, mutation reads
and valid ordered results. The reference executable uses the original
Plan and observation libraries, including the Rust decoder. The adapted
one uses K. One million names are also looked up via the actual private
Rust derive helper and the K name table. The separate corruption loop
checks private table invariants only. This does not test arbitrary
malformed Contract programs.

The adapter bypass gate compiles a separate copy with a selectable
early return. All nine switches change the answer. Replacing an entry
with the original Rust changes no printed answers. A counter after each
successful K call in the generated bindings detects the missing work.
The check requires that change for each individual replacement and for
the paired paths and observed replacement. A second joint replacement
also bypasses the direct table entry used by compilation. A separate
control changes successful K results at the generated ABI boundary
for each entry. The check compares the public output against the
original answers and then deliberately drops the altered result and
returns the original Rust answer. The second trial demonstrates how
a call counter alone can miss this substitution.

The first fault
samples missed short-buffer behavior, independent invalid UTF-8 inputs,
alias resolution and forbidden loads. Private checks now cover those
cases. On Update 7 the first compile sweep accepted an altered comparison
operator check, a removed string kind and a missing declaration count
guard. Punctuation neighbours, the exact string refusal and a u32::MAX
count now catch all three. Three equivalent edits are explained in
[mutation-survivors.tsv](mutation-survivors.tsv). Each file gets a
sample of at most 40 changes. The two external audits also have
targeted replays. The results only cover the changes actually tried.

## Authoring and performance

Two nested loops over three mutable arenas failed the Lean cutpoint
check. Splitting root initialization, the single-body walk and final
publication gives each loop one responsibility. The group uses
fixed-width counters and reports required byte lengths on short output.
Nested scratch paths exceeded the Linux Unix-domain socket limit. Keeping
test fixtures under a short private temporary root restored those cases.

The paired workload compares 20,000 complete diagnostics per batch
after checking each Rust and K result. Across nine pairs the median
was 7.193 ms Rust and 8.062 ms K including its typed adapter. This is
a regression on a busy shared host. Rust requested 3,680,000 bytes
in 30,000 allocations per batch. The K path requested 3,826,688 bytes
in 24,948 allocations, including retries after a 128-byte first loan.
The measured K function uses stack and borrowed output. Rust's global
allocator counts those host buffers. These are cumulative allocation
requests. They do not measure peak memory or resident size.
