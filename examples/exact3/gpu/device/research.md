# GPU device port study

[observed] All 94 Rust tests pass with Bun 1.4.5 on PATH. First run
with system Bun failed after 49 library passes with
“Bun 1.3.14 is older than the pinned Bun 1.4.5” and “stale command
reader; fix: run the frames generator”. No fixtures changed.

[observed] The first slice compares 16 formats and 16,080 extents,
including UINT32_MAX. Dividing first avoids overflow in ceiling division.
No heap is involved. One three-arm test and Wasm passed. Lean approved
21 of 26 sites in this slice. Replacing the eight-pixel block with seven
failed all arms. The generated Rust interface returns a Result per call.

Measurement rule under the revised lane instructions. Run one named
workload once. Use raw alternating release samples and a paired median
summary. No shipping decision follows from this measurement.

[observed] Lifecycle uses five independent bits and compares positive finite
scales as unsigned IEEE payloads. Of 30,000 seeded events across three starting
generations, all action fields, errors and post-states matched Rust. Recovery
at the maximum generation is included. This and serial wake handling use no
heap. The shared Signal cannot be implemented by a lexical edit loan. See
lane BLOCKERS.md. Serial tests do not establish scheduling behavior.

[observed] The two schema files and frame corpus (16,724, 1,282 and
151,847 bytes) match both the Rust generator and the ring files. The
schema is K constant data, transcribed from the macro declarations with
a one-time local script. An explicit stack drives decode, encode and
example enumeration. A 1,024-token JSON stack trapped with BoundsTrap
on the command list. 2,048 passes the full pinned schema. Lean initially
reported "Lean cutpoint check failed" on gd_choice and gd_tree. A named
bound and explicit stack invariant with capacity check fixed that.
The first harness expected 83 native reply examples, got status 0
instead of 12 at ordinal 83, then counted the extra three surface values
and verified all 86. Bytes currently occupy one word each internally.
This simplifies shared traversal at a large memory cost.

[observed] Revised evidence ladder after merge ede7efbc. Input probes in a
disposable build record calls and committed base frames. A separate binary
links the stock debug library, deduplicates inputs, checks the whole and
cached answers and records expected bytes. The disposable build adds a
field to one manually constructed private test view. It is not integrated
evidence. The initial set contains 63,595 distinct vectors. The first
300 passed all three arms. Pilot uses a fresh fuel allowance per entry.

[observed] Validation stages hash entries separately from committed
entries. The maps own numeric indices into the same allocation as the
frame. This avoids cloning the base on validation and charges zero entries
for an empty frame. The first native replay of all 63,595 distinct vectors
matched including counts, command indices and complete reasons. The
43,106 non-validation vectors passed the three arms. Repeated generated
scenes can share one committed prefix in a Pilot entry because each
candidate is cancelled or refused before the next. Full independent
prefixes are used in native replay.

## Final differential and integration results

[observed] The pin changed from af0e038d to dc92ac9b. The update permits
flat sibling integer records. This crate passes private records to local
helpers and joined tests. Wake and request records also contain booleans.
There were no duplicate record declarations or joins removable with this
update. The fixed build order remains in sources.order.

[observed] No Cargo dependencies. Local support includes gd_alloc for
word loans, gd_map and gd_find for chained integer key maps, gd_dec for
decimal refusal fields, gd_utf8 over word-backed bytes, gd_checksum for
FNV-1a, raw IEEE predicates and hexadecimal case output. The base directory
at this merge has no numbered snapshot covering these interfaces. No
dependency on a missing Exact3 port. The oracle uses the pinned wgpu and
ring fixtures. The web fixture is an existing dependent.

[observed] 135,627 input rows produced 63,595 distinct vectors. The second
capture produced the same SHA-256 for both vectors and the case index.
The latter identifies test names, vector kinds and deduplicated IDs. The
probes cover codec, lifecycle and validation boundaries. Private tag and
index cases, wake operations, recorder progress, hand-built validation
state and the named refusal corpus have additional direct or integrated
checks. The capture workspace adds test instrumentation. Stock reference
answers come from the separate unmodified build. No generated input probe
is part of the integrated crate.

The optimized native, separately compiled forced-check ASan/UBSan and
Wasm replays matched all vectors and 96 sessions. Three-build laser test
covered 43,106 codec, format and transition vectors, 559 regular validation
vectors and 19,914 generated scenes. All 96 sessions and three generated
outputs also passed. A first generated browser test reported
"FAIL test_gd_generated_3: pilot=Ok(0)" and 13/14. Its 1,024-byte temporary
could not hold a 2,308-byte frame. Changing the loan to 4,096 passed 14/14.
The test groups share 11 direct tests. Count them once. Twelve source
mutations failed direct parity tests. Sixteen more built and produced
a concrete mismatch in native vector, session or file replay. Evidence
lists each first mismatch. A compiler failure earns no mutation credit.

[observed, superseded by the audit round below] Before the audit, at
compiler dc92ac9b, the complete runner exited nonzero. Its output:

```
laser test timed out on vector 37209
large 0 []
63579/63595 three-arm vectors, 28 mutations refused
Incomplete three-arm replay. See evidence.json and lane BLOCKERS.md.
```

The first 2,000-pair draw trace ran silently for 600 seconds with a
32,768-word loan. The check stops this batch after a timeout. The other
15 inputs involve large retained tables or indexed layouts. They remain
unproven on Pilot. The first attempt with 500,000 words was stopped after
141 seconds to reduce transient storage. A minimal 2,000-call mutable-loan
test took 10,048.81 ms. Pilot clones argument values. This is a plausible
cost driver. The test driver did not identify the active phase. See
the reproducer in lane BLOCKERS.md. Successful and timeout records are
separate. No pass credit was assigned to a timeout.

[observed, pre-audit] Lean approved 1,183 of 2,663 CheckIr sites with 1,480 residual.
There are no entry postcondition claims. The JSON expression stack now
guards its loop bound. Two oracle-only loops still report
LEAN_CUTPOINT_FAIL for p <= data.len in gd_replay and gd_sessions.
The trusted packets come from the oracle. Bounds checks remain active.
The forced native build reported elided=0 and emitted=1926.

[observed] The stock 94 tests and the adapted 94 tests passed. The two
exact-gpu-web-fixture tests passed against the adapted crate. Two extra
native callback traces agreed including visited entries, exact refusal
text, UTF-8 and command order. File tests forced an error at each of
three writes and at process exit and compared the resulting files to
the original Rust binary in a disposable tree. The fifth trace succeeded.
Bun independently checked the real reader. Cancellation has no separate
Rust status. Private tests check the K terminal state at each boundary.

[limits] K owns all transaction maps, counters, error text and queue
links. A descriptor commit can retain an entire frame and its temporary
indexes. Retirements, removed attachments and drained reply records
remain in the allocation until reset or session drop. Validation without
changes and cancellations rewind the cursor. Byte runs use four bytes per
payload byte before headers. No assertion of matching Rust peak memory.
Standalone integration imports the Rust base and projects metadata back
through BTreeMap. The K visited counter excludes this adapter cost.
Mutex serialization gives an exclusive K wake loan and leaves interrupt
and unpark to the host. The pacing tests do not establish atomic ordering
equivalence. In the adapter the Rust fault branches intentionally stay in
the original language. A private draw fixture loads its deliberately
inconsistent index and pass separately before calling the K draw check.

## Audit round (2026-12-15)

[observed] An independent audit (lane AUDIT.md) found seven issues;
AUDIT-RESPONSE.md answers each. The final `./check.sh` at compiler
91ed8193, rustc 1.100.1 and reference fa6a2bcc exited 0:

```
63947/63947 whole three-arm vectors, 41 mutations refused
16 full-size large Pilot jobs passed
```

- 94 stock Rust tests passed, and 95 in the capture build. 135,992
  trace rows gave 63,947 distinct vectors (the first 63,595 unchanged;
  352 boundary vectors appended). Native, forced ASan/UBSan, Wasm and
  three-arm replay each matched all 63,947: 43,122 codec, lifecycle and
  format vectors, 895 regular validation vectors, 19,914 scenes and 16
  large traces, each run whole as its own Pilot job (20 to 51 s each at
  load average about 220).
- Direct tests: 61/61 (device), 64/64 (browser) and 62/62 (session) on
  three arms, with `--pilot-fuel 60000000`; 61 in Wasm. 96 recorder
  sessions, 5 file traces, 109 public refusal paths each with a vector
  plus 2 private ones tested directly, and 41 seeded mutations refused.
- 50,000 refused and polled submissions in 16 MiB retained 0 words.
  300 interleaved submissions with 6 storage retries retained exactly
  what the 60 accepted frames alone retain.
- The adapter ran the 94 unmodified device tests and the 2
  exact-gpu-web-fixture tests against K, plus 2 native callback traces.
- Lean approved 1,958 of 3,737 CheckIr sites, 1,779 residual. The
  forced native build reported elided=865, emitted=1,779.
- kmutate: five samples of 40 faults per file (seeds 1 and 2 on all 19
  K files, seeds 3 to 5 on the core files). Every survivor has a
  refusing vector or test, checked by rerunning that single mutant, or
  a row in mutation-survivors.tsv (53 rows). On the final sources seed 5
  found 10 survivors without an earlier witness or row among 440 faults,
  so unsampled survivors remain. One was a real gap: an always-true
  clear-colour guard read the word after a `ColorLoad::Load` cell.

[observed] K changes made in this round. `gd_encode` refuses an image
of exactly `gd_start` words. Before the change it read header words as
a tree. The recorder reply queue now lives at the high end of the loan
and is released by a successful poll. Rust's crate-private native
example sets (851 commands, 86 replies, 82 browser replies) are now
compared byte for byte with `gd_example`. Before that, K's native
examples had no Rust comparison.

[inferred] The large-trace cost that blocked Pilot at dc92ac9b was gone
by 9d7587d8. The harness changed at the same time, so this round does
not attribute the improvement to the compiler.

## Second audit round and published forms (2026-12-16)

[observed] The whole check ran again under compiler 3214567e (runs 17
and 18; run 18 includes the shared stage) and exited 0.
- R9: `oracle/adapter/bypass.py` perturbs each of the 40 K functions the
  adapter calls. Each perturbation must change a native trace or fail
  an integrated test, and all 40 did.
- R11: `oracle/fuzz.rs` sent 1,000,000 generated inputs to each codec
  entry point (decode, decode_live, decode_replies), with 0 mismatches.
- R13: `oracle/base.py` checks that the vendored base files equal the
  newest snapshot that publishes them.
- A real defect, found while answering A6: K panicked where Rust answers
  `ValidationView::group` after a compute pass. The render group map now
  lives in its own word until the next render pass begins.

[observed] Published K forms for game/render-core: Handle, Command and
ShaderKey, under `shared/` (EXPORTS.md). `shared/probe.rs` compares
them with the stock crate through the generated host interface:
- **Handles:** 239,867 random operations on one handle table. Each gets
  the same verdict and reason text as Rust's `validate` on the frame so
  far. The operations include commits, cancels and 1,937 device resets.
- **Commands:** the stream's finished bytes equal Rust's `encode` and
  `encode_live`. This holds for all 41 command variants (Rust's corpus
  plus 200,000 random commands) and for 20,000 multi-command frames.
  Each command fits a buffer of exactly its size, and a buffer one byte
  shorter refuses it with the stream unchanged.
- **Keys:** 200,000 key pairs order as Rust's derived order does, and
  100,000 handle pairs order and compare as Rust's do.

kmutate on the three published files (40 faults each, seed 7): 22 of
120 faults survived the first form of the probe. Most loosened a
precondition or row check at its exact boundary, because no input sat
at the first invalid value. A type-boundary probe now covers 162
fields, and with two K tests it refuses 19 of the 22. Each was rerun,
with every other occurrence of its token on the line. The other 3 are
equivalent (shared/mutation-survivors.tsv).

The probe found one difference, now fixed. Rust prefixes "use before
creation:" when a later command in the same frame creates the unknown
handle. That is a property of the frame, so `gd_handle_text` now takes a
`later` flag from the caller.

[observed] Authoring friction:
- A function holding `edit rows: Slice[Row]` cannot lend the rows to a
  read-only `Slice[Row]` parameter (LSR0105), so the slot search exists
  twice.
- Large records cross the host interface by reference, small ones by
  value. The probe's calls had to follow that.
- `fail` (as a field) and `out` (as a name) are reserved.
- The 41 simple pushes are generated from a field spec
  (`shared/gen_commands.py`, moved into the crate in the third round,
  when `shared/check.sh` began failing on a stale generated region). The
  committed K is the source of truth, and the probe checks it against
  Rust.

[observed] Baseline: `probe bench` builds one frame of 1,000 draws, each
a 64-byte uniform write, a pipeline, two bind groups, vertex and index
buffers and an indexed draw. That is 7,000 commands and 224,032 bytes.
Rust builds `Frame` as the renderer's Writer does and calls `encode`; K
makes one host call per push and then finishes. Both outputs were
checked equal before timing. Each figure below is ns per frame, averaged
over 200 frames, in alternating order. The machine's load average was
about 333.

| Round | First | Rust | K |
|---|---|---:|---:|
| 0 | Rust | 1930684 | 4648759 |
| 1 | K | 1179967 | 3288842 |
| 2 | Rust | 2195894 | 4064413 |
| 3 | K | 2001620 | 3169490 |
| 4 | Rust | 2012401 | 2791469 |
| 5 | K | 446099 | 955735 |
| 6 | Rust | 445784 | 1174734 |

The medians were 1,930,684 ns for Rust and 3,169,490 ns for K. K was
slower in every round, by 1.4 to 2.8 times, median 2.1. The load moved
both sides by up to four times between rounds, so the ratio is the only
usable figure. There is no separate noise control and no memory figure.

[inferred] Likely costs: one host call per command, byte-at-a-time
writes, and a second copy of commands and arena into the frame at
finish. Rust writes each value once into the output vector. Inside K,
the renderer would call the pushes directly without the host boundary.
That path is not measured. A K-native renderer would be the place to
measure it. Retain Rust for production use.

## Third audit round (2026-12-16)

[observed] The third audit found a wrong answer in the published
Handle table: after the rows grew inside a frame that was then
cancelled, a committed handle could no longer be found (B1 in
AUDIT-RESPONSE.md). The cause was the grow's reinsertion order: a staged
row that had wrapped to the front of the old rows moved ahead of a
committed row with the same home, and the cancel left a hole in that
row's probe chain. Grow now moves committed rows first. Before the fix,
2,477 of 1,280,064 uses in 20,001 generated sessions differed from Rust;
after it, none.

[observed] Why the probe missed it: its walk grew the rows 5 times in
300,000 operations, early, with indices below 12. A walk that never
reaches the state a defect needs cannot see it, however many operations
it runs. The walk now grows the rows about 4,000 times, many inside
open frames, and fails with the old grow put back.

[observed] kmutate on the fixed handle.lsrk (seed 8, 40 faults, fast
stage the K tests, whole stage the probe): 5 survived the first pass.
One loosened `gd_handle_take`'s kind precondition and one let a text cut
inside an appended word write one byte past its buffer; both now have
witnesses (a probe precondition, a K test, and every cut length of five
reason texts compared with Rust's). The other 3 are equivalent programs.

[observed] The adapter sized the validator's word image at 16 words a
frame byte, so a frame of about 268 MB overflowed the u32 slice length
and the adapter panicked where Rust answers. Decoding takes at most 1.34
words a byte, measured over every command of Rust's corpus. The image
now grows from that need, retries `gd_begin` while no callback has run,
and stops at `u32::MAX` words. Three 300 MB frames now get Rust's
answers through K (`oracle/large.rs`).

[observed] The whole check (run 21) ran from a fresh clone of the
branch under 3214567e and exited 0: 63,947 vectors on every arm, 49 of
49 bypass canaries, 0 mismatches in 3,000,000 generated codec inputs,
Lean 2,032 of 3,827 sites approved, and the published forms' 12 K tests,
Lean (567 approved, 133 residual per target) and probe. The two runs
before it are in AUDIT-RESPONSE.md: run 19 failed in a new evidence
parser, and run 20 omitted two probe lines from evidence.json.

[inferred] Both defects this round are limits of a test generator, not
of the K language: a random walk that stays in a small state space, and
a size formula nobody had run at its edge. Neither was a compiler
problem. No K language change is proposed from this round.

## Single baseline run

[observed] ./check.sh bench ran once. Each sample decodes all 827
browser recordings 32 times and consumes the command and byte counts.
Both paths produced 105,856. Rust uses stock owned values, K reuses
a loan of 16,384 words and returns an indexed tree. Corpus creation
is outside the timer. Both use optimized native code. This comparison
includes FFI and different storage layouts. It excludes Rust projection
of the K tree, so the timings cannot predict adapter performance.

| Round | First | Rust ns | K ns |
|---|---|---:|---:|
| 0 | Rust | 5035002 | 8485736 |
| 1 | K | 5049673 | 8470694 |
| 2 | Rust | 5013829 | 8354549 |
| 3 | K | 5006308 | 8354789 |
| 4 | Rust | 5003474 | 8361440 |

The median times were 5,013,829 and 8,361,440 ns per 26,464 decodes.
K took about 67% longer. The joint process peak RSS was 2,304 KiB.
The joint peak cannot identify either implementation's separate RSS.
This run has no dedicated noise control or uncertainty estimate. Retain
shipping Rust. The largest costs to investigate are traversal through
schema tables, per-byte word storage, and the standalone adapter copies.
