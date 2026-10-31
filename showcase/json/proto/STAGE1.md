# JSON stage 1 and string leaf — unverified prototype

[observed] **The stage-1 bar is not met.** On the ten parity files, the
folded UTF-8 words take **1.426× / 1.416× simdjson stage 1** in two independent
nine-round sessions. The separate-pass alternative takes **1.421× / 1.420×**.
The fixed string leaf is approximately tied with simdjson's equivalent
16-byte copy-and-find workload. These are unofficial Studio B measurements,
not full-tape results or proofs.

[inferred] This result does not authorize JSON proof work under
[decisions J1–J3](../../../llp/0002.003.002-json-showcase-record.research.md#3-decisions).
The full tape remains the showcase claim; this lane supplies its two leaves.
Further algorithm work or a separately authorized ISA-model extension would
be needed to meet this lane's 1.10× bar. Missing instructions are a plausible
cost source, not a measured explanation of the entire gap.

## Artifacts and interface

[observed] [stage1.s](stage1.s) exports the fixed
`size_t json_stage1(const uint8_t *, size_t, uint32_t *, uint64_t *)`.
It returns `SIZE_MAX` on lexical rejection, otherwise the exact tier-(ii)
ordered index and its count. It writes one uncounted `n` sentinel at
`index[count]`. The contract's 64 MiB input cap applies. Scratch is ignored;
there is no allocation, stack access or call. The internal
`json_stage1_index` omits UTF-8 and is used only after successful UTF-8
validation by the `d-separate` harness arm.

[observed] [strings.s](strings.s) exports the fixed
`size_t json_string_scan(const uint8_t *, size_t pos, size_t limit, uint8_t *dst)`.
It returns the first quote, backslash or raw control position before `limit`,
or `limit` when none occurs. The bytes before that position are copied
verbatim. Whole vectors are stored, including the stopping vector: up to
16 bytes after the returned prefix can be overwritten, within the caller's
64-byte slack. A load can extend at most 15 bytes beyond `limit`.
No terminator is appended. Stage 2 must observe only the returned prefix.

[observed] The harness exposes `d-words` and `d-separate` only at tier 2.
Its differential retains all four original arms at all three tiers and adds
both word arms at tier 2. Reused UTF-8 words are built directly from the
unchanged [validate.s](../../utf8/arm-d/validate.s); no copy or edit of that
source is needed. The supplied simdjson and simdutf MIT notices are retained
in [LICENSE-MIT.simdjson](LICENSE-MIT.simdjson) and
[LICENSE-MIT.simdutf](LICENSE-MIT.simdutf).

## Algorithm and carried state

[observed] The implementation uses 64-byte blocks, four Q loads, quote and
backslash bitmasks, simdjson 5.0.4's subtract/XOR escape calculation, six scalar
prefix-XOR shifts, structural/scalar classification and sparse index stores.
The last partial block replaces arbitrary padding with spaces before either
JSON or UTF-8 processing, and a scalar valid-position mask removes padding
from the index. Exact multiples of 64 finish through the carried UTF-8
incompleteness check; no extra input block is needed.

[observed] For a block, `Q` is the unescaped quote mask, `O` the operator
mask, `W` the whitespace mask, and `I = prefix_xor(Q) XOR previous_inside`.
The scalar predecessor mask is `N = ~(O | W) & ~Q`; its one-bit carry
supplies `(N << 1) | previous_scalar`. The result is
`(O | (~(O | W) & ~follows_scalar)) & ~(I XOR Q) & valid_positions`.
Raw controls intersecting `I` reject. Escape parity also carries across
blocks, including backslashes outside strings on malformed inputs, as
[CONTRACT.md](../CONTRACT.md) requires.

[observed] The UTF-8 lookup is folded into this block loop, using the same
three tables, previous-vector/error/incomplete states and ASCII shortcut as
the UTF-8 showcase. The separate arm instead calls the unchanged proved
UTF-8 leaf and then the index-only words; both passes are inside timing.
The index-only assembly itself makes no calls.

[observed] Fast paths skip packing absent quote/backslash masks, skip
control checks when the inside-string mask is empty, and skip structural
classification on blocks wholly inside a string without an unescaped quote.
In that last path the scalar-predecessor carry is left stale: it is irrelevant
until a closing quote, whose own position is masked and whose successor
reestablishes the predecessor boundary. Index extraction reverses the mask
once, then uses CLZ, variable shift and AND, unrolled four entries at a time.
Every store is guarded by an actual remaining index bit; there are no
speculative extra index writes.

[observed] An initial version incorrectly folded form feed to comma and SUB
to colon when setting bit 5 for bracket classification. Full differential
found it. The final classifier masks controls out of operator matches; the
exhaustive small-fixture mutation regression covers the defect. Screens on
parity only progressed approximately 1.90× → 1.64× → 1.49× → 1.41×.
The first screen preceded that correction and is not correctness evidence.
Held-out content supplied no implementation or timing choice.

## Stage-1 timing

[observed] Both sessions use the existing runner and batching protocol:
9 rotating outer rounds, 9 samples per invocation, 5 warmups, calibration to
at least 200 µs, identical hot inputs and reused allocations. There are
30 projection prechecks and 270 measurements per session, all successful.
The incumbent arm calls its internal `stage1(..., stage1_mode::regular)`;
no stage 2 or projection is inside these timings. Entries below are ratios
of per-file median times; every file has equal geometric-mean weight.

| Parity file | Folded, session 1 | Separate, session 1 | Folded, session 2 | Separate, session 2 |
|---|---:|---:|---:|---:|
| canada | 1.246× | 1.309× | 1.245× | 1.251× |
| citm_catalog | 1.844× | 1.866× | 1.852× | 1.872× |
| github_events | 1.612× | 1.629× | 1.611× | 1.630× |
| gsoc-2018 | 1.062× | 1.036× | 1.025× | 1.019× |
| instruments | 1.528× | 1.530× | 1.540× | 1.546× |
| marine_ik | 1.449× | 1.409× | 1.464× | 1.465× |
| mesh | 1.251× | 1.219× | 1.259× | 1.265× |
| numbers | 1.301× | 1.236× | 1.247× | 1.235× |
| twitter | 1.585× | 1.583× | 1.583× | 1.587× |
| update-center | 1.545× | 1.587× | 1.516× | 1.524× |
| **Geometric mean** | **1.426×** | **1.421×** | **1.416×** | **1.420×** |

[observed] Session 1 ran 2026-10-31 01:16:57–01:16:59 UTC, one-minute load
3.98–4.06. Session 2 ran 01:17:56–01:17:59 UTC, load 2.83. Hardware is Studio B,
Apple M5 Ultra, Darwin Arm64. Per-round ten-file geometric means range
1.401–1.432× / 1.349–1.423× for folded, and
1.397–1.422× / 1.341–1.424× for separate. These ranges are not confidence
intervals. Folded is about 0.30% slower than separate in session 1 and 0.28%
faster in session 2; these runs establish no stable folding benefit.

[observed] [stage1-results.json](stage1-results.json) retains the exact
medians, ratios, toolchains, manifest and executable hashes. Both sessions
use executable SHA-256
`337da1c8202ee05bcd379eea80750d08914d8f5842b605bf5724d4b900ff1632`.
Raw logs are [final-1.jsonl](../bench/raw/stage1/final-1.jsonl) and
[final-2.jsonl](../bench/raw/stage1/final-2.jsonl). Inputs were regenerated
from the hash-checked archive; manifest SHA-256 remained
`770b737caa1975419cfc1ab30015f78f26c6fc7ad52d764191ef9741d6901d83`.

## String leaf timing and a possible interface improvement

[observed] [strings_bench.cpp](strings_bench.cpp) reaches the pinned
`simdjson::arm64::escaping::copy_and_find` directly. This is its 16-byte,
control-aware form in `include/simdjson/arm64/stringparsing_defs.h`, wrapped
in the same bounded loop and call boundary as our leaf. A scalar loop is
also measured. All three copy the same prefix, stop on the same byte, and
reuse buffers. Calls and memory effects are black-boxed; allocation and
comparison are outside timing. Nine rotating rounds, nine calibrated
samples per arm/length/stop produce 972 measurements without a failed
position or copy check.

[observed] Each table entry is the geometric mean across quote, backslash
and control-byte stopping cases, using the nine-round median per case.
The workload has ordinary ASCII bytes before the stop and no decoding.

| Bytes before stop | Words / simdjson | Words / scalar |
|---:|---:|---:|
| 0 | 0.998× | 0.863× |
| 1 | 1.000× | 0.602× |
| 7 | 1.000× | 0.214× |
| 15 | 1.000× | 0.093× |
| 16 | 0.884× | 0.111× |
| 31 | 0.950× | 0.066× |
| 63 | 1.000× | 0.059× |
| 64 | 1.000× | 0.061× |
| 127 | 1.000× | 0.046× |
| 256 | 1.000× | 0.055× |
| 4,096 | 1.005× | 0.055× |
| 65,536 | 1.001× | 0.055× |

[observed] Exact medians and raw/binary hashes are in
[strings-results.json](strings-results.json); raw data is
[strings-final.jsonl](../bench/raw/stage1/strings-final.jsonl).

[inferred] A later, different interface could copy 32 bytes and return
separate quote/backslash masks, as simdjson's ordinary
`backslash_and_quote::copy_and_find` does. Stage 1 already rejects raw
controls in strings, so a full-parser-only leaf could omit that redundant
check. Keeping masks would let stage 2 select the first event and process
32-byte runs. This might reduce loop/control work but was not measured or
implemented; the delivered function keeps the fixed control-aware interface.

## Decoder, ABI and missing forms

[observed] [audit.py](audit.py) assembles the sources, rejects relocations,
then runs each distinct instruction word through the pinned Lean
`decodeWithForm`, using a byte-matching warm model cache without `lake`.
The decoded operands drive the ABI check. All 752 stage-1 code words decode:
422 in the folded entry and 330 in the index-only entry. The string leaf's
28 words and the unchanged UTF-8 leaf's 196 words also decode. Four
unreachable alignment NOPs after returns and 224 bytes of stage-1 literal
data are outside its code bitmap. No code word is an unsupported instruction.

[observed] There is no x18, x29 or SP access, no call, no callee-save write,
and no indirect transfer except RET x30. v8–v15 are untouched. Stage-1
stores are exclusively u32 index entries and the sentinel through x2;
the string leaf has one Q-store site through x3. The separate route's
ordinary Rust caller sequences two calls outside the hand-word functions.
[decoder-audit.json](decoder-audit.json) records forms, register counts,
image hashes and model-source pins. This is finite decoding/ABI evidence,
not instruction simulation or a correctness theorem.

| Probed form | Example word | Pinned decoder |
|---|---|---|
| PMULL v0.1q,v1.1d,v2.1d | `0ee2e020` | absent |
| ADDP v0.16b,v1.16b,v2.16b | `4e22bc20` | absent |
| ADD v0.16b,v1.16b,v2.16b | `4e228420` | absent |
| TBX v0.16b,{v1.16b},v2.16b | `4e021020` | absent |
| SHL v0.8h,v1.8h,#6 | `4f165420` | present |
| STR q0,[x3] | `3d800060` | present |

[observed] No missing form is used. The supported 64-byte Boolean-to-bitmask
sequence takes 24 instructions, using SHRN, AND, EXT, ORR, SHL and UMOV.
The incumbent's weighted AND/ADDP/UMOV sequence takes 9. Its vector ADD
operator lookup and TBX whitespace lookup also need substitutes here.
The retained operator classifier takes 6 instructions per vector and the
whitespace classifier 3; the incumbent's source takes 4 and 2 respectively.
Simdjson's pinned Arm64 prefix-XOR itself uses the same six scalar XOR
shifts, and explicitly avoids PMULL because of transfer costs.

[inferred] ADDP could remove 15 instructions per packed mask; vector ADD
and TBX could remove more classification work. That arithmetic is an
instruction-count opportunity, not a measured cycle saving. PMULL could
replace the XOR network arithmetically but would require vector transfers;
there is no demonstrated performance benefit to requesting it. No ISA-model
change or proof was attempted.

[observed] Stage-1 `__text` (both entries, alignment and pool) SHA-256 is
`27f9ced44795c6ecbdc1615bb07ab4d40333feee15645c3f63ef62b5248d3526`
(3,248 bytes). String `__text` SHA-256 is
`b25f346971c07e4359b73628050bb71eff100a1f644056fb89b8acb34439d508`
(112 bytes). The separately assembled UTF-8 image equals the already proved
`2887d9b8f7b6d6d7c16882478fc486847fda202e7d81d58f36c2c3da76827301`.

## Correctness evidence

[observed] Full differential: **36,157 cases, 1,518,594 calls, 1,917 files,
zero disagreements**, three padding patterns and alignment rotating modulo
64. It compares complete projections, checks input/padding immutability, and
checks the word arms' sentinel. The held-out files participate unchanged in
this differential only; measurements and screening use parity exclusively.

[observed] Six harness tests pass. Direct word tests include 327,680
stage-1 boundary cases; exhaustive single-byte mutations of both small
fixtures; 30,000 random lexical streams; and **439,072 string-leaf cases**.
The leaf cases put all 32 controls, quote and backslash at every offset of a
64-byte window, at every actual address alignment modulo 64 and with three
padding patterns, plus random bounds/bytes and long runs through 65,536
bytes. Index tests check the sentinel and untouched output suffix.

[observed] [guard.c](guard.c): **73,737 successful calls**, lengths 0..8192,
with `src+n+64` exactly at a PROT_NONE page and input pages read-only.
Index storage ends exactly after `n+1` u32 entries; string destination storage
ends exactly 64 bytes after the decoded prefix. Dense operators, scalar
runs, strings and raw-control rejection exercise both stage-1 variants.
These executions supplement the differential; they are not a footprint proof.

## What a proof could reuse, and what it must add

[observed] The relevant UTF-8 results are summarized in
[LLP 0002.003 §11.6](../../../llp/0002.003-validated-native-backend.rfc.md#116-after-s1-the-next-steps),
with the lookup in `validator/Validator/Utf8/LookupProof.lean`, the program
proof in `Showcase/Utf8Proof*.lean`, and the encoded theorem in
`Lower/Utf8Spec.lean`. Existing ISA execution, memory, vector and structured
loop layers remain unchanged.

[inferred] Reuse the lookup correctness, EXT/byte-table/comparison semantics,
ASCII/stale-PREV reasoning, word decoding/encoding connection, loop/ABI
machinery and read-bound arguments. The separate route can reuse the entire
unchanged UTF-8 theorem. The folded route needs a new composition invariant:
index writes preserve source and literal reads, masked spaces replace the
old masked zeros, and the exact-block final INC check replaces the old
synthetic-zero tail. It cannot inherit the read-only whole-function theorem
unchanged.

[inferred] New obligations include an independent lexical indexing predicate
with malformed-input quote/escape behavior; exact mask packing and operator
classification; odd-backslash carry arithmetic; prefix-XOR parity across
blocks; the inside-string fast-path invariant permitting stale predecessor
state; sparse ordered extraction and cardinality; sentinel inclusion in the
write footprint; termination; and input/image/output separation. For stores,
prove every index write lies in `index[0..n+1)`, the valid initialized prefix
is exactly `count+1`, and source, padding, image and unrelated memory are
unchanged. Reuse generic store semantics, not UTF-8's read-only frame.

[inferred] The leaf additionally needs a copy-prefix relation, a first-stop
lemma for the nibble mask/CLZ, and a frame permitting the final whole-vector
overwrite while bounding it by decoded length plus 64. Limit clamping and
padding reads belong in its statement. Exact code/pool binding, ABI and
termination must cover both functions' real words, including all fast paths.

[inferred] A prospective price, in additional lane-hours, with at least
factor-two uncertainty and no allocation implied:

| Work | Lane-hours [inferred] |
|---|---:|
| UTF-8 reuse, folded-tail adaptation and memory composition | 2–5 |
| Lexical predicate, classification and bitmask packing | 4–10 |
| Escape arithmetic, prefix-XOR carry and fast paths | 5–12 |
| Ordered index stores, footprint, bound and sentinel | 5–12 |
| String prefix/copy/limit and store frame | 2–5 |
| Exact-image composition, ABI/termination, review/fix allowance | 4–10 |
| **Total for these leaves** | **22–54** |

[inferred] This excludes stage 2, its full JSON/tape specification, numeric
conversion, and a theorem for the combined parser. Spend no proof hours on
this candidate while J3's performance condition remains unsatisfied.

## Commands and results

[observed] Commands run from the worktree root; raw outputs are under
`showcase/json/bench/raw/stage1/`. No commit, stash, agent, clone, network,
remote command or `lake` invocation was used. All maintained edits are under
`showcase/json/`.

```sh
cargo build -p laser-cli
node showcase/json/bench/inputs.mjs
RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path showcase/json/harness/Cargo.toml --release
RUSTFLAGS='-C target-cpu=native' cargo test --manifest-path showcase/json/harness/Cargo.toml --release -- --nocapture
showcase/json/harness/target/release/json-harness --differential showcase/json/bench/raw/generated/all.txt
python3 showcase/json/proto/audit.py
RUSTFLAGS='-C target-cpu=native' cargo fmt --manifest-path showcase/json/harness/Cargo.toml -- --check
```

[observed] Build and input hash checks pass (10 parity / 21 held-out /
1,886 conformance files). Tests: 6 passed. Differential: 0 failures.
Decoder/ABI: 752 + 28 + 196 code words pass; all four negative probes remain
unsupported. Formatting passes.

```sh
clang -O2 showcase/json/proto/guard.c showcase/json/bench/raw/stage1/stage1.o showcase/json/bench/raw/stage1/strings.o showcase/json/bench/raw/stage1/utf8.o -o showcase/json/bench/raw/stage1/guard
showcase/json/bench/raw/stage1/guard
node showcase/json/bench/run.mjs --stage1 --sets parity --rounds 9 --iters 9 --warmup 5 --out showcase/json/bench/raw/stage1/final-1.jsonl
node showcase/json/bench/run.mjs --stage1 --sets parity --rounds 9 --iters 9 --warmup 5 --out showcase/json/bench/raw/stage1/final-2.jsonl
node showcase/json/bench/analyze.mjs showcase/json/bench/raw/stage1/final-1.jsonl showcase/json/bench/raw/stage1/final-2.jsonl
clang++ -O3 -mcpu=native -std=c++17 -I showcase/json/bench/raw/supplied/simdjson-5.0.4/singleheader showcase/json/proto/strings_bench.cpp showcase/json/bench/raw/stage1/strings.o -o showcase/json/bench/raw/stage1/strings-bench
showcase/json/bench/raw/stage1/strings-bench 9 > showcase/json/bench/raw/stage1/strings-final.jsonl
```

[observed] Guard checks: 73,737 passed. Stage-1 sessions: 60 total prechecks,
540 measurements, 0 failures. String benchmark: 972 measurements, 0 failed
position/copy checks. Runner output paths must be fresh on reproduction.

```sh
git diff --check
npm run check
```

[observed] `npm run check` passes: 22/22 caps regression tests, issue format
valid, 131 LLP documents / 7,992 references / 0 errors / 0 unchecked. The
ordinary run scans 1,870 tracked source files. Adding files to the real index
is blocked because the sandbox cannot write the shared
`/Users/ccheever/projects/laser/.git/worktrees/sc-json1a/index.lock`.

[observed] A second gate run uses a temporary index and object directory
under ignored `bench/raw/stage1/`, with the common object store available
read-only. That index includes every new deliverable file; it scans 1,874
source files and passes the same checks. Logs are `npm-check.log` and
`npm-check-with-new-files.log` there. The orchestrator must stage these files
in the real index before committing. No real index entry or commit was made.

```sh
export GIT_INDEX_FILE="$PWD/showcase/json/bench/raw/stage1/check.index"
export GIT_OBJECT_DIRECTORY="$PWD/showcase/json/bench/raw/stage1/check-objects"
export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
mkdir -p "$GIT_OBJECT_DIRECTORY"
git read-tree HEAD
git add showcase/json/
npm run check
```

[observed] Reinitialize this temporary index before each full gate run: the
caps regression tests create fixture repositories and inherit the Git
variables, so their `git add -A` rewrites that temporary index. The first
budget check covers the deliverables before those fixture tests run. All
index/object writes stay inside the permitted worktree. Both ordinary and
temporary-index gates passed; all assembly/source files also remain below
the requested 1,500-line cap.
