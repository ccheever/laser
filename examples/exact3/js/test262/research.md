# Test262 port observations

## Path selection

The first operation borrows a UTF-8 path for one call and neither
allocates nor holds a filesystem handle. The Rust sample exercises both
the positive paths and fixture exclusions. The explicit cases cover
staging, suffix and prefix boundaries. Rust str arguments provide the
UTF-8 guarantee at this boundary. Lean leaves a runtime bounds check
on the staging comparison. No error is represented as an empty path.
The selector alone says nothing about ledger equality or VM execution.

## Dependencies

The exact-js-test262 manifest is independent of the parent workspace.
It uses Oxc for syntax and static reference information, ibex3 to
compile, verify and evaluate, and plan and js/value for the public
engine traits. None of those operations can be credited to a runner
that only invokes them. No reviewer was requested under the lane fence.

## Metadata

Base 007 text.lsrk supplies Unicode decoding and whitespace. Returning
triples avoids borrowed record fields. A short workspace asks for retry
and the caller ignores all unpublished rows. The adapter still formats
metadata errors and owns Vec capacity. The Rust oracle compares full
metadata on generated strings and on every readable fixture. The three
build replay uses smaller cases with exact byte comparisons. Concurrent
development runs once used different ABIs in a shared scratch tree
(E0425 missing t262_parse and t262_opens_strict). Give each invocation
a separate overlay and regenerate its bindings.

The nine pairs in oracle/baseline.txt cover 500 scans of all 536 paths.
Medians are 4.81 ms Rust and 52.16 ms K with one ABI crossing per path.
Repeat Rust ranges from 1.77 to 63.75 ms. Peak combined process RSS was
2,670,592 bytes. Heavy scheduling noise and combined RSS prevent an
isolated memory or speed conclusion. Keep Rust in production.

## Judging a run

K now carries the run mask, early error ownership boundary, harness
marker and async failure priority, builtin call cutoff, exact failure
text and first nonpassing state. The real sample includes a refused
builtin during harness loading. Keeping both the log and byte offset
lets the judge distinguish this from the same call in a test. A matrix
of 528 observations compares the complete State with Rust. The replay
selects 249 of these across three builds. The Rust overlay retains
engine calls, profile scans, assembled program storage and file reads.
The first attempt to build the matrix omitted judgments.rs from the
scratch example. Adding the helper to the copy fixed the build.

## Suite

SHA-256 and lower-case hex come from unchanged base 007 digest and
codec modules. The join expands tabs to two spaces because the compiler
rejects mixed indentation at the file boundary. The two pin tests run
through K hashing and equality on actual changed trees. The adapter
still walks and sorts those trees and follows Git references. One
million generated path/specifier pairs and sample-filter lines compare
against Rust. The first development harness used an invalid Rust range
arm (0..=>). Spacing the arrow fixed the compilation error. An early
mutation driver had a NameError on focus before any test executed.

## Reporting

K sorts indices with an in-place heap before hashing passing names.
Empty sets, duplicates, dangling quotes, 140 scalar truncation and
all seven states have Rust answers. Table rounding inspects binary64
bits to avoid rounding twice at half tenths. Rust still owns BTreeMap
entries and their lifetimes, outer loops, area aggregation and the
actual sort calling the K rank comparator. The native comparison
checks both tables and ledger differences as a stream grows to 512
items. All four unmodified integration binaries pass. The initial
as_f64 spelling failed LSR0102, so the code widens high and low u32
words separately before adding.

## Worker messages and metadata diagnostics

K owns tab framing, payload flattening, wrong-worker refusal, Unicode
debug escaping, metadata error bytes, command choice and the worker
action after receive. Rust still owns the child, pipes, timeout, task
assignment and report driver. The committed Unicode range boundaries
are regenerated from the pinned rustc Debug implementation over every
scalar and checked before native comparison. The replay tests were
also executed in Node on a freestanding Wasm build. Generated bindings
are the only module that allows unsafe code in the scratch library.

## Engine

Both profiles come from K at runtime, including all 44 ES2024 exclusions.
The Rust projection holds immutable text and static slices because the
trait demands static lifetimes. K selects ESM versus JSON, graph membership,
refusal category, limit precedence and unit order. The Rust host still
contains real code for Oxc, ibex compilation, module graph storage, JS
values, promise probes and exception introspection. These are partial rows.
The existing Exact3 js/ibex carrier does not implement Oxc or ibex-vm.
This runner passes Shape and Value through the trait and borrows the
returned log. It makes no independent K claim on either dependency.

## Engine requests and CLI entry

The K program builder decides which harness file comes next, which
directive and marker to emit, and where the test starts. The realm
state machine requests the run, optional image round trips, task, log
and failure handling in order. The generated bindings pass slices and
scalar tags, so shared record imports do not improve this boundary.
K decides the engine and command. Two Rust main functions forward to
the same adapter. These tests retain the full Rust engine.
