# GPU device audit response

The independent review covered 29 Rust files and identified seven issues.
[Coverage](coverage.csv) lists 11 complete implementations, 16 replayed
test files and two partial implementations. [Evidence](evidence.json)
records the comparison made by [check.sh](check.sh). Its final run
(compiler 3214567e, rustc 1.100.1, after the second audit) exited 0 with
"63947/63947 whole three-arm vectors, 41 mutations refused", "16
full-size large Pilot jobs passed" and "40 of 40 adapter K entries
detected".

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
