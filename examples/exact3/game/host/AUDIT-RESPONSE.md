# Response to the independent game/host audit

## Round 3 at aa4e82d684

The independent reviewer reported zero mismatches in 6.4 million
comparisons on arm64 macOS. This response covers both findings and
the three observations. My checks ran on Linux x86-64 at compiler
3214567e49a7c269f30b969994aa3e2fde1541a2.

### R3-1. Empty profile arguments

[run.sh](oracle/adapter/run.sh) uses the Bash plus-alternate expansion
for the optional array under nounset. The debug invocation supplies zero
extra arguments. Release supplies exactly one, --release. I checked both
expansions with Bash 5.2 and ran both host and mount profiles. I have no
local Bash 3.2. The reviewer ran the same expansion under macOS Bash 3.2.

### R3-2. Audio constants and fault a1

The audio.rs row is partial at rung 2. Its six constants come from
audio.lsrk. The native comparison calls gh_audio_limits against the stock
crate. The integrated build uses these values at compile time. Rust keeps
AudioPull and MobileAudioStream.

The generator now reads the public name set independently from the
original Rust files. Both executables must print the same 18 values.
In a disposable copy I retained the original audio.rs declarations as
in a1. The integrated check failed in prepare.py with all six missing
names. Each constant also has a separate K fault.

### Rust-free checks for n8 and n9

The tests in [tests/audit.lsrk](tests/audit.lsrk) have matching public
Rust probes in [probes.rs](oracle/adapter/probes.rs).

- n8 changes both mask literals to 0x7f000000. test_gh_finite_edge
  checks the exponent transition, maximum finite value, infinity and
  NaN, then checks the inset and the projection at w = z = f32::MAX.
  The anchor is visible at (640, 400) with depth 1.
- n9 accepts zero as a terminator. test_gh_nul_origin checks bytes
  0, 1 and 2, a missing terminator, and a NUL following wake. The
  marked NUL with a real terminator starts the body at byte 10.

I seeded the two edits separately and ran bash check.sh k. Each run
failed 1 of 44 direct tests on all three arms at the expected name.
The clean crate export passed 48 replay groups, all 44 direct tests,
all 92 Wasm exports and default-stack queue compaction without Rust.

### Base snapshot

The refresh tool compared vendor/base/text.lsrk with 007 and reported
zero copies. The stale list predates that content. check.sh records the
newest matching snapshot by byte comparison. A disposable 008 with the
same contents passed. Changing its bytes failed. Standalone exports
verify the digest of the vendored file.

### Adapter dependence and a2

The 37 ordinary runtime entries each have two controls. The first
interrupts the entry. The second changes an answer after K runs, including
mutated storage for unit results. For a selected input a Rust fallback
then replaces the changed field with the fixed stock answer or its private
protocol encoding. The dependency check requires the changed answer to
fail and the fallback to erase that failure. Both positive client builds
run the same probes. The controls share an instrumented binary.

I also replaced gh_write_plan's answer with an equivalent Rust calculation
after calling K in a disposable adapter. The skip check still observed
the call. The result check stopped at “K answer ignored”, gh_write_plan.
The stopped-run probe now asserts the first batch as well as the suffix.

### Additional limits and mutation survey

The binding takes u32 lengths. K now handles origin words across spans.
The Rust adapter bounds each transfer of pixels, anchor rows, record
names, posts and envelopes. The new public probes cover split UTF-8,
atomic refusal of an incomplete pixel buffer, long record refusals,
queue refusals and first-match anchor lookup across batches. See
[research.md](research.md) for a separate Linux test beyond 4 GiB.

The fast stage replays the committed Rust answers. Only survivors go on
to direct tests. On this pin the view sweep refused 38/39, including
32 by replay. The remaining low mask bit is equivalent as documented in
[mutation-survivors.tsv](mutation-survivors.tsv). The original byte
sweep refused 40/40. After adding segmented origin parsing I repeated
only bytes.lsrk. It refused 40/40, 25 by replay. No sweep timed out.
[mutation-survey.tsv](mutation-survey.tsv) identifies each input set.
The old pin and earlier joins remain historical. The seed cache also
keys the compiler, scripts, K sources, tests, vectors and vendor files.

## Round 2 history at ff3c572c

The reviewer found zero mismatches in 929,723 comparisons and confirmed
the file statuses and rungs. The remaining issues were missing tests for
the visibility predicate and a line count error in every coverage row.

### R2-1. Projection boundaries

`oracle/vectors.rs` asks the original Rust crate to project both
`[1, 1, 1]` and `[-1, -1, 0]` using the identity matrix and a 1280 × 800
viewport. It repeats the cases at `m[15] = 1.0000001e-5` with the corner
coordinates scaled by that value. In both cases, `test_gh_vector_28`
expects both corners to be visible. For each matrix the replay also
varies one coordinate at a time across each of the six faces. It tests the exact bound and the adjacent representable
f32 on either side while the other coordinates stay inside.

`oracle/mutate.py` makes each comparison strict separately and requires
a replay test to fail. This covers the reported upper depth (s1), lower
x (s3), and upper y (s4) mutations plus both opposite screen bounds
and the lower depth bound. The original projection code already agreed
with Rust. The replay refused all six strict comparisons.

### Coverage counts

`coverage.csv` now counts newline bytes as `wc -l` does.
`oracle/evidence.py` checks the file set and each count against the
Rust checkout. The 18 rows account for 4,953 lines. Five complete
sources have 688 lines, two partial sources have 296, two untouched
platform files have 94 and nine replayed test files have 3,875.

### Mutation survey

I ran the following command for each of the nine top-level K files,
with TMPDIR set to a writable scratch directory and the compiler
environment from the README.

```sh
kmutate "$file" --root . --jobs 2 --run 'bash oracle/sweep.sh' --out "$TMPDIR/$file.tsv"
```

The runner joins the K implementation in the disposable copy, compares
every script with the committed Rust answers and runs the direct tests.
The default sample seeded 319 changes, including 39 for view and zero
for types. The initial runs refused 272 with zero timeouts. I replayed
the 47 survivors individually with the added cases, trying every matching
operator when the same token appeared twice on a line.

The new cases rejected 31 more changes. The Rust vectors cover an
incorrect origin prefix, placement overflow and thin viewports around
pixel thresholds. `tests/bounds.lsrk` checks short anchor buffers,
hidden rows, placement and staging limits, queue restore and overlapping
compaction, refusal messages, invalid scale, byte equality and raw
pixel guards. Across the sample, 303 changes were refused and
[mutation-survivors.tsv](mutation-survivors.tsv) explains each of the
16 equivalent changes. The survey is separate from the repeatable
fault checks in `bash check.sh`.

### Final checks

A fresh export of b06d4da1b passed `bash check.sh k` with new build and
cache directories and no RUST_TREE, EXACT3_BASE, LANE_ROOT or KPORT set.
The replay suite passed 50/50 and the direct suite passed 39/39 on all
three native arms. Both suites include the same two base tests. All 87
distinct tests passed on Wasm. The default-stack compaction probe also passed.

The full run regenerated byte-identical answers and K from 13,358
fixture operations and 965 additional operations. Rust 1.100.1 passed
125 host and 123 mount tests in debug, 73 host and 102 mount in release,
and 10 supplemental API probes on each build. Stock and integrated names
and outcomes matched, including two ignored mount tests in debug and one
in release. The integrated probes refused nine changes to the K archive.
The K tests refused all 56 seeded mutations, 39 in isolated tests and
17 in replay. [evidence.json](evidence.json) lists each fault and the
results with the current compiler pin.

## Round 1 history

The following findings and run counts refer to the first audit.
The audit reviewed c1d03708. The changes here address its eight findings.
[coverage.csv](coverage.csv) accounts for five complete sources, two partial
sources, two untouched platform files and nine replayed tests. Rung 3
applies to the covered work in 16 files. Independent confirmation is
reserved for the coordinator.

### 1. Four accepted mutations

Added the following requests to the independent Rust answering pass in
oracle/vectors.rs. Regeneration must match both oracle/vectors.gz and
oracle/embedded.lsrk. oracle/mutate.py introduces each fault separately
and requires a failing replay test. The additional integrated checks use
the public Rust API against the same archive with one fault at a time.

| Seed | Added input and expected answer | Integrated probe |
| --- | --- | --- |
| m04 | Empty word between the origin prefix and terminator gives Device at byte 9 | empty_origin |
| m07 | Gain 65 is refused and a loss can still take the reserved slot | only_loss_can_use_last_slot |
| m10 | Zero depth at the first positive w above the cutoff remains visible | near_plane_is_visible |
| m11 | An infinite inset in any of four positions fails validation | infinite_inset |

The replay also includes adjacent threshold bit patterns, nonfinite
and negative insets, invalid legacy focus, a thin viewport and a
released sample held across a stopped run.

### 2. Checkout isolation

check.sh locates the crate by its own path, reads RUST_TREE and uses
the configured tools and caches. Each invocation gets a fresh directory
under CARGO_TARGET_DIR. It writes evidence only beside the invoking
script. No check sources a machine-specific setup file. The K-only
command `bash check.sh k` consumes the committed K, including the 48
replay groups. It needs no Exact3 checkout or generated Rust binding
as input. The full command rebuilds the answers and compares the files.

### 3. Rust toolchain, profiles and evidence

The driver selects the toolchain named in RUST_TREE/rust-toolchain.toml.
Private workspaces copy that file and the game workspace's full profile
section, including dev optimization level 1, release overflow checks
and one codegen unit. The driver compares cargo and rustc versions.
oracle/evidence.py checks the profile text and toolchain files, uses
separate per-package logs and matches test names and outcomes. Rust
linking uses Cargo's JSON artifact paths. No test binary path pattern
is needed.

### 4. Record ownership

K now selects the identity in gh_field_key, decides whether the writer
runs in gh_changed, and invalidates the identity in gh_whole. The adapter
drops the previous S only when K invalidates it. This preserves the
original immediate release. Keeping S alive across whole would change
destructor timing. The whole_forces_same_fields probe checks release,
skipping and republication. Both test_gh_identity and the integrated
m09 mutation detect a missing invalidation.

The record.rs row is partial. Rust still holds S, invokes its PartialEq
and drop, and calls the writer. K owns staging, logical capacity, refusal,
identity transitions, sequence and output commit. lib.rs stays partial.
Unused frame layouts were removed. Frame and timing types, registration,
world dispatch and GPU reexports stay Rust. All Rust test files are
replayed, including the three with earlier K restatements.

### 5. Callback unwind

Before the adapter change, retry_after_callback_unwind passed on stock
Rust and failed on the integrated queue. After the tick panic the observed
Rc count was 1 and the expected count was 2. Delivery now guards device
loans until K releases the prefix. Its destructor restores every moved
object on refusal, fixture early return, tick panic or stop panic. The
probe checks occupancy, reference ownership, physical release, retry
order and counts on both builds. A callback returning Err still poisons
the queue as before.

### 6. Five gaps in integrated coverage

oracle/adapter/probes.rs supplements the unchanged host and mount suites.
oracle/adapter/mutations.py relinks the same Rust client against nine
separate mutated K archives. Each expected assertion must fail in its
named test. Build failures do not count. In addition to the four cases
above this checks m05 tier_edge, m08 old_envelope_refuses_focus, m09
whole_forces_same_fields, m12 two_pixel_floor and m14
stopped_run_keeps_release. For m14 the equivalent fault clears the
release byte on the new in-place compaction path. Run
`bash check.sh integrated` to repeat these checks independently.

### 7. Wasm stack

gh_keep slides live rows and post bytes forward in physical order and
remaps delivery indices with a 65-byte table. It no longer allocates
a second 66,916-byte queue. oracle/stack.lsrk and oracle/stack.mjs
exercise overlapping compaction of a 65,535-byte post on the default
Wasm stack. The combined fixture suite uses a 4 MiB stack because
its callers allocate large test buffers. README.md records the linker
arguments. Both runners check the result byte as well as status.

### 8. Library identity, Lean and ABI limits

- The adapter links libapi.a from the verified native API build.
  prepare.py generates no K. The existing Rust mutation fixture supplies
  alternate limits, rounding bias and elapsed periods to shared K helpers.
- The API has 172/382 Lean approvals and 210 residual sites. The suite
  has 610/1034 and 424 residual on each target. Residual runtime checks
  remain enabled.
- Inline event words and adapter slot IDs are separate conventions.
  gh_free_slot returns 65 for an out-of-range identity. gh_peek returns
  tag 4 for a missing row. test_gh_payload_mode checks both plus the
  maximum admission limit. The queue size and matrix length remain typed
  caller preconditions. Short buffers can trap.
- The pan test binds its 0.1 step to a typed f32 local. check.sh rejects
  duplicate top-level names after joining sources.

The earlier benchmark is historical. This response makes no speed
or memory parity claim. See [evidence.json](evidence.json) for the
rerun counts and [research.md](research.md) for limitations.

### Reproduction

I exported the crate alone from commit 8f56a85b into a fresh directory
and invoked its script from elsewhere. With RUST_TREE, KPORT and lane
variables unset, the K-only check passed all 78 tests and the small-stack
probe. The full run used new build and compiler-cache directories, an
initial RUSTUP_TOOLCHAIN of 1.93.1, the reference RUST_TREE and explicit
pin variables. Both Rust builds selected 1.100.1. The full check caught
51 K mutations and nine integrated mutations. Its evidence.json matched
the original rerun byte for byte.
