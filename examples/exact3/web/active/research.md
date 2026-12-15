# Web active port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

## Reader input

The oracle links the original reader module against exact_markdown built from the
pinned sources. Twenty resize transitions check zero fill, preservation, shrinking
and the 16 KiB threshold. K keeps a logical length in caller storage. Rust grows
a thread-local Vec. The input byte loan ends at return. Neither the allocator nor
the final Wasm pointer interface is compared by this experiment. The boundary
mutation accepted 16383 but incorrectly rejected 16384 and failed replay.

The baseline workload will alternate optimized Rust prepare and K prepare over
the same sizes, check retained bytes and report all paired times and capacity.
Measure resizing only after warming both buffers. Shared host timings cannot
establish a shipping performance win.

## Reader ABI and parser

[observed] The vendored Markdown implementation matches the integrated
markdown directory byte for byte. The group uses the internal piece table
after styling and flattening. It encodes flags, weight, scale bits, length
and text directly. The C bridge owns instance storage and exposes pointers.
K clears regrowth and reports logical lengths. Invalid input has no visible
output. No caller slice survives a call. The Wasm adapter reserves 16 MiB of
word scratch, 128 KiB of output and 16 KiB of input. This is considerably
more committed address space than a small Rust Vec. No allocation parity
claim follows. The original resize-only observation above predates this ABI.

[observed] In [baseline.json](baseline.json) the median of eleven 14,000-call
batches is 378916 ns for optimized shipping Rust, 402750 ns for K and 388875 ns
for the repeated Rust control. The paired K minus Rust median is +23834 ns,
with a distribution-free interval from the second to tenth ordered difference
of -208334 to +278125 ns. The checksum touches the last byte, which is zero on
this sequence. Both implementations have 16384 writable bytes after warming.
No conclusion on integrated timing. Keep shipping Rust.

[inferred] The first optimization trial should size the word loan from actual
block and piece counts. A shared Markdown piece visitor could expose a stable
interface without a syntax change. A private joined table is workable today.
No language change proposed. The lane brief bars reviews, so Astra 6.3, Fable
and Neon remain open. These conclusions are the author's.

## Accounts and replies

[observed] The oracle adds one private test to a scratch copy, leaving
every original body intact. It compiles the account cookie fixture and
records the two states around lowering, including every source factory,
resource decoder and missing and duplicate template hooks. The same
activation can have a raw reply marker before sign-in is declared.
Check the marker even for that case. The original tests exercise the
page fence and malformed manifest paths. A caller supplies the Contract
web_auth and event_streams results, plan rows, quoted resource strings,
access facts and census expressions. K consumes these in order. A plan
delta stores cumulative ends and numeric IDs. Failed drafts are unpublished.
The adapter stores returned rows and converts immutable diagnostics to
the static Rust interface. A four-value length distinction is checked at
that boundary. The lib test and the three assigned binaries passed 4 and
15 cases respectively with the first adapter. This includes the ignored
fixture publisher, offline, with an example origin.

[observed] Joined event functions implement replace_once and hook errors.
The standalone compiler uses the same definitions from events. The base
snapshot owns Base64. A full browser reader module is a new build input
and will change the document bytes. Embedded module equivalence is
behavioral. A malformed activation can leave the Rust caller with some
replacements before refusal. The K writer obeys the web draft protocol
and leaves those changes unpublished. Keep that difference visible.

[inferred] Eleven ordered template edits can repeatedly copy the whole
account script. A single scan of known markers can change behavior if
a quoted value contains a later marker. A trial should separate the five
activation edits from the seven application substitutions, time exact
and short writes, and include a literal marker in the fixture. Keep the
language unchanged until those costs are isolated. No integrated parity
claim. The resize baseline does not measure template processing.

## Build and walk

[observed] WebRequest and WebCompletion cross the native file boundary
by import from types.lsrk. Only scalar and slice values cross the C ABI.
K sequences two directives and either two reference compiler invocations
or one K invocation. Host code resolves OS paths, spawns and returns status.
Reference mode reproduced both directives and the identical 174269-byte
Wasm file. The 219762-byte candidate contains the joined reader and its
dependency closure. The build uses 3 state words, 6 request and 7 reply
u64s and one disposable argument buffer. The larger Wasm artifact is a
size regression. No browser startup or integrated latency parity claim.

[observed] The plan decoder is the unchanged types, entry, reader, layout
and decode set shared with bindings. K marks a range on pop, preserving
root order and avoiding repeated work for shared derives. Operand sets
are sorted during insertion. Reachability expands the initializers of
seed slots too and removes the router last. A tight caller retries with
larger private stack and result loans. A raw instruction costs six u64s.
Two short arrays start at 16 extra code words and 64 output words.
The plan adapter currently marshals every resource at each visit. That
cost and linear scans of visited ranges can dominate a short expression.

[inferred] First measure retaining a per-generation packed graph, then
a range hash table if the remaining scan matters. No syntax change
needed to test either. Explicit completion matching and checked offsets
were straightforward. Multiple outstanding effects would benefit from
a typed owner API, but a new language construct is not justified here.

## Integrated reader measurement rule

Use the complete parse.tsv set, including the 16 KiB document and both
sides of the piece limit. Check every byte before timing. Warm each
module with four passes. Measure eleven alternating pairs of four passes,
including input copies, prepare, parse, size and a last-byte checksum,
plus a repeated Rust control. Report the median paired difference, its
second and tenth ordered samples, binary size and linear memory after
warmup. Both are size-optimized freestanding Wasm modules on the same
Node process. A positive or inconclusive difference retains Rust.
These numbers include the host boundary. Report reserved memory, not
peak resident usage or individual allocation traffic.

## Reader comparison

[observed] The [paired Wasm run](wasm-baseline.json) checks all 91
vectors before timing. The median K minus Rust difference was -250876 ns
per four passes, with ordered bounds -736000 to +727167 ns. That interval
does not resolve parity. K used 17170432 bytes of linear memory after
warmup against 1441792 for Rust. The K module measured 219850 bytes and
Rust 174269. The earlier size above came before extracting the forbidden
piece predicate. The unchanged parser's word scratch dominates the K
reservation. These are committed Wasm page counts visible to JavaScript.
They do not measure process RSS.

[inferred] Profile md_init, the style columns and md_flatten together.
A smaller fixed array would need an upper bound for every accepted
16 KiB input. Shrinking it on the observed corpus alone risks turning a
valid parse into a capacity refusal. Retain the current capacity and the
Rust implementation pending that study.

## Handler staging and publication

[observed] Input and output temporaries have different lifetimes. An
identity load does not force a snapshot of a subsequent expression. A
second write to a slot gives the earlier occurrence a suffixed name. K
takes one ID, one fact word and one dependency end per write, plus the
read IDs and guard facts. It publishes one choice word per write and
three decisions for guard, trap and snapshot staging. The adapter
retains the actual lowered expression and stage objects. Reusing the
same serializer for callbacks avoids a second ordering rule in the
host. A missing optional callback still contributes a body end.

[inferred] The nested read check and later-write lookup are quadratic
in many small writes. Benchmark a versioned slot map before changing
the representation. The principal ergonomic cost was the repeated
translation between Rust trees and flat K facts. An immutable expression
handle table would make a better experiment than a language change.
Pending that provider, retain the Rust object owner. No language change
or sub-RFC is proposed for this section.

The account microbenchmark compiles the original private account_script
and replace_once functions verbatim with rustc -O. It first compares
every output byte, then alternates eleven pairs of 1000 calls with a
repeat Rust control. The K writer borrows two 16 KiB buffers across the
batch. Rust allocates and drops its actual String results. The timings
include Rust allocation and the generated K ABI. They exclude the Rust
adapter's growing buffer retries. Report Rust final capacity separately
from K reserved capacity. Neither measures peak temporary allocation.

## Verification limits

[observed] Each target verifies the publication unit with 883 Lean
approvals and 295 residual checks. The reader has 1349 approvals and
1897 residual checks. Residual checks stay enabled. The seven-group join
uses the lead's assembler, including its handling of identical vendor
definitions. Its static check covers 143 source files. The resulting
unit does not supply an end-to-end page owner.

[observed] The three-arm publication run has 35 account and stream
answers, three action walks, four build payloads and 19 private tests.
The reader has 20 resize cases, 91 parse cases and an edge test. Its
optimized native comparison agreed on all one million generated inputs,
including 550073 accepted and 449927 refused. The generator favors short
fragments. It does not enumerate the maximum-size language. Node ran the
91 parser vectors and 83 publication calls on 42 vectors. One-byte-short
writes are checked separately in publication.mjs. No browser parity
claim follows from running Wasm under Node.

[observed] Fifteen manually selected faults failed a named test.
The separate [sample](sweep.tsv) ran kmutate with seed 1 and at most
eight faults on every owned production K file. Its final 72 changed
programs failed. Templates had no eligible mutations. Their three byte
strings are checked against the original JavaScript sources. During
development the suite accepted changes to stream names, request edits,
completion widths, page selection, event admission and router reads.
The added tests cover those particular misses. The sampled run is not
exhaustive. A changed template with correct anchors still needs browser
coverage for behavioral guarantees.

[observed] A failed focused adapter compile called len on plan::Timers.
The [compiler output](oracle/timer-adapter-failure.json) records both
failed targets. The forwarding code now counts selected timers through
the iterator. This change leaves K unchanged.

[inferred] Prefer short, independent fact queries in one generation and
a typed, reusable workspace for publication. Holding a read slice across
its next write raised the ownership check. Inlining the bounded loan made
its end unambiguous. Splitting the code-walk loop into visited and extend
helpers made its invariant tractable. The compiler also needed an explicit
return type and separate edit annotations. No proposed language change.
Astra 6.3, Fable and Neon did not review any section. The lane brief
prohibits outside review.

## Account script results

[observed] The [first run](publication-first.json) and
[repeat](publication-baseline.json) agree on the direction of each
difference. Times below are nanoseconds per 1000 calls. Bounds are the
second and tenth ordered paired differences from eleven alternating
pairs. They describe the local run on a shared host. The Rust control
is a second run of the same optimized reference in each pair.

| Script | Run | Rust median | K median | Rust control | Median K minus Rust | Bounds |
|---|---|---:|---:|---:|---:|---|
| Plain | First | 249167 | 186041 | 238708 | -63126 | -128916 to -19416 |
| Plain | Repeat | 252500 | 151042 | 238959 | -100083 | -144417 to -24000 |
| Paginated | First | 5003958 | 146725208 | 4995292 | +135613375 | +100816458 to +167450959 |
| Paginated | Repeat | 5749292 | 122470500 | 5868459 | +117086292 | +111024124 to +125689583 |

K reserves 32768 bytes across its two buffers. The Rust result capacities
were 13155 and 16312 bytes. The paginated Rust path also uses transient
strings. This experiment does not measure their peak. The plain path
benefits from reuse. The paginated K path still scans, verifies unique
markers and copies successive drafts. Profile the searches and byte copies
in the complete publisher before proposing an optimization. Keep Rust.

## Scope of the linked runs

The full integration and dependent logs were taken before the reader
predicate extraction and the added capture, staging, cold replay, stream
scheduling and provider calls. Their compiled K reader was 219762 bytes.
The later focused build uses the 219850-byte reader and the current
adapter. Each run uses an isolated publication directory. The original
reply mount test deliberately ignored in the ordinary suite runs under
the focused command with an example origin. Cargo and the browser
fixtures run with network access denied. The reference failure files
come from the lead's separate unmodified Rust runs. Matching test names
and panic sites is weaker than comparing every diagnostic byte and does
not confer rung 3.
