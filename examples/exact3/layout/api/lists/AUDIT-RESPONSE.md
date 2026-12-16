# Lists audit response

## Round 4 · F10, F11 and the steer, on compiler 3214567e

Every count below comes from `./check.sh` at b473c97ba, after merging
origin/port/exact3, on compiler 3214567e (update 7), rustc 1.100.1 and
macOS arm64 (exit 0, 47 min). The run is in [evidence.json](evidence.json).
The run at 3b38728ae, before that merge, gave the same counts. Before any K change I
reproduced F10 against the old adapter (bfc86ccd4) and recorded the Rust
outputs [observed].

### The method: every ChildList method against Rust

The coordinator asked for a change of method, so I did not patch only
the reported cases. [oracle/child_matrix.rs](oracle/child_matrix.rs)
is built once against the pinned Rust crate and once against the
adapted crate. It is built in release and in debug (dev profile, so debug
assertions and overflow checks are on), with unwinding. For every length
from 0 to 130 it builds a list in arena `a` and prints one line per case:
the result or the panic text, then the outcome of draining both arenas.

* Every public method runs once per length: default, len, is_empty, iter,
  clone, eq, hash, Debug, pretty Debug, From<Vec>, collect, extend,
  push, push_retained and Drop. The pushes include shared, borrowed and
  foreign lists. Lists are also published into a fragment in each arena,
  written after their clones drop, and drained with exact reference
  counts.
* Every index, length and range argument from 0 to len+34, plus 200 and
  usize::MAX, goes to Index, get, chunk_ptr_eq, with_hint, IndexMut,
  replace, shift_y_from and clone_prefix. Each runs on owned, shared and
  foreign lists in arena `b`.
* Each clone_prefix whose length exceeds its stored children reruns
  every method on that list, at every index from 0 to its length plus 34.
  These lists are F10's "gaps".

`./check.sh matrix` runs this stage alone, and `./check.sh` includes it.
Each profile produces 332,694 lines, with 88,905 panic lines in release
and 89,175 in debug. Rust and K differ on none of them, and the stage
fails on any difference [observed].

What the comparison found and K now does, as Rust does (d7f441ab4,
980ab1eb6) [observed]:

* **F10.** `clone_prefix(len)` past the end now returns Rust's list. That
  list has len() above its stored children and shares chunks with the
  source. Every later read, hash, comparison, format, edit and release of
  it matches Rust. The range-end panic carries Rust's numbers, and the
  `a child` panic unwinds through the held partial list. Each chunk now
  keeps its own length; before, K assumed full chunks.
* **Release wrapping.** In release Rust wraps chunk owner counts and the
  `Released` cursor length, so K does too. In debug K reports Rust's
  `attempt to subtract with overflow`.
* **Unwinding and drop order.** A push onto a shared directory marks the
  list held before `a list written alone`, as Rust's unwinding drop
  sees it. A chunked writer releases into its first chunk's arena, not
  the arena of its last edit.
* **Panic texts.** The index, range-end and range-start texts carry the
  numbers K returns.
* **Wide indices.** Indices above u32 reach K as u64, so usize::MAX is
  answered by K and not by the adapter.

### F11: Index cannot bypass K

The matrix stage reruns its binary twice per profile with
`LISTS_POINT_FAULT`. One run inverts K's point-lookup status, and the
other changes the offset K returns. Every Index line that reached K
must change: 13,362 status faults and 8,515 offset faults (the
successful reads) are rejected in each profile [observed]. An adapter
that decides Index in Rust, like the auditor's `scratch/q1`, leaves
these lines unchanged and fails the stage [inferred from the stage's
assertion; I did not rebuild q1].

### R9 per op, not per binding

Three bindings carry several methods each, through an op code. With
`LISTS_OP_SKIP=entry:op`, the binding returns without calling K for
that op alone. The full matrix must then differ or fail. All 31 skips
are refused in each profile: 27 shared and the four internal chunk
views described below [observed].

* Unobservable: `with_hint` (call op 1), whose capacity hint Rust never
  exposes.
* Unreachable: chunk op 3. It serves `FragmentArena::own`, and the gate
  asserts from the adapted source that nothing calls it.
* The internal views `single_slice`, `chunk_slice` and `chunks` have no
  public method. The K arm of the matrix now checks each list it prints
  with `lists_chunk_views_agree` in
  [adapter/private.rs](oracle/adapter/private.rs): chunks match
  iteration, chunk slices match chunks, and only a list of two or more
  chunks lacks a single slice. Skipping any of these views fails the
  matrix.
* The earlier per-binding `LISTS_SKIP` check still refuses all 27
  bindings against the eight streams.

The coordinator's newer note asks for controls that return the
unmodified Rust body's answer. This adapter has no Rust body to fall
back to: its storage is K words. Its controls return without K, or
change K's reply.

### Mutations: kmutate on every implementation file

At 980ab1eb6 on compiler 335a4d45, I ran `kmutate FILE.lsrk --root
<copy> --run 'ulimit -t 30 && ./check.sh vectors' --seed 7` with no
`--max`, so every fault ran. Each row is in
[oracle/kmutate-sweep.tsv](oracle/kmutate-sweep.tsv) [observed]:

| File | Faults | Refused | Survived |
|---|---:|---:|---:|
| child_list.lsrk | 1,881 | 1,455 | 426 |
| lanes.lsrk | 1,123 | 981 | 142 |
| space.lsrk | 1,082 | 984 | 98 |
| store.lsrk | 139 | 127 | 12 |

Most survivors changed what K returned to the adapter, but no vector
recorded those answers. So I added a vector of every ABI call instead of
writing one vector per survivor. The generated binding
([oracle/abi_trace.py](oracle/abi_trace.py)) records each call's
arguments and K's results when `LISTS_ABI_TRACE` names a file. The
results are the return value, a digest of each edited slice and a digest
of each edited memory. Four runs are recorded, each one that matched
Rust:

* The release sample of the matrix: lengths 0, 1, 4, 5, 32, 33, 65 and 97,
  with indices at every multiple of 32 and at both ends. Its 1,323 lines
  must appear in order in the full Rust output.
* The debug sample: lengths 3, 33 and 65 (577 lines), with memory grown
  eight words at a time so that K's allocations fail and are retried.
* The relinked eight-stream run, whose streams must still equal Rust's.
* The grid suite on one thread (65 tests passed). Hash-map order changes
  its call order between runs, so this trace is recorded once and
  replayed, not regenerated.

The matrix and stream traces are regenerated byte for byte by every
check. `./check.sh vectors` and rung 2 replay all four traces on the K
under test. That raised rung 2 from 130 to 436 tests [observed].

I reran every surviving fault against the stronger check with
[oracle/survivors.py](oracle/survivors.py). It reuses kmutate's own
fault list for the unchanged file. The reruns used compiler 3214567e,
and every row is in [oracle/kmutate-rerun.tsv](oracle/kmutate-rerun.tsv).
Of the 678 survivors, 303 are now refused and 375 remain [observed].
[mutation-survivors.tsv](mutation-survivors.tsv) lists each remaining
survivor. 75 rows argue that the change is the same program [inferred,
by reading]. The other 300 are marked Open (133 child_list, 85 lanes,
78 space and 4 store): no vector distinguishes them yet. Some are known
gaps:

* 11 child_list faults sit in K-only wrappers that the adapter never
  calls.
* 6 faults change formatting only under a width or the `+` flag. The
  rung 3 flags comparison formats those inputs, but kmutate runs the
  vectors stage only.
* One threshold is observable only with a list of seven chunks, beyond
  the matrix's 130 children.

I did not resweep the files from scratch. The K files did not change
after the sweep; only the vectors did.

### Other steer items

* **check.sh from any checkout.** check.sh and every script it calls
  take tools and trees from the environment, and none contains a lane
  path. Build and vector stages need no Rust tree [observed by grep and
  by running vectors in more than a thousand copies of this directory].
* **R12, limits.** The adapter buffers now grow to u32::MAX words and
  refuse only beyond that (3b38728ae). No run reached that size. K
  follows the build's debug flag for arithmetic overflow, where Rust
  follows overflow-checks. The two agree in the standard profiles; the
  two settings set independently are not compared, and the
  child_list.rs row names this.
* **R13.** The shared vendor/base/table.lsrk equals snapshots 003
  through 007. The gate requires the newest, now 007, and prints the
  matches.
* **Compiler.** The check passes under update 7 (3214567e). Lean now
  approves 1,464 of 2,798 sites on each target, with 1,334 checks
  retained. `laser test` reports v2; the gate requires exit 0, `ok`, no
  entry errors and a complete entry, and gives native runs an hour.
* **Coverage.** child_list.rs stays partial, as the steer records it
  until the freeze, with its remainders named. space.rs and lanes.rs
  stay complete; their rows now name the open mutants.

## F9 · Out-of-range ChildList indexing at 0b618a2e6

The reviewer reproduced the earlier gate and found one new difference.
The old adapter emitted the failed equality, both operands and the
message when Rust emitted just `a child`. I marked child_list.rs partial
in 663fbf195. Before changing the adapter I recorded the reference
outputs in abdc6b8e8 and reproduced the failure on the old adapter for
C81 (five children at index five) and C82 (three at index three).

The adapter now uses a boolean assertion with Rust's exact message.
It still calls K's point lookup, checks the returned offsets against
the typed projection on success, and refuses an invalid read before
accessing that projection.

* [flags.rs](oracle/flags.rs) compares immutable and mutable indexing
  at the end of lists of lengths 0, 3, 4, 5, 32 and 33 and at usize::MAX.
  It checks the last valid point in each nonempty list. All fourteen
  failures must match [the Rust transcript](oracle/flags.txt) byte for
  byte on both release arms with unwinding enabled.
* `test_la_lists_child_limits_index` checks the actual K view call
  at lengths zero through 33. It requires both refusals to leave the
  destination unchanged, then reads the last valid point when present.
  The two focused faults force the K lookup to report success or make
  its caller return success on a missing point.

I also tested C81 and C82 in separate aborting processes. Both arms
printed `a child` before SIGABRT, and each last valid read succeeded.
The updated mutation sample refused all 55 edits to child_list.lsrk.

The rerun uses the live compiler specified in the updated lead notes,
91ed8193. The parent and group pins match. The earlier audit ran on
9d7587d8. The shared table still matches snapshot 006.

## macOS audit at 3b547634

I lowered all three claims in 202ba08b3. Before editing the K paths I
linked [the edge cases](oracle/flags.rs) against both the pinned Rust
crate and the old adapter. The previous adapter printed decimal fields
on E15, panicked on E27a–f, and returned different panic text on E27g–h.
The committed [reference output](oracle/flags.txt) is the Rust result.

### F-A · Formatter flags

The adapter passes width, alignment, UTF-8 fill and the low formatter
bits to K. The pinned Rust toolchain exposes the two hex flags via the
deprecated Formatter::flags method. K emits signs, decimal digits, signed
32-bit hex, uppercase and lowercase letters, alternate prefixes, padding,
field names and delimiters. Width expands the output loan per step.
The Rust sink only accepts the resulting bytes.

The gate checks E15 on both list types with lower and upper hex, width
five, explicit plus, pretty zero-padded hex, centered Unicode fill,
left-aligned uppercase hex and width 85. The private K tests check the
numeric helper, the pretty field lines and output bounds. Two focused
digit mutations must fail, including the audit's m10 change.

### F-B and minor panic texts · Release edits

The K append and prepare helpers take the caller's debug-assertion mode.
E27a–d exercise a clone, a Vec, a collected 40-item list and a second
arena. The debug publication tests still require both misuse panics.
E27e–f exercise physical spare slots in the four-item inline buffer.
K clears those slots on allocation, copies them on clone and accounts
for their fragment IDs on replacement. The logical length stays fixed.

K probes equality before holding the list. It selects the physical
buffer or chunk and reports the appropriate bounds failure after the
hold. Rust applies the events and raises the corresponding panic.
E27g–h, an empty list, usize::MAX, a missing chunk, a wrapped single
chunk index and a partial lane chunk all compare with the original
panic payload or return value under release optimization with unwinding.
The main release replay keeps the reference workspace's abort profile.

### F-C · Mixed-size churn

The [seeded generator](oracle/churn.rs) builds break tokens of zero
through eleven bytes and exclusion spaces of zero through three
rectangles. It releases a random live reference on roughly half the
nonempty offers. The old adapter took 64.67 seconds at 400,000 per
kind in this workload. Only 0.19 seconds went to break tokens.
The previous seven-pair benchmark measured normalization alone.

K now separates released payloads by capacity. It pushes and pops
directly from the matching stack and reserves the address-ordered
free list for directory growth. The final removal resets the frontier
and the size heads while preserving the next ID. The K tests check
mixed-size reuse, pressure, collision chains, growth and teardown.
The gate compares individual reference IDs, missing values and release
outcomes through one million inputs per kind. It also compares live
reference counts and a digest including sampled lookups. See
[research.md](research.md) for the cost and memory tradeoffs.

### F-D · Published IndexMut

The new private K test writes, gives, tries to mutate, and verifies
the stored point is unchanged. The m5 deletion is a mandatory focused
mutation. The old adapter's run helper already converted status 6 into
a panic. The caller now also requires a positive acknowledgement before
lending the mutable projection and again at writeback. The adapted
unwind probe verifies that a published list refuses the loan. This is
a K-only handoff invariant tested separately from the Rust differential.

### G1 · Reproduction and mutation checks

The lists gate records the compiler pin, host, effective source digest
after the lead's unit substitution, symbols, target verification counts
and actual test results. It checks the shared table against the latest
published snapshot. The table matches 003 through 006. The lead-only
scratch copy checks the same published hashes. There is no private
base copy in this group.

The [sampling log](oracle/kmutate.tsv) records 55 edits per production
file, seed 23, with 214 refused and six equivalent. The
[explanations](mutation-survivors.tsv) also preserve earlier equivalent
cases. New checks cover slot zero, oversized offsets, both maximum
lane fields, header size limits, pretty field layout, allocation and
clone refusal, mismatched lengths, exact event capacity, the four-item
boundary and the precedence of a failed hold. A focused run caught
a missed child-length edit after spare slots became writable. The
regression test now reads the logical end and a written spare slot.

The adapter gate separately refuses all 27 individually skipped K
bindings and compares eight streams against Rust. Plain Rust data
types and typed projections supply the interface. No serde, file
format parser, socket or other external service is involved. Tokens
are opaque bytes. The two timing programs and oracle I/O are scaffolding.
Only the coordinator can award rung 4.

## Previous Linux audit

The Linux audit at `57ddbe47c` refuted the earlier completion claim.
Commit `6c1fe05a0` marked all three rows partial during repair.
The audit inputs are in [oracle/audit.rs](oracle/audit.rs) and the
committed expected transcript is [audit.xz](oracle/audit.xz). The
gate builds this program against the pinned Rust crate and again
against the adapter, then compares both outputs with the transcript.

## F1 · LaneItemList Debug

The pre-fix comparison printed a flat list for E25, even for a single
item with fields 1, 2, −3 and 4. The reference starts with
`LaneItemList { chunks: [[LaneItemRecord`. K now writes the list and
chunk delimiters, field labels, signed decimal numbers and length.
The adapter passes each piece to the formatter. The transcript checks
compact and alternate formatting at lengths 0, 1, 64 and 65. K replay
checks the one-item bytes, chunk separators, indentation and a short
output buffer.

The auditor also checked ChildList Debug. Its old Rust formatter
matched those values. K now renders the child record and list syntax
as well, including signed coordinate limits and the largest fragment
ID. The transcript compares both forms at 0, 1, 2, 5 and 33 children.
The Rust formatter only receives the resulting UTF-8 pieces.

## F2 · Snapshot readback

The former adapter selected a Rust value using the K slot alone.
Every read now uses `la_lists_snapshot`, `la_lists_checkpoint` and
`la_lists_saved_item` to call `la_lanes_record`, `la_lane_checkpoint`
and `la_lanes_snapshot_item`. The adapter materializes all fields from
K values and checked spans, including track arrays, signed positions,
checkpoints and item lists. The first reconstruction passed value
comparisons but failed the new `Rc::ptr_eq` test. The adapter now
preserves the supplied identity only when `la_lists_reuse_identity`
confirms that the complete decoded value agrees, including logical
items across differently laid-out heaps. Otherwise it returns the
decoded value. Every removal path drops the associated identity.

The new Rust cases distinguish 40 generations of the same node, check
replacement and removal, inspect an outstanding reader and cover
`usize::MAX` as checkpoint data. K tests also retain a replaced slot,
reject malformed spans, and read items after mutating the original loan.
The gate corrupts the snapshot copy in an executable mutant and skips
each read binding separately in the adapter replay.

## F3 and F7 · Child release and publication

The first K replay of a cloned one-child list at x = 1000 with fragment
7 failed with `entry failed: Native(1)`. K now returns no chunk before
reading any inline word as a pointer. Like Rust, the cursor retains
its count. The K test covers zero through four children and checks
reclamation. The private Rust check exercises the same one-child
cursor through the adapter, including directory disposal.

`ChildList::give` now flushes the outstanding mutable point before
transferring ownership. The [private probe](oracle/adapter/private.rs)
writes through IndexMut, calls give directly, then reads a fresh clone.
This forces the value to cross the K boundary without an intervening
hold or getter. The original publication suite remains unchanged.

## F4, F5 and F6 · Surviving mutants

| Audit ID | Check added |
|---|---|
| M12 | Change only writing direction. Compare equal and unequal spaces through the Rust adapter and directly in K. |
| M8 | Change only span from 2 to 1. Vary each of the other three lane fields independently too. |
| M1 | Use inactive MinContent payloads 99 and 44, check equality and hashes against zero, then activate the payload. |
| M6 | Attempt a push with count 0xffffffff. Verify refusal, unchanged count and untouched allocator before an ordinary push. |

All four edits are mandatory in [the focused gate](oracle/mutate.py).
M9 only changes a capacity hint carried between directories. The
[exceptions table](mutation-survivors.tsv) records its use and the
other equivalent edits.

## F8 · Scale and space use

* Interner ID and value directories now double and rebuild from live
  slots. Each uses a mixed 64-bit key before bucket selection and
  resolves collisions by exact comparison. K keeps stable IDs and
  payloads, and releases dynamic indexes at the last removal.
* A growing hash index selects lane records by full node and generation.
  Independent iteration links support enumeration and single removals.
  K reserves space for both the payload and any growth before publication.
* The Rust projection map holds a lazy typed view for each live ID only.
  Last release removes the entry. K still decides presence, payload,
  reference counts and final release.

Checks exercise 2,048 distinct Rust space inserts and removals, 300
direct K insertions with high-word keys and collisions, multiple lane
resizes, short growth loans, exact rollback and final reclamation.
Large `with_capacity` hints now reserve lazily in K. The 64-bit Rust
case constructs a list with a hint of 2^32. Actual stored data still
uses the lead's u32 word offsets. Collision chains, free-list scans and
snapshot copying can still be linear. No latency guarantee follows.

## Gate and scope

`./check.sh` takes its toolchain, output directories and Rust reference
from the environment. The replay uses committed K and vectors. The
standalone build requires no Rust checkout. Cargo resolves artifacts
from JSON under the pinned offline lockfile. The test counts come from
the processes. The adapter instruments each generated lists binding
in scratch and returns an empty answer in one binding per process.
Every such process must fail or differ from an unmodified Rust stream.
The benchmark uses the ordinary binding.

These modules have no text grammar, serde decoder, floating-point
result or platform math entry point. Break tokens are opaque bytes.
The tests compare exact words and include failure paths, large hints,
short buffers, edge counts and stale IDs. The lead provides the only
copy of shared records, core and vendored units. All other layout
groups remain Rust in the consumer tests.

## Verification

The [report](REPORT.md) and [evidence](evidence.json) record the
compiler, Rust pin and per-stage results. The new
[kmutate sample](oracle/kmutate.tsv) uses seed 23 and 55 attempts
per production file. K rejected 214 of 220. The six equivalent edits
are the two allocation size checks, two free-list conditions, the
header-only ID probe and an unused write to a new child chunk. No other sampled edit survived. The earlier
coverage mismatch in the lengths group was resolved by the lead.

I also rebuilt the native adapter against four separate faults in
scratch. Each fault failed the same recheck used by the full gate
before Cargo ran the consumer suites.

| Fault | Observed rejection |
|---|---|
| M8, omit the span comparison | Expected `equal false`, got `equal true` |
| M12, compare only the first 36 words | Expected `direction false true`, got `direction true true` |
| Write zero for every snapshot payload word | The `Rc::ptr_eq` assertion failed |
| Omit the flush in give | The pending write reached an already published list and panicked with `a list written alone` |
