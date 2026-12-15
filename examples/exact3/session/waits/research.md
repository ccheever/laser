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

sources.order gives the exact join. Base snapshot 006 supplies UTF-8,
Unicode whitespace, search, byte comparison, number output, JSON and
digest primitives. The vendored num, Contract syntax raw lexer, Plan
reader and instruction helpers, Plan observation codec and schema are
unchanged copies. The join normalizes indentation, removes resolved
imports and hides dependency ABI annotations. The evaluator and its
redirect callback use separate native libraries. Their internal base
copies also match 006. No shared declaration changed. The scratch join
is still needed for private helpers and vendor internals. It reads no
Rust source to build K.

Local helpers implement counted UTF-8 writes, lexical depth and span
selection, name table indexing, set insertion and fresh read scheduling.
An app read is the only file operation. The host still reads and owns
the app buffer. A full Contract parse and compile_path_source with
native diagnostics are missing from the K dependency graph. The Rust
Plan codec supplies a typed Plan for both observation and the compiler.
The route and evaluator bridge still requires the concrete Rust Routes
layout. The resident retains Until and all backing values, Rc steps
and results. Failure unwinding and conversion of dependency errors into
Rust strings are adapter work. These are the reasons both production
rows remain partial. See [the blockers](BLOCKERS.md).

## Evidence and limits

The linked harness compiles the original modules with the private
admission switch exposed in scratch. It compares 106 recorded cases
to the original and the adapted API. The 18 presentation answers also
come from the original function. The comparisons include ordering,
failure strings, slot paths, compiled names and kind, schema, encoded
plan length, typed rows and examined byte counts. They do not compare
every encoded Plan byte. Rust assertions and fixtures stay intact.
The native harness includes the real compiler, codec and evaluator.
The three K test arms and wasm replay their boundary projections.
They check the individual decisions, name spans, typed decode outputs
and diagnostics. The complete compiler and engine are outside these
portable tests. The very large cursor limits run in native Cargo tests.

There are 124 vector cases and 11 additional private K checks. All 135
pass on native O3, ASan and UBSan, Pilot and wasm32. No test exhausted
fuel. Lean approved 1,516 of 2,439 library sites and 3,611 of 4,535
suite sites. Remaining checks run dynamically. The native K evaluator
had 2,442 approvals and 1,557 residual sites, the redirect module 2,217
approvals and 338 residual sites. A separate seeded native comparison
checks one million composed comparison expressions against Rust operands
and one million altered byte strings against Rust UTF-8 validation.
It covers quoting, nesting, Unicode, invalid input and missing operators.
It does not generate arbitrary malformed Plan containers or full apps.

The adapter bypass gate compiles a separate copy with a selectable
early return. All eight switches change the answer. The first fault
samples missed short-buffer behavior, independent invalid UTF-8 inputs,
alias resolution and forbidden loads. Private checks now cover those
cases. The remaining equivalent comparison is explained in
[mutation-survivors.tsv](mutation-survivors.tsv). Each sample has at
most 40 mutations per implementation file. This is a sample, with no
claim about all possible changes.

## Authoring and performance

Two nested loops over three mutable arenas failed the Lean cutpoint
check. Splitting root initialization, the single-body walk and final
publication gives each loop one responsibility. The group uses
fixed-width counters and reports required byte lengths on short output.
Nested scratch paths exceeded the Linux Unix-domain socket limit. Keeping
test fixtures under a short private temporary root restored those cases.

The paired workload compares 20,000 complete diagnostics per batch
after checking each Rust and K result. Across nine pairs the median
was 6.986 ms Rust and 10.536 ms K including its typed adapter. This is
a regression on a busy shared host. Rust requested 3,680,000 bytes
in 30,000 allocations per batch. The K path requested 3,826,688 bytes
in 24,948 allocations, including retries after a 128-byte first loan.
The measured K function uses stack and borrowed output. Rust's global
allocator counts those host buffers. These are cumulative allocation
requests, not peak memory or resident size.
