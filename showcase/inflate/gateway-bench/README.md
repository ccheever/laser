# Gateway S0 measurement harness — Draft

[observed] This is the correction requested for
[LLP 0010 §12](../../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#12-direction-panel--2026-11-09)
and LLP 0006.043.000 §4. Orientation read LLP 0000, empty foundation,
current overlay, the two governing sections, original inflate S0/bench,
rules/scope fence and `style`. Only implemented specs bind. Scope is
measurement/scoping under `showcase/inflate/`; no proof, decoder words,
product change, model extension or new process gate. Hand-off: orchestrator
for prototype funding/registration and a separate product-integration decision.

## Frozen inputs

[observed] Product `0b5ce1a6909ea7453915f05d98b82fdc9c982a65`, fetched
from main **inside the private clone**. All corpus bytes, source copies,
libraries, compiled JS/Hermes bytecode and executables remain in
`~/projects/laser-lanes/_src/a0b/`. Only scripts/metadata/receipts are committed.
[Manifest](recorded/corpus.jsonl), [freeze](recorded/freeze.json),
[product file hashes](recorded/product-audit.json). Freeze time
**06:43:35.662 UTC**, manifest SHA-256
`32bf9568661e29e8188e85255478f93c0575f6d85dedb4182f97ae2ca9cf2a7e`.
It precedes all timing, including smoke/calibration runs.

[observed] Six connections, **102** messages, 51 per split. Each starts
HELLO, then READY, twelve real-shaped MESSAGE_CREATEs from the fixture's
message histories, two repeated dictionary witnesses adapted from the
gateway test, then ACK. Parity seeds 11/13/17, heldout 23/29/31; heldout-base
uses the transcript world. READY cells: ordinary, exactly 1 MiB and exactly
3 MiB. Large READY uses the product's `sizedReady` and role/channel/overwrite/DM
shape generators. Parity shape 32/24/8/40; heldout 48/32/12/65. The generators
are shared across sets: this is recipe/seed-held-out, not an independent live
traffic distribution. No production capture, secrets or account access.

[observed] Node 24.21.0/system zlib 1.2.12 `createDeflate()` defaults,
one encoder per connection, `Z_SYNC_FLUSH` after each JSON and no finish.
This matches `fixture/server.ts:35–61` and the gateway test recipe; it does
not assert that every live Discord server uses this compression level or
strategy. Ninety messages need previous output: fresh raw zlib cannot decode
them to their frozen bytes. Twelve control messages are independent. For
libdeflate **only**, strip the first packet's two-byte header and append
`01 00 00 ff ff` (a final empty stored block) to make a valid one-shot raw
diagnostic; every byte is compared. No history-dependent packet is passed to
libdeflate as if it were an independent stream.

[observed] Manifest origin clarification: its HELLO note says
`gateway.test.ts:9 HELLO`; that line is actually the test's identity.
The structural HELLO example is line **13** (interval 1000); this corpus uses
the fixture server's default interval **41250** (`fixture/server.ts:266`).
The immutable payload/hash/split is unchanged. This is a metadata citation
correction, not a claim to have copied the test's exact HELLO bytes.

## Arms and timer projection

| [observed] Arm | Included per-message work |
|---|---|
| zlib-ng (primary) | **2.2.5**, source pin `425439062b114a0f6cf625022c41d929c7e879f9`; native API `zng_inflate`, streaming zlib context, whole packet per call, `Z_SYNC_FLUSH`, `zng_inflateValidate(0)`. Header parsing once and window update per packet; no checksum accumulation/validation. |
| zlib-ng-adler | Same binary/context/schedule, default checksum accumulation enabled. There is still no final trailer/check on these packets. Diagnostic only. |
| system-zlib | macOS **1.2.12**, `inflate`, persistent zlib stream, whole packet, `inflateValidate(0)`. Same output/consumption checks. |
| fflate-hermes-app | Published **fflate 0.8.3** browser ESM copied from the existing Bun cache, bundled with Bun, `hermesc -O`, product-pinned **lean Hermes** `d412d3bd851278712c20cca25d094e32641a0465`, bytecode 99, macOS arm64 MinSizeRel runtime. One `Unzlib` per connection, every push `final=false`. |
| fflate-node-app | Identical bundle/input/schedule on Node **24.21.0** (V8), not Bun. |
| fflate-*-whole | Same runtimes/contexts, one whole packet push instead of app slicing; chunking diagnostic. |
| libdeflate-diagnostic | **1.25**, reused decompressor from source pin `c8c56a20f8f621e6a966b716b31f1dedab6a41e3`, raw `_ex` API with exact consumed count; independent control packets only (12/102). Source reused from S0 and copied/built privately, not fetched again. |

[observed] fflate's **source** tag v0.8.3 resolves to
`dcb3714a6c25db3a2748641019c5277413d09714`, fetched by commit.
The measured published browser file is separately SHA-256 pinned in
[build.json](recorded/build.json), as are source `src/index.ts` and the bundle.
The package uses ES5 constructor lowering; directly bundling the raw TS with
Bun preserved classes and failed `Inflate.call(this,...)`. That smoke build
was rejected before accepted sessions. No fflate algorithm was patched.
Hermes libraries/headers were already in the product's pinned bundle cache;
`hermes-host.cpp` adds print and a monotonic timer only. No Hermes download,
system install or build in the original product checkout occurred.

[observed] `app` schedule models an **idle mapper arrival**: push 64 compressed
bytes until 64 KiB has been produced, then 1 KiB pushes for the remainder.
A packet already queued in the live product starts directly with 1 KiB pushes;
that arrival-dependent scheduling is not replayed. Yields do not alter the
inflater's state and are outside this kernel timer. fflate's allocations,
subarray creation, retained history, and output-chunk callback collection
are timed. UTF-8 conversion/JSON/store/scheduler and connection construction
are excluded; constructor cost is recorded separately in each JS sample.
Native initial allocation/reset is likewise outside the per-message timer.

[observed] Native output buffers are preallocated to known output size+1,
with 64 allocated spare bytes but **only size+1 passed as API capacity**;
input length is exact. Timed regions include decoder calls, return values
escape, and native header/window work. Full output comparison and status/
consumption checks occur **after** each call's timer on every message of
every repetition. JS does the same complete byte comparison after each
message. These finite comparisons are not guard-page testing or a proof of
the stricter zero-slack candidate contract.

[observed] Native clocks use `CLOCK_UPTIME_RAW` nanoseconds; Hermes calls that
clock through a host function; Node uses `performance.now`. No timer overhead
is subtracted. Native repeats target at least 64 MiB/connection (64–2048
replays); JS calibrates including verification toward 120 ms, at least two
replays. All preserve message order, reset context only between connection
replays, warm before timing and compare every output. JS source/data loading,
bytecode evaluation and startup are outside decoder timing. Native per-call
timers add material fixed cost to tiny controls, so absolute nanoseconds
and the noisy tiny-cell ratios must remain visible.

[observed] Seven interleaved shuffled rounds of all eight arms per connection,
two parity sessions, one heldout session; **7,623 samples** and **912,347 timed
message calls** checked, plus calibration/warmups. One benchmark process at
a time, six build jobs maximum, no remote work. `uptime` before every arm
invocation outside timing; load **2.88–5.97**. These are unofficial shared-M5
Ultra results, without affinity/reservation. Median round max/min **1.147×**,
worst **37.61×**; median parity-session ratio **1.021×**, worst **3.472×**.
The every-cell 10% gate needs quieter confirmation; median aggregation does
not erase this noise. All raw rounds and environment records are retained.

[observed] `analyze.py`: per-message/arm/session seven-round median, then
geometric mean of parity's two session medians. A cell is **sum output bytes /
sum those message times**, decimal MB/s. Relative time divides the same cell
times by zlib-ng. Libdeflate's denominator uses only its eligible control
messages, never a partial-cell comparison disguised as full streaming coverage.
[Full table](recorded/timing-table.md), [per-message values](recorded/timing-per-message.jsonl),
[session medians](recorded/timing-session-medians.jsonl), [noise/sizes](recorded/timing-summary.json).

[observed] [Additional artifact hashes](recorded/artifact-hashes.json) retain
every generated input script/HBC, fetched archive and actual library flags.
They supplement the build receipt without rewriting its hash in the accepted
session environment records. The recorded harness source hashes name the
exact C/JS callback/timer code used in those sessions.

## Reproduce on Studio A

[observed] All commands run from the lane worktree except the explicitly
private product test. No installer, network corpus, package manager install,
or change to Laser's build is required. Fetches beyond the authorized product
main fetch were only the two public source archives at fixed commits:

```sh
curl -fL https://codeload.github.com/zlib-ng/zlib-ng/tar.gz/425439062b114a0f6cf625022c41d929c7e879f9 -o ../_src/a0b/downloads/zlib-ng.tar.gz
tar -xzf ../_src/a0b/downloads/zlib-ng.tar.gz -C ../_src/a0b
curl -fL https://codeload.github.com/101arrowz/fflate/tar.gz/dcb3714a6c25db3a2748641019c5277413d09714 -o ../_src/a0b/downloads/fflate.tar.gz
tar -xzf ../_src/a0b/downloads/fflate.tar.gz -C ../_src/a0b
cmake -S ../_src/a0b/zlib-ng-425439062b114a0f6cf625022c41d929c7e879f9 -B ../_src/a0b/build/zlib-ng -DCMAKE_BUILD_TYPE=RelWithDebInfo '-DCMAKE_C_FLAGS_RELWITHDEBINFO=-O3 -g -mcpu=native -DNDEBUG' -DZLIB_COMPAT=OFF -DZLIB_ENABLE_TESTS=OFF -DWITH_GTEST=OFF -DBUILD_SHARED_LIBS=OFF
cmake --build ../_src/a0b/build/zlib-ng -j6
bun showcase/inflate/gateway-bench/corpus.ts ../_src/a0b
python3 showcase/inflate/gateway-bench/build.py
python3 showcase/inflate/gateway-bench/run.py parity replay-parity-1
python3 showcase/inflate/gateway-bench/run.py parity replay-parity-2
python3 showcase/inflate/gateway-bench/run.py heldout replay-heldout
python3 showcase/inflate/gateway-bench/stream_state.py
python3 showcase/inflate/gateway-bench/isa.py
```

[observed] Corpus generation refuses an existing corpus directory; back up the
private bytes first or use a new authorized external subdirectory. It writes
the manifest/freeze metadata: do not overwrite the delivered freeze in an
accepted replay. `run.py` verifies all manifest hashes/build hashes and refuses
an existing session directory. `analyze.py` explicitly names the three accepted
sessions; change those names for a replay. Large embedded JS/HBC stays private.
The complete product gateway tests also passed: **24 tests / 350 expectations**
with `/Users/ccheever/.bun/bin/bun test apps/excord/discord/gateway.test.ts`
in the private clone, after linking its node_modules/fflate to the private
cached package copy. [Receipt](recorded/product-gateway-tests.txt).

[observed] `isa.py` is adapted from S0's `bench/isa.py`; it checks 4,238
actual words against the unchanged model. The later `sample` replay was
separate from accepted timings and recorded its own started PID; it exited
normally. It establishes the NEON hot loop, not per-cell causal costs.
[ISA assessment](../ISA-GATEWAY.md). A model-restricted candidate, malformed
refusal corpus, phone timings, 16 MB READY timing and host-binding overhead
remain unmeasured; none is inferred from the output comparisons.

## Fragment-shaped C candidate arm

[observed] `native.c` also supports `-DGATEWAY_PROTO`, linked with
`../proto/inflate_msg.c`. It uses the same whole-message timer, connection
replay, capacity, warmup and post-timer byte comparisons as the native arms.
The candidate includes its strict checks and history updates in the timer.
`../proto/bench.py` builds both `-O3 -mcpu=native` and vectorization-off images
under `_src/a1`, checks the frozen stock-image hashes, and runs **parity only**:

```sh
python3 showcase/inflate/proto/bench.py build
python3 showcase/inflate/proto/bench.py run parity-1
python3 showcase/inflate/proto/bench.py run parity-2
python3 showcase/inflate/proto/bench.py analyze parity-1 parity-2
```

[observed] No command in this candidate runner can select heldout. The candidate
correctness differential separately replays all 102 messages without timing.
See [candidate record](../proto/PROTO-C.md) for final status and evidence.
