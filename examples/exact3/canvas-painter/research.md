# Canvas painter port study

## Scope and build

The port covers the nine source files of exact-canvas-painter. Seven
unchanged Rust test and fixture files drive the K library. The dependent
is exact-canvas-painter-dash. Its Rust unit remains external, as it would
for any caller implementing Unit. The K test doubles cover the adapters
used by the parent crate. This is an experimental native integration.
The shipping tree is unchanged.

The K-only build works with no Rust tree or lane variables. The
implementation retains the source join in oracle/vectors.py for the
shared geometry graph. Update 4 supports flat public floating-point
records across modules. Builds set -ffp-contract=off and disable Cargo
release LTO for the direct Rust links. On 3214567e the engine has
1,601 Lean-certified sites and 1,047 residual checks. Before the
publication change the same compiler approved 1,582 with 1,008
residual checks, up one approval from 335a4d45. The new publication
pass and the standalone definition added checked indexing. The
difference between those two builds includes the new code.
The area helper retains checked products and additions
on the 32-bit halves. The generated C checks those operations before using
the results. Tests include a zero side, an exact maximum and area overflow.
The smaller solid entry has nine approvals and seven residual checks. Those counts include the joined
dependencies. Residual checks remain enabled.

## Ownership, dependencies and costs

K validates framing, enums, numeric ranges and source text, then issues
commands in one transaction for every callback. A word loan holds the
allocation cursor, references, checkpoints, saves, clips, both paths,
versions of gradients and patterns, decoded source handles, paint state
and work counts. K requests a larger loan when a complete block will not
fit. The adapter grows it and retains any pending dash reply across
retries. A failed callback restores the generation before publication.
The compacting collector follows reference bitmaps, relocates roots and
drops transient commands after export. One retained handle is released
when its last K state disappears. A successful list owns its own handles.

K relinks the command chain in paint order. While the collector is
idle, K uses the forwarding word of each path and snapshot to number
distinct objects, then clears the temporary marks. Publication takes
linear time in the command count and constant additional K storage.
Rust creates and clones Arc handles at K's request. Two vectors hold
these opaque handles until the last command is converted. The old
path and gradient hash maps, revision address comparison, duplicate
Kind field and reversal of the paint list in Rust are gone.
The Rust boundary reconstructs GPU painter types and dispatches trait objects.
It lends decoded immutable pixels to K samplers. Counters in private Rust
tests read K's work fields, including verb visits during materialization.
The tests can force low credit by writing their retained field. The
adapter imports this field only in test builds. K selects each error, looks up the
canvas opcode, quotes source strings with the pinned Unicode data and
assembles Display text. Rust interns static reasons at runtime.

Vendor copies use the shared canvas list, matrix and opcode definitions
including canvas/codes, base snapshot 007 text validation and libm,
and the GPU painter. During
the port, local stroke expansion and blur estimation filled two missing
dependencies. After merging 4c2a6677 the adapters in strokes.lsrk and
paint.lsrk call the shared gp_expand, gp_kernel, gp_grow and gp_extent.
The remaining K adapters expose pooled runs and line bounds directly,
avoiding a pack to a second path format. No Rust geometry kernel is
used for translation.

Local helpers include a persistent word allocator, graph collection,
decimal diagnostics, signed floor division for clear spans and stable
merge of interleaved stop triples. Base order needs contiguous keys and a
mutable u32 permutation. The graph is a single u64 loan. The local merge sorts triples in that
loan, preserves duplicate order and normalizes signed zero. Unsorted
snapshots use three extra words per stop temporarily. The shared libm
routines supply sincosf, fused multiply-add, square roots, hypot and
Euclidean remainder. A finite binary32 squared distance uses the
binary32 root. Overflow uses binary64 hypot on the widened differences,
which matters at sharp stops. Nearest repeat selects the final texel
when the remainder is NaN, matching Rust min with a finite operand.

The collector walks the graph even when a callback did little work.
Key lookups scan linked versions, and pruning many distinct keys can be
quadratic. Storage retains its high water mark until drop. Header copying,
temporary arenas, path export and reference counts are unmeasured costs.
K shares geometry across callbacks internally. The Rust representation
can have different Arc addresses across separately published lists.
Trusted caller loans, handles and dash packets are assumed consistent.
The ABI tests cover the u32 ceiling, inconsistent pixel counts and
storage growth arithmetic. They use scalar lengths and constrained loans
instead of exhausting host memory. A trap discards the job with unknown charge.

## Reproduction and differential results

See evidence.json for pins, commands, exit statuses and counts. The
release vector harness links the scratch libm reference described in
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md). Its first run failed
with “requires panic strategy abort” until the standalone Rust program
matched the workspace profile. The 34 solid cases exercise byte
boundaries and seeded inputs over all composite operators. The scenes
harness adds image sampling, revision rollback, gradient kinds, clear,
strokes and blur.

The unmodified stock and integrated Cargo suites each passed 45 unit,
four hostile, two blend and 32 dependent tests. In separate copies an
observation pass inserts probes around the public entries without changing
the tests. The streams in oracle/callbacks.gz cover 76,747 callbacks
including 4,940 refusals and 6,923 image submissions. They contain input
bytes, retained credit on entry, image metadata and pixel hashes, errors,
command counts and a rolling signature over ordered paths, fill rules,
operators, clip transforms, sigma, solids and eight samples per shader.
The libm reference and K streams matched byte for byte.

The first trace comparison had 508 different callback signatures despite
green integration tests. The reduced oracle/f32.lsrk reported Pilot true
and both native arms false. Named f32 constants emitted unsuffixed C
literals. Explicit f32 complements in interpolation restored intermediate
rounding. The compiler update now suffixes f32 literals in
C. Four invalid texture maps exposed differences in quiet NaN signs.
The two trace producers normalize NaNs for comparison only.

The 466 engine and solid tests cover 329 compact sessions (406 callbacks),
34 solid vectors, 33 boundary groups and 70 private and edge checks.
A separate compiler regression checks binary32 interpolation.
Session selection excludes the large hostile
streams, unit exchanges and multi-list callbacks, and samples repeated
opcode failures. The full streams run on native. Hashes can collide and
the shader probes constrain only their coordinates. The integration and
these comparisons do not establish universal equivalence.

The additional oracle/limits.gz probes compare four constructor cases,
malformed inputs and 13 operation sequences at each remaining allowance
from zero through 48, with a second callback after each attempt. This
gives 1,293 callback attempts, including 1,070 successful results with
remaining point and blur budgets. Native probes compare formatted errors,
retention and dash counts too. All 33 generated groups run on all three
K arms. The private checks also cover loan retry, invalid UTF-8,
snapshot reuse and removal, dash charging and short diagnostic buffers.
Mutations in oracle/check.py and oracle/mutations.tsv require actual
failing K tests. A compile error alone fails the harness. A framing
mutant triggers checked overflow. No exhaustive mutation claim is made.

## Float comparison and storage observation

The third review found that a missing gradient color had the wrong sign
when the global alpha was negative zero. A direct comparison now checks
each float independently in addition to the existing signature comparison.
No rounding tolerance is used. NaNs are compared by class. The generator
enumerates each operand position in the recording grammar and also mixes
raw f32 and f64 patterns with ordinary colors, coordinates, extreme scales,
clipping and repeated callbacks. Variable payloads use representative
lengths. The private comparison checks offsets before interpolation, colors
before dithering and samples after it. A missing offset corresponds to the
binding's NaN sentinel. The Rust reference uses libm 0.2.16.

A separate [revision comparison](oracle/revisions.rs) includes the
original Rust gradient module directly. It tests one million paints
of an axis-aligned linear gradient, including duplicate keys, removals
of present and absent keys, exact and insufficient budgets and reuse
with no credit. K supplies the normalized key and decides whether the
caller must materialize a new snapshot. The comparison checks the
remaining credit, revision decision, stop ordering and every stop and
sample channel. The private Rust tests also check Arc identity.

The binding still lends its Vec to the K graph. The K allocation cursor,
reachability walk, forwarding addresses and reuse policy govern every
block. Update 6 loans are internal to one invocation. The host also keeps
the arbitrary Unit trait object supplied by its caller. A statically named
K operation cannot represent that stored host callback. No row is partial
because of host storage or dispatch. Nested record sharing does not replace
the source join for these private helpers and shared geometry functions.

The compaction probe checks the allocation cursor and the command list
after each successful and refused batch. The retained Vec capacity is a
high-water mark. Reuse after warmup establishes a bound on this workload
only. The other probes count binding completions only in a separate scratch
build. The ordinary integrated suites use uninstrumented glue.

## Audit changes

See [the audit response](AUDIT-RESPONSE.md) for the independent findings,
reproductions, toolchain update and new differentials. macOS arm64 was
unavailable for this run.

Two circle corners were evaluated in binary64 by native C. For a round
dot of width 0.6 centered at (1, 1), both coordinates of the second arc
centre must have bits 1065353215. The K code now rounds the far side
before subtracting the radius. A second Rust scene uses a 0.12 stroke to
exercise rounding in gp_expand. The GPU painter copies include its fixes
to stroke and both raster sites. Tests exercise gp_ramp and gp_events
directly because the translator produces commands for a separate renderer.
The joined canvas modules match their imported snapshot. The frozen
canvas and GPU type files match the merged branch.

The adapter now checks packet lengths, storage growth, image indexes
and public Centreline lengths before forming an ABI slice. The private
missing-gradient query returns a K sentinel that the binding converts
back to the Rust indexing panic. The boundary probe checks this on both
trees. It also duplicates an empty centreline with usize::MAX credit.
The K copy operation now separates failure from the returned allowance.
A first archive failed Rust compilation with E0502. Checking the image
handle in an argument closure borrowed the context also lent to K.
Converting the handle before taking the mutable loan fixes the conflict.
K handles the fieldless Exhausted conversion. The host now passes raw
image source bytes and the opcode to cp_label.

The added Rust cases include lists with multiple errors, rollback after
failed draws and cache invalidation. The tests in oracle/edges.lsrk cover
small allocation loans, callback replies, exact scalar and shader edges,
failure ordering and the internal graph. The diagnostics table checks
message bytes independently of the status probes.

## Fault seeding

The first pass used kmutate with seed 1 and 40 edits per local K
implementation file. It tested a fresh copy for every edit. The native
command joins the K from that copy, replays the committed vectors and
runs the private probes. The first two files used the K-only driver.
Later copies moved test dispatch into a C main to reduce compilation
time. The comparison and all engine work still run in K.

The 14 first passes rejected 510 out of 560 faults with zero timeouts.
The test set grew during the runs. The initial survivors and their
resolution are in oracle/faults.tsv. Reapplying those 50 edits with
the added tests rejected 42. Capacity tests target the corresponding
expressions in cp_capacity_for after its extraction. Six of those edits
preserve results. The other two could add billions of empty scan rows,
so cp_row and test_cp_scan_limits now exercise the clamped bounds
directly, including a canvas of height u32::MAX. The native mutation
driver counts compiler refusals and checked traps as rejections. The
fixed negative suite requires an actual failing test. See the audit
response for subsequent campaigns. The second audit rejected
553 of 560 after replaying the 13 initial survivors and one timeout.
[The ledger](oracle/second-audit-faults.tsv) maps these 14 edits to the
six new checks, one existing test and seven equivalence explanations.

A third [campaign](oracle/third-audit-faults.tsv) used seed 6 on all
14 implementation files. Of 248 mutations, 233 failed immediately
and seven more failed after extending the private tests. Eight were
equivalent. In particular the collector must unlink a shadowed definition
while keeping a different live ID between two versions. The public
probe separately checks the compaction call and lifetime of commands.

Update 7 retains the previous results for the twelve unchanged files
on 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039. Their 192 edits included
six equivalent changes. For gradient.lsrk and store.lsrk on
3214567e49a7c269f30b969994aa3e2fde1541a2, seed 7 selected 40 and
16 edits respectively. The [two survivors](oracle/update7-faults.tsv)
both failed after adding checks for a negative-radius root and a sample
before the first stop. Both failed again in isolation on all three arms.
All 56 fresh edits were rejected. No sweep timed out.

The next independent review verified the port on macOS arm64 and
identified an opportunity to catch early rounding in the native driver.
The added recordings change only gradient coverage. At pixel (9, 7) the
linear parameter is 9.5/64. With stops at 0.1 and 0.3 and opacity from
zero to one, rounding after division yields alpha bits 0x3e780000.
Narrowing both operands before division yields 0x3e77ffff. With stops
at 0.125 and 0.375 the two paths agree. Both recordings come from the
same Rust harness as the earlier cases.

On compiler 3214567e the unchanged full driver passed 466 cases and
the new gradient subset passed 45. The premature rounding mutation
failed at session 328 in the full driver and 34 in the subset. The
control alone with the ten private tests passed on the mutant. Repeating
seed 7 with two workers rejected all 40 gradient edits at the fast stage.
The [manifest](oracle/gradient-sweep.json) binds this result to the compiler
pin, sources, vendored files, scripts, test inputs and result ledger.
The other thirteen files retain their historical measurements above.

## Timing and memory

The named workload is solid source-over conversion. Each batch sweeps
all 65,536 byte channel and global alpha pairs, with a common checksum.
Rust uses the original private solid body extracted verbatim at build
time. K includes the native binding call. The shared host ran one warmup
and nine paired optimized batches with alternating order and a second
Rust sweep as noise control. The medians in oracle/bench.csv are
2,076,747 ns for Rust, 1,842,707 ns for K and 4,044,559 ns for control.
Paired K/Rust ratios range from 0.347 to 2.166 with median 0.897.
Control/Rust ranges from 0.726 to 2.226. Every checksum agreed.
The wide variation even between Rust sweeps on this shared machine
precludes drawing a speed conclusion from the medians.
Each loop uses a 16-byte output array and a scalar mode with zero heap
allocation by construction. This loop count excludes stack spills and
surrounding runtime costs. Running GNU time with format %M on the built
bench executable three more times measured 2,304, 2,308 and 2,336 KiB of
peak RSS for the combined process. Those readings include both engines
and the harness. They do not isolate either engine's footprint or measure
end-to-end callbacks.
This microbenchmark provides no basis for replacing shipping Rust.

## Compiler and Wasm

The native builds use the pinned compiler. A local depth binding before
arena indexing resolved a Lean loop cutpoint failure. The subtraction of
held credit needs the wrapping spelling inside its guard. Temporary
mutable subranges are unavailable through take, so the growth test
copies a 300-word header into a second loan. See the lane BLOCKERS.md
for the compiler outputs and reproducers.

Node passed all 34 solid cases using the installed Rust lld exposed as
wasm-ld-21 in scratch. Compiler update 4 supports the internal arenas.
An initial build then failed with undefined symbol __multi3. Clang
rewrote the division guards on blur width times height in cp_blur and
gp_blur_samples. The painter now computes the high half and carry
explicitly. Its Wasm export list comes from all laser_cp_ declarations
in the generated header. This keeps the unused GPU module entry private
and leaves its vendored K unchanged. The resulting module imports
nothing. Node invokes the actual translation ABI with five image
rectangles at exact and one-short credit.


Compiler 91ed8193 supplies the missing high product helper. On Linux
the reduced extent example linked to a 1,232-byte module and the engine
with all dependency exports linked to a 285,544-byte module. The check
continues to expose the painter ABI alone. Its 34 solid cases and ten
engine cases passed on this pin as well.
