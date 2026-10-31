# LZ4 hand-written words — unverified prototype, 2026-10-31

[observed] This lane implements `lz4_block_decode` in
[decode.s](decode.s), linked into the S0 harness as `d-words`. It has no
correctness theorem. The strict contract and unmodified raw-safe speed
denominator are [CONTRACT.md](../CONTRACT.md). All edits stayed under
`showcase/decomp/`; compiler, validator and LLP sources were unchanged. No
network, remote machine, additional agent or commit was used by this lane.

## Design and frozen boundary

[observed] Orientation used the root LLP, the empty foundation and current
overlays, [LLP 0002.003 §11.6](../../../llp/0002.003-validated-native-backend.rfc.md#116-after-s1-the-next-steps),
the [UTF-8 words](../../utf8/arm-d/validate.s), and the S0 report/contract.
This is the authorized decompressor prototype, not a new compiler feature or
proof assignment. The entry is `(src, n, dst, cap) -> i32`, with x0–x3 as
arguments, w0 as the decoded length or −1, and x30 as the return address.
Buffers are disjoint, arbitrarily aligned, and do not wrap the address space;
`n, cap <= 2^30`. Both size limits and empty-input/output cases are checked in
the words. There are no buffer adapters, allocations or preflight in `d-words`.

[observed] The algorithm follows the supplied LZ4 1.10.0
`LZ4_decompress_generic` fast loop and two-stage shortcut. The upstream
BSD-2-Clause notice is retained in [LICENSE.lz4](LICENSE.lz4).

- [observed] The shortcut handles 0–14 literals and 4–18 match bytes with one
  16-byte literal transfer and sequential 8 + 8 + 2-byte match transfers.
  After reading the token it requires at least 17 input bytes and more than
  32 output bytes. The offset is checked against decoded history and against
  zero before any match load. Small offsets and extended lengths branch out.
- [observed] Longer literal and offset>=16 match runs use 32-byte wild copies,
  expressed as two single Q loads/stores. Match transfers are sequential:
  load 16, store 16, load the next 16, store the next 16. A snapshot of all
  32 source bytes would be incorrect for offsets 16–31.
- [observed] Offsets 1, 2 and 4 construct a repeated 16-byte value using byte
  DUP or scalar shifts/OR plus two 64-bit lane inserts. Offsets 3, 5, 6 and 7
  generate four bytes in recurrence order, copy four initialized bytes, then
  use an equivalent history distance of 9, 10, 12 or 14 for 8-byte copies.
  Offsets 8–15 use sequential 8-byte copies.
- [observed] Guarded exact tails use literal transfers of 16/8/4/2/1 bytes;
  matches use 16-byte chunks only for offset>=16, 8-byte chunks only for
  offset>=8, and otherwise increasing-byte copies.
- [observed] The exact fallback for offsets under eight uses byte copies for
  the whole match. [inferred] A long small-offset match very near capacity
  could therefore be slower than the reference's wide-copy-then-tail strategy;
  this is a remaining optimization opportunity, not a measured cycle share.
- [observed] Length extensions check remaining capacity before addition and
  require their terminating byte. Literal lengths are also checked against
  remaining input. The final sequence must consume the input exactly. The
  last-match start is retained in x5, with the output base as the no-match
  sentinel. Every legal match starts after that base because it needs earlier
  history. Final literals after a match must number at least five, and the
  distance from last-match start to actual output end must be at least twelve.
  Subtracting addresses inside the buffer avoids a potentially wrapping
  start-plus-twelve bound. Ending with a match,
  zero/prehistory offsets, missing extensions and insufficient capacity refuse.
  With zero capacity only the single byte `00` succeeds. The final token's
  low nibble is otherwise ignored, as the contract requires.

[observed] One three-round parity-only pilot established the design's speed
without a speed-tuning iteration. Static address-arithmetic review then
replaced a potentially wrapping last-match-start + 12 bound with a distance
comparison, adding one word outside the hot loop. The initial freeze and audit
are retained as `2026-10-31-proto-*-superseded.json`. A corpus differential on
that earlier image was already running; no result from it informed this fix.
The final source and binary were frozen at
[2026-10-31-proto-freeze.json](../bench/recorded/2026-10-31-proto-freeze.json)
before every reported nine-round timing session. Later comment and license
notice clarifications left the audited image and tested binary unchanged, as
[the build receipt](../bench/recorded/2026-10-31-proto-build.json) records;
the final receipt includes those clarifications. The pilot is retained
separately as `2026-10-31-proto-pilot.jsonl`; it is excluded from the reported
nine-round sessions. No design or tuning choice used held-out input.

## Decoder and ABI audit

[observed] [audit.py](audit.py) uses S0's cached, byte-matching model and the
explicit cached Lean 4.34.1 binary, without Elan or `lake`. It assembles the
entire function, checks that it has no relocations, and passes every word to
`Validator.Arm64.decodeWithForm`. A Lean driver computes reads and writes
from each **decoded instruction**, rejecting SP/x18/x29 access, x19–x29 or
v8–v15 writes, calls and indirect transfers other than `ret x30`. It also
compares the complete audited image with the linked function in the measured
binary. Pins, per-word forms, reads and writes are retained in
[2026-10-31-proto-audit.json](../bench/recorded/2026-10-31-proto-audit.json).

| Audit item | Result |
|---|---|
| [observed] Decoded words | 250 / 250, 1000 code bytes, no literal pool or padding words |
| [observed] Distinct decoder form names | 44 |
| [observed] Image SHA-256 | `0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44` |
| [observed] Measured binary SHA-256 | `a15a1486b77b84deae110f60d9d7b4d7eb5600658f315fc01030e64ff3f314a3` |
| [observed] GP writes | x0–x14, x16–x17; x15 is unused |
| [observed] Vector writes | v0–v1 only; all of v8–v15 preserved |
| [observed] SP/x18/x29 accesses, callee-save writes, calls | 0 |
| [observed] x30 | Read only by the three return instructions |
| [observed] Unmodelled forms | 0; no LDUR Q, Q pairs, or post-index ST1 |

[inferred] The decoder/ABI audit is syntactic evidence, not an execution,
memory-safety or refinement proof. No missing form is necessary to reach the
measured gate; no unaudited instruction variant is presented as a decoder arm.

## Memory footprint and overlap

[observed] The implementation's data reads are confined to `src[0,n)` and
`dst[0,cap)`. It has no tables, stack, other data memory, or input padding.
Its writes are confined to `dst[0,cap)`; source bytes are never written.
Instruction fetches read the function image. The following bounds are a code
review and tested property, pending a word-level proof.

| Copy path | Physical access beyond its logical run |
|---|---|
| [observed] Shortcut literal | One 16-byte source load and destination store, even for zero literals; at most 16 extra bytes, guarded inside both buffers |
| [observed] Generic literal wild32 | `32 * max(1, ceil(length/32))` bytes; at most 31 extra for a nonempty run, 32 for an empty run; at least 32 bytes remain in both buffers after the logical end |
| [observed] Shortcut match | 18 bytes; at most 14 extra; the combined shortcut margin bounds the complete store range |
| [observed] Match wild32 | At most 31 extra; at least 32 bytes remain after the logical end |
| [observed] Small-offset pattern16 | At most 15 extra; at least 16 bytes remain after the logical end |
| [observed] Small-offset wild8 | At most 7 extra without a seed, at most 12 with the eight-byte seed plus first eight-byte copy; at least 16 bytes remain after the logical end |
| [observed] Exact literal/match tails | No read or write beyond the logical copy extent; match source uses the recurrence, not snapshot semantics |

[observed] Every destination read belongs to a match. The possible widths
are 1, 2, 4, 8 and 16 bytes. At the start of a sequence, the decoded prefix is
initialized and correct. For width 16 or 8, the effective history distance is
at least that width, so the entire load precedes the current store cursor.
Each earlier transfer completes before the next load, which admits overlapping
logical matches. In the 8 + 8 + 2 shortcut, the first eight bytes are history,
the second load may include the first store, and the final two-byte load may
include either preceding store. Offset 1/2/4 pattern loads read exactly 1/2/4
history bytes. The 3/5/6/7 seed reads each byte after its needed predecessor
has been stored, and its next four-byte load reads only history or those seed
bytes; its adjusted distance then admits eight-byte loads. Byte tails read a
strict predecessor because offset zero was already refused.

[inferred] Thus no destination load needs caller initialization, including
loads used only for speculative output. Every read is from decoded history or
bytes generated by an earlier transfer in that match. Overshoot bytes may
later be overwritten; a subsequent sequence's valid offset cannot select
bytes beyond its own decoded cursor. Future output initialization cannot
affect acceptance or the returned prefix. Stores may change bytes after the
returned count, within capacity; those bytes and partial output on refusal
are explicitly unobserved. This reasoning must become the initialized-prefix
and periodic-copy invariants in a proof.

## Correctness evidence

[observed] The harness includes `d-words` in every bounded differential and
existing reference/guard test. A new directed test covers all 4,928 pairs of
offset 1–64 and length 4–80. Eight final literals make even a four-byte final
match satisfy the strict twelve-byte ending rule. Capacities include exact
successful output, 64 extra bytes, the match ending exactly at capacity, and
the match ending one byte past capacity; the latter two must refuse. Four
output fills and canaries are checked by the unit test. The full differential
adds all 16 padding/fill combinations, rotating 0–31 alignments, and exact-start
and exact-end guard pages for every directed pair and all four capacities.

[observed] The complete S0 differential also retains every generated block,
capacity-one-short calls, corpus truncations, all small-seed truncations and
all 255 single-byte substitutions at every small-seed byte, length streams
above 2^32, and both documented raw-reference acceptance exceptions.
Successful generated output is checked against the original corpus bytes.
Refusal compares only the boolean result and bounds, as specified.

[observed] The final harness tests passed **7/7**. The complete final
[differential](../bench/recorded/2026-10-31-proto-differential.json) passed
**536,394 cases, 51,493,824 bounded arm calls and 238,584 guard-page calls**,
with **zero unexpected disagreements**, canary failures or guard faults.
The extra arm and directed matrix explain the increase over S0. The raw
reference still accepts the documented malformed classes: 155,696 offset-zero
calls and 1,760 ending-condition calls. The strict facade and `d-words` refuse
those inputs. These are pattern-expanded calls, not distinct malformed blocks.
The earlier 249-word full run is retained separately as superseded evidence.

## Frozen Studio B recordings

[observed] The two parity sessions and one held-out session use the same
binary and unchanged S0 `bench/run.mjs` timing method: nine rotating,
interleaved rounds, one warmup pass, power-of-two calibration to at least
0.5 ms, and the median of three batched samples per process. Each session
checks every arm's complete output against the original bytes before timing.
Inputs, allocation, container parsing, hashing and checking are outside the
measured calls. Capacity is exactly the known decoded size. All strict
checks and copies are inside `d-words`; the separately timed `b-strict`
includes its structure-only preflight and raw safe decode.

[observed] [Input verification](../bench/recorded/2026-10-31-proto-inputs-verified.json)
rehashed all 48 packs, 12 original files and both supplied archives against
S0 receipts. All match. They contain 6,502 blocks and 847,754,320 decoded bytes
across the four compression/block settings. The fixed parity/held-out split is
unchanged. The final held-out set is timed **once**, in one nine-round session,
after all design choices are frozen; it is not used for tuning. Parity has the
required two sessions. The three-round pilot is not combined with them.

[observed] Ratios use each file/setting's median across rounds against raw
`b-safe`, then an equal-file geometric mean. Parity combines its two session
geometric means geometrically; held-out has one session. GB/s is decoded
bytes/ns, decimal, with the same weights. This is an unofficial Studio B
recording, as in S0. The orchestrator owns any official designation.

[observed] All **1,944** timed measurements and **216** complete-output prechecks
passed; each of the 72 input/arm groups in each session has exactly nine
rounds, and every environment record names the frozen binary hash.
Host: `macstudio-charlie-apt101-b`, Apple M5 Ultra, 36 logical CPUs. One-minute load ranged
from **2.81 to 4.53**.
Median round max/min was **1.072×**, maximum **1.196×**.
The largest parity ratio change between sessions, including both block settings,
was **0.91%**. These are shared-machine observations.

| Session | Start–end UTC | One-minute load |
|---|---|---|
| [observed] [parity-1](../bench/recorded/2026-10-31-proto-parity-1.jsonl) | 2026-10-31T06:41:35.470Z – 2026-10-31T06:42:08.675Z | 2.81–2.95 |
| [observed] [parity-2](../bench/recorded/2026-10-31-proto-parity-2.jsonl) | 2026-10-31T06:42:08.749Z – 2026-10-31T06:42:41.249Z | 2.90–4.53 |
| [observed] [heldout-once](../bench/recorded/2026-10-31-proto-heldout-once.jsonl) | 2026-10-31T06:42:41.318Z – 2026-10-31T06:43:10.683Z | 3.41–3.77 |

[observed] Parentheses are decoded GB/s; ratios are time relative to raw safe.

| Set / compression | Raw safe GB/s | `d-words`: time (GB/s) | Strict facade: time (GB/s) |
|---|---:|---:|---:|
| [observed] parity / fast | 5.934 | **1.007× (5.892)** | 1.968× (3.015) |
| [observed] parity / hc9 | 7.135 | **1.017× (7.016)** | 2.008× (3.553) |
| [observed] heldout / fast | 6.730 | **1.018× (6.614)** | 2.009× (3.350) |
| [observed] heldout / hc9 | 5.926 | **1.008× (5.877)** | 2.022× (2.930) |

| Set / compression / blocks | Raw safe GB/s | `d-words`: time (GB/s) | Strict facade: time (GB/s) |
|---|---:|---:|---:|
| [observed] parity / fast / 64k | 5.269 | 1.008× (5.229) | 1.988× (2.651) |
| [observed] parity / fast / whole | 6.684 | 1.007× (6.639) | 1.949× (3.429) |
| [observed] parity / hc9 / 64k | 7.086 | 1.019× (6.952) | 2.012× (3.521) |
| [observed] parity / hc9 / whole | 7.185 | 1.015× (7.080) | 2.004× (3.585) |
| [observed] heldout / fast / 64k | 5.518 | 1.023× (5.395) | 2.040× (2.705) |
| [observed] heldout / fast / whole | 8.207 | 1.012× (8.108) | 1.978× (4.149) |
| [observed] heldout / hc9 / 64k | 6.007 | 1.012× (5.934) | 2.027× (2.963) |
| [observed] heldout / hc9 / whole | 5.845 | 1.004× (5.822) | 2.018× (2.897) |

[observed] **The orchestrator’s prototype gate is met:** parity fast and HC9
are each <=1.10× raw safe. Each parity session individually meets those
two aggregate thresholds; both separately reported block settings also
remain below 1.10×. The held-out session is consistent with parity, but
does not enter the gate. No missing-form variant or post-held-out tuning
was performed. The small-offset exact-tail limitation above remains.

[observed] Complete per-file/per-session values and loads remain in the
linked JSONL files and their `.analysis.json` siblings; the combined
[summary](../bench/recorded/2026-10-31-proto-summary.json) retains all cells
and the gate calculation.

[inferred] This meets the orchestrator’s speed condition for considering a
proof. It does not establish correctness for all inputs; the words remain
an unverified prototype until a theorem covers this exact image.

## Exact verification commands

[observed] The following commands all completed successfully; outputs are
retained under `bench/recorded/2026-10-31-proto-*`. The pinned Lean audit checks
the exact linked image, not an assembled file that differs from the benchmark.

```sh
RUSTFLAGS='-C target-cpu=native' cargo test --manifest-path showcase/decomp/harness/Cargo.toml --release --offline
showcase/decomp/harness/target/release/decomp-harness --differential showcase/decomp/bench/raw/generated/all.txt
python3 showcase/decomp/proto/audit.py
PATH="$PWD/showcase/decomp/bench/raw/check-bin:$PATH" npm run check
```

[observed] The restricted worktree's real Git index is read-only. The gate
therefore uses S0's existing root-scoped Git adapter with a private index and
objects under ignored `bench/raw/`; fixture repositories retain their own
indexes. New files are added to that private index before checking. The real
index and HEAD are unchanged. No commit was made. In a normal writable
checkout, stage the new files and run plain `npm run check`.

[observed] The final repository check passed: budgets, 22/22 caps tests, issue
formatting, and LLP references/metadata (zero errors or unchecked references).
The [check log](../bench/recorded/2026-10-31-proto-check.txt) and
[receipt](../bench/recorded/2026-10-31-proto-gate.json) retain the result and
confirm the unchanged real index and HEAD.

[observed] The exact three recording commands are in
[bench/README.md](../bench/README.md#hand-written-strict-word-prototype).
Per-session analysis is reproduced with:

```sh
node showcase/decomp/bench/analyze.mjs showcase/decomp/bench/recorded/2026-10-31-proto-parity-1.jsonl showcase/decomp/bench/recorded/2026-10-31-proto-parity-2.jsonl showcase/decomp/bench/recorded/2026-10-31-proto-heldout-once.jsonl
```

## What a proof would reuse and add

[observed] UTF-8's
[`LaneLemmas.lean`](../../../validator/Validator/Showcase/LaneLemmas.lean)
provides `pack_extract`, `lane_pack`, `lane_splat`, `readLE_byte` and `lane_load`;
[`Arm64/Memory.lean`](../../../validator/Validator/Arm64/Memory.lean)
already models scalar/Q loads and stores, unaligned addresses and writeback.
[`MemoryLemmas.lean`](../../../validator/Validator/Showcase/MemoryLemmas.lean)
contains `writeLE_frame`. The existing UTF-8 image/layout, certified path,
bottom-tested-loop, ABI composition and
[`encoded_refines_spec`](../../../validator/Validator/Lower/Utf8Spec.lean)
method show how to connect an exact assembled image to an abstract program
and then an independent byte specification. No new ISA decoding or execution
semantics are needed for these 44 forms.

[inferred] Reuse lane and load lemmas for Q transfers and repeated-pattern
construction; reuse the fetch/layout/certificate and whole-function
composition method with this image and four-argument ABI. Extend instruction
simulation and ABI certificates for the forms used here: UTF-8's existing
`ABISafe` predicate deliberately excludes stores and many scalar memory forms,
so that theorem does not apply unchanged. Its read-only whole-memory equality
must become a frame outside destination capacity, with immutable source and
image regions.

[inferred] New obligations are a strict block parser specification; early
refusal and all length/capacity bounds; exact-input-end loads without UTF-8's
64-byte padding; scalar/Q store byte equations and initialized-prefix frames;
byte-recurrence overlap rather than `memmove`; phase-preserving small-offset
expansion; wild-copy overshoot inside capacity and independence of unobserved
bytes; final-match/literal conditions; termination/step bounds across parsing,
extensions and copies; and an end-to-end returned-count/refusal theorem.
The raw reference's accepted malformed blocks cannot serve as that spec.

[inferred] A provisional price is **12–24 lane-hours**, including independent
review: 2–4 for the strict parser/spec and executable model, 4–8 for store,
overlap and wild-copy lemmas, 4–8 for word paths, frames and whole-function
composition, and 2–4 for adversarial review/fixes. These are estimates, not
measured proof work or authorization to start it. The recorded UTF-8 proof
cost was about 97 lane-minutes after its fast words, but it did not modify
memory. Existing store infrastructure may lower this estimate; output overlap
and refusal completeness are the main uncertainty.
