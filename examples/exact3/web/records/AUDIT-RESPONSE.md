# Records audit response

The [coverage table](coverage.csv) is limited to this group's seven
Rust files. The audit ran on Update 4. The rerun uses the compiler
selected by the environment in [evidence.json](evidence.json). All
seven vendored base files matched snapshot 006 before the repair.
No table or K source is generated from Rust during a K build.

## F1 · Trailing path components

Commit 99eefb2de added 33 vectors harvested from the pinned Rust
implementation. Against the previous K code, 284 of 306 tests passed
and 22 failed. In particular, `compiler_edge_53` produced `sub/` for
`app/sub/` where Rust returned `sub`.

Commit 6a911c971 added `web_records_path_end` in [names.lsrk](names.lsrk).
K now selects both ends of a matched prefix remainder, retaining interior
spelling, root, leading dot and parent components. A failed prefix match
keeps the original diagnostic filename. Display keeps a valid `exact:`
identifier intact. Compiler diagnostics, provenance display and the
installed input helper all consume the K bounds. Replay checks the bytes
of the result for both display and input. Reverting just the diagnostic
end bound fails `compiler_edge_53` on both native arms and Pilot.

## F2 · Read status and UTF-8

The [harvest](oracle/harvest.rs) records the read status and raw file
bytes separately from the Rust diagnostic. Cases include a successful
read of byte 0xff, an empty file, readable text and read failure.
M4 removes the UTF-8 check. It fails `compiler_edge_67` by attaching a
range to an unreadable string.

## F3 · Final dot and widened columns

Each mutation runs alone against committed vectors. M9 fails `path_97`
with a bounds trap at the final dot. M10 fails `compiler_edge_70` with
a 32-bit addition overflow. The span cases include zero, MAX−1 and MAX
with a nonzero line offset. M15 also fails, although it was originally
thought equivalent. With app `app` and file `ap`, `path_102` reports a
bounds trap. See [the individual results](seeds.json).

## F4 · Reproducible production IR

The old evidence omitted the identity of the joined source. Eight shared
records were added to `../types.lsrk` between c295b8fec and 0b618a2e6.
That changed the group join. The old compiler is no longer the active
pin, so the exact cause of the historical mismatch remains unverified.

The checker now records SHA-256 for the shared types and production
join, builds the production source again in another directory, and
requires equal IR hashes. The native source excludes the replay tests.

The clean checkout with compiler 91ed8193 produced the same hash twice,
`07bf18740fede81cc7def9cb586032f9d08b2f2fb53cb7380f9770d168fba66e`.
The native build has 757 of 1,486 Lean approvals and 729 residual sites.

## F5 · Evidence that the installed adapter calls K

[Three scratch tests](oracle/adapter/diagnostic_tests.rs) call the
installed adapter independently. The [trace check](oracle/adapter/live.py)
requires successful calls by test name. Refusal must call
`web_records_refusal`, usage must call `web_usage`, and compiler refusal
must call `web_records_compiler_file`, the request and completion steps,
and `web_records_compiler_refusal`. Each must read K's typed leaves.

The harness substitutes the original Rust answer for each entry in turn
in the scratch test build. All three values must still compare equal
on every run. The same trace check must reject exactly the bypassed
entry. The checker removes these test bodies before the original Rust
suite. The eight constant Id values still come from K during installation.

Both `./check.sh rung2` and `./check.sh` stop immediately on a missing
trace, an accepted bypass or a differential mismatch. The former has
its own exit status and scratch evidence. The latter continues through
the package suites and records their failures in [evidence.json](evidence.json).

## Wider mutation checks

The [per-file sweep](mutations.json) ran on all 16 K implementation
files. The first pass accepted the removal of the out-of-range start
guard and the short diagnostic name buffer check. New vectors exercise
the last valid position, a position beyond the end, and a one-byte
name with zero and one bytes of storage. The repeated sweeps reject
both removals. Of 592 seeds the test command refused 579, including
inner runtime timeouts. All 13 survivors have a line in
[mutation-survivors.tsv](mutation-survivors.tsv). The summary rejects
missing and stale explanations. No automatic mutation site was available
in writer.lsrk. We separately replaced each of the three writer operands.
All 31 independent Wasm mutations and five native and Pilot mutations
failed at named tests. The original 28 mutations together failed 161
tests. The native harness also rejected all 33 default-return ABI stubs.

## Rerun

A clean local checkout at dc109ac12 regenerated 233 vector groups
and passed 306 tests on native O3, native ASan/UBSan, Pilot and Wasm.
The installed adapter reproduced 158 vector results and 11 staging
outcomes. All nine original provenance cases reached K. Each of the
three Rust substitutions passed its value assertions and was rejected
by the trace check. All 2,800 grid cases and six million generated
comparisons matched the pin. The latter comprise one million calls
each for keys, provenance, receipts, compiler refusals, plain refusals
and usage. A separate build without Rust tree variables reproduced
the native IR hash.

The diagnostic row returns to complete at rung 2. The two other
production rows remain partial. The [visitor reproductions](repro/result.json)
still fail on positional receipts and null provenance. The provenance
test file is replayed, and the three support files remain untouched.

## Whole-package limits

The default check exited 1. The clean web build linked and ran 88
targets. It passed 1,034 tests, failed 50 and ignored 250. All 50
failures had the same target, test and panic location in the
[stock control](../oracle/failures/stock-exact-static-web.txt).
The server dependent passed 39 and failed one across 12 targets.
Its Chromium test could not bind a loopback socket. See the [web
log](oracle/failures/exact-static-web.txt) and [server
log](oracle/failures/exact-sdui-server.txt). No row claims rung 3.

The final `./check.sh replay` exited 0 on the working checkout. It
verified the same source, IR hash and installed archive, reran the
four execution paths and the negative controls, and preserved the
full integration results from the clean checkout.
