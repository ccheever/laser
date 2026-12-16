# Terminal rendering

The [paired comparison](oracle/render-timing.json) covers the Rust
render::envelope function and the same call through K. It includes
all adapter allocations and copying. Each row summarizes 15 triples,
each with 24 calls, alternating the order of two runs of the shipping
Rust function around one K run. Intervals bootstrap the median paired
percentage change. RSS is the maximum across fresh processes in bytes.

| Input | Rust µs | Adapter µs | Change % [95% interval] | Control % [95% interval] | Rust / adapter RSS |
|---|---:|---:|---|---|---|
| Terminal without findings | 80.79 | 55.08 | −31.22 [−39.88, −28.01] | −1.29 [−16.08, +31.01] | 7,094,272 / 7,012,352 |
| Nested diagnostics | 132.75 | 420.29 | +231.78 [+201.48, +346.02] | −2.26 [−13.90, +15.90] | 7,438,336 / 7,487,488 |

The first batch has two next commands, including an apostrophe,
non-ASCII text and an empty word. The second adds artifacts, an
internal error and its nested output failure. Both vary receipt
values and exit codes. A tool-wide timing still needs the integrated
process. The diagnostic path regresses. Keep Rust in place.

The adapter borrows the fields and lends byte buffers. The initial
diagnostic scratch is 32,768 u64 and 131,072 bytes. K materializes
typed diagnostic JSON and parses it into the provider's tree, and
loads the immutable catalog for each nonempty set of findings.
A profiling pass should separate repeated ingestion from allocation
and formatting. A persistent read-only catalog and a direct typed
tree loader could eliminate work without relaxing loan boundaries.
The input Value writer uses the same iterative stack as the record
writer. The contract admits the full u64 range, negative zero,
floats, objects and arrays. No new language extension was required.
The lane excludes reviewers. Independent review remains open.

## Private checks and mutation limits

The initial sweeps rejected 31 of 40 changes to fields and 32 of 40
to render. Probes for truncated typed fields, an invalid tagged action,
exact enum loans, the first short diagnostic allocation, malformed
receipt offsets and short versions rejected 15 more. Two comparisons
add zero, which neither complete JSON writer can return. See
[the equivalences](../mutation-survivors.tsv). The first Wasm probe
put 393,408 bytes on a 65,536-byte stack. Giving it the same borrowed
scratch as the renderer eliminated the stack allocation.

## Process records

K selects the component preceding the last src, preserves relative
spellings and chooses location fallback, panic message, record fields
and remedy. The host transfers the payload variant and optional
location. The same program processes actual borrowed, owned and
opaque panic payloads in separate child processes. It also compares
100,000 generated Unix spellings with std::path::Path and replays 25
captured outputs. No new K feature was needed.

The 40-change sample on panic.lsrk missed the invalid operation tag.
An explicit fourth tag now detects it. The second traversal with a
non-strict loop bound failed to make progress at end of input. That
mutant was stopped manually and the Wasm sample now limits Node to
15 seconds. This stop is a liveness observation, separate from the
19 directed assertion failures in the full process check.

The [paired measurements](oracle/records-timing.json) cover 2,400
repetitions of location, internal and output_failed per sample.
The reference median was 2.143 ms and the adapter took 2.083 ms.
The paired change of −2.18% has a 95% interval of [−4.49, +0.92].
The same-code control was +9.69% [+1.07, +29.26]. Peak RSS was
6,881,280 and 6,766,592 bytes respectively. Parity remains unresolved.

## Output effects

Each implementation received the same 800 combinations of envelopes,
format and two independent writers. The harness compared every byte,
write and flush count and exit code. The emitters agree on retries,
zero progress, failed writes, reader closure, interrupted flush and
errors while reporting the first failure. We compared 100 full JSON
envelopes. The 48 three-arm cases and 1,224 Wasm calls passed, as
did 31 directed faults. The expanded probe passed 1,332 Wasm calls.

The initial automatic samples rejected 38 of 40 changes to stream and
31 of 40 to envelope. The new probes reject nine more, including
a stale request, an inconsistent destination, truncated artifact
counts and an exact-length argument array. The two comparisons that
include zero are equivalent. The first artifact probe put its length
word over the path size and failed with 0 instead of 1. It now puts
that word inside the borrowed byte count.

The [JSON](oracle/json-timing.json) and [terminal](oracle/emit-timing.json)
measurements each use 15 paired triples of 24 emit calls with memory
writers. These include formatting, stream effects and allocation.

| Format | Rust µs | Adapter µs | Paired % [95% interval] | Control % [95% interval] | Rust / adapter RSS |
|---|---:|---:|---|---|---|
| JSON | 48.33 | 81.42 | +55.38 [+38.63, +84.21] | −5.86 [−14.51, +4.30] | 8,568,832 / 8,552,448 |
| Terminal | 100.33 | 68.54 | −31.93 [−43.23, −20.49] | +2.62 [−17.82, +14.20] | 8,765,440 / 8,519,680 |

JSON regressed. It still uses separate compact and indented buffers.
Profile these passes and the copied result before changing the writer.
Retain Rust. The controller uses only the existing loan and effect
protocol. Each mutable parameter needs an explicit edit marker.

## OS arguments

The original private decode function and K agreed on 100,008 lists.
The comparison checks the full diagnostic including the token's range.
All 19 replay lists matched on three backends. Seven directed mutations
were refused. The initial sweep refused 38/40. The empty command line
with 13 bytes of scratch and the one-word header whose body is missing
caught both remaining changes on rerun. Expanded Wasm passed 1,713 calls.

We keep the raw list separate from the lossy line. The latter makes
repeated token lookups cheap and maps each broken subsequence to the
same replacement character Rust would print. Operation matching uses
the generated constant grammar. The host holds the actual function
pointers. There is one extra raw copy on Unix. Benchmark that cost with
the lifecycle before considering adoption.

## Invocation

The [argument sample](oracle/arguments-timing.json) measures 2,400
calls on fix, two flags and an invalid final byte. The Rust control
calls the original private decoder. K also produces the command line,
switches and operation index, work that Rust performs separately.
The [dispatch sample](oracle/dispatch-timing.json) measures 24 calls
of run_os on a strict unknown verb through the returned Envelope.
Both callers use the same Rust parser for this isolated comparison.
The integration suite replaces that parser too. The test for feedback
counts calls in the isolated comparison. No feedback is due on the
timed refusal.

| Input | Rust µs | Adapter µs | Change % [95% interval] | Control % [95% interval] | Rust / adapter peak RSS bytes |
|---|---:|---:|---|---|---|
| Invalid word | 1.02 | 2.75 | +101.25 [+18.02, +199.70] | +4.23 [−40.46, +142.47] | 8,470,528 / 8,421,376 |
| Refused command | 17.66 | 45.53 | +118.03 [−8.93, +442.56] | −15.59 [−79.43, +13.54] | 8,962,048 / 9,289,728 |

Both medians are slower. The controls show substantial interference.
Keep Rust in place. Measure the full process separately. The direct
comparison includes the raw copy, command reconstruction and the
exact-op projection. The decision projection avoids copying the
handler's text, result, receipt input and artifacts. It still converts
diagnostics into JSON, indexes it and parses the ordered commands
again. Profile that work separately from startup and the effects.

A local session of two words suffices to check request identity. K
owns the order of effects and decides which failures advance. The 10
schedules cover process, OS, text and panic entry points, including
cwd failure, invalid bytes, rejected words, successful dispatch and
panic exit. All 40 seeded changes to the continuation were refused.
The direct ABI tests also try short state, stale replies and repeated
completions. Reusing the parser's counted text reader lets Rust move
typed data without a second parser. Reusing the op provider costs a
second transfer. No language change is needed to express this protocol.

The full run passed 94 cases on all three backends, 5,279 Wasm
calls and 51 directed changes. Seven of eight surviving changes from
the 40-change projection sweep were caught by tests for equal capacity,
missing fields, invalid tokens, empty strings or no map scratch.
The expanded Wasm probe passed 5,285 calls. The remaining strict
flag comparison is equivalent on the typed domain, as recorded in
[the mutation ledger](../mutation-survivors.tsv). The first replay
build rejected a test parameter named fail. Renaming the parameter
to failure left the assertions unchanged.

## Single build diagnostic

The dev adapter passes one record in the process renderer's existing
field layout. Retain the record's final LF and drop only the extra list
separator. Both new replay tests initially failed because the extraction
cut off both line feeds. Direct comparison showed identical prefixes
and a trailing LF from K. The pinned render_into uses writeln for each
line. Restore the missing byte in the captured expectation and compare
each of the 96 original findings directly with exact_diag::render.

The [paired finding measurements](oracle/finding-timing.json) record
24 calls per process, alternating a nested record and an edit.
Medians were 53.00 µs Rust, 320.17 µs K and 52.96 µs repeat per batch.
K increased cost by 510.3% [460.5%, 643.0%]. The repeat control changed
by -3.9% [-22.1%, 27.7%]. Peak RSS maxima were 8830976, 8945664 and
8847360 bytes. Measure sharing an immutable catalog before considering
adoption. The current call pays for materializing the catalog each time.
