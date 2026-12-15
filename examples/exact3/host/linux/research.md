# Linux port notes

[Observed] The stock Rust crate uses per-side modifier bits. A US keyboard
and a keypad interpret a code differently. The first workload is one
million codes cycling through 0..127, with an accumulated checksum,
two warmups and ten alternating pairs. Both implementations perform
a lookup without heap allocation. The ABI returns a status and a u32
with zero for a miss. Paired results include the generated wrapper.
This is an isolated baseline on a shared host. It cannot establish
replacement parity or whole-session memory costs.

[Observed] The host owns app callbacks and an engine with live
capabilities. Neither a borrowed byte slice nor a node ID can stand
in for those capabilities. See the interface in README.md. The
presentation boundary in tests/regressions.rs requires keeping an
unshown scene separate from the frame that still receives input.

## Keyboard, focus and raster checkpoint

The oracle links the stock crate and records exact answers. K packs
keymap words with NUL terminators. A per-side modifier mask preserves
a held sibling on key release. Reflection lets the four focus directions
share a strict comparison, including exact ties. The binary32 projection
happens after integer addition. Rounded boxes fit with i64 cross products
before ellipse cuts. Empty border interiors need a distinct side rule.

The reference and integrated adapter both ran the 72 Linux cases.
The adapter also ran the four exact-windows cases. These include a failed
presentation and the six exact2 page comparisons. Dashed borders retain
the reference's solid rendering. The original negative expectation for
that page remains active. The oracle file holds sampled primitive
inputs, including the explicit chord examples, PLACED rectangles and
divider cases. The full session inputs run in the original tests. They
are not independently replayable engine snapshots in Pilot.

The benchmark file records Rust ns, K ns, checksum, Rust allocator bytes
for the Rust arm and Rust allocator bytes for the K arm. Both allocate
zero in this loop. The K lookup uses no heap-backed object. The counter
cannot see a C allocation or measure a session's peak resident memory.

## State, publication and remaining Rust

[Observed] The session test now records size, stale and focus from
stock boot through a discarded stage, two presentations, focus on node
zero, clearing focus and a resize. The K replay compares those public
observations. The separate private receipt test exercises refusal,
retry, duplicate acknowledgement and a post surviving a busy pass.
The pointer transition keeps the first contact, refuses motion inside
the inclusive slop circle, asks for a scroller at the original point,
then stores that scroller across subsequent moves. A single u64 carries
an optional node with bit 32 set for presence. Zero is absent. The
next distinct value, 2^33, serves as a refusal or a disabled target
that leaves focus unchanged.

[Observed] K consumes each call or field token, chooses FIFO slots
and requests guard release before the synchronous wake. Native locks,
Arc, the Send callback and the opaque mail objects stay with the host.
K also writes the answer bytes. The host projects a borrowed Value
variant, raw number bits and child count or text. The K cursor requests
the next child at each depth. It uses plan's actual wire tag conversion
without exporting the plan arena. Inline and heap text share a wire tag.
The stock answers include signed zero and a NaN payload as raw bytes.

[Observed] The session driver asks for each engine run, snapshots all
ready queues before calls, then takes the mailbox, performs HTTP work,
sends commands and asks for the revision. The phase machine accounts
for immediate replies and retries a busy pass. K orders and deduplicates
image sources using a heap of indices into a UTF-8 pool. It selects
retained pictures by binary search. Pointer and typing decisions run
in K over the same persistent loans. The adapter performs the selected
engine, native keyboard and scroller operations.

[Observed] The label walk uses an explicit K stack and distinguishes
missing text from a present empty string. The scene walk uses K child
order, postorder focus, line positioning and fallback face geometry.
Rust still walks live scene rows, calls the provider, combines inherited
state and assembles controls and scrollers. Host retains the capability
map, the engine and its published and presented objects, timers, and
parts of the event and navigation logic. See the lane BLOCKERS.md
for retained line shares and examples.

[Observed] vendor/REVISION and vendor/SHA256SUMS identify the copied
K sources of engine/api, engine/core-engine, engine/core-link,
engine/core-plan, plan and scene. All 363 source hashes were checked.
Only the three plan declarations named in README.md are joined from
those dependency snapshots. At this merge core-link has predicates,
with no dynamic_images for product boot. A mock cannot run the actual
turns, revisions or native callbacks. There are no fabricated dependency
results or local substitutes for the missing engine. The integrated
harness keeps the original Rust dependencies in use. The GTK trial
and Wayland surface are platform-specific and were left alone.

[Observed] Base snapshot 005 supplies text, case tables, signed stable
order, number and fields, radix, integral and roots. The font parser
uses base_integer with a checked i32 narrowing and cursor in lx_bdf_num.
base_nibble handles digits in lx_bdf_bits and base_padded writes the
PPM dimensions. Local helpers still needed include lx_eq for an exact
byte word, lx_space for split_ascii_whitespace (which excludes vertical
tab), lx_visible for final spacing, lx_fit for the radius ratio, and
lx_pass for the host's post and quiet rules. directory and layout_graph
informed the choice of slices and explicit state. No example body is
shared by reference. The K font bytes are committed. The check verifies
them by decoding the actual BDF and comparing to Rust glyph results.
The separate builder consumes variable row counts and a caller-supplied
word table, constructs a contiguous index from the minimum code point,
then sizes and writes the Rust source. The host services file requests.
Six outputs matched the Rust script byte for byte. Twelve refusal paths
matched the error class and absence of output. Panic locations, system
error suffixes and the full formatting of diagnostics are not compared.
It never builds a fresh K table from Rust.

## Evidence and misses

[Observed] At compiler 2f0700f0 and rustc 1.100.1, 1,965 rows plus
33 private tests passed under native optimization, ASan/UBSan, Pilot
and freestanding Wasm. The 83 negative cases in oracle/mutations.py
each copy one call chain and change one result or condition. All 83
failed. The stock and adapted harvest agree on every row.

[Observed] oracle/mutations/ contains the initial default-budget kmutate
runs for all nine completed implementation modules. The probes join
the changed dependency closure from the copy and compare the relevant
committed vectors plus private transitions. Some cases pack multiple
vectors into one counted test. Later probes include the newly added
checks. The data files record the original line numbers before fixes.

| Module | Seeded | Normal refusals | Stalls | Survived |
|---|---:|---:|---:|---:|
| answer | 40 | 36 | 0 | 4 |
| bdf | 40 | 27 | 1 | 12 |
| font | 40 | 32 | 2 | 6 |
| frame | 40 | 34 | 0 | 6 |
| keymap | 19 | 19 | 0 | 0 |
| keys | 40 | 39 | 0 | 1 |
| pointer | 40 | 38 | 0 | 2 |
| remote | 40 | 38 | 0 | 2 |
| typing | 40 | 40 | 0 | 0 |

Two font mutants stopped making progress at the space and break
conditions on original lines 75 and 83. Their optimized and sanitized
processes were stopped individually. kmutate labeled those runs refused
after 326 and 122 seconds. BDF line 66 timed out. The table separates all
three from ordinary refusals. Explicit scanner progress guards now let
all three faults complete and fail their replay.

The new witnesses cover queue invariants and exact wire capacity, the
widest line and max-content offers, collapsed rounded borders, decimal
PPM headers, zero-size and one-pixel beam edges, contact release and
focusability. test_lx_bdf_edges covers trailing whitespace, signed limits,
overwide digits, exact table capacity, invalid bitmap and width, clipped
rows, a missing code, and a short atlas. The trailing-space case reaches
the end of the loan in the whitespace loop. Its less-or-equal mutant
reads out of bounds. Equivalent mutations are explained separately in
mutation-survivors.tsv. This is sampled coverage. The initial 33
survivors are historical observations, not a claim of a second clean
339-fault sweep.

[Observed] Earlier, each of the 11 implementation files was sampled with
kmutate FILE.lsrk --root . --max 1 --run './check.sh probe' using the
lane environment in each shell. mutation-results.tsv records the last
sample per file. The first reduced probe missed the F9 positive case,
the Back leave request, the enabled ground colour and a malformed DWIDTH.
The probe and private checks were expanded and those faults refused on
rerun. The equivalent row guard in font.lsrk is documented separately
in mutation-survivors.tsv. Sampling leaves many operators untested.

[Observed] Early integration measured all 72 Linux tests and four
Windows tests passing but still reported the following missing entries.

```
Bypass refusals 81 unexercised ['lx_contains', 'lx_empty', 'lx_progress', 'lx_resize']
AssertionError: ['lx_contains', 'lx_empty', 'lx_progress', 'lx_resize']
```

The corpus now exercises signed and zero dimensions, half-open edges,
a resize, and four progress values measured from filled pixels. The
unmodified tests and the harvest running against the adapter together
reach 109 bindings. The build driver supplies two more witnesses. Injecting one early error per binding must fail its
witness. This detects an absent call path. The value comparisons come
from the separate unmodified tests and stock harvest. The bypass fault
is inserted into the scratch generated module only. The caller's
storage, wake delivery, thread scheduling, clock, GTK and compositor
failure traces remain outside the differential corpus.

[Observed] The first freestanding attempt failed twice with

```
wasm32 clang failed (exit status: 1):
clang: error: unable to execute command: posix_spawn failed: No such file or directory
clang: error: linker command failed with exit code 1 (use -v to see invocation)
```

The scratch driver gives Clang the versioned command name it looks up,
then executes the existing toolchain's wasm-ld. The early counted-loop
Lean failure was avoided with an explicit cursor. The compiler owner
has since reported a fix. A missing saturating unsigned conversion
required a checked binary32 threshold and a signed conversion. Borrowed
record fields, transferable shared handles and native callable values
remain limiting. See the lane blocker report for minimal examples.

## Measurements at the updated pin

[Observed] On compiler 2f0700f0 the joined library had 945 approved
checks and 616 residual checks.
The totals include the shared helpers. A residual remains checked at
runtime. These counts give no proof of native transitions or termination.

[Observed] One million seeded compositions per chord, width and wrapping
entry matched the stock crate. The exhaustive run checked lowercase
and whitespace for all 1,112,064 Unicode scalar values. There were 499,968 additional malformed
UTF-8 trials for each of those interfaces. For the BDF path the full
input matched 95 advances and 1,710 rows. Six separate refusals and a
million fragment trials checked signed widths, bitmap digits and the
first rejected line, including 416,286 malformed tokens. Those fragment
expectations use Rust's number and hexadecimal operations from build.rs.
They do not run a million Cargo builds or compare general diagnostics.

[Observed] 4,096 binary32 samples per function matched libm 0.2.16
for roundf, floorf and hypotf. Results other than NaN use exact bits,
including the sign of zero. NaNs compare by class. Against this host's platform
math the first two agreed. There were 34 hypotf differences up to one
ULP. The distinction matters at a finger's slop threshold. The K choice
follows the shared libm reference.

[Observed] For a million Held::bit lookups the medians of ten timed
runs were 3,795,439.5 ns for Rust and 3,588,786 ns for K. The paired
checksums were 1,992,083. Neither arm charged the Rust allocator.
The ranges overlapped widely on the shared machine. See the raw pairs
in oracle/bench.txt. Timing covers only this lookup including the
binding, with two warmups. It says little about staging or presenting
an actual scene.
