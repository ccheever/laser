# Static data in K

**Type** Research
**Status** Draft
**Date** 2026-12-15

Rust consumes str. The ABI separately refuses invalid UTF-8 and
the generator covers every isolated non-ASCII byte. The language
caps JSON depth at 64. The iterative descent uses three words per
open container. Each object keys its own rows by the combination
of container offset and decoded key bytes. The duplicate error
precedes the colon check. Split surrogate pairs and input cut
inside a UTF-8 sequence in a four-byte hexadecimal escape get
different messages. The base snapshot supplies scalar handling,
radix conversion, white space, short escapes and decimal rounding.
The pinned Rust parser accepts a plus as the first of four hex
characters. Reusing the strict base JSON parser for complete
documents would lose that case and the exact error sites.

The first slice passed 834 comparisons and 142 tests on each native
arm and Wasm. Suppression of the export changed the observations.
The one million generated strings use the Rust parser for results,
message text and location. The first integrated run passed 78 type
and two analyzer tests. That first slice excluded typed validation.
The lane excludes review. Astra 6.3, Fable and Neon remain open.

## Typed validation and inline constants

The parser publishes a private tree of tagged values with one byte
extent on each container. The syntax projection adds call arguments,
unary operators, identifiers and source positions. K walks both trees
with the same evaluator. Each frame occupies fourteen words. The
explicit stack grows with nesting. It does not reserve a frame for
every element of a list. The plan provider supplies scalar tags, wire
tags and finite-number checks from the unchanged files in
`vendor/plan/values`. A local reader checks earlier bytes, including
the exact byte count and depth refusals in Plan's public debug form.
It can stream straight into the destination and normalize bool bytes
without building a second tree. It never publishes a partial value.

The checker reports a missing field in schema order. It first refuses
any unrecognized key in input order. An enum allocates the slots for
every variant and validates only the selected fields. The rest require
canonical zeros, including a nested inactive enum's first variant
name. Inline references allow bounded lists to widen through lists
and options. Action parameters still require exact equality. A lifted
refinement error keeps the parent call site, whereas a nested type
mismatch points to the expression. Raw status, diagnostic bytes, span
selection and the output bytes all enter the comparison.

## Cost hypotheses and comparison design

Measure declaration alone on a 32-element numeric list as JSON and
inline expressions and on the same source bytes as text. A public
benchmark shim calls the original or replacement private function.
For integration, compare whole checkers on the same files against
shipping Rust and repeat with all landed adapters in one archive.
Keep fixed inputs outside the timer and publication, errors, shape
creation and drop inside. The Rust control repeats the same optimized
binary. Rotate all three arms for 24 blocks, discard three warm-ups
and bootstrap median paired changes with 10,000 resamples. Count heap
requests and requested bytes in separate runs. These measurements
exclude peak resident memory, stack loans, retained capacity and
allocator overhead. No conclusion about parity follows from a noisy
control, from overlap with zero or from an isolated faster section.

The adapter currently rebuilds the type projection and lends prior
binding bytes for each declaration. That can copy quadratic bytes for
long chains. A retained immutable schema and offsets into one
generation's value storage should be profiled in the integrated pass.
Measure cold and repeated declarations, wide records, long binding
chains, and unknown keys at either end. Separate building loans,
retries, Plan writing and validation before proposing changes. Keep
the same inputs, public errors, canonical bytes and ownership checks.

## Sub-RFC for checked byte output

Experiment with a checked append operation returning either the new
cursor or an explicit space request. The common case today threads
a sentinel through each call. A slice operation needs a second guard
before consuming that cursor, and forgetting it can trap on short
error buffers. Lower the operation to a capacity compare, a write and
a checked advance. The owner publishes the prefix only after success.
Prove that a failed append leaves the committed cursor unchanged.
Compare short buffers and exact lengths against the existing writer,
including zero-byte writes, escaped slashes, and a prior failed write.
Compare residual checks, code size, retry counts and paired timings
before considering syntax. This is an experiment for the language
team. It needs no compiler change in the port.

## Baseline with compiler 9d7587d8

[Raw paired samples and allocation traces](oracle/bench.txt) cover
the standalone group and a checker with only this adapter installed.
Times give median nanoseconds per call. The interval is for the
median paired percentage change. The last two columns give requested
bytes and allocation count per call.

| Workload | Rust ns | K ns | Change and 95% interval | Rust bytes / requests | K bytes / requests |
|---|---:|---:|---|---:|---:|
| json | 2,918.8 | 3,929.0 | +45.76% [+38.60, +48.12] | 5962 / 87 | 5880 / 29 |
| text | 249.5 | 491.7 | +93.97% [+90.12, +101.39] | 1507 / 11 | 3048 / 19 |
| inline | 1,591.8 | 2,856.0 | +81.38% [+79.86, +84.17] | 3796 / 52 | 8336 / 37 |
| checker-json | 14,306.0 | 26,331.4 | +64.79% [+61.61, +67.52] | 35986 / 557 | 67026 / 751 |
| checker-inline | 11,988.3 | 21,104.2 | +75.41% [+72.06, +79.92] | 33820 / 522 | 69482 / 759 |

All five intervals show a regression. The JSON declaration alone
requests fewer allocations and slightly fewer bytes. The whole checker
requests more of both. The repeated Rust arm changes by −1.09% to
−0.26% at the median. Other lanes and this lane's replay jobs share
the machine. Rerun after integration on a quiet machine. Leave the
shipping implementation in place.

## Independent fault sample

The [per-file results](oracle/mutation-audit.tsv) count 680 edits.
The tests refused 665, four changes hung in the Wasm harness and
[eleven are equivalent](mutation-survivors.tsv). Every seeded file
ran in a separate copy. After a failing audit we replayed survivors
against the added probes. Changed production files received fresh
samples. The prior value reader's loop can repeat a scalar forever
if the type wrapper test becomes unconditional. The nested-option
loop has the same risk if its conjunction becomes a disjunction.
Two changes to the walk return before popping completed frames.
Timeouts are separate from value or diagnostic differences.

The probes cover a stack just large enough for one or two frames,
a shortage while comparing an action parameter, the exact string,
node and Plan count limits, the depth of a referenced option chain,
and failed error writes. A nested path is necessary to distinguish
a missing child from an extra empty segment at the root.

## Static data at rung 3

Compiler 9d7587d8 passed 1,335 Rust observations and
241 tests on each of native release, sanitizer, Pilot and Wasm.
It rejected all 88 directed edits. All 42 extra declaration
checks matched the original. Each of 4 suppressed exports changed
the application run. The generator checked 1,000,000 cases per
entry point. The scratch overlay replaces all of static_data.rs.
The original and adapted suites matched for 78 type tests and
2 analyzer tests. The K-only release build passed.
Native proof approved 861 sites and retained 831 checks.
