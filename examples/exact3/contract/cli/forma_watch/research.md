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
known observes a matching fingerprint. The session fixture still has
Rust channels and an interner. A scan of failed keys can become linear.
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
values. The full parser, structured debug quoting and non-value design
fields are still Rust. A private index is valid only with its original
name data. The adapter must discard it after a refused construction.

[observed] Fingerprints use a stack and canonical directory set, a 50-byte
stamp buffer, and a heap sort on line ordinals. Raw path component bytes
are checked before display. The max nanosecond stamp exceeds u64 and
uses seconds followed by a zero-padded fractional part. The Rust fixture
tests directory cycles, duplicate roots and files named with newlines.
The adapter still interns paths and accumulates lines. Its path search
can be quadratic. The comparison does not establish a performance win.

[observed] The integration build joins the published packet, operation
and request modules from forma_edit, using its window helper and adapter.
Those sources belong to their producer. No K parser or complete graph
has been copied into this group. Tests that need those results consume
the existing Rust producers as stand-ins.

## Evidence limits and next comparison

[observed] The scalar capacity guard accepts 4294967295 and rejects
4294967296 without making a 4 GiB allocation. The joined native library
kept 387 runtime checks before and after extraction. The approval count
fell by three as the total site count fell by three. A replay initially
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

[observed] The separate early-return controls check for a completed
native call even when Rust returns the same scalar. Returning a computed
Rust answer *after* calling K could still evade that instrument. The
independent Rust vectors and source mutation runs check the algorithms.
The integration trials establish no replacement of an entire Rust file.
The brief's rule against modifying other groups rules out changing the
calling server to adopt the new session storage in this lane.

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
The missing components are producers and host integration. A new syntax
proposal would not supply the graph or a complete plan. No sub-RFC.
This is the author's assessment. The brief excluded agents, reviewers
and remote commands. Astra 6.3, Fable and Neon seats remain open.
