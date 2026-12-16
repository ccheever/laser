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
engine/core-plan, plan and scene. All 406 source hashes were checked.
Only the three plan declarations named in README.md are joined from
those dependency snapshots. At this merge core-link has selectors and predicates,
with no dynamic_images for product boot. A mock cannot run the actual
turns, revisions or native callbacks. There are no fabricated dependency
results or local substitutes for the missing engine. The integrated
harness keeps the original Rust dependencies in use. The GTK trial
and Wayland surface are platform-specific and were left alone.

[Observed] Base snapshot 006 supplies text, case tables, signed stable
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

[Observed] The audit updated the joined dependency inputs to the
revision recorded in vendor/REVISION. The driver resolves executables
and libm from Cargo JSON. It verifies the unmodified test directories
and compares the actual Linux test names in both builds. It writes
evidence and timings under the target. The Linux x86-64 run used a
git archive extraction with before and after content hashes. The
standalone library and replay also ran with RUST_TREE and EXACT3_BASE
unset. macOS arm64 execution remains unverified.

[Observed] A repeat on a warm target failed with
`panicked at host/linux/build.rs:2:71: called Option::unwrap() on a None value`.
Cargo used a previous adapted build script for the stock run because
the scratch copy retained timestamps older than the adapter. The driver
now copies file contents and permissions with fresh modification times.
The stock build runs without LX_CHECK_DIR. The snapshot preflight also
rejected a modified radix.lsrk in a separate archive with
`vendor/base/radix.lsrk differs from base snapshot 006`. All 17 base
sources, including number and radix, match the published 006 index.

[Observed] Catching panics from the pinned dev build exposed an incorrect
pixel miss when a public frame had less storage than its dimensions.
K now returns a distinct refusal, even though an out-of-bounds coordinate
still returns absence. Twenty-two saved panic and success outcomes cover
this difference, a scale whose square overflows even with an empty
source, dimension overflow, alpha multiplication and rectangle edges.
The six short-frame cases distinguish transparent, clipped and visible
writes. An eight-word input in the first guard replay caused
`"passed":2022,"failed":6`. Giving the test the full 33-word raster
descriptor corrected it. The pixel loan remains one word.
Checked conversions protect usize indices and loan sizes. The generated
Rust binding checks every slice length with u32::try_from. Unpacking a
low word from a tagged u64 or reinterpreting a signed coordinate is a
bit projection. A single portable loan is limited to u32 elements.

[Observed] Superseded: before the audit, on compiler 2f0700f0, kmutate
used the grouped probe command, and its rows were later replaced by the
replay-based run described in the audit response section. Those results came from
the dependency closure in each changed copy. Every implementation
module had a run. The probe compares its groups of committed vectors
and private checks. It packs repeated shapes into a single loop. Line
numbers in the TSVs identify the code before subsequent fixes.

| Module | Seeded | Refused | Timeouts | Survived |
|---|---:|---:|---:|---:|
| answer | 40 | 40 | 0 | 0 |
| bdf | 40 | 35 | 0 | 5 |
| font | 40 | 39 | 0 | 1 |
| frame | 40 | 28 | 1 | 11 |
| host | 40 | 33 | 0 | 7 |
| keymap | 19 | 19 | 0 | 0 |
| keys | 40 | 39 | 0 | 1 |
| paint | 40 | 29 | 0 | 11 |
| pointer | 40 | 40 | 0 | 0 |
| remote | 40 | 40 | 0 | 0 |
| typing | 40 | 40 | 0 | 0 |
| Total | 419 | 382 | 1 | 36 |

Changing the scale loop bound to include the end caused a 55-second
timeout. K now refuses a zero-length step. The same fault is also
seeded in the ordinary check. Remaining witnesses include a soft break
after the longest line, a rounded border with a visible hole, maximum
signed edges, the last mailbox pass, focus visibility, nonsecure fields,
role dispatch, an exact-depth label stack, short scene loans, a missing
BBX argument, advance 255, row 65535 and successful write completion.
See mutation-survivors.tsv for unchanged behavior. All original probes
are sampled results. This table does not claim a second full sweep.

An intermediate negative run reported `"passed":1,"failed":110`.
The isolated fault removed the intersection endpoint check. Another
overflow in the width calculation masked the omission. The regression
now also uses a negative endpoint whose wrapped value would yield a
representable width. A diagnostic attempt to build all deliberately
faulty programs for Wasm produced `wasm32 Lean certify gate failed
(3785/5381 sites Lean-certified)` on the mutated lx_edit loop. Negative
cases run in the three laser test arms. The production and positive
programs carry no such mutations.

The previous run had two hung font mutants and a timed-out BDF scan.
Both scanners gained progress checks. These earlier faults remain in
the explicit negative suite. The final font probe on the new source
also exercises consecutive soft breaks after the widest line.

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

## Audit response, compilers 9d7587d8 and 335a4d45

[Observed] An independent audit (AUDIT.md in the lane, answered in
AUDIT-RESPONSE.md here) refuted frame.rs and build.rs. Frame drawing
divided by zero for a rectangle or rounded clip with a negative size,
and K answered where the debug Rust oracle panics on i32 overflow in
inner, raster, text, picture and nearest. The lesson is the one R12
states: a debug panic is a result. Every signed operation Rust checks
now has a K guard in front of the wrapping arithmetic, and the K refusal
becomes the adapter's panic. The vectors missed this because no fixed
input had a negative size; a generator found it in its first case.

[Observed] oracle/geometry.rs is that generator: one million inputs per
entry point (draws, inner and rectangles, snap, nearest) against the
stock debug crate, panics compared as refusals. Linked against the
audited K it stops at draw case 0 with `K error in draw: DivZeroTrap`,
then at `inner case 2` and `nearest case 0`. On the current K every
input agrees.

[Observed] build.rs now reproduces each panic text of the stock script:
key names, code points, ParseIntError kinds, assert_eq values and the
overflow messages. oracle/fonts.rs runs the verbatim stock body on one
million generated fonts plus two rows of 2^30-1 and 2^30 digits (14 s,
1 GiB peak), and prints 154 font vectors that the K replay compares
byte for byte. The earlier check tested refusals by substring.

[Observed] The integration stage used to prove only that K was entered.
It now perturbs every visited binding's output (return value, or every
element of its output slices) and requires the harvest or a stock test
to change. Eight paint and measurement bindings were unobserved at
first: the stock pixel tests compare with a tolerance. The harvest now
hashes four whole frames, and the K-backed tree prints the same hashes
as stock Rust.

[Observed] kmutate ran 40 faults per implementation file (19 for
keymap) with the full replay as the command; oracle/mutations/ holds
the rows. Survivors were boundaries with no vector on one side (the
`rx*ry` limit, a border edge past a valid inset, the panel shape, codes
next to u32::MAX), diagnostic fields the replay never compared, and a
few equivalences listed in mutation-survivors.tsv. Each survivor that
got a vector is also seeded in oracle/mutations.py, so the ordinary
check proves it is refused.

[Observed] Two harness defects of my own appeared on the way. Editing a
test while a full check ran mixed new tests with the old joined source
(one spurious failure), so every full run now starts from a `git
archive` of a commit. Rows that emit no K test shifted the test numbers
of later rows, and the negative suite pointed 28 seeds at the wrong
tests until each such row got a placeholder test.

[Observed] On 9d7587d8 the joined library had 1,091 Lean-approved sites
and 732 residual run-time checks (979 and 635 on 2f0700f0); the new
guards account for most of the rise in both. On 335a4d45 the same
source has 1,100 approved and 734 residual; the compiler notes say
counted loops now replay their endpoint bounds, which can add sites.

[Observed] The final check ran from a `git archive` of commit
34df83410e on 335a4d45 and passed every stage in 14 minutes: 2,224
replay cases on the three laser arms and on Wasm, 147 of 147 seeded
faults refused, 1,000,000 generated inputs per entry point (text,
BDF fragments, whole fonts, five geometry entry points), 72 + 4
integration tests, 109 bypass witnesses and 108 result-use witnesses.
The table is in AUDIT-RESPONSE.md. The kmutate sweeps were kept with
the pin each ran under (frame, remote, font, keys, keymap on 9d7587d8;
the rest on 335a4d45, bdf straddling the replacement) because no
implementation file changed after its sweep.

[Observed] Compiler 335a4d45 adds shared records, loans of K arenas
across files and private function parameters. Its notes suggest
moving storage into K where a row is partial because Rust holds
storage. That does not reach either partial row here: host.rs is
partial because the product engine and its capability handles
(`dynamic_images`) do not exist in K, and paint.rs because the applied
scene belongs to the engine. Rust keeps the scene for the length of an
application callback, so even with shared records K could only hold a
copy. The `fn` parameter form now passes parsing (repro/callable.lsrk
fails with LSR0105, "function parameters require a private function")
but still cannot take application code supplied at run time. I did
not attempt the storage move in this round; it is the next work for
host.rs's session maps.

[Observed] `./check.sh bench` on the same archive and 335a4d45 passed
every stage again and wrote oracle/bench.txt: ten paired runs of a
million Held::bit lookups (columns: Rust ns, K ns, checksum, Rust and
K allocator bytes). Medians 2,662,718 ns Rust and 2,697,775 ns K; the
paired differences (K minus Rust) split five and five, median +63,274
ns. The pair order alternates and Rust's time follows it: 3,022,586 ns
when Rust runs first, 2,316,277 ns when it runs second, while K stays
near 2,697,000 ns either way. The comparison is inconclusive, so Rust
stays the shipping path for this lookup. The checksums are 1,992,083
and neither arm allocates. The order effect, not the binding, is the
largest term; a fairer harness would warm both arms before each pair.

## Audit round 2, compiler 3214567e

[Observed] The second audit (reviewer opus, AUDIT.md in the lane,
answered in AUDIT-RESPONSE.md) found the port VERIFIED WITH GAPS. Two
gaps were limits.

- B2: Rust's corner cut multiplies `4*rx*rx` before `ry`, so with
  `ry = 0` it overflows where `rx*ry` does not. K had reassociated the
  product. The fix is one more term in the guard. The lesson is R12
  again: evaluation order is part of the result when overflow is a
  panic.
- H2: K's output is a u32 slice, so a table past 4 GiB cannot be
  written. Stock Rust writes it. K now refuses with a message saying
  so, after every check Rust makes, and keeps no rows once a lower
  bound shows the table will not fit.

[Observed] H2's limit cannot be compared with stock Rust at size:
the stock body would build a 6.4 GB string on a shared machine. I made
the limit a parameter inside K instead. The build calls it at u32::MAX
and the oracle at small limits, compared with the stock output length
on every generated font (2,387,548 comparisons). This tests the logic
at both sides of the bound, but not the constant itself. That constant
is stated in the coverage row.

[Observed] The audit's partial-bypass question exposed a weak check:
one changed row per binding proves K's answer is used somewhere, not
everywhere. A trace of the calls made by each harvest row
(`LX_TRACE`) now lets the twelve direct bindings demand a changed row
on every row of their kind. For the other 96 bindings the rule cannot
be that strict: a changed paint output often leaves a session row the
same, so the counts are recorded but not required.

[Observed] Sweeping the edited files again found guards whose two
sides were covered only by accident. The `below` test made the `last`
test redundant, `review 60` hit both, and an inner radius check was
shadowed by the inset check for every input I first tried. Picking each
vector so that only one guard decides took longer than writing the
guards.

[Observed] `./check.sh bench` on the archive of 2fabcf7db8 and
3214567e passed every stage again and rewrote oracle/bench.txt. Medians
of ten paired million-lookup runs of Held::bit: 3,611,924 ns Rust and
3,256,832 ns K. K was faster in 7 of the 10 pairs, at a load average
near 65. A 7-3 split is far from significant (two-sided sign test
p = 0.34), and the previous run at 335a4d45 went the other way. The
result is inconclusive and Rust stays.

[Observed] Partial rows. The table of outstanding calls moved from a
Rust `HashMap<u64, Capability>` into K (`lx_call_put`, `lx_call_take`,
`lx_call_count`). K decides where a call goes and when it is answered;
Rust stores the opaque capability in the slot K names. The protocol
took three return codes in one u64 (slot, refusal, grow-to), because a
K export cannot return a record across the boundary and the table must
grow from the Rust side. host.rs keeps 783 of 971 lines (786 before).
The step is small. The rest of host.rs needs the engine boot, the
application callbacks and the public `paint::View` maps, which are the
blockers in the lane BLOCKERS.md, not missing time.

[Observed] Compiler 3214567e: Lean approves 1,113 sites with 757
residual checks on the final source (1,103 and 740 before the call
table moved into K; 1,100 and 734 on 335a4d45 before the round-2
changes). `laser test` now exits 1 when a test fails and
reports entry errors separately. The check now fails on any entry
error.

## Measurements at the earlier pin (2f0700f0)

[Observed] On compiler 2f0700f0 the joined library had 979 approved
checks and 635 residual checks.
The totals include the shared helpers. The archive matched 1,987 Rust
vectors and passed 41 private tests on optimized native, ASan/UBSan,
Pilot and Wasm. The three laser test arms rejected all 120
deliberate faults. All eleven unmodified module probes passed in the
archive with 1,070 grouped cases. These probes group comparisons
differently from the full run. The production source passed laser check
with zero diagnostics. A residual remains checked at runtime. These counts give no proof of native transitions or termination.

[Observed] One million seeded compositions per chord, width, wrapping and
measurement entry matched the stock crate. The exhaustive run checked lowercase
and whitespace for all 1,112,064 Unicode scalar values. There were 499,968 additional malformed
UTF-8 trials for each of chord, width and wrapping. Three metric
overflows also produced the expected refusals. For the BDF path the full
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
runs were 3,452,403 ns for Rust and 3,714,607 ns for K. The paired
checksums were 1,992,083. Neither arm charged the Rust allocator.
The machine was shared with other builds. See the raw pairs
in oracle/bench.txt. Timing covers only this lookup including the
binding, with two warmups. It says little about staging or presenting
an actual scene.
