# Runtime and memory evidence

This is the runtime lane of [the verification-payoff pilot](../../../llp/0068.037.000-when-verification-pays.research.md).
The predeclared workloads and decision rule are in [PLAN.md](PLAN.md).
The scalar proof, reader semantics, sanitizer checks, mutation tests and edit
series live beside this folder and are separate evidence.

The corrected [baseline](baseline-corrected.json), [runtime summary](runtime.json),
[complete runtime pairs](pairs.jsonl), [baseline pairs](baseline-corrected-pairs.jsonl),
[memory summary](memory-summary.json) and [raw memory samples](memory.jsonl)
are recorded. [prepared.json](prepared.json) binds the artifacts and sources.
[preflight.json](preflight.json) records the exact-prototype checks.
[diagnostics.json](diagnostics.json) discloses subsequent diagnostic-capture
and documentation fixes without replacing the original recorded hashes.

Checked16 loses against manual on all six primary workloads. Its direct
comparison to scalar helps on short/boundary scans and posts/small parsing,
but loses on long no-hit scanning and prose. Checked32 also loses every
manual-relative primary. Keep the incumbent. Every instrumented scanner allocates zero heap blocks,
and all Laser strategies have matching parser allocation/retention counts.

Use a fresh output folder after completing the [validation steps](../README.md).

```sh
python3 -B one/pay/bench.py selftest /tmp/pay-run
python3 -B one/pay/bench.py prepare /tmp/pay-run
python3 -B one/pay/bench.py baseline /tmp/pay-run
python3 -B one/pay/bench.py run /tmp/pay-run --validated
python3 -B one/pay/bench.py memory /tmp/pay-run
```

`prepare` builds everything before timing, including ordinary and tuned Rust,
scalar and explicit ARM64 vector Rust scanners, a separately instrumented
memory build, and an independently compiled incumbent duplicate in a new
cache. Its source hashes must match the pinned incumbent plus the identical
public probe edge. The duplicate has its own source directory, compilation
and artifact hash. Every Laser arm uses the same
ordinary build flags. The historical first baseline predates these fixes
and was discarded.

Before timing, checked paths must have a generated checked helper, the
expected width and overlapping tail in generated C, no fallback diagnostic,
and positive `reader.paths` on both the linked `_probe` and `_f_string`.
The result is tied to that library's SHA-256. A mismatched/unknown checked16
path stops the run. A declared checked32 fallback is outside the comparison.
The independent scanner oracle also tests 1,000 seeded arbitrary-byte slices
per arm. The public reader preflight checks serialization against Python,
success/failure classification, untouched input and cleanup using actual
`size_t` Laser and `u32` Rust slice-length prototypes. These finite tests do
not replace the separate proof or semantic validation.

The native timer loads all arms into one process, prewarms three blocks and
randomly interleaves every arm in each of 41 blocks. The counted work includes
the call boundary and, for readers, `json_parse` plus `json_end`. No build or
regeneration occurs during timing. Times are normalized by identical calls
and inputs. Input hashes and checksums are checked outside each timed region.
Invalid documents require the same failure class. Numerical error codes may
differ. Ordinary Rust readers are product context only, without a matching
verification claim.

The estimator bootstraps paired blocks. In addition
to the six primary checked16/manual comparisons, every workload reports a
direct checked16/scalar ratio and interval. A correlated synthetic control
with manual 100, scalar 80 and checked 90 (and an extended varying series)
requires `1.125 [1.125,1.125]`, so loss against scalar cannot be hidden by gain
against manual. All samples, orders, repetition counts and checksums remain
available.

Memory is a separate phase. Five fresh ordinary processes report peak physical
footprint and retained malloc-zone deltas. Separate generated-C malloc/calloc/
realloc/free wrappers and Rust `GlobalAlloc` wrappers count allocator requests,
usable live bytes, peak bytes and post-cleanup retention. They may inhibit
allocator optimization and are never timed. Laser's shipped small-piece pool
retains blocks after a document ends. This retained runtime cache
is included in the counts. Ordinary memory
records have no counter instrumentation. Their zero counter fields mean
unavailable. Scanner allocation counts use instrumented builds. Process footprint includes the loader, input and runtime.

Machine inspection describes these particular compiled builds. The full reader's compiled-path
qualification applies to the exact recorded hashes. No production compiler,
shipping reader or normal build is modified by this harness.

The post-measurement [inspection](inspection.json) explains the long-scan
result without additional timing. In the actual linked manual build, a
steady no-hit iteration executes 13 instructions per 16 bytes and branches
around first-lane calculation. Checked16 executes 33 on the corresponding
no-hit path. The instructions `shrn`, `rbit`, `clz`, `csel`, a second mask reduction and
range/fallback control remain. Its two hit-only instructions are excluded
from that count. Entry, tails and failure paths have other costs.

For the plain source labeled scalar, the generated C runs
two ordinary turns then calls `own_97320721c67e5623`, Laser's automatic
loop-block helper (`r/own.py`). The main generated reduction handles 64 bytes.
Clang emits four vector loads and one combined maximum reduction, 32
instructions per 64-byte no-hit iteration. This explains why comparing only
to an assumed byte-at-a-time baseline would mislead. Strong contracts in
these generated files are inside `#ifndef SHIP`, while the shipped build
defines `SHIP` and excludes these assertions.
This suggests a cause. We did not measure hardware counters or isolate
the effect of changing each instruction.

Set `PAY_RUN` to the disposable output folder before inspecting these paths.

```sh
otool -tvV "$PAY_RUN/manual.dylib"
otool -tvV "$PAY_RUN/scalar.dylib"
otool -tvV "$PAY_RUN/checked16.dylib"
rg -n 'own_|loop_find|#ifndef SHIP' "$PAY_RUN/scalar.c" "$PAY_RUN/checked16.c"
```

The bounded instruction excerpts and library hashes are retained in the
inspection record. The measured build retained compiler stderr, while the
future runner now checks and retains stdout and stderr. The inspection checked the
generated widths, tails and linked scanner and reader paths directly.
