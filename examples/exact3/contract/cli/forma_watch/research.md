# Forma watch experiment under LLP 0042

**Type:** Research
**Status:** Draft
**Systems:** Language, Interop, Compiler
**Author:** Codex
**Date:** 2026-12-15

## Baseline rule

Before measuring, use 13 rotated Rust/K/Rust triples of 10,000 passes over
the nine row-name inputs. Compare the median paired elapsed nanoseconds
and range of ratios with the repeat Rust control. Include validation,
the generated native call and the same visible byte spans. Rust adapts
its original Vec of references to those spans. Both use a 128-word
destination. This measures the exported operation. It cannot decide
adoption, which also needs matched ownership, a direct shipping comparison,
integrated workloads and uncertainty under controlled load.

## Row references

[observed] The nine fixed cases plus malformed and short output checks
pass all arms. See evidence.json. The scanner holds offsets into the
loan, allocates no heap and requests 512 bytes of backing in the harness.
Rust additionally allocates its reference vector and the conversion
vector. Snapshot 007 supplies UTF-8 validation. A lexical guard before
reading the previous byte avoids a second cursor. The Rust implementation
includes a trailing hyphen despite the comment about the lexer.
[observed] Initial scanner medians were 4.556 ms Rust, 6.174 ms K and
4.495 ms control. Paired K/Rust median 1.355, range 0.258 to 2.918.
The [triples](oracle/bench.tsv) show scheduling noise. Validation and
the call boundary need separate profiles before optimizing.

## Checker

[observed] A zeroed loan uses 788 bytes plus eight bytes per key. K
chooses growth before mutation, evictions, pin lists and requests.
The deterministic Rust channel harness runs the original methods on
160 events. The job comparison uses whole-job identity, while completed
results use key and fingerprint. The worker can report an older failure
after the newest send. A success alone cannot clear that failure until
known observes a matching fingerprint. A second fixture compares both private
Checker implementations on a million events using equivalent connected
channels and seeded OS path spellings. Rust supplies the channel ends.
K stores the job, key and print bytes and moves each surviving range
at most once per compaction. The pool header is 12 bytes. Its dense
rows use 12 bytes each plus 32 bytes of table backing per reserved row
before saturation, plus the byte pool. At 16 rows the allocation policy
reserves 704 bytes for rows and buckets. Temporary job argument bytes,
zeroed spare capacity and the worker copy are additional. A scan of failed keys can become linear.
The original hash map may be much cheaper in a long broken session.

## Walk and scrub

[observed] File equality splits into target, stamp and digest stages. The
host retains the original paths and performs filesystem effects. K asks
for a digest only on the same identity, retains a changed stamp with
equal bytes and rejects retargets. Snapshot 007 supplies SHA-256.
The synchronous edit loans hold no worker pointers. The group imports
CliWalk and CliBase from the shared schema. A concatenated build needs
imports first, so the head file imports the whole group's dependencies.
The scrub consumer uses interned pairs and status 0 absent, 1 parsed,
2 invalid. A missing design side and a failed parse dispatch differently.
No syntax change is needed for these loops. The scratch adapter still
materializes Rust requests, leases and diagnostics. A linear lookup per
claim or removed token may lose to ordered map lookup.

## Retention and fingerprints

[observed] K folds ASCII and the -exact- prefix for lookup but returns
the original ranges in order. The index costs 16 bytes per name plus
eight bytes and the concatenated spelling bytes. The classifier parses
number syntax without evaluating a float. The native harness compares
formatted keys with the original Rust closures on one million seeded
values. The parser is still Rust. K writes names,
options, condition lists, axes, dials, exports and non-value parameters.
K's quoting uses the kernel style interval table. The native differential
compares the output for every Unicode scalar with Rust Debug. Staging
needs eight bytes per field and its UTF-8 bytes, four bytes per scratch
reference word and a separate output loan. These are storage formulas.
They do not include allocator rounding or measure peak RSS. A private index is valid only with its original
name data. The adapter must discard it after a refused construction.

[observed] Fingerprints use a stack and canonical directory set, a 50-byte
stamp buffer, and a heap sort on line ordinals. Raw path component bytes
are checked before display. The max nanosecond stamp exceeds u64 and
uses seconds followed by a zero-padded fractional part. The Rust fixture
tests directory cycles, duplicate roots and files named with newlines.
The adapter collects observations and lends K the
path bytes. K assigns path IDs and orders lines. The checker worker and
the top-level directory reads are still Rust. A scan of visited IDs
can remain quadratic. The comparison does not establish a performance win.

[observed] The integration build joins the published packet, operation
and request modules from forma_edit, using its window helper and adapter.
Those sources belong to their producer. No K parser or complete graph
has been copied into this group. Tests that need those results consume
the existing Rust producers as stand-ins.

## Walk ordering

[observed] Rust Path orders platform components. A byte sort of the
display string can change parent order and conflate invalid UTF-8.
The adapter enumerates OS components once. K uses a stable bottom-up
merge of ordinals over component tags and bytes, then optionally
removes adjacent equals. It handles a missing symlink target differently
from an empty target. The two index arrays take eight bytes per item.
The projection adds one u32 cut per item, two u32s per component or
terminator, eight bytes for initial offsets, and the input bytes.
A separate output loan holds the joined params key. Rust's original
sort may have lower costs on ordered directory lists.

## Evidence limits and next comparison

[observed] The scalar capacity guard accepts 4294967295 and rejects
4294967296 without making a 4 GiB allocation. The previous six-file
library had 387 residual runtime checks. See evidence.json for the
expanded build. A replay initially
timed out during a wider host stall. The updated build subsequently ran
the three arms and Wasm. See [current evidence](evidence.json) and
[earlier trials](oracle/initial-evidence.json). No large-allocation
test or chunked transport for inputs longer than a K slice was attempted.
The experimental native glue still relies on checked conversions and
unwraps and may fail on such inputs.

[observed] Extracting the original private Rust freshness method allowed
a product of ten filesystem transitions and 32 combinations of design,
manifest, once, module and base state. The 320 replay rows check whether a
new stamp was published even on subsequent invalidation. Eighteen separate
slot observations compare changed names, deletions, ordering and the
request to check every chain. The observation types control the outcomes
of host calls. They cannot prove the race behavior of a live filesystem.

[observed] The focused comparison covers the entire assigned Rust test
list and the nine private cases. The expanded adapter and original
program each passed that list. Full Contract had failures before the
adapter was installed. The original parser of Cargo output missed a
failure marked `- should panic`. The comparison now checks libtest's
totals per binary. The adapter's dependent links only the library. A
successful dependent run offers no evidence about the private worker.

[observed] The controls exercise every watch entry extracted from the
adapter. They require the original scalar and a call witness. The
perturbed native result must reach the binding consumer. A separate
variant returns Rust's fixed expected answer after the call and fails
that check. The per-case trace also requires every entry in the actual
binary. These controls cover the generated return boundary. They do not
prove all higher-level callers consume every byte or that the remaining
Rust producer logic can be replaced.

[observed] The private library tests do not all drive the watch binary.
Five supplementary cases extract fixture construction from the original
sources and compare file digests and retention keys, including both
sides of all six design edits. Running the Rust assertions separately
keeps the timing checks out of the instrumented probes. The comparison
does not establish K equivalence for the builds themselves.

[inferred] Profile the interner, scanning of pin lists, repeated graph
observations, and validating already-admitted row text individually.
Test a generation-bound UTF-8 view in the library before considering
new syntax. Keep the original scanner, matched adapted Rust and K in
the comparison, include peak live bytes and allocations, alternate
order, and repeat under lower load. Neither faster source authoring
nor noisy timing differences justify adoption.

## Language decision and review

[inferred] Keep K unchanged for this experiment. Scalars and slice loans
can express the cursor, authorization of a write and the pending job.
Shared record imports let both the scrub and checker paths use one pool.
The record-slice indexing and prefix issues in BLOCKERS.md need small
local expressions. No additional source-language feature was necessary.
The missing components are producers and host integration. A new syntax
proposal would not supply the graph or a complete plan. No sub-RFC.
This is the author's assessment. The brief excluded agents, reviewers
and remote commands. Astra 6.3, Fable and Neon seats remain open.
