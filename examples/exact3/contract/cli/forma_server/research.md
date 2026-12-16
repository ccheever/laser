# Forma server port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler
**Author:** Codex
**Date:** 2026-12-15

## Method

The primary section workload frames a short JSON transaction from a
fresh cursor and returns owned bytes. Both implementations allocate
and validate the bytes and consumed position on each iteration. Run
20,000 calls per arm, alternate first arm, keep the first pair for
warmup and report the median and range of paired ratios for the
other eleven. Compare a second Rust run for noise. Include returned
capacity and persistent cursor size. This measures the shipping reader
against K plus its Rust loan adapter. A win would also require the
integrated CLI and all primary workloads to beat noise with matching
ownership. Keep shipping Rust pending those measurements.

The section follows LLP 0041, Parallel handoff, and LLP 0041.004,
Conversions. The fast path uses u32 slice offsets. Streaming avoids
computing the sum of two unbounded byte counts. The branch on capacity
keeps retry explicit as in LLP 0037, Where writing the port took attention.

## Line reader

[observed] All 69 Rust vectors agreed on three arms. Lean approved 11/20
sites and retained nine dynamic checks. The first harness generated negative
EOF consumption for short final chunks. Capping the generator's offset at
the actual input length fixed the rejected tests without changing the oracle.
The 101-byte transaction retained 101 bytes in Rust and 102 plus 12 bytes of
cursor in the adapter. The median paired K/Rust ratio was 1.99
(range 1.50 to 4.47, see samples.txt). The second Rust arm also varied.
The adapter repeats the scan on growth, a possible contributor. No language
change follows from that additional work. Consider pre-lending space at
the integration optimization pass. No independent reviews were run under
the lane restriction. Astra, Fable and Neon seats remain open.

## Commands and protocol

[observed] The pinned CLI accepted EXACT_ROOT pointing at the isolated
reference tree. Without it the CLI exited 2 before Forma dispatch. The
harness links the original contract rlib, executes that binary, and
extracts read_line, digest and marks_only unchanged because they live in
private binary modules. Base snapshot 007 supplies UTF-8, SHA-256 and
JSON. The emitter contributes packed strings, JSON writers, command
entry points and the marks-only predicate. Stage those files only once
when joining the groups. The scalar protocol tag and fixed output loans
need no shared record changes.

[inferred] The two-word command result avoids constructing the rest
vector. The adapter still converts argv to the emitter's format. K can
scan UTF-8 and all JSON tokens to choose a method. The Rust Value consumers
still deserialize the same bytes to read method-specific fields and report
serde diagnostics. This double parse is a likely regression. The cost
has not been isolated. Keep that boundary experimental.

## Staging and recovery

[observed] The joined build approved 982 of 1,518 sites. All 173 reference
vectors and five private tests passed native, sanitizers and Pilot. They
include 32 seeded combinations of edits, seen and required revisions.
The Rust harness uses the original stale expression and the BTreeMap's
iteration order. Three JSON journal vectors include empty and multiple
rows, quotes, a newline and multibyte text. A later Wasm run passed the
additional private tests for a total of 211, including 27 commit paths.
A second Wasm replay limited to the journal passed 32 tests. The first
adapter with K journal decisions passed all 79 assigned cases. The
overlay deletes the original commit and complete_or_exit bodies. It
also replaces the original recovery classification. No real crash is
induced outside a test's private app.

[observed] The state machine uses 32 bytes of ticket storage per write.
K uses initialized buffers for ordered output. A full inverse queue
uses 2,048 bytes plus Rust's retained issued records. Count and payload
storage still depend on the Rust server. SVG sorting inserts IDs into
the output prefix and takes quadratic moves for reverse order. The
packed comparator is lexical on OS bytes. Rust Path ordering normalizes
components, so paths with equivalent but differently spelled components
need further comparison. Required strings are already ordered by the map
at the input boundary. K makes two separate stale passes to retain the
same repeated file in both passes. There is no per-request sort in K.

[inferred] A typed internal cursor may be more readable than a mutable
word array for commits. The shared records in PLAN.md already specify
tickets and replies. Trial conversion to that existing record once
the joined host owns outstanding request lifetimes. A new language
feature is unnecessary for this experiment. The write adapter still
combines some host operations, for example opening and syncing one
temporary file. Its holds, directory walk, error formatting and loader
are Rust. Do not replace shipping code based on these traces.

## Mutation findings

[observed] An initial sample rejected all 40 framing changes. The
command sample missed a last-path check and a redundant single-argument
import bound. An explicit early return and three flags without a path
now exercise those cases. An import with explicit null sources was
absent from the first request sample and is in the new vectors. The
initial scanner audit had to stop one nonterminating mutant. Those
results predate the final joined sources. They confer no rung on the
new build. Keep the source and vector hashes with each fresh sweep.
