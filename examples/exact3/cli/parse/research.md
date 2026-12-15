# CLI parsing trial

**Type** Research

**Status** Draft

The primary workloads are command parsing against a borrowed grammar and
the same calls including the runtime argument projection. Check accepted
requests, ordered errors and spans against pinned Rust before timing.
Use alternating pairs, a repeated Rust control, process peak RSS and
a 95 percent bootstrap interval on the paired medians. Keep shipping
Rust if either comparison is unresolved or slower. Use the pinned
implementation itself as the optimized Rust algorithm. Disable ThinLTO
for the standalone comparison. The whole installed binary remains
unmeasured.

## Initial parser comparison

[observed] On 9d7587d8, 183 Rust parse results and 21 line and distance
cases passed on optimized native, sanitizers and Pilot. The native probe
also compared one million typed command lines at seed 2526693350365167961.
It found 86,014 accepted requests and 913,986 refusals. It checks full
Rust Diagnostic values. CommandLine and nearest run on every iteration.

[observed] The initial run in oracle/baseline.json used 15 alternating
pairs. Each sample parses the real grammar vectors five times (760 calls,
515 successes). Rust took 1,158,542 ns median, with 9,601,024 bytes peak
RSS. The paired prepared change was −0.75% [−19.40, +21.72] with
9,682,944 bytes peak RSS. The repeated Rust control gave +0.94%
[−16.34, +18.83]. Including grammar projection cost +608.00%
[+509.42, +721.30] with 10,305,536 bytes peak RSS. Raw elapsed medians
for K were 1,182,958 and 8,326,000 ns respectively. The intervals are
95 percentiles of 10,000 median resamples with seed 20261215.

[inferred] The prepared result is unresolved. The adapter rebuilds
the 92,102-byte immutable table on every call. Reuse the verified
grammar loan for the static table and keep a fresh typed projection
for custom callers. Measure again before drawing conclusions.

## Reusing the immutable grammar

[observed] Only the process's static grammar keeps a projected loan.
The adapter checks the identity of both operation and flag tables and
checks the host list. Synthetic grammars still get their own bytes.
K constructs the request, errors and fixes for each call. Reuse stores
no input command, filesystem answer or parse result.

[observed] The [second run](oracle/bench.json) used the same 760 calls,
including 515 successes. Each process compares the full results before
the timer starts. In the cached case this also warms the table. The
projected number measures repeated calls. A one-command process can
pay the initial projection and allocator cost.

| Path | Median ns | Peak RSS bytes | Change vs Rust, paired 95% interval |
|---|---:|---:|---:|
| Pinned Rust | 1,120,875 | 9,633,792 | reference |
| Repeated Rust | 1,144,417 | 9,633,792 | +2.84% [−0.68, +14.98] |
| K on a prepared table | 1,090,000 | 9,764,864 | −2.98% [−6.31, +12.50] |
| K including the warm adapter | 1,072,541 | 9,879,552 | −4.67% [−7.72, +13.09] |

[inferred] Table reuse removed most of the adapter cost in this sample.
Neither path establishes parity with optimized Rust. Keep Rust. A future
integrated profile should include cold invocation and deallocation,
and isolate the allocation of command text and typed diagnostics. A
similar Rust implementation could also reuse token and distance storage.
The comparison neither measures that variant nor establishes a speedup
for an installed binary.

## Boundaries and ergonomics

[observed] The checked UTF-8 input comes from typed arguments. K
uses offsets into a single command line and counts scalars when
comparing names. The borrowed distance row carries no state across
commands. A missing optional value and an empty string have distinct
representations. File checks suspend only on a complete request.
Reusing the completion on retry prevents a second stat. A short
loan has no published output. The host lends initialized buffers,
performs the requested file operation, maps static IDs and creates
the Rust return types. The only imported Exact3 algorithm used here
is diag's range conversion. The six vendored files are unchanged.
There is no stand-in.

[observed] Numeric records imported cleanly. Returning a borrowed
subslice from a helper did not type-check. The index and loan stay
together at the call site instead. Binding the Unicode row width
before iteration made Lean accept the bound. The examples and
diagnostics are in the lane's friction log. Cursor helpers and the
existing record interface were sufficient. No language change is
proposed. The lead's restrictions preclude independent reviewers.

## Mutation sample

[observed] The first 12 faults per file gave 53 refusals out of 60.
Tests now cover an out-of-range span, short row, direct unknown verb
and a missing final file argument. After adding the typed platform
refusal, the [larger sample](oracle/kmutate.tsv) gave 189 refusals in
200 trials, with no timeout. The sample used the default seed 1 and
40 changes on each of line, tokens, output, refusals and parse.

[observed] Further Rust vectors cover local flags, equally near names,
the difference between an unknown verb and a flag with leading dashes,
short options other than -h and a help operation with an argument of
its own. A private offset check runs before range clamping. The
[retest](oracle/retest.tsv) reran every surviving change. Eight were
rejected. The [other three](mutation-survivors.tsv) assign an unchanged
cost on equality or compare a verb index to the position of a flag.
The total is 197 rejected out of 200 sampled changes. This sample
does not cover all available sites.

## Edits after construction

[observed] Rust exposes argv and text as independently mutable fields.
Its private byte starts stay fixed at construction. The initial bridge
used the original packed bytes for all three, overlooking later edits.
The revised K range query takes the saved starts, current text and
current word length. Its edit path takes the current public argv,
including a replaced command name. Unknown-verb diagnostics take their
word from the current argv and their range from those fixed starts.

[observed] Four additional original Rust inputs cover independent edits
to text, empty strings, Unicode boundaries, a renamed program and an
added argument. The three arms matched 262 cases. The Wasm harness
matched 1,137 calls. The added native controls rejected both a stale
start and a changed separator. There is still no non-Unix system run.
