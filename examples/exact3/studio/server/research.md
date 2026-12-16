# Studio server port study

The first slice replays the unchanged private is_safe_segment from main.rs
against 50 UTF-8 names including the fixture filenames. The oracle extracts
the function because this binary exposes no library target. It scans names
without allocating, as does K. Each baseline sample has 1.2 million calls
and a second Rust control. See bench.csv for the raw alternating pairs.
The K measurement includes the generated status and slice wrapper. This
compares one helper only. The fixture also needs a descriptor walk.

## Reader and effects

The byte stream oracle uses verbatim Server::read and its helpers over a
Cursor. Both builds consume complete request bytes. The Rust reader owns
a BufReader and Strings. K returns offsets into a caller loan and the
exact error bytes. The first comparison exposed an unchecked short
HTTP version prefix. The seeded run then found the harness comparing
header success with full request success on a truncated body. Composing
the K EOF event fixed that mismatch. The stored corpus includes both
paths. Differential timing does not exercise socket deadlines.

Vendored K comes from the Studio, Studio API and two session directories
and base snapshot 007. join.py includes the used base and API declarations.
Session launches and Board::call still cross the typed host interface.
The segment decoder is local because Rust accepts a plus inside a
two-character radix escape and performs lossy UTF-8 repair afterwards.

## Server integration boundary

The K request reader returns an offset and extent for each borrowed part,
or a reply status and its exact message. Reads can yield and resume with
a longer prefix. The reparse cost is bounded by the 16 KiB header limit,
but many one-byte reads repeat work. Rust keeps the backing Vec and
descriptors. A worker owns its slot until the RAII guard returns the
credit, including a failed spawn. K decides whether a new credit exists.
K selects a read, operation, file or immediate refusal. It walks components
and checks the file class and sizes before and after open. The Rust worker
does the openat, statat and data transfer. A failed HTML conversion falls
back to the unmodified 404 page.

The K operation envelope uses the vendored Studio schema. The shared
codec cannot supply serde_json's diagnostic text for rejected typed
documents. Rust converts valid values at the Board boundary and supplies
those errors. It serializes board snapshots and individual Said or Refused
payloads. K selects pointer windows and builds the response envelope. The
host still sequences listener startup and owns descriptor lifetime and the
thread primitives. These are limits on the ownership claim.

## Faults observed during development

The first state sweep retained two equal-boundary edits, documented in
mutation-survivors.tsv. A separate mutation of the deadline floor to one
nanosecond less survived. The replay now checks 249999999 ns explicitly.
A failed entropy check could still touch the output before reporting
false. The short and long input cases now inspect the original zero byte.
The earlier file-step mutation could continue past the requested component.
A deliberately invalid later component distinguishes that extra work.
A board mutation removed the stop for a partial UTF-8 tail. Its native
test program stopped making progress. I terminated that specific program,
discarded that sweep, bounded the loop by the raw input length and repeated
the board sweep. The completed corpus includes the incomplete tail.

## Verification

The compiler approved 539 of 841 sites including the referenced shared
code. The others keep runtime checks. Three-arm replay and a separate
Wasm execution ran 232 tests. Native generated workloads use seed 1844579
and compare one million requests, one million names and one million
percent-decoded strings. The generator is intentionally bounded. It
does not exhaust combinations of header sizes, socket packetization,
Unicode or the Studio JSON schema.

The recorded sweep sampled 40 faults per file. Of the 240 changes, 233
were rejected on the first completed pass per final source, three more
by subsequently added tests and four produce the same observable answer.
Each stored TSV begins with the SHA-256 of the implementation. The three
rechecks correspond to path, entropy and entropy_both in seeds.py.
A fresh portable run also seeds eleven other faults, including skipping
the request parser. Evidence includes the failing test name for each.

## Baseline at the recorded compiler

In the nine paired samples in bench.csv the median times for 1.2 million
segment checks were 11.53 ms for Rust and 2.55 ms for K. A second Rust
measurement in the same rounds had a median of 26.84 ms. This control
moves far more than the observed difference. All counts matched.
memory.json records 1,589,248 bytes of peak RSS in each separately
spawned process, including the common executable and runtime. This
cannot isolate the memory used by a single helper. Neither implementation
needs a heap allocation for the predicate. The load and scope rule out
a conclusion about production replacement or server throughput.

## Repository check

The combined npm check reported `Gate exceeded its 60-second budget.`
and `4 check(s) failed in 60.23s.` Budgets had passed. The remaining
three steps each printed ETIMEDOUT. Following the compiler notes I ran
them independently. Budgets passed seven categories, caps tests passed
22 of 22, the issue format check passed, and ref-check reported 337 LLP
documents, 2307 references in 60942 files, zero errors and zero unchecked.
A second gate run reported `LLP references and metadata: spawnSync python3 ETIMEDOUT`
and `2 check(s) failed in 60.01s.` The third invocation finished with
`All checks passed in 25.68s.` It covered 60945 files after adding fixtures.
A fourth invocation passed in 22.94s.

## Socket integration

The first adapter trial failed both copies of the limits case with
`Connection reset by peer` (OS error 54) on macOS. The last successful
event was the transfer-encoding refusal. Reading exactly 16385 bytes
left part of the oversized headers unread when closing the socket.
Rust's BufReader can consume another complete 8192-byte refill. The
adapter now accepts that full refill into private storage. K keeps
the original 16384-byte limit. Both copies passed in the next run.

The two instrumented server test targets use a package-only opt-level
override to avoid repeating the long release optimization of the same
test harness. The dependencies, K library and separate baseline retain
their optimized builds.

## Fixture replay

The instrumented copy emitted 44 exchanges. The second three-arm suite
replays their request decisions and exact response heads or overload reply.
It checks error bytes, the injected page and the accepted read envelope.
The board payload is supplied as an input and descriptor outcomes belong
to the live test. All 44 also pass on wasm32, bringing the total to 276 cases on each
of the four builds.
The trickle test uses a separate stream and observes wall time and worker
release directly. It produces no send-helper transcript row.

## Package checks and remaining work

Both Cargo test binaries passed all five embedded cases, five capture
copies and one transport test. They matched the committed vectors byte
for byte after normalization. The transport trace has 22 operations on a
local server and four startup diagnostics. The test modules share the
temporary path redirect. The extra copies only collect evidence. They
do not add to the upstream test count.

The portable, Cargo and final replay phases ran separately. The final
phase used saved integration results after adding the Wasm fixture check.
The recorded exit code is 101 for the canvas target.

The manifest registers the parent package's tests/canvas.rs as a separate
target. The target passes five of seven tests here. The two failures are
`seeded_canvas_byte_growth_is_refused` and
`the_canvas_page_holds_its_byte_ceiling`. Each stops at canvas.rs:247:14.

    bun on PATH: Os { code: 2, kind: NotFound, message: "No such file or directory" }

A second run under Node passed seven of seven with the same Brotli
expression and an adapter for Bun.stdin.arrayBuffer(). Only the first
run counts toward the original package result. The browser test needs
the Linux browser toolchain. The inverse Cargo dependency tree contains
only exact-studio-server. The package has no downstream Rust suite for
rung 3. The server still depends on the Rust Studio board and session
implementations, typed Serde conversion, backing storage and host driver.
The partial source row is limited to rung 2.
