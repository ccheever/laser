# GPU device audit response

Three independent reviews covered 29 Rust files. [Coverage](coverage.csv)
lists 11 complete implementations, 16 replayed test files and two
partial implementations. [Evidence](evidence.json) records the
comparison made by [check.sh](check.sh). Its final run (run 21, from a
fresh clone of the branch, compiler 3214567e, rustc 1.100.1, after the
third audit) exited 0 with "63947/63947 whole three-arm vectors, 41
mutations refused", "16 full-size large Pilot jobs passed" and "49 of
49 canaries detected".

## Third audit (REFUTED, B1 to B3)

The third audit (at `31a620780c`, compiler 3214567e) found one wrong
answer, in the published Handle table (B1), and two notes on where the
evidence lies (B2, B3). It held src/validate.rs, validate/commands.rs,
validate/table.rs and validate_compute.rs complete at rung 2, and every
device and bypass seed it tried was refused by the check. Each finding,
the change, and the check that now covers it:

### B1. A committed handle was lost after grow then cancel (wrong answer)

`gd_handles_grow` reinserted rows in old row order, so a creation staged
in the open frame that had wrapped to row 0 could land before a
committed row with the same home. `gd_handles_cancel` then emptied it,
and lookups, which stop at the first empty row, no longer reached the
committed row.

Watched fail first:
- `test_gd_handle_grow_cancel` (shared/tests/handle.lsrk) is the
  auditor's reproduction: generation 1, 4 rows, Buffer 3 committed,
  Buffer 11 staged (same home, wraps to row 0), grow into 8 rows,
  cancel, use Buffer 3. Before the fix it failed on all three arms.
- `grow_cancel` in shared/probe.rs runs that reproduction and 20,000
  sessions of the auditor's shape: rows start at 2 and grow to 2n+1 on
  112, 1 to 6 committed creations, 1 to 8 staged ones, cancel, then a
  use of every index 0 to 63, each compared with Rust's `validate`
  (verdict, reason text, and the stored value of a live handle). Before
  the fix, 2,477 of 1,280,064 uses differed, every one Rust "ok" and K
  "unknown … handle" (the auditor saw 2,430 of 1,280,000).

Fix: `gd_handles_grow` moves rows committed before the frame (states 1,
2, 4) first, and the frame's creations (states 3, 5) after them. So no
committed row sits behind a row the cancel empties. The comments on
cancel and grow state the invariant and why creation and grow keep it.
After the fix the test passes on three arms, and the probe finds 0
differences in 1,280,064 uses after 41,518 grows.

The probe's random walk (`handles()`) also missed it: its rows grew only
5 times, early, with indices below 12. A quarter of its operations now
draw indices from 0 to 63, and a device reset may start again from 2
rows, so rows grow about 4,000 times, many inside open frames. With the
old grow put back (and the session test skipped), the walk alone also
fails: K answers 39 for a `Destroy` of a committed BindGroupLayout that
Rust accepts. The walk now also stops with a message if rows grow past
65,536 with a creation still refused for room, rather than running on.

coverage.csv: src/types.rs stays complete at rung 2; its note names the
fix and the witnesses. The device validator never used this table
(sources.order has no `shared/`), so no answer of the device crate
changed.

### B2. Where the integrated evidence lies

The auditor's note stands: rung 3 for the validator rests on
`native.sh` and `bypass.py`, not on the replayed Rust tests. Two changes
widen what those stages see:
- **Filled buffers.** `bypass.py` now has a second canary, `NAME:out`,
  for each adapter entry that fills a byte buffer (9 of the 40:
  `gd_corpus`, `gd_encode`, `gd_error`, `gd_event`, `gd_frame`,
  `gd_poll`, `gd_preflight_error`, `gd_reason`, `gd_schema`). It flips
  every byte K wrote and leaves the return value alone. The check
  requires every canary to be detected: 49 of 49.
- **D2 without native.sh.** `view.lsrk:36` reading `w[26]` in place of
  `w[39]` was refused only by `native.sh`. `test_gd_inspect` now also
  looks up a render group inside a compute pass, where word 26 is the
  compute pass's own empty map and word 39 keeps the render groups.
  `oracle/trial.py`, the cheap stage, refuses D2 (exit 3, in
  `laser_test_gd_inspect`) and passes on the unchanged source.

### B3. `shared/check.sh` passed a `release/deps` that cargo 1.100.1 does not make

`shared/check.sh` now reads the `exact_gpu_device` rlib and the
directory of every dependency's rlib from `cargo build
--message-format=json`, and passes them to `check.py`, which gives rustc
one `-L dependency=` for each. The main check.sh links only the uplifted
`target/<profile>/libexact_gpu_device.rlib`, which cargo 1.100.1 still
writes, and the crate has no dependencies. No script names a `deps`
directory now.

### The rest of STEER and "What 31 reviews found most often"

- **Clean checkout (STEER 3).** No script in the crate names a lane
  path. Generated K is committed: `shared/gen_commands.py` (moved into
  the crate from the lane's scripts) writes the simple pushes of
  `shared/command.lsrk`, and `shared/check.sh` fails if the committed
  pushes differ from what it generates. The device K and the shared K
  build with no Rust tree (`./check.sh build`, `python3 check.py tests`).
- **1, R9 per entry.** Already per entry (40 of 40); now also per filled
  buffer, 49 canaries in all (B2).
- **2, R13 by content.** `oracle/base.py` already compares by content;
  STALE-BASE.tsv does not list this directory.
- **3, limits.** The adapter sized the validator's word image at 16
  words a frame byte, which passes `u32::MAX` at about 268 MB. Measured
  over every command of Rust's frame corpus, decoding takes at most 1.34
  words a byte (`EndRenderPass`). The image now starts at 2 words a
  byte, `gd_begin` is retried with twice that when K reports the image
  short (no extension callback has run yet), the image keeps headroom
  before each step, and it never grows past `u32::MAX` words. The
  recorder's doubling is capped the same way. `oracle/large.rs` (run by
  `native.sh`) validates three 300 MB frames, built against both crates,
  and requires equal output. With the old estimate put back, the adapted
  build panicked with `OverflowTrap` there. What remains is the
  binding's own limit: a frame needing more than `u32::MAX` words (about
  3 GB) or longer than `u32::MAX` bytes still stops the adapter.
- **4, overflow-checks.** Not applicable: the validator's arithmetic is
  checked or guarded in Rust (`checked_add`, `height > 0` before
  `rows - 1`), and submission IDs use `checked_add().expect`, so no
  answer depends on wrapping.
- **5, float zero signs.** Not applicable: the device does no float
  arithmetic; scalars are raw bits.
- **6, sweep ledger.** `mutation-sweeps.tsv` records each sweep run this
  round with the swept file's hash, a hash of everything its command
  read (the joined K, tests, vectors and scripts), and the compiler pin.
  `oracle/sweeps.py` verifies them at the start of check.sh and fails
  on any that no longer holds. Sweeps from earlier rounds were recorded
  without hashes; they are listed below as history, not as current.
- **7, the check can pass.** check.sh no longer stops on a stock suite
  failure. evidence.py compares each integrated test's outcome with the
  stock outcome, by name, and records the stock failures. Without `bun`
  on the PATH, `generated_frames_are_current_and_stale_seeds_fail`
  fails in both (seen while rerunning the adapter stages), and the
  check can still pass.

### Check runs this round

All three ran `./check.sh`, unedited, in a fresh `git clone` of the
branch, with only `lane-env.sh` sourced and `RUST_TREE` set.
- Run 19 (`9a212a36`) failed at its last step. Every stage passed, but
  evidence.py's new comparison with the stock control read outcomes
  from `test NAME ... ok` lines, and in the integrated log `bun`'s own
  output split one such line. Outcomes now come from libtest's name
  lines and its failure list (`d627795b`).
- Run 20 (`d627795b`) exited 0, but evidence.json left out the probe's
  grow-and-cancel line and the generated-pushes check (`152f9c4e` adds
  both).
- Run 21 (`152f9c4e`) is the final run; evidence.json is its output.

### Mutation sweeps this round

Swept only the files whose K or tests changed, as WORKAROUNDS asks
(`--max 40 --jobs 2`, compiler 3214567e), each recorded in
`mutation-sweeps.tsv`:

| File | Seed | Fast stage | Whole stage | First pass | After witnesses |
|---|---|---|---|---|---|
| shared/handle.lsrk | 8 | the 12 K tests on three arms | the tests and probe.rs against the stock crate | 35 refused, 5 survived | 37 refused, 3 survived |
| view.lsrk | 9 | — (`oracle/trial.py` is the cheapest refusing stage) | `oracle/trial.py` | 38 refused, 2 survived | 39 refused, 1 survived |

Each survivor of a first pass got a witness or an equivalence row, and
the file was swept again with the same seed on the new tests, so the
ledger row describes what was run:
- `handle.lsrk:56` (`gd_handle_take` accepts kind 10): the probe now
  requires a precondition failure for kind 10 and a fresh index for
  kind 9.
- `handle.lsrk:267`, second `<` (a text cut inside an appended word
  writes one byte past the buffer): `test_gd_handle_text_cut`, and the
  probe compares every cut length of five reason texts for all ten kinds
  with Rust's text.
- `view.lsrk:78` (`p<=msg.len` → `<`): an extension message that is
  exactly `unknown Buffer handle 42;` gets the use-before-creation
  prefix, as Rust's `starts_with` gives (`test_gd_preflight`).
- Equivalent, with rows in `shared/mutation-survivors.tsv`:
  `handle.lsrk:70`, `:149`, `:202` and the first `<` of `:267`.
  `view.lsrk:67` already had its row; two view rows' reasons named
  line numbers from an older text and now give both.

The other device files and `shared/shader_key.lsrk` and
`shared/command.lsrk` did not change in K (command.lsrk's generated
region changed only in its marker comment), so their earlier sweeps
stand, recorded below without hashes.

## Second audit (VERIFIED WITH GAPS, A1 to A6)

The second audit (at `66cd2b77`, compiler 91ed8193) found no wrong
result. Answering its findings turned up one: see A6.

### A1. The integrated stage passed when the adapter kept Rust bodies (R9)

Added `oracle/adapter/bypass.py`, run by check.sh after the adapter
tests. It compiles a canary copy of the generated K interface in which
the result of one K function, picked at run time by `GD_CANARY`, is
perturbed (low bit flipped, bool negated). It requires the generated
adapter to call exactly the K functions in `oracle/adapter/entries.txt`
(40), then, for each one, that the adapted crate change a result: the
native traces differ from stock Rust or an integrated test fails. With
no canary the canary build must match stock and pass every test.

The first run found six entries whose answer nothing observed:
`gd_blend`, `gd_has`, `gd_kind`, `gd_pixel`, `gd_poll` and `gd_visible`.
`oracle/native.rs` now prints every Format helper over all formats,
`Capabilities::has`/`contains`, `BlendState::reads_constant` over all
factors, `create_key`, and a recorder session with two surfaces that
toggles visibility, submits through `Submissions` and polls. The
recorder adapter's `poll` now refuses any K status other than 0 or 112;
it used to ignore everything except 112. Now all 40 are detected.

I reran the auditor's three bypasses on a copy of the crate. The
integrated tests still pass (96), and the new stage fails each time:
- Keeping the Rust `Recorder` and `Lifecycle::apply`: "adapter no
  longer calls K for ['gd_event', 'gd_frame', 'gd_poll', 'gd_submit',
  'gd_visible']".
- `if !faults` → `if false` in the validator: stock and adapted native
  traces differ (`native.sh` already fails on this one too).
- Keeping the `gd_next` call but answering with Rust's `checked_add`:
  "gd_next: NOT DETECTED".

### A2. No generated-input codec stage (R11)

Added `oracle/fuzz.rs` to the check's oracle loop. It makes 1,000,000
seeded inputs per entry point (`decode`, `Frame::decode_live`,
`decode_replies`), 3,000,000 in all. They start from the 851 native and
827 browser example frames, 2,000 multi-command frames with random
arenas, their live encodings, and 168 single-reply and 500 multi-reply
batches. Each input gets one to three edits: byte overwrites, small tag
values, 32- and 64-bit edge values (0, 1, 2, 2^31, 2^32±1, 2^32−2, 2^63,
`u64::MAX`) at aligned and unaligned offsets, truncation, insertion,
deletion, splices from another seed and trailing bytes. 85% are
resealed with a valid checksum. Accepted inputs must re-encode to the
same bytes on both sides, and refused ones must give the same text. A K
storage refusal where Rust answers counts as a mismatch. `evidence.py`
requires at least a million per entry point and 0 mismatches.

### A3. Vendored `radix.lsrk` was older than snapshot 007 (R13)

`vendor/base/003/` is now `vendor/base/007/`, a byte copy of snapshot
007 (radix changed: `base_hex4` skips a leading `+`, and
`base_hex4_strict` is new; checksum is unchanged). `oracle/base.py`
runs in every check, including `./check.sh build`. It prints which
snapshots each vendored file equals and fails unless it equals the
newest snapshot that publishes the file. The two radix survivor rows
moved to the new line numbers.

### A4. Evidence counts written as literals (R12)

`evidence.py` now takes every count from the run:
- Public and private refusal witnesses come from the run's own
  `refusals.tsv`. Each private witness must be a test in the joined K.
- The mutation count must equal the number `mutate.py` attempted.
- The device and web-fixture test counts must equal those of the stock
  run. check.sh now also runs the stock web-fixture tests.
- Wasm sessions must equal the recorder session count.
- Callback traces are counted from the markers in the native output.

The literal checks for 16 large vectors, 19,914 scenes, 112 refusal
rows, 41 mutations and 94/2 tests are gone. The large set and the
scenes must still equal what the corpus implies.

### A5. The reply-reservation guard in `view.lsrk` had no witness

`test_gd_preflight_reserved` reserves 10 reply words at the end of the
loan. A preflight message one word longer than the space between the
cursor and the queue is refused with the session unchanged, and an
exact fit succeeds. Dropping `-w[54]` (the auditor's X4) now fails it
[observed with a single-mutant rerun].

### A6. `validate.lsrk:105` had no row, and a real difference behind it

Checking whether `EndRenderPass` zeroing the pipeline and group words is
equivalent showed that K kept render and compute bind groups in one map
(`w[26]`), while Rust keeps two. Rust's render `groups` survive
`EndRenderPass` and any compute pass until the next `BeginRenderPass`.
Its `compute_groups` live only inside a compute pass. So a native
preflight callback calling `ValidationView::group(slot)` during or
after a compute pass got the old render group from Rust, while K
returned 113 and the adapter panicked. This is a panic where Rust
answers (R12).
- **Witness:** a third trace in `oracle/native.rs` (render group bound,
  then a compute pass, then a plain command, querying `group(0)` and
  `compute_group(0)`). It failed first with "invalid preflight loan
  left: 113".
- **Fix:** word 39 now holds the last render pass's group map. Pass
  setup no longer clears it, and `group()` reads it. `compute_group()`
  answers only inside a compute pass (`w[24]!=0`), as in Rust.
  `test_gd_inspect`, which had built pass state by hand on the old
  shared-map model, was updated to the Rust model.
- **Row:** with this in place, the `t==37 → true` mutant is unobservable,
  and its row in mutation-survivors.tsv gives the reasons.

The auditor's other kmutate survivor, `recorder.lsrk:50 n>256 → n>=256`,
already has a row.

### Mutation sweep after this round

Following Update 6, only the edited files were swept again: bindings.lsrk,
view.lsrk and vendor/base/007/radix.lsrk, 40 faults each (seed 6,
compiler 3214567e). Earlier results stand for the unchanged files.

There were 12 survivors:
- 4 already had rows: bindings 29 and 31, view 161 and radix 51.
- 1 got a new equivalence row: radix 18. Both the original and the
  mutant stop at a byte that cannot be a hex digit.
- 7 are now refused by new tests, each confirmed by rerunning that
  mutant:
  - bindings 107 (`test_gd_render_groups_kept`);
  - view 87 (`test_gd_preflight_reserved`);
  - radix 20 and radix 31 ×4 (the base_hex4 `+` cases in
    tests/primitives.lsrk).

mutation-survivors.tsv now has 55 rows.

### Compiler

Merged origin/port/exact3 (compiler 3214567e, COMPILER.md Update 7; Update 6
was 335a4d45). The whole check ran again on it and exited 0: run 17,
then run 18 after the published forms were added (shared/check.sh is
now its last stage). evidence.json is run 18's output:
- 63,947 vectors on all arms.
- 3,000,000 generated codec inputs with 0 mismatches.
- 40 of 40 adapter entries detected.
- 63/63 direct, 66/66 browser and 64/64 session tests on three arms;
  63/63 in Wasm.
- Lean approved 2,023 of 3,810 sites.

AtomicU64 is still refused under this compiler (BLOCKERS.md).

## First audit

### F1. Ownership of the Rust interfaces

The lib.rs row is partial. K owns the concrete recorder, its transaction
and reply queue, and the checked ID increment. Device and dispatch to an
arbitrary implementor stay in Rust, including the call inside
Submissions::submit. The two lifecycle test rows are replayed. The adapter
runs the original tests against the K lifecycle. The pacing row remains
partial. FrameExecutor, synchronization and callback delivery stay in Rust.
The integrated standalone validator imports a Rust table. The caller still
uses Rust commit, attach, detach and reset there. The K table performs these
operations in standalone K tests, and K commits recorder transactions.

The integrated tests cover substitution at the Rust API boundary. Fault
injection still uses Rust test branches. The host calls native validation
closures, projects borrowed data and reconstructs ResourceChanges. The
recorder adapter grows storage and materializes a typed frames slice.
The [interface table](README.md) distinguishes these responsibilities.

### F2. Checkout and reference provenance

All five shell entry points use inherited tools and paths. check.sh
resolves the input and output roots before moving to its own directory.
The K build uses committed schema data and vendored source. Run
`env -u RUST_TREE ./check.sh build` to exercise this path. Full runs use
`RUST_TREE/gpu/device`, require rustc 1.100.1, verify the compiler revision
and tool hashes at exit, and write all generated files under the configured
build and cache roots. The published evidence is copied from that output.
The first 63,595 vectors regenerated with the pinned compiler had the same
SHA-256 as the pre-audit corpus before appending new probes.

### F3. Refusals, boundaries and mutations

[refusals.tsv](oracle/refusals.tsv) gives a zero-based vector ID for each
of 109 public paths. The native harness plays each complete packet through
K, checks the exact Rust outcome, and records the first observed nonzero
error register. The runner compares this index with the committed file.
Code 1 requires overflow in the 32-bit web address model. Code 31 requires
an inconsistent private draw context. test_gd_private_refusals checks both
numeric codes and full messages directly. The new Rust inputs live in
[boundary.rs](oracle/boundary.rs). Answers come from the stock debug
library, including the native validator for baked shader inputs.

[mutate.py](oracle/mutate.py) repeats the original 28 probes and the 13
audit edits individually. A compilation failure aborts that check.
The following cases guard the reviewer's examples.

| Edits | Witness |
|---|---|
| M1, M12 | Buffer usage 128 and texture usage 64 |
| M2 | Readback of zero bytes from an existing buffer |
| M3, M11 | Equal viewport depths and a single empty scissor dimension |
| M4, M8 | Completed-image release ordering and overflow in a region end |
| M5 | 32 mip levels with a dimension of 2³¹ |
| M6 | The fourth blend constant |
| M7 | test_gd_wrap signals at the largest epoch |
| M9, M10 | test_gd_table_boundaries detaches an interior surface, resets and rejects an old handle |
| M13 | Dispatch count 65,536 in each dimension |

#### kmutate sweeps

`kmutate FILE --root . --run 'python3 -B oracle/trial.py'` ran on every
implementation file, including the vendored base files. `trial.py` joins
the copy's K, builds it with forced checks, runs every direct test and
compares every committed vector, session, schema, corpus file and
native example set (`oracle/check.c`). Each run seeds 40 faults.

| Sample | Files | Sources | Survivors | Already covered by a row | Resolved by a new witness | Resolved by a new row |
|---|---|---|---:|---:|---:|---:|
| seed 1 | 19 K files (shader.lsrk has no faults to seed) | as of the first sweep | 20 | 0 | not split | not split |
| seed 2 | the same 19 | after seed-1 fixes | 30 | not split | not split | not split |
| seed 3 | 9 core files | after seed-2 fixes | 34 | not split | not split | not split |
| seed 4 | 11 core files | after seed-3 fixes | 27 | 7 | 12 | 8 |
| seed 5 | the same 11 | final sources | 20 | 10 | 7 | 3 |

I did not record the split for seeds 1 to 3; each of their survivors
was resolved the same way. Every survivor now has a vector or test that
refuses it, or a row in [mutation-survivors.tsv](mutation-survivors.tsv)
(53 rows) that says why the changed program is the same program. Each
witness was checked by rerunning that single mutant through `trial.py`
on a copy of the crate with the one edit (a small lane script, not part
of check.sh). Where kmutate's report was ambiguous (two `false` or `or`
tokens on one line) every occurrence was rerun.

Seed 5 was drawn on the final sources to measure what remains. Of its
440 faults, 10 survived with no existing witness or row, spread over 8
files. Seed 3 had found 34 survivors in 9 files. Unsampled faults
without a witness therefore certainly remain.

Seed 5 also found a real gap: with `if w[load]!=0` forced true the
render check reads the word after a `ColorLoad::Load` cell as a clear
colour. The new load-then-clear vectors (a cleared attachment whose
view index has a non-finite bit pattern) refuse it. And
`test_gd_submit_runs_37208` now pins the recorder's visited and kept
counts to Rust's after each accepted frame.

New witnesses added in this round:

- Vectors, one condition at a time (`oracle/boundary.rs`): texture extent
  and stencil fields, missing pass reads, present targets, pipeline
  layouts and shaders and group layouts, depth-only pipelines, sampler
  slots holding a buffer or texture, storage texture formats and mip
  counts, mip attachment sizes, binding ranges that end at or past the
  buffer, depth attachments, a sampler entry before a destroyed buffer,
  32-bit index alignment, native byte ranges past `u32::MAX`, valid UTF-8
  of every lead-byte class, a live frame with a bad checksum, storage
  bindings visible to the fragment stage in a compute pass, copies and
  presents naming missing textures or the wrong format, compute groups
  and layouts that are missing or destroyed, empty and reversed draw
  spans, lifecycle attach and resize with one invalid field at a time,
  texture writes to missing or destroyed textures, pipeline entry names
  that are not UTF-8, and a loaded then a cleared colour attachment.
- `oracle/committed/native-examples`: Rust's crate-private native example
  sets (851 commands, 86 replies) and the 82 browser replies, written by
  one added capture test and compared byte for byte with `gd_example`.
  Before this, K's native examples had no Rust comparison.
- `tests/squeeze.lsrk` (generated by `oracle/squeeze.py`): seven corpus
  frames validated at every loan size from the committed mark up. Each
  attempt either refuses with 112 (1010 while decoding) and leaves the
  cursor and every committed table word unchanged, or gives the full-loan
  answer. A submit squeeze checks that an exhausted submission queues
  nothing. These refuse the dropped-allocation-check mutants.
- Direct tests: surface attach without storage, a six-word lifecycle
  state, staged lists of unequal length, the storage-exhausted message,
  decode and encode floors, example ordinal bounds, a reserved queue
  larger than the loan, a preflight message that exactly fills the loan,
  one-sided staging, a web byte range ending exactly at `u32::MAX`,
  `gd_arena` region ends, an empty loan to `gd_submit`, pending replies
  that move when a loan grows (`test_gd_queue_growth` polls the same
  bytes as a session that never grew), and an empty frame that commits
  by rewinding standalone but stays in recorder history
  (`test_gd_empty_commit`), loans too short for the validation delta
  map (`test_gd_prepare_floor`), and refusal codes with no text
  (`test_gd_reason_unknown`).

One K change came from this: `gd_encode` now refuses an image of exactly
`gd_start` words (`<=`), which cannot hold a tree. Before, it read header
words as a tree.

### F4. Large cases

Each of the 16 validation vectors over 10,000 bytes now runs whole, with
no reduction, as its own three-arm `laser test` job (native -O3, forced
ASan/UBSan, Pilot). `oracle/arms.py large` gives each job a word loan
sized from native replay. With compiler 9d7587d8 and the current
harness each job took 12 to 16 seconds; in the final run (compiler
91ed8193, machine load average about 220) each took 20 to 51 seconds.
In the audited run (compiler
dc92ac9b, one batch) 37209 hit the 600-second limit. I did not isolate
whether the compiler update or the harness change removed the cost.
A timeout or failure is recorded against that vector, the later jobs
still run, and `evidence.py` fails unless all 16 appear in
`large_validation.whole`. Evidence lists the vector ID, byte size and
word loan of every trace Pilot ran whole.

| Original IDs | Bytes | Words |
|---|---:|---:|
| 37209 | 73,166 | 32,768 |
| 57154–57159 | 176,172–304,278 | 126,976–155,648 |
| 57187–57190 | 153,700–154,290 | 106,496 |
| 57202–57206 | 153,760–256,436 | 106,496–180,224 |

Sizes are those of the current committed corpus, as `large.json`
records them. The earlier reduction harness (`oracle/reduce.rs`) is
removed because nothing depends on it.

### F5. Storage after polling

Before changing the recorder, test_gd_reclaim failed with
`FAIL test_gd_reclaim: pilot=Ok(0)` and 11/12 passed. The same test
passed after the change. Pending replies occupy a contiguous area at the
high end of the loan. The queue stores record lengths and reconstructs
indices when polled. A short output retains all replies. A larger loan
moves the queue before allocation. A successful poll releases the entire
area, including refusals between accepted frames. The temporary duplicate
surface map also rewinds.

[stress.rs](oracle/stress.rs) compares every poll with the original
recorder through 50,000 refusals in 16 MiB. No words remain allocated
for these submissions. A second sequence mixes 300 accepted and refused
submissions, forces storage and output retries, and compares final usage
with a recorder that received only the 60 accepted frames. Accepted
history, descriptors, retired entries and removed attachment storage
can still cost more than their Rust equivalents.

### F6. Unused declarations

The unused request and wait declarations were removed. test_gd_reflection
constructs and reads all three bundle record types. They are data only.
test_gd_reclaim and test_gd_reply_loans exercise gd_submit_next, including
ID exhaustion and failure without consumption. test_gd_table_boundaries
checks detach and reset. test_gd_change_counts and
test_gd_descriptor_equality check private comparisons, differing counts,
generation, auxiliary data, keys, retirement and short descriptor loans.

### F7. Verification and retry behavior

The replay and session readers check the packet cursor explicitly.
The compiler rollout rejected the old loop syntax with
`[LSR0102] unknown K function 'invariant'`. The port now uses executable
stack guards, explicit cursor checks and the unsigned index type for
nonnegativity. The evidence check rejects LEAN_CUTPOINT_FAIL.
Each large job runs independently. A timeout is a failure, later jobs
still run, and the next invocation retries failed jobs. Only successful
results are cached. The historical decode measurement in research.md was
taken before these changes and has no current performance claim.
