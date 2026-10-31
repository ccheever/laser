# JSON stage 2: unverified, iterative compact-tape prototype

[observed] Studio B, 2026-10-31 UTC, lane `sc-json1b`. **The prototype fails
the 1.7× stage-2 gate.** The C `-O3` serial stage, including the separate
conversion pass, is **7.03×** simdjson stage 2 with the scalar string fallback,
and **4.39×** with sc-json1a's frozen NEON string leaf. The requested full-tape
projection with a hypothetical 1.0× stage 1 is respectively **4.57× / 3.02×**.
Measured full parsing with the scalar index is **9.13× / 7.99×** DOM.
These are unverified prototype measurements, not a proof or official quiet-machine results.

[inferred] J3's condition is unsatisfied, including with the vector string
leaf. Do not fund a JSON word proof of this program. Both its grammar/tape
code and its numeric conversion cost need improvement before another gate.
Even the vector build's grammar alone is 2.94× simdjson's entire serial stage.
No held-out performance measurement or tuning choice was made.

[observed] Governing boundary: [JSON contract](../CONTRACT.md),
[J1–J3](../../../llp/0002.003.002-json-showcase-record.research.md#3-decisions),
and [fragment surface](../../FRAGMENT.md). Existing compiler and `validator*/`
sources are unchanged. No agents, network, remote commands, stash or commits
were used. Only `showcase/json/` contains source/document changes.

[observed] Sources and integration:

- [tape.lsr](stage2/tape.lsr): index-driven state machine and compact-tape writes.
- [string.lsr](stage2/string.lsr): scalar copy leaf, escape decoding and surrogate pairs.
- [number.lsr](stage2/number.lsr): grammar and exact integer/binary64 range refusals.
- [index.lsr](stage2/index.lsr), [utf8.lsr](stage2/utf8.lsr): checked Laser scalar stand-in.
- [main.lsr](stage2/main.lsr): allocation-bearing reachability fixture outside the fragment closure.
- [bridge.c.in](stage2/bridge.c.in), [build.rs](../harness/build.rs): ABI adapter, C `-O3`, optional leaf linkage.
- [stage2.rs](../harness/src/stage2.rs): preallocated workspace, conversion pass and canonical projection.
- [parser.rs](../harness/src/parser.rs): the existing conversion factored into a single-span helper, shared with S0.
- [fragment-check](fragment-check/src/main.rs): calls the repository's existing checker and printer, without a compiler fork.
- [runner](../bench/run.mjs), [analysis](analyze-stage2.mjs): interleaved parity-only profiles and reproducible tables.

[observed] The algorithmic reference was the supplied, hash-verified simdjson
5.0.4 archive's `src/generic/stage2/json_iterator.h`, especially
`walk_document`, object field/continue, array value/continue and scope return.
The implementation uses a state variable and `while`, rather than gotos.
Each iteration consumes `indexes[k]` and looks up `indexes[k+1]`; the final
lookup is the sentinel `n`. It does not walk the raw input to rediscover
structural tokens. Strings, number spellings and scalar trailing whitespace
are inspected locally. The latter rejects unindexed suffixes such as `1x`.
A test removes a colon from the index while preserving source bytes and
confirms refusal, establishing that the index affects parsing.

[observed] Interface: `json_stage2(src,n,indexes,count,tape,bytes,stack)` returns
`{tape,strings,valid}`. Input is at most 64 MiB, with 64 arbitrary readable
padding bytes, tier-(ii) index semantics and one unprojected `n` sentinel.
The full harness uses arm (a)'s existing scalar reference indexer, which
already appends that sentinel and validates UTF-8. The standalone Laser
indexer has the same behavior and is separately fragment-checked.
No input/padding byte is written.

[observed] Caller storage is `n+3` u32 index slots, `n+2` u64 tape words,
`n+64` string bytes, `n+64` conversion scratch bytes and **1,024 u8 stack
cells**. Each stack cell saves the parent continuation (root done, array
continue or object continue). Container type is represented by the current
state. Only initialized prefixes are read; the stack is written on every
push and is not cleared inside or between calls. All variable-sized working
storage is supplied by the caller; no parse call allocates. The C adapter
checks the emitter's allocation and growth counters across every stage-2 call.
The inherited event workspace remains allocated outside timing but is not
used by the prototype.

[observed] Tape words use the low eight bits as the tag:

| Tag | Words | Payload |
|---|---:|---|
| 1 / 2 | 1 | Array open / close |
| 3 / 4 | 1 | Object open / close |
| 5 | 1 | String arena offset in bits 8–35, decoded byte length in bits 36–63 |
| 6 | 2 | Checked number span: next word is `start_u32 | end_u32 << 32`, end exclusive |
| 7 / 8 / 9 | 2 | After conversion: signed integer / unsigned integer / binary64; next word is all 64 value bits |
| 10 / 11 / 12 | 1 | True / false / null |

[observed] Keys and values both use string tag 5; member order and duplicate
keys are retained. There are no matching-container links or random-access DOM
metadata, as permitted by the contract. The 28-bit string fields exceed the
64 MiB input limit. The loose `n+2` word bound covers two-word numbers because
their spelling and required delimiters pay for those words.

[observed] Stage 2 returns tag-6 spans, with the contract's exact decimal
refusals already checked. No binary64 conversion is called from Laser.
After return, the host traverses those spans and replaces each number header
and payload in place using `convert_number_outside_claim`. It retains the
existing long-exponent normalization, underflow handling and negative zero.
This conversion is inside both full and serial timing. The canonical
projection runs afterwards and emits the contract's exact event bytes,
including little-endian numeric bits and decoded string lengths/bytes.
Before conversion, tag 6 and its packed span correspond to the proposed
claim's tag 6 plus two little-endian u64 endpoints.

[observed] The fixed C leaf ABI is
`json_string_scan(src,pos,limit,dst) -> size_t`. The scalar Laser fallback has
one extra scalar destination offset because the fragment cannot borrow a
shifted mutable subview. The adapter translates this to `dst + offset`.
`JSON_STRING_LEAF_OBJECT` replaces only that emitted fallback body; all
grammar, escapes and refusal logic remain emitted Laser.
The extra experiment freezes the sibling lane's locally available leaf in
[2026-10-31-stage2-string-leaf.s](../bench/recorded/2026-10-31-stage2-string-leaf.s),
source SHA-256 `d73082de42792a28751b10093a217f6dd72cb6e4f90ca947a0dc54d353f9cc7b`,
object SHA-256 `74a73e2016bee75719966b80a4f0830d50c8834ef30a9e0757a9b0cceed601a6`.
It may overwrite up to 16 unobserved arena bytes at the stopping block;
`n+64` output slack contains those writes. It uses readable input padding
but clamps its returned position to the logical limit. No stage-1 words
were substituted in either build.

[observed] Fragment conformance: `showcase/fragment/` does not exist here;
the lexer uses `laser_native::fragment::{check,Checked::print}` through
`laser fragment ... --contract lexer-v1`. The new small Rust driver calls
those same public functions on the unchanged compiler. Results: **15 functions**
checked/printed from `json_stage2`, **one** from `json_string_scan`, and **four**
from `json_index`, with zero checker/printer diagnostics. The source has no
recursion, `loop`, owned buffer locals, allocation, mutable subviews, externs
or indirect calls in those closures. Each `while` has written length/capacity
invariants and a decreasing bound; range-for endpoints are explicit bounded
sizes. Unicode division/remainder by powers of two was replaced in source
by shifts/masks. The C emitter accepted the final source without
`E_UNSUPPORTED`. Each source file is under 1,500 lines; the largest Laser
file is 516 lines.

[observed] The diagnostic extracted tree has 1,022 scalar locals, ten
lowered loops and 52 direct-call sites across the 15 stage-2 functions
(counted from the printed constructor fields). It is not a frozen JSON IR
or a proved `ProgramContract`. The CLI still refuses the JSON entry with
seven `E_FRAGMENT_TYPE` diagnostics for the **lexer ABI**, exit status 2.
The underlying closure checker passes before that ABI check fails.

[inferred] The source has the constant-SP fragment form: a fixed acyclic call
graph and caller-supplied bounded scratch. Actual constant SP at every machine
step still requires the fragment lowering's private caller frame arena.
The C ceiling uses ordinary system-compiler call/spill frames; it is not
an exact-word or constant-SP artifact. Static acceptance and differential
success prove neither loop invariants nor memory safety.

[observed] Correctness: the complete existing differential ran on 1,917 input
files plus its generated/direct cases: **36,157 cases, 1,410,123 calls,
zero disagreements**, separately with the scalar fallback and the frozen
vector leaf. The original four arms still run on all tiers; the new arm runs
on tier (iii). Every case uses zero, `0xff` and seeded-random padding, with
alignment rotating modulo 64. The differential compares complete canonical
bytes and input/padding immutability; its small FNV display hashes are not
the oracle. No failures were used to tune against held-out bytes.
The four harness tests pass, including the unchanged overflow midpoint and
million-byte cancelling-exponent regression, index dependence and repeatable
conversion-only profiling.

[observed] Measurement: two sessions **per scanner mode**, nine rotated
interleaved rounds each, 15 samples per invocation, five warmups and the
existing at-least-200-us batch calibration. Each session has 720 timed
invocations and zero failures. Only the ten fixed parity inputs were timed.
The competitor is eager DOM `parse` and its already-indexed stage 2, with
`next_structural_index` reset each call. The prototype serial mode resets
its state/stack depth and includes conversion; grammar mode excludes it.
Conversion-only mode reads a returned-span snapshot prepared outside timing
and writes the same compact value tape, without parsing, reindexing,
restoration copies or allocation inside timing. Grammar-plus-conversion
sums are within about 3% of the measured serial stage on these files.

[observed] Flags: Rust release with `RUSTFLAGS='-C target-cpu=native'`;
Laser's ordinary C emission compiled by clang with
`-std=c11 -O3 -mcpu=native -ffp-contract=off -fPIC`. The C emitter's runtime
bounds/invariant/decrease checks remain; no guard-erasing edits were made.
Allocation, I/O, calibration, dispatch setup and canonical projection are
outside timing. Conversion, stack writes and all output writes are inside.

[observed] Scalar sessions have stage-2 geometric means **6.98× / 7.06×**,
with recorded one-minute load ranges **8.89–13.68 / 6.27–8.16**. Vector-leaf
sessions have **4.38× / 4.40×**, loads **10.86–13.13 / 3.49–3.97**.
All three load averages are retained before every invocation in the raw
JSONL. These shared-machine Studio B results are unofficial; the agreement
across sessions supports this large failed-gate finding, not a quiet-machine
performance claim or confidence interval.

[observed] Scalar binary SHA-256:
`dc430b0cbd65816aed01b0b26984508107ab1c8c62afb49585269d240b283cd9`.
Vector-leaf binary SHA-256:
`54629e5fbb9128628f81d701de89d226c2d418ed4e83324b2f068ddd49f7534f`.
Reproduction rows, source input hashes, compiler versions and timestamps:
[scalar 1](../bench/recorded/2026-10-31-stage2-scalar-1.jsonl),
[scalar 2](../bench/recorded/2026-10-31-stage2-scalar-2.jsonl),
[leaf 1](../bench/recorded/2026-10-31-stage2-leaf-1.jsonl),
[leaf 2](../bench/recorded/2026-10-31-stage2-leaf-2.jsonl).

[observed] Scalar string fallback, ratio of each file's medians across the
18 round medians. Geometric means weight files equally; conversion share
is the isolated conversion time divided by serial time, with an arithmetic
mean in the final row. [inferred] The projected column is computed **per file**
as `0.41 * 1.0 + 0.59 * serial_ratio`, then geometrically averaged. It assumes
a hypothetical 1× stage 1 and is not a measurement of the combined route.
The actual simdjson stage split varies by file; the fixed weights are the
requested projection, not those files' measured shares.

| File | Grammar / simd s2 | Serial incl. conversion / simd s2 | Conversion / serial | Measured full / DOM | Projected full (s1=1) |
|---|---:|---:|---:|---:|---:|
| canada.json | 2.32× | 5.09× | 55.28% | 7.75× | 3.42× |
| citm_catalog.json | 4.15× | 5.47× | 24.26% | 7.49× | 3.64× |
| github_events.json | 8.99× | 9.56× | 3.70% | 11.41× | 6.05× |
| gsoc-2018.json | 10.77× | 10.78× | 0.41% | 14.38× | 6.77× |
| instruments.json | 5.37× | 6.57× | 17.34% | 7.45× | 4.29× |
| marine_ik.json | 2.55× | 4.99× | 48.42% | 6.33× | 3.35× |
| mesh.json | 2.77× | 5.78× | 53.19% | 7.96× | 3.82× |
| numbers.json | 2.81× | 6.44× | 55.40% | 8.83× | 4.21× |
| twitter.json | 8.11× | 8.84× | 5.60% | 10.13× | 5.63× |
| update-center.json | 9.36× | 9.52× | 1.59% | 12.61× | 6.03× |
| Geometric mean | 4.87× | 7.03× | 26.52% mean | 9.13× | 4.57× |

[observed] Frozen NEON string leaf, with the same scalar stage-1 stand-in
and numeric conversion. [inferred] Projection and aggregation follow the
same formula as above.

| File | Grammar / simd s2 | Serial incl. conversion / simd s2 | Conversion / serial | Measured full / DOM | Projected full (s1=1) |
|---|---:|---:|---:|---:|---:|
| canada.json | 2.24× | 4.97× | 55.61% | 7.69× | 3.34× |
| citm_catalog.json | 3.14× | 4.48× | 29.84% | 7.07× | 3.05× |
| github_events.json | 3.34× | 3.67× | 9.37% | 8.52× | 2.57× |
| gsoc-2018.json | 2.01× | 2.09× | 2.15% | 10.12× | 1.64× |
| instruments.json | 3.66× | 4.82× | 22.43% | 6.50× | 3.25× |
| marine_ik.json | 2.44× | 4.90× | 49.31% | 6.32× | 3.30× |
| mesh.json | 2.66× | 5.78× | 52.76% | 7.91× | 3.82× |
| numbers.json | 2.73× | 6.23× | 55.33% | 8.86× | 4.08× |
| twitter.json | 3.81× | 4.31× | 11.37% | 8.08× | 2.95× |
| update-center.json | 4.11× | 4.26× | 3.40% | 9.70× | 2.92× |
| Geometric mean | 2.94× | 4.39× | 29.16% mean | 7.99× | 3.02× |

[observed] Vector-leaf absolute timings (microseconds per call) make the
numeric-heavy cost visible. These are independent profile measurements,
not a subtraction of two large full-call timings.

| File | simd DOM | simd s1 | simd s2 | Prototype full | Scalar s1 | Grammar | Conversion | Serial | (grammar+conversion)/serial |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| canada.json | 1170.50 | 284.58 | 882.25 | 9004.79 | 4666.33 | 1976.96 | 2436.92 | 4382.00 | 1.01 |
| citm_catalog.json | 285.67 | 150.06 | 138.63 | 2021.04 | 1385.33 | 434.88 | 185.10 | 620.42 | 1.00 |
| github_events.json | 10.93 | 5.42 | 5.50 | 93.13 | 71.15 | 18.36 | 1.89 | 20.19 | 1.00 |
| gsoc-2018.json | 519.83 | 289.13 | 217.54 | 5260.71 | 4858.38 | 436.58 | 9.77 | 455.25 | 0.98 |
| instruments.json | 48.57 | 22.71 | 25.86 | 315.63 | 192.23 | 94.67 | 27.94 | 124.56 | 0.98 |
| marine_ik.json | 1526.96 | 425.04 | 1088.46 | 9646.46 | 4205.00 | 2657.83 | 2632.42 | 5338.63 | 0.99 |
| mesh.json | 379.75 | 92.94 | 284.25 | 3004.00 | 1339.38 | 756.63 | 867.17 | 1643.54 | 0.99 |
| numbers.json | 69.32 | 18.36 | 51.29 | 614.33 | 292.83 | 140.17 | 176.69 | 319.33 | 0.99 |
| twitter.json | 118.08 | 63.00 | 54.79 | 954.42 | 715.00 | 208.63 | 26.81 | 235.92 | 1.00 |
| update-center.json | 102.75 | 45.91 | 57.06 | 997.13 | 750.13 | 234.71 | 8.27 | 243.08 | 1.00 |

[observed] On `canada`, `marine_ik`, `mesh` and `numbers`, conversion takes
55.61%, 49.31%, 52.76% and 55.33% of the vector build's serial time. Their
inclusive serial ratios are 4.97×, 4.90×, 5.78× and 6.23×. The scanner improves
string-heavy files substantially, but neither build meets the gate.

[observed] **Floor: unavailable with the existing lowering unchanged.**
The three parts were inspected separately:

| Part | Existing support / concrete missing piece |
|---|---|
| Source checker and frozen IR | The generic closure checker/printer accepts these scalar functions. The CLI accepts only `lexer-v1`; `fragment/print.rs` hardcodes lexer region names, limits, LF padding and entry descriptors. There is no JSON `ProgramContract`, entry adapter or frozen JSON program. |
| S3 generic verified lowering | `FragmentV1Relation.EntryShape` requires the exact seven-parameter lexer signature (Token/Refusal/Level buffers) and three `size` results. This entry has u32 indexes, u64 tape, byte arena/stack and a bool result. `FragmentV1Alloc.Compiler.emitImageRaw` explicitly rejects a different entry ABI. `Statements.ingress` also hardcodes lexer buffer lengths and the two 5,793-entry scratch partitions. |
| Exporter / deployment | The exporter exists: `FragmentV1Alloc.Export.exportLexer` compiles and checks `lexerS3/lexerImage`; `FragmentV1Encode.Export` derives provenance from the lexer's frozen IR, uses the lexer symbol/register contract and writes lexer manifest/words names. It is not a JSON exporter. The UTF-8 path lowers the separate register-level `FragmentExt` tree and `Utf8Program`, not arbitrary source-shaped `FragmentV1` programs. |
| Optional string words | The generic S3 scalar compiler rejects executable lane128 operations and has no external string primitive call/bridge. The C fallback substitution is an unverified benchmark hook. A future proof needs an exact-word leaf theorem and a compositional boundary that allows the hidden tail stores. |

[observed] Source evidence:
[CLI contract](../../../crates/laser-cli/src/fragment.rs),
[entry printer](../../../crates/laser-native/src/fragment/print.rs),
[EntryShape / ProgramContract](../../../validator/Validator/Showcase/FragmentV1Relation.lean),
[compiler ABI guard](../../../validator/Validator/Lower/FragmentV1Alloc/Compiler.lean),
[ingress](../../../validator/Validator/Lower/FragmentV1Alloc/Statements.lean),
[unsupported scalar/lane operations](../../../validator/Validator/Lower/FragmentV1Alloc/Symbolic.lean),
[lexer exporter](../../../validator/Validator/Lower/FragmentV1Alloc/Export.lean),
[serialization](../../../validator/Validator/Lower/FragmentV1Encode/Export.lean),
[UTF-8 lowerer](../../../validator/Validator/Lower/Utf8Layout.lean),
[S3 record](../../../llp/0002.003-validated-native-backend.rfc.md#117-s3-the-generic-verified-lowering-proved),
and [lowering search](../../SEARCH.md). Executable division/remainder was
another concrete unsupported S3 operation; the power-of-two source rewrite
removed it from this prototype. No new scalar IR constructor is requested.

[inferred] The entry rejection alone prevents compiling this program through
the unchanged route. It is stronger evidence than assuming that the generic
simulation or the UTF-8 theorem automatically supplies a new parser ABI.
There are therefore **no floor words or floor timings**. I did not rebuild
or edit `validator*/`, run Lean, forge an exporter receipt, or label C or
handwritten code as proved words. Additional compiler/instantiation failures
could surface once the entry/export path exists; the absence of such failures
has not been experimentally established.

[inferred] Conditional price, in **lane-hours**, if a competitive program
first passes J3. These are scoping estimates, not proof work performed or
a request to fund this failed candidate. The calibration is S3's roughly
56 measured lane-hours, including 23 for generic simulation, 18.5 for the
lexer IR proof and six for 16 helper summaries. Its fourfold miss on the
remaining generic work warrants substantial uncertainty.

| Work needed | Estimated lane-hours | Required result |
|---|---:|---|
| JSON entry/regions/observation and generic ingress transport | 4–10 | Arbitrary padding, u32/u64/byte layouts, 1,024 initialized-prefix stack cells, source/output/scratch disjointness, constant-SP private frames and normal return on contractual inputs |
| JSON extraction/freeze/export integration | 4–10 | Honest source/IR pin, positive program contract, JSON manifest/symbol/ABI, compiled-image equality and an unchanged generic compiler where possible |
| Independent declarative JSON specification and algorithm refinement | 20–40 | Grammar/index correspondence, root completion, depth, ordered duplicate keys, Unicode scalar decoding and exact numeric refusals; no assumption that the chosen program is the JSON specification |
| Helper/root IR proofs and guard discharge | 20–40 | String/number/tape summaries, rank preservation, initialized reads, output capacities and compact-tape/span projection; reusable state-machine induction over the index |
| Exact compiled-word instantiation, safety/ABI/coverage and integration | 8–16 | Generic simulation composition, exact serialized/loaded words, permitted-axiom audit and repeated correctness/timing |
| **Stage-2 subtotal, overlapping stages kept separate above** | **56–116** | Roughly **60–120 h**, not the withdrawn 34–68 h forecast |
| Optional NEON string-leaf proof and composition | 8–20 additional | Word semantics, readable padding, bounded hidden tail stores and the source/IR primitive bridge |

[inferred] Stage-1 word proof, an optimized numeric-conversion implementation
and proof of binary64 conversion are excluded. Conversion remains explicitly
outside the theorem and inside timing. The existing low-cost floor-enable
slice alone is about 8–20 h (first two rows); it would produce a measurable
unverified instance, not a proved JSON parser. A changed fast program must
be repriced rather than carrying these estimates forward automatically.
The present verdict remains **stop before proof**.

[observed] Exact build and verification commands used from the repository
root are below. Raw generated inputs were already present; no input generation
or network operation was needed. Fresh output paths are required by the
runner and fragment diagnostic exporter.

```sh
cargo build -p laser-cli
./target/debug/laser check showcase/json/proto/stage2
./target/debug/laser build showcase/json/proto/stage2 --target native --emitter c --out showcase/json/bench/raw/stage2-native
CARGO_TARGET_DIR=showcase/json/bench/raw/fragment-check-target cargo run --manifest-path showcase/json/proto/fragment-check/Cargo.toml --offline -- showcase/json/bench/raw/stage2-final-ir
./target/debug/laser fragment showcase/json/proto/stage2 --entry json_stage2 --contract lexer-v1 -o showcase/json/bench/raw/stage2-json-abi-unavailable
RUSTFLAGS='-C target-cpu=native' cargo test --manifest-path showcase/json/harness/Cargo.toml --release
RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path showcase/json/harness/Cargo.toml --release
showcase/json/harness/target/release/json-harness --differential showcase/json/bench/raw/generated/all.txt
```

[observed] Results: CLI build succeeds; Laser check has zero errors/warnings;
C emission succeeds; fragment driver passes all three roots; the lexer-only
CLI command is the expected exit-2 ABI refusal; harness tests pass 4/4;
release build succeeds; scalar differential has zero disagreements.

```sh
node showcase/json/bench/run.mjs --stage2 --sets parity --bin showcase/json/bench/raw/stage2-ceiling-scalar/json-harness --rounds 9 --iters 15 --warmup 5 --out showcase/json/bench/raw/stage2-ceiling-scalar/session-1.jsonl
node showcase/json/bench/run.mjs --stage2 --sets parity --bin showcase/json/bench/raw/stage2-ceiling-scalar/json-harness --rounds 9 --iters 15 --warmup 5 --out showcase/json/bench/raw/stage2-ceiling-scalar/session-2.jsonl
node showcase/json/proto/analyze-stage2.mjs showcase/json/bench/raw/stage2-ceiling-scalar/session-1.jsonl showcase/json/bench/raw/stage2-ceiling-scalar/session-2.jsonl
clang -c showcase/json/bench/raw/stage2-leaf/strings.s -o showcase/json/bench/raw/stage2-leaf/strings.o
JSON_STRING_LEAF_OBJECT="$PWD/showcase/json/bench/raw/stage2-leaf/strings.o" RUSTFLAGS='-C target-cpu=native' cargo test --manifest-path showcase/json/harness/Cargo.toml --release
JSON_STRING_LEAF_OBJECT="$PWD/showcase/json/bench/raw/stage2-leaf/strings.o" RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path showcase/json/harness/Cargo.toml --release
showcase/json/bench/raw/stage2-leaf/json-harness --differential showcase/json/bench/raw/generated/all.txt
node showcase/json/bench/run.mjs --stage2 --sets parity --bin showcase/json/bench/raw/stage2-leaf/json-harness --rounds 9 --iters 15 --warmup 5 --out showcase/json/bench/raw/stage2-leaf/session-1.jsonl
node showcase/json/bench/run.mjs --stage2 --sets parity --bin showcase/json/bench/raw/stage2-leaf/json-harness --rounds 9 --iters 15 --warmup 5 --out showcase/json/bench/raw/stage2-leaf/session-2.jsonl
node showcase/json/proto/analyze-stage2.mjs showcase/json/bench/raw/stage2-leaf/session-1.jsonl showcase/json/bench/raw/stage2-leaf/session-2.jsonl
```

[observed] Binary copies were made after each build, before changing the leaf
mode. The restored default executable has the exact SHA-256 of the scalar
ceiling copy; its complete differential was rerun after restoration. For standalone reproduction, first copy the desired
build's `showcase/json/harness/target/release/json-harness` to the named binary
path. The frozen leaf source can be copied from the recorded `.s` above into
`raw/stage2-leaf/strings.s`. The four sessions report 720/720 successful
measurements apiece; vector build tests pass 4/4 and its full differential
has zero disagreements. Differential result artifacts:
[scalar](../bench/recorded/2026-10-31-stage2-scalar-differential.json),
[leaf](../bench/recorded/2026-10-31-stage2-leaf-differential.json).

[observed] Restored the default scalar build and reran its four tests and
release build successfully. Its executable hash equals the scalar timing
binary above. Laser formatting (six files), Rust formatting, Node syntax
checks and `git diff --check` pass.

```sh
RUSTFLAGS='-C target-cpu=native' cargo test --manifest-path showcase/json/harness/Cargo.toml --release
RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path showcase/json/harness/Cargo.toml --release
showcase/json/harness/target/release/json-harness --differential showcase/json/bench/raw/generated/all.txt
GIT_INDEX_FILE="$PWD/showcase/json/bench/raw/stage2-check-index" npm run check
```

[observed] The final scalar differential again passed **36,157 cases /
1,410,123 calls / zero disagreements**. The repository gate passed all budgets, **22/22** caps regressions,
issue format, and **131 LLP documents / 7,996 references / 12,112 files**,
with zero reference/metadata errors (5.10 s on the first final run). Since
this worktree's real git metadata is read-only and the gate inspects tracked
files, a temporary copy of its index included all **21 new files** via
`git add --intent-to-add`. `GIT_INDEX_FILE` points at that copy; the real
index is unchanged. Temporary writable object storage with the real object
directory as an alternate was used while preparing that index. No commit
or staging change to the real worktree was made.
