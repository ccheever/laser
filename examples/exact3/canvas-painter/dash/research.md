# Experimental dash cutter

## Ownership and dependencies

The Rust public surface is one constant, DASHES. The lasting state behind
it is a pattern. Each accepted pattern occupies its own native DashUnit
slot. The owner retains f32 interval bits, period and one pending result.
It keeps no pointers into a caller loan. A cut has its own meter, piece,
chord and subpath arenas, a subdivision stack and point buffers. It
spends the caller's credit even on an ordinary refusal. The painter sees
geometry only after a successful cut. A short read preserves the result.
A new cut cancels an unread one. Repeated calls can reuse output capacity.

The 32 vendored K files match the coordinator snapshot at aa1a78cb3.
Canvas types, codes, list and geom come from the painter's own vendor
directory. The newer standalone Canvas list also needs its formatting
stack. Combining it with this painter snapshot failed with
`LSR0102 unknown K function` for `num_float`. Keeping the painter's
matching set resolved that failure. Both required libm sources and their
license match base snapshot 005. The join in oracle/check.py uses
base/libm remainder and roots, GPU painter types and path, Canvas types, codes, list and geom, painter
types, then dash types, cursor, accept, pattern, measure, walk and dash.
Add unit for the native owner. The Canvas exchange test instead adds the
GPU stroke code and the painter's store, shapes, strokes and dashes. The initial local stroke
transport was replaced when cp_cut and cp_dashed landed. There are no
outstanding dependency stand-ins or shipping Rust math dependencies.

GPU painter supplies vectors, finite checks, transforms and gp_flatten.
The dash-specific chord subdivision and parameter calculation stay here.
Rust's Held and Cursor use K arenas and one-past positions. A forward
arrival spends credit even if two successive values coincide. The byte
cursor in base snapshot 002 does not implement these metered walks.
The local dash_length uses the wider fallback when f32 squaring overflows.
The first and last piece of a measured path have already been paid for
when the rectangle corner is constructed.

The host selects and releases opaque handles. The test adapter mirrors
Rust ownership with Arc, Mutex and the generated native session. Its Send
implementation assumes exclusive ownership with the process allocator.
It drains patterns and batches the wire encoding before charging a
stroke, even for one that will run out of credit early. The owner
preserves the f32 sum across calls. Its staged verb and reply arenas
retain their high-water capacity until drop. Offsets and header-inclusive
reply sizes use u64. Arena item counts are u32. The unmodified painter still supplies
recording, outline expansion and rendering in the integrated tests.
A separate K test passes a painter request through the cutter and back
through the painter decoder, including a run, a dot and remaining credit.

## Evidence and limits

The Rust observer compiles scratch copies of the private modules with
observer calls, preserving the original tests. Four more tests add
boundary and seeded random calls, compare three refusal cases with the
stock crate, cover rounded phase and seam fallthroughs and collect
math statistics. Every whole cut is checked against the
separately built unmodified Rust crate. The other private observations
depend on the instrumentation. The check regenerates 143,505,304 bytes
and requires byte equality with the compressed fixture before replay.

| Operation | Frames |
|---|---:|
| Whole cut | 1,113 |
| Already measured contours | 42 |
| Measurements | 158 |
| Distance lookup | 201 |
| Segment | 3 |
| Tidy | 3 |

Both optimized native and forced ASan/UBSan builds replay all 1,520
frames. The K comparator checks status, remaining credit, steps, visits,
transitions, counts, order and coordinate bits. Of 1,213 distinct frames,
844 fit the three-arm run. The bounds are 1,024 intervals, 2,048 source
words, 16,500 frame bytes, 5,000 metered steps and 1,024 destination
words for private measurements. Pilot has a five million step limit per
test and copies slice arguments on calls. Large cases run through the
native ABI as described in compiler workaround 13. The three arms also
cover 30 private cases, the Canvas exchange and
174 acceptance cases including f64 extrema and seeded random bits.
The status-only wasm32 export passes the same 174 cases under Node.

The original 32 dash tests and 51 painter tests run with the four
implementation files replaced by the adapter. The consumer is a real
dev dependency in the reverse direction. Both suites trace calls into
DashUnit.cut. The Rust source test scans the adapter and its own seeds.
A separate lexical check rejects direct reads of named authored arenas
outside cursor.lsrk and rejects a seeded bypass. It cannot prove the
absence of aliases or uncharged paths. The original fixture comparison
retains ten browser differences alongside 216 seam matches. Across
72 distance rows the maximum printed discrepancy is 0.0010. Of 360
stress draws 238 complete within the test budget.

The initial mutation check missed dropping the vertical term of a wide
length and inserting a held start twice. A 3e20 by 4e20 line and a closed
path with a final absorbed leg now detect both. The owner probe initially
expected eight steps. The interval arrival at the end brings the count to
nine. The final set changes four acceptance rules, one published credit,
41 geometry and metering rules, the reply-size decision and eight
session rules. Every mutant
must compile. Owner mutants must reach a failed assertion. The piece
cursor mutant skips the first paid arrival and fails with
`frame 0 trap 0 mismatch 3`. Bounded K arenas
test allocation refusal for intervals, output headers, segment points,
staged verbs and pieces.
System allocator failure was not injected. An ordinary exhaustion is covered separately
from a trap.

## Audit additions

Before the independent review, the native check passed from clean Git archives on Laser 378c10b8 and
then on its successor 2f0700f0. Both used rustc 1.100.1. The first run
predated the scalar math observer and had nine private K tests. The
1,514-frame stream had the same digest in both runs. The stock and
adapter versions of the four additional private Rust tests all passed.

The coordinator flagged three expressions in vendored GPU stroke and
raster code. The cutter itself joins only GPU types and path. The current
exchange test also joins the updated GPU stroke code. The updated copies
carry the upstream rounding fixes. All f32 arithmetic literals in the
cutter are bound before use.

The observer compares every scalar square root and floating remainder
in the dash modules with Rust libm 0.2.16 and the K base functions.
It returns the Rust libm result to the instrumented copy. The links to
the stock public crate and the integrated Rust painter stay separate.
On Linux x86-64 all 4,175,765 sqrtf, 21 sqrt and 142 fmodf calls matched
bit for bit. No platform result differed from libm. The maximum
distance was zero ULP for each operation. Results are specific to this host.

The original private push adapter ignored the measured coordinates when
they differed from the stored ones. It now forwards both and returns K's
growth flag. A line measured from (0, 0) to (3, 4) and stored from (2, 4)
covers this distinction. Four extra private tests run separately against
both the pin and adapter. They also cover missing pieces, empty lookups,
reversed segments, cursor reuse and exhaustion. The Rust panic for a
piece on an empty walk comes from an explicit K refusal in the adapter.

The point balance just before the first cut on a two-verb line costs 13.
With 12 points, arrival at the subpath is refused. With 13 and a 262,149
unit line using [1, 1], the transition guard refuses before another point
is charged. Shortening the line by one makes the guard pass. The first
lookup then runs out of credit. Both Rust and K check these outcomes.

A seeded early return on an unpaid verb initially survived. The outer
cut still reported exhaustion when the inner measurement incorrectly
reported success. The direct zero-credit verb test now rejects that
change. An unconditional split timed out on a curve. A flat quadratic
with exactly nine units of credit now rejects it immediately at the
measurement boundary. The invalid-tag return also has a direct check.

## Independent mutation search

The [raw results](oracle/kmutate.tsv) use seed 1 and at most 40 changes
per production file. The command in README.md joins each copy, checks
private tests and the owner, and compares acceptance and geometry
against committed data. A short unoptimized replay rejects early
mismatches. Passing copies still have to replay all 1,520 frames at O3.
A refusal here includes compiler errors, traps and failed assertions.
The separate 55 deliberate mutations in check.sh have stricter failure
checks. The two searches overlap.

| File | Seeded | Refused | Timed out | Survived |
|---|---:|---:|---:|---:|
| types | 0 | 0 | 0 | 0 |
| pattern | 18 | 18 | 0 | 0 |
| accept | 38 | 36 | 0 | 2 |
| cursor | 40 | 40 | 0 | 0 |
| unit | 40 | 36 | 2 | 2 |
| measure | 40 | 40 | 0 | 0 |
| walk | 40 | 39 | 0 | 1 |
| dash | 40 | 34 | 1 | 5 |
| Total | 256 | 243 | 3 | 10 |

The declaration file yielded no candidates. A run during development
missed an initial nonzero sum and the last batch that fits in an arena.
The sum now has a zero-pattern check. The same append and staging
functions take an item limit and run against a one-item capacity in the
private tests. Those tests also cover an empty header, a short header
and a failed verb push. Further measurement survivors required tests of
a failed piece push, an incomplete request, a close with no pieces and
a short leg absorbed by an already large f32 distance. The latter test
looks at the stored start of the next piece. Geometry alone masked it.

The table uses the last search for each file after adding these tests.
All three timeouts changed pop loops to continue at unsigned length
zero. The [ten remaining changes](mutation-survivors.tsv) have the
same observable behavior. The [audit response](AUDIT-RESPONSE.md)
details the two new rounding witnesses and publication limit check.

The seeded acceptance generator compared one million inputs against
the stock Rust crate. There were 670,034 unpaired, 176,540 inactive
and 153,426 active answers. The transport experiment also compared 20
cuts near the 4,096-item batch boundary under both adequate and
insufficient credit. The generated inputs cover streams of floats.
The dash crate has no text or byte grammar.

## Compiler and harness friction

The latest record imports accept fixed-width integer fields. Floating
point, nested records and arena arguments here still require the ordered
join. The Lean check of the joined owner includes the vendor code and
approves 455 of 599 sites, leaving 144 dynamic checks. The core without
the owner has 446 approved and 135 residual sites. The pattern check
approves 10 of 12 sites. These counts include the new batch and
publication paths. Residual sites retain their runtime checks. Geometry is tested through differential replay.

- A loop-local interval arena gave `[LSR1005] cannot consume outer moved value`.
  Moving allocation and use into dash_storage gave it a call lifetime.
- `native K build: paged owners have a private ABI` prevented use of the
  optional paged build. The native session uses the normal arena ABI.
- Building the observer with a different Rust toolchain gave E0514.
  The driver checks rustc against rust-toolchain.toml before building.
- Reusing generated bindings for an altered owner gave
  `undefined symbol: laser_host__ko8_DashUnit_f50f21bbf3b92d24_method1`.
  Each mutant now uses the binding emitted for its own library.
- Parsing the combined Cargo log as pure JSON failed with
  `JSONDecodeError: Expecting value` on a progress message. The linker
  reads the compiler-artifact records and skips progress text.
- The first observer probe returned `AssertionError` on the unqualified
  test name. The harness checks the qualified refusal test and runs
  the new rounding cases after the original stream. It parses the
  actual test summary. The JSON test runner reports counts without
  case names, so the M19 negative control isolates one case.
- The full freestanding wasm32 build fails with
  `<stdin>:1676:24: error: unknown type name 'LaserArena'`.
  A single Arena push reproduces the missing runtime. See the lane's
  BLOCKERS.md and the separate wasm_cut result in evidence.json.

## Timing and memory

The line16384 workload uses pattern [3, 5], offset -1.25, identity matrix
and 4,194,304 points of initial credit per cut. Each process accepts one
pattern, warms up with four cuts and clocks 128 calls through Pattern::cut.
It hashes the credit, run lengths and coordinates and drops the results.
The harness checks identical hashes and rejects dots or closed runs.
Preparation of the pattern is outside the timer. Process peak RSS includes
startup and warmup. Rust uses the release crate, K the native release
owner and optimized Rust transport. This includes the session lock, wire
conversion and result copy. The test stops at the centreline. Rasterization
is covered by correctness tests only.

[The nine paired samples](oracle/bench.txt) alternate which implementation
runs first. Median elapsed time per batch was 33.35 ms for Rust and 43.01 ms
for K. The median of the nine K/Rust ratios was 1.294, with values from
1.128 to 1.536. Consecutive Rust controls varied by a median absolute
4.4 percent relative to the first of each pair. K took longer in every
pair on this shared host. This workload does not establish parity. Median peak process RSS was 2,304 KiB for
both. This coarse reading cannot isolate arena retention or peak live
geometry. An earlier wait4 probe included the Python launcher's peak
of 20,736 KiB in every sample. These samples use the system timer's
per-process report. Linux reports KiB with -f %M. The macOS branch
converts the bytes from -l to KiB. Only Linux x86-64 ran here.

[An earlier run](oracle/bench-first.txt) with the default optimization
of the generated Rust binding, concurrent checks and no control measured
38.89 ms for Rust and 48.00 ms for K. The initial prototype before the
Canvas exchange is recorded in commit 8b50fd4f. These runs differ in
conditions and give no evidence of a speedup. Keep shipping Rust in place.
Profiling the integrated path and reducing boundary copies remain separate
optimization work.
