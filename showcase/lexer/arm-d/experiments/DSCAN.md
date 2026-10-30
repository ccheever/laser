# Cursor-local NEON scans in the shaped image

[observed] Measurement only, lane `sc-dscan`, Studio B, 2026-10-30 UTC.
No variant has a theorem or receipt. All changes are uncommitted.

[observed] **Gate: FAIL.** The all-three variant takes **2.710 / 2.773 ms**,
**1.929 / 1.931× arm (b)**. It saves **29.25% / 29.07%** of shape's time
and reaches approximately arm (c)'s scalar time, but misses both **2.12 ms**
and **1.5× the same session's b**. The C direct-scan control still takes
only **1.845 / 1.888 ms**. Cursor-local scans help substantially through
this image; they do not make it meet the funded proof gate.

## Boundary and construction

[observed] This implements the next measurement proposed by
[ATTRIBUTION.md](../../arm-b/experiments/ATTRIBUTION.md), using the exact
route-(b) layer-4 `shape` image covered by `SShape.lexer_shaped_refines`.
The input is the tracked `image/shape/lexer-image.words` and matching JSON:
6,105 words, 4,359 code words, 24,420 bytes, SHA-256
`19a107f43d90f4a698555f82efd6f69f8974b2da8c0362fb749d348ef76a3480`.
The 309-byte threshold pool remains at byte 24,108, with its three padding
bytes. The caller frame remains 25,904 bytes. The tracked image, every
receipt, compiler, validator package and LLP are unchanged.

[observed] Governing context: foundation is empty; the current design RFCs
remain Draft. [LLP 0002.003 §3.3 and §3.6](../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary),
the [span contract](../../CONTRACT.md), [shape design](../../../../validator-shape/DESIGN.md),
and the [2026-10-29](../../bench/recorded/2026-10-29-studio-a-shape.md) /
[2026-10-30](../../bench/recorded/2026-10-30-studio-a-shape-vs-b.md) records
set the experimental boundary. The older `validator-shape/SHAPE.md` describes
the initial split stop; the later committed records and image are the proved
starting point specified in the brief. `llp-orient` hand-off: none.

[observed] [dscan.py](dscan.py) and [dscan_asm.py](dscan_asm.py) reuse
[VECTOR.md](VECTOR.md)'s assemble/extract/splice approach and the existing
Mach-O text extractor. They patch the exact words at fixed addresses. They
do not regenerate, relocate or optimize the rest of the image. Identifiers
have two physical sites: the separately callable helper and the inlined
ordinary-token scan. Both are included in `dscan-ident`. `dscan-quote`
replaces only ordinary quoted contents, retaining the existing closing
quote, escape validation and refusal continuations. It leaves templates
alone. `dscan-line` replaces only the root LF search. `dscan-all` combines
the three changes. There is no mask prepass, allocation or scan preparation.

[observed] The identifier routines fit inside the replaced loops. The LF
and quote routines occupy previously zero, non-code words in the existing
gap; one branch at each original loop entry reaches them. All original
words outside the replacement intervals and these explicitly allocated gap
slots remain byte-identical. Even the now-unreachable scalar tails remain
unchanged. [dscan_check.py](dscan_check.py) checks every word, reports every
maximal changed interval, checks the pool, and audits every code word.
Ranges below are zero-based, half-open **word indices**; multiply by four
for byte offsets. Exact byte ranges and operand counts are in `raw/dscan/audit.json`.

| Variant | Changed words | Exact changed word ranges | Code words |
|---|---:|---|---:|
| `shape` | 0 | none | 4,359 |
| `dscan-ident` | 84 | [1832,1875), [3361,3362), [3363,3403) | 4,359 |
| `dscan-quote` | 32 | [3669,3670), [4392,4423) | 4,390 |
| `dscan-line` | 17 | [76,77), [4360,4376) | 4,375 |
| `dscan-all` | 133 | union of the three rows above | 4,406 |

[observed] All **80 distinct new instruction words** decode in the pinned
ISA model. The model lacks vector byte subtraction, so the identifier
routine expresses the same ASCII ranges with supported unsigned NEON
comparisons. It uses ORR, CMHI, CMEQ, AND, SHRN and UMOV, with ordinary
scalar RBIT/CLZ for the first matching nibble. No new ISA form is required.
The static operand audit extends the existing `scan_registers.py` decoder
only for these explicit forms: no x18, x29 or SP access; no x6 write;
**v8–v15 are untouched**. The scans write no new private-memory slots and
introduce no calls or saved-link handling.

[observed] The load scheme is the same as
[direct_scan.h](../../arm-b/experiments/direct_scan.h): LF and quote read
16 bytes at the current cursor; identifiers read that block and the block
one byte later for the hyphen's successor predicate. It relies on the
contract's **64 readable LF bytes after n**, inside the timed lexer. LF
padding stops the identifier/LF predicates; quote scanning includes LF as
a stop byte and checks the trimmed line end before interpreting a hit.
Results are clamped to the original bound where applicable, and padding
does not enter tokens or consumed counts. This is a contextual substitution
under the lexer contract, not a claim about arbitrary short helper buffers.

[observed] The opt-in `ARM_D_UNPROVED_EXPERIMENT` addition to
[build.rs](../build.rs) accepts only explicit JSON/words paths under
`experiments/raw/`, rejects named images/stand-ins, and skips the proof
receipt invocation with an explicit warning. The regular manifest parser,
object writer, adapter, harness, full file/loaded equality checks and timed
call are unchanged. With the flag absent, the ordinary selection and
receipt path are unchanged. The shape control is an exact raw copy of the
proved words linked by this same harness; it does not replay the proof.
Each complete image occurs exactly once in its executable, and the shape
control's image hash equals the tracked hash above.

## Equality, tests and timing

[observed] Before timing, `same-spans.mjs` checked all eight arms against
arm (c): **310 dev files, zero differing files, zero execution failures**;
then `dev-accepted.cat`: **one file, zero differences/failures**. All five
shape-based binaries passed all **32 projected goldens**. Logs and binary
hashes are under `raw/dscan/`; hashes are rechecked before each session.

[observed] [dscan_contract.rs](dscan_contract.rs) compares each actual
variant image with actual shape words on **1,637 cases per variant**
(6,548 total). These cover every short alignment, 16/64-byte boundaries,
long runs through 65,537 bytes, final unterminated lines/strings, escaped
quotes, valid/invalid escapes, hyphen lookahead, CRLF, Unicode trimming
and the 20-refusal stop. The source is read-only, with **exactly n+64 bytes
before an unreadable page**. Output, scratch and frame canaries remain
intact; returned counts and observable records match. Logs bind both full
image extents to these check executables.

[observed] Only `dev-accepted.cat` was timed: **1,451,061 bytes, 259,741
tokens, zero refusals**, complete consumption in every row; SHA-256
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
The unchanged `bench/run.mjs --unofficial` ran **11 rotating rounds**, 101
timed calls/process, 15 warmups, batch 1. Session B reverses A's initial
eight-arm list. Every process records load; no build, test, Lean invocation
or profiler from this lane overlapped either final session. All **176/176**
rows succeeded. Cells give the median of 11 process medians, then their
min–max; each ratio uses the same session's anchor median.

| Variant | A ms [min–max] | /b | /c | /shape | B ms [min–max] | /b | /c | /shape |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `b` | 1.405 [1.388–1.451] | 1.000 | 0.519 | 0.367 | 1.436 [1.418–1.492] | 1.000 | 0.521 | 0.367 |
| `c` | 2.705 [2.676–2.750] | 1.925 | 1.000 | 0.706 | 2.757 [2.742–2.852] | 1.920 | 1.000 | 0.705 |
| `c-vector` | 1.845 [1.836–1.921] | 1.313 | 0.682 | 0.482 | 1.888 [1.873–1.932] | 1.315 | 0.685 | 0.483 |
| `shape` | 3.831 [3.797–3.962] | 2.727 | 1.416 | 1.000 | 3.909 [3.857–3.922] | 2.722 | 1.418 | 1.000 |
| `dscan-ident` | 3.305 [3.265–3.444] | 2.353 | 1.222 | 0.863 | 3.372 [3.338–3.439] | 2.348 | 1.223 | 0.863 |
| `dscan-quote` | 3.631 [3.606–3.768] | 2.584 | 1.342 | 0.948 | 3.722 [3.690–3.754] | 2.592 | 1.350 | 0.952 |
| `dscan-line` | 3.434 [3.410–3.629] | 2.444 | 1.269 | 0.896 | 3.513 [3.467–3.564] | 2.447 | 1.274 | 0.899 |
| **`dscan-all`** | **2.710 [2.680–2.778]** | **1.929** | **1.002** | **0.708** | **2.773 [2.737–2.823]** | **1.931** | **1.006** | **0.709** |

[observed] The adjusted gates are **2.107 / 2.154 ms** (1.5 × **1.405 /
1.436 ms**). The best variant misses by **0.603 / 0.619 ms**, requiring
another **22.25% / 22.32%** reduction from its own elapsed time. Even the
lowest process medians, **2.680 / 2.737 ms**, exceed both gates. The fixed
2.12 ms test also fails in both sessions. The C-vector control passes both
forms of the gate. No image variant passes.

[observed] Isolated identifier, quote and LF substitutions save **0.525 /
0.537 ms**, **0.200 / 0.187 ms**, and **0.397 / 0.396 ms**, respectively.
The combination saves **1.120 / 1.136 ms**. These isolated deltas nearly
sum here; no additive interaction-free law is assumed. All-three takes
**1.469 / 1.469× C-vector**, while the gate permits about **1.142 / 1.141×**.
The baseline shape/c multiplier, **1.416 / 1.418×**, reproduces the previous
shape record's approximate range on this unofficial machine.

[observed] Studio B is `macstudio-charlie-apt101-b`, macOS Arm64
(`Darwin 27.0.0`), Apple M5 Ultra as identified in the brief. Tools: rustc
1.99.1, Apple clang 21.0.0, Node 26.11.1, Python 3.9.6. A ran
**16:34:49–16:35:20 UTC**, one-minute load **1.79–1.99**; B ran
**16:35:20–16:35:52 UTC**, load **1.97–1.98**. These endpoints span the
first through last process starts; completion follows the last start by
less than one second. The complete raw rows, rotations, hashes and loads
are retained in `raw/dscan/session-{1,2}.jsonl` and `summary.json`.

## Remaining work in the timed image

[observed] [dscan_profile.py](dscan_profile.py) uses the existing local Mach
PC sampler on exact, uninstrumented shape/all words: three runs per image,
1,000 complete calls per run, 100-microsecond requested sample spacing.
It collected **79,439 / 56,158** in-image samples, with zero sampler failures.
The raw PCs and aggregate address groups are in `raw/dscan/profile-*.log`
and `profile-summary.json`. These diagnostics preceded final timing.

| PC region | Shape samples | All-three samples |
|---|---:|---:|
| Identifier scan bodies | 18.41% | 2.75% |
| Quote scan and escapes | 5.66% | 1.74% |
| Root LF scan | 9.59% | 6.99% |
| Root remainder | 19.34% | 18.24% |
| Scan-line remainder | 41.64% | 62.79% |
| Other unchanged helpers | 5.36% | 7.49% |

[observed] In the all-three image, the scan-line remainder includes entry,
space/comment and column work (**17.47%** of all samples), punctuation and
brackets (**15.55%**), numeric/overflow caller work (**7.79%**), identifier
dispatch/vendor caller (**7.57%**), record emission/address/count work
(**7.07%**), and first/second-token bookkeeping (**3.09%**). Unchanged
trimming and template helpers account for **4.22% / 2.78%** separately.

[inferred] The scan bodies shrink to **11.49%** of samples; the surrounding
root and scan-line remainder alone occupy **81.03%**. Faster direct scans
leave the current scalar walker, dispatch, memory homes/address construction
and state protocol in place. These are PC occupancy diagnostics, not exact
cycle accounting, a physical store cost, or an additive causal attribution.
The sampler has skid/periodicity and shared-machine uncertainty; the
packaging test process overlapped these diagnostics, never final timing.

## What proving this variant would require

[inferred] No proof attempt was made. The narrowest route is a **checked
primitive/macro substitution after shape**, proving the two identifier
sites, quote-content skip and root LF search against their exact scalar
continuations. Establish the least stopping position, the hyphen lookahead
rule, nibble-mask/ctz identity, finite progress, no overflow and bounded
unaligned loads using the existing padding contract. For quotes, retain
closing/escape/refusal behavior, including tails past the trimmed end.
Derive preconditions at each real call/inline site; do not strengthen the
headline contract to make a helper proof convenient.

[inferred] Composition must justify live-register/flag agreement, permitted
differences in dead temporaries/private bytes, the unchanged saved-link and
frame discipline, exact memory observation and immutable preservation.
The new gap code needs fetch/coverage/placement and continuation proofs.
Compose back to `Refines lexerS3 image.toArtifact`, retaining its existing
observation, safety, ABI and reserved-register conclusions; then pin the
whole literal, loaded image and audit. Decoding and span tests establish
none of these universal claims.

| Prospective route/work | Additional lane-hours [inferred] |
|---|---:|
| Exact read-only scan semantics and hand-word proofs | 4–10 |
| Checked contextual substitution, live values, bounds and continuation transport | 5–12 |
| Whole-artifact composition, pins, audit and deployment integration | 3–8 |
| **Narrow checked-substitution route** | **12–30** |
| Generic vector lowering instead of the specialized substitution/proofs | **22–50**, plus program/composition work |
| New ISA forms | **0 required** for the measured words |

[inferred] These alternatives overlap and have **at least factor-two
uncertainty**. The 12–30-hour estimate prices only these read-only scans
after today's shape image. It is narrower than ATTRIBUTION's **20–50 h**
direct-scan/composition estimate, which also allowed walker work, and
VECTOR's **22–56 h from homes**, which included a mask cache, its stores,
walker changes and remaining scalar recipes. The generic route still needs
lane homes/temporaries, vector locations/clobbers, load/lane/extraction
recipes, certificates and allocation/state/statement/loop simulation; it
is not removal of a rejection check. Existing ISA forms avoid an ISA-extension
project, not the vector simulation or substitution proofs. ATTRIBUTION's
**40–100 h** wider program additionally includes remaining scalar lowering
and integration; these estimates are not new measured proof costs.

[inferred] **Do not buy the proof of these scans alone against the stated
performance gate.** They remove about 1.1 ms, but the measured image is
still about 47% slower than the equivalent direct-scan C control. Further
scalar walker/dispatch/lowering measurements would have to demonstrate
the additional ~22% reduction before funding the wider 40–100-hour
program. This result rejects the sufficiency of this exact substitution
bundle, not cursor-local SIMD generally. It neither prices a universal
"proof tax" nor supports an epoch/indentation algorithm rewrite.

## Reproduction and final checks

[observed] Run from the repository root, entirely offline. Arm (b) is built
normally with its default features and ThinLTO profile; arm (c) is rebuilt
from the current Laser package using the already-built local CLI. The
`c-vector` control reuses ATTRIBUTION's exact C substitutions and header,
with the original clang flags. All Rust timing builds use
`RUSTFLAGS='-C target-cpu=native'`. Sources, commands, generated C/assembly,
images, executables, model/source hashes and logs remain in ignored
`raw/dscan/`. No network, remote command, clone, stash, agent or commit was used.

```sh
export PYTHONDONTWRITEBYTECODE=1
python3 showcase/lexer/arm-d/experiments/dscan.py build
python3 showcase/lexer/arm-d/experiments/dscan_check.py audit
python3 showcase/lexer/arm-d/experiments/dscan_check.py decode
python3 showcase/lexer/arm-d/experiments/dscan.py check
python3 showcase/lexer/arm-d/experiments/dscan.py contract
python3 showcase/lexer/arm-d/experiments/dscan.py test
python3 showcase/lexer/arm-d/experiments/dscan_profile.py
python3 showcase/lexer/arm-d/experiments/dscan.py time --session 1
python3 showcase/lexer/arm-d/experiments/dscan.py time --session 2
python3 showcase/lexer/arm-d/experiments/dscan.py summary
# Once, only after every choice and final measurement is frozen:
python3 showcase/lexer/arm-d/experiments/dscan.py heldout
```

[observed] The only Lean invocation was a tiny IO decoder, run inside
`validator/`, with the required guard and both thread/job limits:

```sh
# The decode action above creates this temporary .lean file and invokes:
DSCAN_RAW=/Users/ccheever/projects/laser-lanes/sc-dscan/showcase/lexer/arm-d/experiments/raw/dscan
cd validator
LEAN_PATH=/Users/ccheever/projects/laser/validator/.lake/build/lib/lean \
LAKE_JOBS=1 LEAN_NUM_THREADS=1 \
python3 ~/projects/laser-lanes/_orch/lean-guard.py \
  "$DSCAN_RAW/decode-model-output.log" \
  lean --run "$DSCAN_RAW/Decode.lean" "$DSCAN_RAW/new-words.txt"
```

[observed] The exact argv and environment are recorded in `commands.jsonl`.
Warm model dependencies are read from the existing local
checkout, with matching source hashes checked first. No `lake`, proof
build or validator edit occurred. The decoder completed in **0.7 s**, peak
**0.42 GB**, and is retained as `Decode.source.txt`. Initially retaining it
as `Decode.lean` made the older v2 receipt regression inventory that ignored
file and fail (28 Rust tests passed, one failed; the 66-test Python suite
reported two subtest errors). Renaming this temporary program to text fixed the cause;
no check or receipt was relaxed. The failure log is retained.

[observed] Final checks:

| Command | Result |
|---|---|
| `dscan.py build` | Offline b/c/C-vector and five regular arm-d harnesses built; full file/loaded image equality passes |
| `dscan_check.py audit` / `decode` | Exact ranges above; ABI passes; 80/80 distinct new words decode |
| `dscan.py check` | Eight arms, 310 dev files plus accepted cat, zero differences/failures; 5 × 32 projected goldens pass |
| `dscan.py contract` | 4 × 1,637 actual-image differential, read-only source, guard-page and canary cases pass |
| `dscan.py test` | Shape and all-three: **29/29 Rust tests each**; each includes the **66-test Python literal regression suite**; main/image/doc targets have zero tests |
| `dscan.py time --session 1/2` / `summary` | 88/88 successful rows per session; all counts, hashes, reverse order, rotation, batch and unofficial fields checked |
| `dscan.py heldout` | **One final invocation**, 310 held-out files plus their accepted concatenation, eight arms: **311 files, zero differing files, zero execution failures** |
| `rustfmt --check --config skip_children=true showcase/lexer/arm-d/build.rs showcase/lexer/arm-d/experiments/dscan_contract.rs`; Python AST/line/whitespace scan; `git diff --check` | Pass; every new source is below 1,500 lines |
| `npm run check` with the isolated index/object environment below | **Pass**: budgets, **22/22** caps regressions, issue format, **130** LLP documents / **7,983** references, zero errors/unchecked |

[observed] No held-out file was opened until choices and the final timing
summary were frozen; no held-out input was timed. The held-out command is
guarded against a second invocation. The default-image words remain
byte-identical; only the explicit opt-in build branch and these experiment
sources/report changed. Repository gate output is retained in
`raw/dscan/npm-check.log`; staging for that tracked-file gate uses an
isolated index/object directory under raw, leaving the real index unchanged.

[observed] Exact final gate command, after adding only the seven changed
source/report paths to that isolated index (the alternate object directory
supplies the existing HEAD objects):

```sh
GIT_INDEX_FILE="$PWD/showcase/lexer/arm-d/experiments/raw/dscan/check-index" \
GIT_OBJECT_DIRECTORY="$PWD/showcase/lexer/arm-d/experiments/raw/dscan/check-objects" \
GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \
npm run check
```

## Studio A recording

[observed] The orchestrator timed these binaries on Studio A at a load of
3.7–4.6 ([record](../../bench/recorded/2026-10-30-studio-a-dscan.md)).
`dscan-all` ran at 0.986–1.001× arm (c) and 1.86–1.93× arm (b) in four
sessions, on dev and held-out, forward and reversed. [inferred] It misses
this lane's 1.5×-arm-(b) gate, but it ties the first registered lexer
minimum of LLP 0002.003 §11.2, "no slower than arm (c) at `-O3`". No proved
image meets that minimum yet.
